pub mod migrations;

use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use sqlx::{AssertSqlSafe, Connection, PgConnection, PgPool};

pub use migrations::{PORTED_MIGRATIONS, PortedMigration};

use crate::DbError;
use crate::ledger::{self, LedgerMismatch};

pub const MIGRATION_LOCK_TABLE: &str = "kysely_migrations_lock";
pub const MIGRATION_LOCK_ROW_ID: &str = "migration_lock";
pub const KYSELY_MIGRATION_LOCK_ID: i64 = 3_853_314_791_062_309_107;
const LOCK_TIMEOUT_MILLISECONDS: i64 = 60 * 60 * 1_000;
const LOG_TARGET: &str = "DatabaseRepository";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Assessment {
    Fresh,
    Current {
        count: usize,
    },
    Upgrade {
        count: usize,
        pending: Vec<&'static str>,
    },
}

pub fn assess_names(expected: &[&str], actual: &[String]) -> Result<Assessment, LedgerMismatch> {
    if actual.is_empty() {
        return Ok(Assessment::Fresh);
    }
    let Err(mismatch) = ledger::compare(expected, actual) else {
        return Ok(Assessment::Current {
            count: actual.len(),
        });
    };
    if !mismatch.extra.is_empty() {
        return Err(mismatch);
    }
    let applied: BTreeSet<&str> = actual.iter().map(String::as_str).collect();
    let is_prefix = expected
        .iter()
        .take(applied.len())
        .all(|name| applied.contains(name));
    if !is_prefix {
        return Err(mismatch);
    }
    let pending: Option<Vec<&'static str>> = expected[applied.len()..]
        .iter()
        .map(|name| migrations::find(name).map(|migration| migration.name))
        .collect();
    match pending {
        Some(pending) => Ok(Assessment::Upgrade {
            count: actual.len(),
            pending,
        }),
        None => Err(mismatch),
    }
}

