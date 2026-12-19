use futures::stream::BoxStream;
use sqlx::{PgExecutor, PgPool};
use uuid::Uuid;

use super::fragments::{STATUS_ACTIVE, STATUS_DELETED, STATUS_TRASHED};

pub fn get_deleted_ids(pool: &PgPool) -> BoxStream<'_, Result<Uuid, sqlx::Error>> {
    sqlx::query_scalar::<_, Uuid>(
        r#"select "id" from "asset" where "status" = $1::assets_status_enum"#,
    )
    .bind(STATUS_DELETED)
    .fetch(pool)
}

pub async fn restore(executor: impl PgExecutor<'_>, user_id: Uuid) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        r#"update "asset"
set
  "status" = $1::assets_status_enum,
  "deletedAt" = $2
where
  "ownerId" = $3
  and "status" = $4::assets_status_enum"#,
    )
    .bind(STATUS_ACTIVE)
    .bind(None::<chrono::DateTime<chrono::Utc>>)
    .bind(user_id)
    .bind(STATUS_TRASHED)
    .execute(executor)
    .await?;
    Ok(result.rows_affected())
}

pub async fn empty(executor: impl PgExecutor<'_>, user_id: Uuid) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        r#"update "asset"
set
  "status" = $1::assets_status_enum
where
  "ownerId" = $2
  and "status" = $3::assets_status_enum"#,
    )
    .bind(STATUS_DELETED)
    .bind(user_id)
    .bind(STATUS_TRASHED)
    .execute(executor)
    .await?;
    Ok(result.rows_affected())
}

pub async fn restore_all(executor: impl PgExecutor<'_>, ids: &[Uuid]) -> Result<u64, sqlx::Error> {
    if ids.is_empty() {
        return Ok(0);
    }
    let result = sqlx::query(
        r#"update "asset"
set
  "status" = $1::assets_status_enum,
  "deletedAt" = $2
where
  "status" = $3::assets_status_enum
  and "id" = any ($4::uuid[])"#,
    )
    .bind(STATUS_ACTIVE)
    .bind(None::<chrono::DateTime<chrono::Utc>>)
    .bind(STATUS_TRASHED)
    .bind(ids)
    .execute(executor)
    .await?;
    Ok(result.rows_affected())
}
