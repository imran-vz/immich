use std::collections::BTreeSet;

use sqlx::{AssertSqlSafe, PgPool};

use crate::DbError;

include!(concat!(env!("OUT_DIR"), "/rs_migrations.rs"));

pub const RS_SCHEMA: &str = "immich_rs";
pub const RS_MIGRATIONS_LOCK: i64 = 0x0069_6d6d_5f72_7300;

pub async fn applied_rs_migrations(pool: &PgPool) -> Result<Vec<String>, sqlx::Error> {
    let exists: bool = sqlx::query_scalar("SELECT to_regclass('immich_rs.migrations') IS NOT NULL")
        .fetch_one(pool)
        .await?;
    if !exists {
        return Ok(Vec::new());
    }
    sqlx::query_scalar("SELECT name FROM immich_rs.migrations ORDER BY name ASC")
        .fetch_all(pool)
        .await
}

pub async fn run_rs_migrations(pool: &PgPool) -> Result<Vec<String>, DbError> {
    run_migrations(pool, RS_MIGRATIONS).await
}

pub async fn run_migrations(
    pool: &PgPool,
    migrations: &[(&str, &str)],
) -> Result<Vec<String>, DbError> {
    let mut transaction = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(RS_MIGRATIONS_LOCK)
        .execute(&mut *transaction)
        .await?;
    sqlx::raw_sql(
        "CREATE SCHEMA IF NOT EXISTS immich_rs;
         CREATE TABLE IF NOT EXISTS immich_rs.migrations (
           name text PRIMARY KEY,
           applied_at timestamptz NOT NULL DEFAULT now()
         );",
    )
    .execute(&mut *transaction)
    .await?;

    let applied: BTreeSet<String> =
        sqlx::query_scalar::<_, String>("SELECT name FROM immich_rs.migrations")
            .fetch_all(&mut *transaction)
            .await?
            .into_iter()
            .collect();
    let known: BTreeSet<&str> = migrations.iter().map(|(name, _)| *name).collect();
    let unknown: Vec<&str> = applied
        .iter()
        .map(String::as_str)
        .filter(|name| !known.contains(name))
        .collect();
    if !unknown.is_empty() {
        return Err(DbError::RsMigrations(format!(
            "{RS_SCHEMA} has migrations this build does not know (applied by a newer Rust server): {}",
            unknown.join(", ")
        )));
    }

    let mut newly_applied = Vec::new();
    for (name, sql) in migrations {
        if applied.contains(*name) {
            continue;
        }
        tracing::info!(target: "DatabaseRepository", "Running {RS_SCHEMA} migration \"{name}\"");
        sqlx::raw_sql(AssertSqlSafe(*sql))
            .execute(&mut *transaction)
            .await?;
        sqlx::query("INSERT INTO immich_rs.migrations (name) VALUES ($1)")
            .bind(*name)
            .execute(&mut *transaction)
            .await?;
        newly_applied.push((*name).to_owned());
    }
    transaction.commit().await?;
    Ok(newly_applied)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embeds_rust_migrations_in_order() {
        let names: Vec<&str> = RS_MIGRATIONS.iter().map(|(name, _)| *name).collect();
        assert_eq!(names.first().copied(), Some("0001_job_queue"));
        let mut sorted = names.clone();
        sorted.sort_unstable();
        assert_eq!(names, sorted);
        assert!(RS_MIGRATIONS.iter().all(|(_, sql)| !sql.trim().is_empty()));
    }
}