pub async fn assess(pool: &PgPool) -> Result<Assessment, DbError> {
    let names = ledger::read_ledger(pool).await?.unwrap_or_default();
    Ok(assess_names(&ledger::expected_migrations(), &names)?)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ExecutedMigration {
    name: String,
    timestamp: String,
}

pub fn parse_executed_at(name: &str, timestamp: &str) -> Result<i64, DbError> {
    DateTime::parse_from_rfc3339(timestamp)
        .or_else(|_| DateTime::parse_from_str(timestamp, "%Y-%m-%d %H:%M:%S%.f%#z"))
        .map(|parsed| parsed.timestamp_millis())
        .map_err(|_| {
            DbError::Boot(format!(
                "corrupted migrations: previously executed migration {name} has an invalid timestamp {timestamp}"
            ))
        })
}

pub fn next_executed_at(now: i64, max_executed_at: i64) -> i64 {
    if now > max_executed_at {
        now
    } else {
        max_executed_at + 1
    }
}

pub fn iso_timestamp(millis: i64) -> String {
    DateTime::<Utc>::from_timestamp_millis(millis)
        .unwrap_or_default()
        .format("%Y-%m-%dT%H:%M:%S%.3fZ")
        .to_string()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrationPlan {
    pub max_executed_at: i64,
    pub pending: Vec<&'static PortedMigration>,
}

fn plan(expected: &[&str], rows: &[ExecutedMigration]) -> Result<MigrationPlan, DbError> {
    let mut executed = Vec::with_capacity(rows.len());
    let mut max_executed_at = 0;
    for row in rows {
        let executed_at = parse_executed_at(&row.name, &row.timestamp)?;
        max_executed_at = max_executed_at.max(executed_at);
        executed.push((executed_at, row.name.as_str()));
    }
    executed.sort_unstable();
    let executed: Vec<&str> = executed.into_iter().map(|(_, name)| name).collect();

    let known: BTreeSet<&str> = expected.iter().copied().collect();
    let extra: Vec<String> = executed
        .iter()
        .filter(|name| !known.contains(*name))
        .map(|name| (*name).to_owned())
        .collect();
    if !extra.is_empty() {
        return Err(LedgerMismatch {
            missing: Vec::new(),
            extra,
        }
        .into());
    }
    for (index, name) in executed.iter().enumerate() {
        if expected[index] != *name {
            return Err(DbError::Boot(format!(
                "corrupted migrations: expected previously executed migration {name} to be at index {index} but {} was found in its place. New migrations must always have a name that comes alphabetically after the last executed migration.",
                expected[index]
            )));
        }
    }

    let applied: BTreeSet<&str> = executed.iter().copied().collect();
    let mut pending = Vec::new();
    let mut unported = Vec::new();
    for name in expected.iter().filter(|name| !applied.contains(*name)) {
        match migrations::find(name) {
            Some(migration) => pending.push(migration),
            None => unported.push((*name).to_owned()),
        }
    }
    if !unported.is_empty() {
        return Err(LedgerMismatch {
            missing: unported,
            extra: Vec::new(),
        }
        .into());
    }
    Ok(MigrationPlan {
        max_executed_at,
        pending,
    })
}

async fn ensure_lock_table(pool: &PgPool) -> Result<(), sqlx::Error> {
    let exists: bool =
        sqlx::query_scalar("SELECT to_regclass('public.kysely_migrations_lock') IS NOT NULL")
            .fetch_one(pool)
            .await?;
    if !exists {
        sqlx::query(
            r#"create table if not exists "kysely_migrations_lock" ("id" varchar(255) not null primary key, "is_locked" integer default 0 not null)"#,
        )
        .execute(pool)
        .await?;
    }
    let row: Option<String> =
        sqlx::query_scalar(r#"select "id" from "kysely_migrations_lock" where "id" = $1"#)
            .bind(MIGRATION_LOCK_ROW_ID)
            .fetch_optional(pool)
            .await?;
    if row.is_none() {
        sqlx::query(r#"insert into "kysely_migrations_lock" ("id", "is_locked") values ($1, $2)"#)
            .bind(MIGRATION_LOCK_ROW_ID)
            .bind(0_i32)
            .execute(pool)
            .await?;
    }
    Ok(())
}

async fn acquire_migration_lock(connection: &mut PgConnection) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(AssertSqlSafe(format!(
        "\n    with set_timeout as (\n      select set_config('lock_timeout', '{LOCK_TIMEOUT_MILLISECONDS}', true) as config_val\n    )\n    select pg_advisory_lock({KYSELY_MIGRATION_LOCK_ID})\n    from set_timeout"
    )))
    .execute(connection)
    .await?;
    Ok(())
}

async fn release_migration_lock(connection: &mut PgConnection) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(AssertSqlSafe(format!(
        "select pg_advisory_unlock({KYSELY_MIGRATION_LOCK_ID})"
    )))
    .execute(connection)
    .await?;
    Ok(())
}

struct RunOutcome {
    succeeded: Vec<&'static str>,
    failed: Option<(&'static str, DbError)>,
}

async fn migrate_up(
    connection: &mut PgConnection,
    expected: &[&str],
) -> Result<RunOutcome, DbError> {
    let mut transaction = connection.begin().await?;
    let rows: Vec<(String, String)> =
        sqlx::query_as(r#"select "name", "timestamp" from "kysely_migrations""#)
            .fetch_all(&mut *transaction)
            .await?;
    let rows: Vec<ExecutedMigration> = rows
        .into_iter()
        .map(|(name, timestamp)| ExecutedMigration { name, timestamp })
        .collect();
    let plan = plan(expected, &rows)?;

    let mut outcome = RunOutcome {
        succeeded: Vec::new(),
        failed: None,
    };
    let mut max_executed_at = plan.max_executed_at;
    for migration in plan.pending {
        let result: Result<(), sqlx::Error> = async {
            for statement in migration.statements {
                sqlx::raw_sql(AssertSqlSafe(*statement))
                    .execute(&mut *transaction)
                    .await?;
            }
            max_executed_at = next_executed_at(Utc::now().timestamp_millis(), max_executed_at);
            sqlx::query(r#"insert into "kysely_migrations" ("name", "timestamp") values ($1, $2)"#)
                .bind(migration.name)
                .bind(iso_timestamp(max_executed_at))
                .execute(&mut *transaction)
                .await?;
            Ok(())
        }
        .await;
        match result {
            Ok(()) => outcome.succeeded.push(migration.name),
            Err(error) => {
                outcome.failed = Some((migration.name, error.into()));
                break;
            }
        }
    }
    if outcome.failed.is_some() {
        transaction.rollback().await?;
    } else {
        transaction.commit().await?;
    }
    Ok(outcome)
}

pub async fn run_migrations(pool: &PgPool) -> Result<Vec<String>, DbError> {
    run_migrations_against(pool, &ledger::expected_migrations()).await
}

pub async fn run_migrations_against(
    pool: &PgPool,
    expected: &[&str],
) -> Result<Vec<String>, DbError> {
    tracing::info!(target: LOG_TARGET, "Running migrations");
    let result = run_locked(pool, expected).await;
    let outcome = match result {
        Ok(outcome) => outcome,
        Err(error) => {
            tracing::error!(target: LOG_TARGET, "Migrations failed: {error}");
            return Err(error);
        }
    };
    for name in &outcome.succeeded {
        tracing::info!(target: LOG_TARGET, "Migration \"{name}\" succeeded");
    }
    if let Some((name, error)) = outcome.failed {
        tracing::warn!(target: LOG_TARGET, "Migration \"{name}\" failed");
        tracing::error!(target: LOG_TARGET, "Migrations failed: {error}");
        return Err(error);
    }
    tracing::info!(target: LOG_TARGET, "Finished running migrations");
    Ok(outcome.succeeded.into_iter().map(str::to_owned).collect())
}

async fn run_locked(pool: &PgPool, expected: &[&str]) -> Result<RunOutcome, DbError> {
    ensure_lock_table(pool).await?;
    let mut connection = pool.acquire().await?.detach();
    let result = async {
        acquire_migration_lock(&mut connection).await?;
        let outcome = migrate_up(&mut connection, expected).await;
        let released = release_migration_lock(&mut connection).await;
        let outcome = outcome?;
        released?;
        Ok::<RunOutcome, DbError>(outcome)
    }
    .await;
    let closed = connection.close().await;
    let outcome = result?;
    closed?;
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    fn rows(values: &[(&str, &str)]) -> Vec<ExecutedMigration> {
        values
            .iter()
            .map(|(name, timestamp)| ExecutedMigration {
                name: (*name).to_owned(),
                timestamp: (*timestamp).to_owned(),
            })
            .collect()
    }

    #[test]
    fn assesses_ledgers() {
        let order = ledger::expected_migrations();
        let base = order.len() - PORTED_MIGRATIONS.len();
        let production: Vec<String> = order[..base].iter().map(|n| (*n).to_owned()).collect();

        assert_eq!(assess_names(&order, &[]), Ok(Assessment::Fresh));
        let all: Vec<String> = order.iter().map(|n| (*n).to_owned()).collect();
        assert_eq!(
            assess_names(&order, &all),
            Ok(Assessment::Current { count: order.len() })
        );
        let pending: Vec<&str> = order[base..].to_vec();
        assert_eq!(
            assess_names(&order, &production),
            Ok(Assessment::Upgrade {
                count: base,
                pending
            })
        );
        let partial: Vec<String> = order[..base + 5].iter().map(|n| (*n).to_owned()).collect();
        assert!(matches!(
            assess_names(&order, &partial),
            Ok(Assessment::Upgrade { count, ref pending }) if count == base + 5 && pending.len() == PORTED_MIGRATIONS.len() - 5
        ));

        let older: Vec<String> = order[..base - 1].iter().map(|n| (*n).to_owned()).collect();
        let error = assess_names(&order, &older).err();
        assert_eq!(
            error.map(|e| e.missing.len()),
            Some(PORTED_MIGRATIONS.len() + 1)
        );

        let mut newer = all.clone();
        newer.push("1899999999999-FromTheFuture".to_owned());
        let error = assess_names(&order, &newer).err();
        assert_eq!(
            error.map(|e| e.extra),
            Some(names(&["1899999999999-FromTheFuture"]))
        );

        let mut gap = production.clone();
        gap.remove(3);
        assert!(assess_names(&order, &gap).is_err());

        let mut skipped = production;
        skipped.push(order[base + 1].to_owned());
        assert!(assess_names(&order, &skipped).is_err());
    }

    #[test]
    fn timestamps_follow_kysely() {
        assert_eq!(
            parse_executed_at("a", "2026-11-23T20:25:57.007Z").ok(),
            Some(1_795_465_557_007)
        );
        assert!(parse_executed_at("a", "2026-12-19 02:00:00.123456+00").is_ok());
        assert_eq!(
            parse_executed_at("a", "nope").err().map(|e| e.to_string()),
            Some(
                "corrupted migrations: previously executed migration a has an invalid timestamp nope"
                    .to_owned()
            )
        );
        assert_eq!(iso_timestamp(1_795_465_557_007), "2026-11-23T20:25:57.007Z");
        assert_eq!(iso_timestamp(1_795_465_557_000), "2026-11-23T20:25:57.000Z");
        assert_eq!(next_executed_at(10, 5), 10);
        assert_eq!(next_executed_at(5, 5), 6);
        assert_eq!(next_executed_at(3, 5), 6);
    }

    #[test]
    fn plans_like_kysely() {
        let expected = ["1-a", "2-b", "1795125596774-AddAssetVideoIsFragmented"];
        let planned = plan(
            &expected,
            &rows(&[
                ("2-b", "2026-01-01T00:00:00.000Z"),
                ("1-a", "2026-01-01T00:00:00.000Z"),
            ]),
        );
        let Ok(planned) = planned else {
            panic!("{planned:?}")
        };
        assert_eq!(planned.max_executed_at, 1_767_225_600_000);
        assert_eq!(
            planned.pending.iter().map(|m| m.name).collect::<Vec<_>>(),
            vec!["1795125596774-AddAssetVideoIsFragmented"]
        );

        let reordered = plan(
            &expected,
            &rows(&[
                ("1-a", "2026-01-02T00:00:00.000Z"),
                ("2-b", "2026-01-01T00:00:00.000Z"),
            ]),
        );
        assert!(
            matches!(&reordered, Err(DbError::Boot(message)) if message.starts_with("corrupted migrations: expected previously executed migration 2-b to be at index 0 but 1-a"))
        );

        let unknown = plan(&expected, &rows(&[("0-z", "2026-01-01T00:00:00.000Z")]));
        assert!(matches!(&unknown, Err(DbError::Ledger(m)) if m.extra == names(&["0-z"])));

        let unported = plan(
            &["1-a", "2-b"],
            &rows(&[("1-a", "2026-01-01T00:00:00.000Z")]),
        );
        assert!(matches!(&unported, Err(DbError::Ledger(m)) if m.missing == names(&["2-b"])));
    }
}
