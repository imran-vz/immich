pub mod migrations;

use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use chrono::{SecondsFormat, Utc};
use futures::future::BoxFuture;
use sqlx::pool::PoolConnection;
use sqlx::{AssertSqlSafe, Connection, PgConnection, PgPool, Postgres, Row};
use tokio::sync::oneshot;

use crate::consts::{LOCK_HEARTBEAT, LOCK_KEEPALIVE_PROBES, MIGRATION_LOCK_TABLE, MIGRATION_TABLE, TABLE_PREFIX};
use crate::error::{FutoError, FutoResult};

const LOG: &str = "Yucca/DatabaseRepository";
const KYSELY_MIGRATION_LOCK_ID: i64 = 3_853_314_791_062_309_107;

pub struct HeldLock {
    release: Option<oneshot::Sender<oneshot::Sender<()>>>,
}

impl HeldLock {
    pub async fn release(mut self) {
        if let Some(release) = self.release.take() {
            let (done, wait) = oneshot::channel();
            if release.send(done).is_ok() {
                let _ = wait.await;
            }
        }
    }
}

#[derive(Default)]
pub struct LockOptions {
    pub on_lost: Option<Box<dyn FnOnce() + Send>>,
    pub paused: Option<Arc<AtomicUsize>>,
    pub heartbeat: Option<Duration>,
}

async fn still_holds(pool: &PgPool, key: &str, pid: i32, started: &str, timeout: Duration) -> Option<bool> {
    let query = sqlx::query(
        r#"SELECT 1 FROM pg_locks
      JOIN pg_stat_activity USING (pid)
      WHERE locktype = 'advisory'
        AND granted
        AND objid = hashtext($1)::oid
        AND pid = $2
        AND backend_start::text = $3"#,
    )
    .bind(key)
    .bind(pid)
    .bind(started)
    .fetch_all(pool);
    match tokio::time::timeout(timeout, query).await {
        Ok(Ok(rows)) => Some(!rows.is_empty()),
        _ => None,
    }
}

pub async fn hold_lock(pool: &PgPool, key: &str, options: LockOptions) -> FutoResult<Option<HeldLock>> {
    let heartbeat = options.heartbeat.unwrap_or(LOCK_HEARTBEAT);
    let mut connection: PoolConnection<Postgres> = pool.acquire().await?;
    let row = sqlx::query(
        "SELECT pg_try_advisory_lock(hashtext($1)) AS locked, pg_backend_pid() AS pid, backend_start::text AS started
         FROM pg_stat_activity WHERE pid = pg_backend_pid()",
    )
    .bind(key)
    .fetch_one(&mut *connection)
    .await?;
    let locked: bool = row.try_get("locked")?;
    let pid: i32 = row.try_get("pid")?;
    let started: String = row.try_get("started")?;
    if !locked {
        return Ok(None);
    }
    let keepalive = heartbeat.as_millis().div_ceil(1000).max(1).to_string();
    sqlx::query(
        "SELECT set_config('tcp_keepalives_idle', $1, false),
                       set_config('tcp_keepalives_interval', $1, false),
                       set_config('tcp_keepalives_count', $2, false)",
    )
    .bind(&keepalive)
    .bind(LOCK_KEEPALIVE_PROBES.to_string())
    .execute(&mut *connection)
    .await?;

    let (release_sender, mut release_receiver) = oneshot::channel::<oneshot::Sender<()>>();
    let pool = pool.clone();
    let key = key.to_owned();
    let LockOptions { on_lost, paused, .. } = options;
    tokio::spawn(async move {
        let done = loop {
            tokio::select! {
                done = &mut release_receiver => break done.ok(),
                () = tokio::time::sleep(heartbeat) => {
                    if paused.as_ref().is_some_and(|count| count.load(Ordering::SeqCst) > 0) {
                        continue;
                    }
                    if still_holds(&pool, &key, pid, &started, heartbeat).await == Some(false) {
                        if let Some(on_lost) = on_lost {
                            on_lost();
                        }
                        connection.detach();
                        return;
                    }
                }
            }
        };
        let alive = sqlx::query("SELECT 1 FROM pg_stat_activity WHERE pid = $1")
            .bind(pid)
            .fetch_all(&pool)
            .await
            .map(|rows| !rows.is_empty())
            .unwrap_or(true);
        if alive {
            if let Err(error) = sqlx::query("SELECT pg_advisory_unlock(hashtext($1))")
                .bind(&key)
                .execute(&mut *connection)
                .await
            {
                tracing::warn!(target: LOG, "Advisory lock session failed {error}");
            }
        } else {
            connection.detach();
        }
        if let Some(done) = done {
            let _ = done.send(());
        }
    });
    Ok(Some(HeldLock {
        release: Some(release_sender),
    }))
}

