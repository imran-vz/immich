use std::collections::BTreeSet;
use std::fmt;

use sqlx::{AssertSqlSafe, Connection, PgPool};

use crate::DbError;

pub const MIGRATION_ORDER: &str = include_str!("../../../../server/src/schema/migrations/ORDER");
pub const BASELINE_SQL: &str = include_str!("../schema/baseline.sql");
pub const BASELINE_PATH: &str = "server-rs/crates/immich-db/schema/baseline.sql";
pub const LEDGER_TABLE: &str = "kysely_migrations";

pub fn expected_migrations() -> Vec<&'static str> {
    parse_order(MIGRATION_ORDER)
}

pub fn parse_order(order: &str) -> Vec<&str> {
    order
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerMismatch {
    pub missing: Vec<String>,
    pub extra: Vec<String>,
}

impl fmt::Display for LedgerMismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "The database migration ledger ({LEDGER_TABLE}) does not match the migrations this server was built for."
        )?;
        if !self.missing.is_empty() {
            writeln!(
                f,
                "Migrations missing from the database: {}",
                self.missing.join(", ")
            )?;
            writeln!(
                f,
                "Starting this server applies missing migrations only to databases already migrated by Immich v3.4.x or later. Upgrade older databases by starting the matching Node release once, then start this server again."
            )?;
        }
        if !self.extra.is_empty() {
            writeln!(
                f,
                "Migrations in the database that this server does not know (the database was migrated by a newer version; downgrades are not supported): {}",
                self.extra.join(", ")
            )?;
        }
        write!(f, "Refusing to start.")
    }
}

impl std::error::Error for LedgerMismatch {}

pub fn compare(expected: &[&str], actual: &[String]) -> Result<(), LedgerMismatch> {
    let expected_set: BTreeSet<&str> = expected.iter().copied().collect();
    let actual_set: BTreeSet<&str> = actual.iter().map(String::as_str).collect();
    let missing: Vec<String> = expected
        .iter()
        .filter(|name| !actual_set.contains(*name))
        .map(|name| (*name).to_owned())
        .collect();
    let extra: Vec<String> = actual_set
        .iter()
        .filter(|name| !expected_set.contains(*name))
        .map(|name| (*name).to_owned())
        .collect();
    if missing.is_empty() && extra.is_empty() {
        Ok(())
    } else {
        Err(LedgerMismatch { missing, extra })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LedgerState {
    Fresh,
    Current { count: usize },
}

pub async fn read_ledger(pool: &PgPool) -> Result<Option<Vec<String>>, sqlx::Error> {
    let exists: bool =
        sqlx::query_scalar("SELECT to_regclass('public.kysely_migrations') IS NOT NULL")
            .fetch_one(pool)
            .await?;
    if !exists {
        return Ok(None);
    }
    let names: Vec<String> =
        sqlx::query_scalar("SELECT name FROM public.kysely_migrations ORDER BY name ASC")
            .fetch_all(pool)
            .await?;
    Ok(Some(names))
}

pub async fn check_ledger_against(
    pool: &PgPool,
    expected: &[&str],
) -> Result<LedgerState, DbError> {
    match read_ledger(pool).await? {
        None => Ok(LedgerState::Fresh),
        Some(names) if names.is_empty() => Ok(LedgerState::Fresh),
        Some(names) => {
            compare(expected, &names)?;
            Ok(LedgerState::Current { count: names.len() })
        }
    }
}

pub async fn check_ledger(pool: &PgPool) -> Result<LedgerState, DbError> {
    check_ledger_against(pool, &expected_migrations()).await
}

pub fn prepare_baseline(sql: &str) -> Result<String, DbError> {
    if sql.trim().is_empty() {
        return Err(DbError::BaselineMissing);
    }
    let mut prepared = String::with_capacity(sql.len());
    for line in sql.lines() {
        if line.starts_with('\\') {
            continue;
        }
        let upper = line.trim_start().to_ascii_uppercase();
        if upper.starts_with("COPY ") && upper.contains("FROM STDIN") {
            return Err(DbError::Baseline(
                "baseline.sql contains COPY ... FROM stdin; regenerate it with pg_dump --inserts"
                    .to_owned(),
            ));
        }
        prepared.push_str(line);
        prepared.push('\n');
    }
    Ok(prepared)
}

pub async fn apply_baseline_sql(pool: &PgPool, sql: &str) -> Result<(), DbError> {
    let prepared = prepare_baseline(sql)?;
    let mut connection = pool.acquire().await?.detach();
    let result = async {
        let mut transaction = connection.begin().await?;
        sqlx::raw_sql(AssertSqlSafe(prepared))
            .execute(&mut *transaction)
            .await?;
        transaction.commit().await
    }
    .await;
    let closed = connection.close().await;
    result?;
    closed?;
    Ok(())
}

pub async fn apply_baseline(pool: &PgPool) -> Result<(), DbError> {
    apply_baseline_sql(pool, BASELINE_SQL).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embeds_node_migration_order() {
        let names = expected_migrations();
        assert!(names.len() >= 117);
        assert_eq!(
            names.first().copied(),
            Some("1744910873969-InitialMigration")
        );
        assert!(names.iter().all(|name| !name.contains(' ')));
    }

    #[test]
    fn compare_reports_missing_and_extra() {
        let expected = ["a", "b", "c"];
        assert!(compare(&expected, &["c".into(), "a".into(), "b".into()]).is_ok());
        let mismatch = compare(&expected, &["a".into(), "z".into()]).err();
        assert_eq!(
            mismatch,
            Some(LedgerMismatch {
                missing: vec!["b".into(), "c".into()],
                extra: vec!["z".into()]
            })
        );
        let text = mismatch.map(|m| m.to_string()).unwrap_or_default();
        assert!(text.contains("b, c"));
        assert!(text.contains(": z"));
    }

    #[test]
    fn baseline_placeholder_fails_clearly() {
        assert!(matches!(
            prepare_baseline("  \n"),
            Err(DbError::BaselineMissing)
        ));
        assert!(matches!(
            prepare_baseline("COPY public.x (a) FROM stdin;\n"),
            Err(DbError::Baseline(_))
        ));
        let prepared =
            prepare_baseline("\\restrict abc\nCREATE TABLE t ();\n\\unrestrict abc\n").ok();
        assert_eq!(prepared.as_deref(), Some("CREATE TABLE t ();\n"));
    }
}
