use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct VersionHistoryRow {
    pub id: Uuid,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    pub version: String,
}

pub async fn get_all(
    executor: impl sqlx::PgExecutor<'_>,
) -> Result<Vec<VersionHistoryRow>, sqlx::Error> {
    sqlx::query_as(r#"select * from "version_history" order by "createdAt" desc"#)
        .fetch_all(executor)
        .await
}

pub async fn get_latest(
    executor: impl sqlx::PgExecutor<'_>,
) -> Result<Option<VersionHistoryRow>, sqlx::Error> {
    sqlx::query_as(r#"select * from "version_history" order by "createdAt" desc"#)
        .fetch_optional(executor)
        .await
}

pub async fn create(
    executor: impl sqlx::PgExecutor<'_>,
    version: &str,
) -> Result<VersionHistoryRow, sqlx::Error> {
    sqlx::query_as(r#"insert into "version_history" ("version") values ($1) returning *"#)
        .bind(version)
        .fetch_one(executor)
        .await
}