pub async fn with_session_lock<T, F, Fut>(pool: &PgPool, key: &str, callback: F) -> FutoResult<T>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = FutoResult<T>>,
{
    let mut connection = pool.acquire().await?;
    sqlx::query("SELECT pg_advisory_lock(hashtext($1))")
        .bind(key)
        .execute(&mut *connection)
        .await?;
    let result = callback().await;
    sqlx::query("SELECT pg_advisory_unlock(hashtext($1))")
        .bind(key)
        .execute(&mut *connection)
        .await?;
    result
}

pub async fn with_lock<T, F>(pool: &PgPool, key: &str, callback: F) -> FutoResult<T>
where
    F: for<'c> FnOnce(&'c mut PgConnection) -> BoxFuture<'c, FutoResult<T>>,
{
    let mut transaction = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(key)
        .execute(&mut *transaction)
        .await?;
    let value = callback(&mut transaction).await?;
    transaction.commit().await?;
    Ok(value)
}

async fn table_exists(connection: &mut PgConnection, table: &str) -> FutoResult<bool> {
    let row = sqlx::query(
        "SELECT EXISTS (SELECT 1 FROM pg_catalog.pg_tables WHERE schemaname = current_schema() AND tablename = $1) AS present",
    )
    .bind(table)
    .fetch_one(&mut *connection)
    .await?;
    Ok(row.try_get("present")?)
}

async fn ensure_migration_tables(pool: &PgPool) -> FutoResult<()> {
    let mut connection = pool.acquire().await?;
    if !table_exists(&mut connection, MIGRATION_TABLE).await? {
        sqlx::query(AssertSqlSafe(format!(
            r#"create table if not exists "{MIGRATION_TABLE}" ("name" varchar(255) not null primary key, "timestamp" varchar(255) not null)"#
        )))
        .execute(&mut *connection)
        .await?;
    }
    if !table_exists(&mut connection, MIGRATION_LOCK_TABLE).await? {
        sqlx::query(AssertSqlSafe(format!(
            r#"create table if not exists "{MIGRATION_LOCK_TABLE}" ("id" varchar(255) not null primary key, "is_locked" integer default 0 not null)"#
        )))
        .execute(&mut *connection)
        .await?;
    }
    let exists = sqlx::query(AssertSqlSafe(format!(
        r#"select "id" from "{MIGRATION_LOCK_TABLE}" where "id" = $1"#
    )))
    .bind("migration_lock")
    .fetch_optional(&mut *connection)
    .await?;
    if exists.is_none() {
        sqlx::query(AssertSqlSafe(format!(
            r#"insert into "{MIGRATION_LOCK_TABLE}" ("id", "is_locked") values ($1, $2)"#
        )))
        .bind("migration_lock")
        .bind(0_i32)
        .execute(&mut *connection)
        .await?;
    }
    Ok(())
}

pub async fn run_migrations(pool: &PgPool) -> FutoResult<()> {
    ensure_migration_tables(pool).await?;
    let mut connection = pool.acquire().await?;
    let mut transaction = connection.begin().await?;
    sqlx::query(AssertSqlSafe(format!("select pg_advisory_xact_lock({KYSELY_MIGRATION_LOCK_ID})")))
        .execute(&mut *transaction)
        .await?;
    let mut ledger: Vec<(String, i64)> = sqlx::query(AssertSqlSafe(format!(
        r#"select "name", "timestamp" from "{MIGRATION_TABLE}""#
    )))
    .fetch_all(&mut *transaction)
    .await?
    .into_iter()
    .map(|row| {
        let name = row.try_get::<String, _>("name")?;
        let timestamp = row.try_get::<String, _>("timestamp")?;
        let millis = chrono::DateTime::parse_from_rfc3339(&timestamp).map_or(0, |date| date.timestamp_millis());
        Ok::<_, sqlx::Error>((name, millis))
    })
    .collect::<Result<_, _>>()?;
    ledger.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
    let mut last_timestamp = ledger.last().map_or(i64::MIN, |entry| entry.1);
    let executed: Vec<String> = ledger.into_iter().map(|(name, _)| name).collect();
    for name in &executed {
        if !migrations::MIGRATIONS.iter().any(|migration| migration.name == name) {
            tracing::error!(target: LOG, "Migrations failed: Error: corrupted migrations: previously executed migration {name} is missing");
            return Err(FutoError::error("Migrations failed."));
        }
    }
    for (index, name) in executed.iter().enumerate() {
        if migrations::MIGRATIONS.get(index).map(|migration| migration.name) != Some(name.as_str()) {
            let found = migrations::MIGRATIONS
                .get(index)
                .map(|migration| migration.name)
                .unwrap_or_default();
            tracing::error!(target: LOG, "Migrations failed: Error: corrupted migrations: expected previously executed migration {name} to be at index {index} but {found} was found in its place. New migrations must always have a name that comes alphabetically after the last executed migration.");
            return Err(FutoError::error("Migrations failed."));
        }
    }
    for migration in migrations::MIGRATIONS.iter().skip(executed.len()) {
        let mut failed = None;
        for statement in migration.up {
            if let Err(error) = sqlx::raw_sql(AssertSqlSafe(*statement)).execute(&mut *transaction).await {
                failed = Some(error);
                break;
            }
        }
        if let Some(error) = failed {
            tracing::error!(target: LOG, "Migration \"{}\" failed", migration.name);
            tracing::error!(target: LOG, "Migrations failed: {error}");
            return Err(FutoError::error("Migrations failed."));
        }
        let millis = Utc::now().timestamp_millis().max(last_timestamp.saturating_add(1));
        last_timestamp = millis;
        let timestamp = chrono::DateTime::from_timestamp_millis(millis)
            .unwrap_or_else(Utc::now)
            .to_rfc3339_opts(SecondsFormat::Millis, true);
        sqlx::query(AssertSqlSafe(format!(
            r#"insert into "{MIGRATION_TABLE}" ("name", "timestamp") values ($1, $2)"#
        )))
        .bind(migration.name)
        .bind(timestamp)
        .execute(&mut *transaction)
        .await?;
        tracing::debug!(target: LOG, "Migration \"{}\" succeeded", migration.name);
    }
    transaction.commit().await?;
    tracing::info!(target: LOG, "Finished running migrations");
    Ok(())
}

pub async fn truncate_tables(pool: &PgPool) -> FutoResult<()> {
    let rows = sqlx::query(
        r#"
      SELECT tablename FROM pg_tables
      WHERE schemaname = current_schema()
        AND starts_with(tablename, $1)
        AND tablename NOT IN ($2, $3)"#,
    )
    .bind(TABLE_PREFIX)
    .bind(MIGRATION_TABLE)
    .bind(MIGRATION_LOCK_TABLE)
    .fetch_all(pool)
    .await?;
    if rows.is_empty() {
        return Ok(());
    }
    let tables = rows
        .iter()
        .map(|row| row.try_get::<String, _>("tablename").map(|name| format!("\"{}\"", name.replace('"', "\"\""))))
        .collect::<Result<Vec<_>, _>>()?;
    sqlx::query(AssertSqlSafe(format!("TRUNCATE {}", tables.join(", "))))
        .execute(pool)
        .await?;
    Ok(())
}
