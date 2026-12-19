use sqlx::PgExecutor;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct MoveRow {
    pub id: Uuid,
    #[sqlx(rename = "entityId")]
    pub entity_id: Uuid,
    #[sqlx(rename = "pathType")]
    pub path_type: String,
    #[sqlx(rename = "oldPath")]
    pub old_path: String,
    #[sqlx(rename = "newPath")]
    pub new_path: String,
}

pub async fn create(
    executor: impl PgExecutor<'_>,
    entity_id: Uuid,
    path_type: &str,
    old_path: &str,
    new_path: &str,
) -> Result<MoveRow, sqlx::Error> {
    sqlx::query_as(
        r#"insert into "move_history" ("entityId", "pathType", "oldPath", "newPath") values ($1, $2, $3, $4) returning *"#,
    )
    .bind(entity_id)
    .bind(path_type)
    .bind(old_path)
    .bind(new_path)
    .fetch_one(executor)
    .await
}

pub async fn get_by_entity(
    executor: impl PgExecutor<'_>,
    entity_id: Uuid,
    path_type: &str,
) -> Result<Option<MoveRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  *
from
  "move_history"
where
  "entityId" = $1
  and "pathType" = $2"#,
    )
    .bind(entity_id)
    .bind(path_type)
    .fetch_optional(executor)
    .await
}

pub async fn update(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    old_path: &str,
    new_path: &str,
) -> Result<MoveRow, sqlx::Error> {
    sqlx::query_as(
        r#"update "move_history" set "id" = $1, "oldPath" = $2, "newPath" = $3 where "id" = $1 returning *"#,
    )
    .bind(id)
    .bind(old_path)
    .bind(new_path)
    .fetch_one(executor)
    .await
}

pub async fn delete(executor: impl PgExecutor<'_>, id: Uuid) -> Result<MoveRow, sqlx::Error> {
    sqlx::query_as(
        r#"delete from "move_history"
where
  "id" = $1
returning
  *"#,
    )
    .bind(id)
    .fetch_one(executor)
    .await
}

pub async fn clean_move_history(executor: impl PgExecutor<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"delete from "move_history"
where
  "move_history"."entityId" not in (
    select
      "id"
    from
      "asset"
    where
      "asset"."id" = "move_history"."entityId"
  )
  and "move_history"."pathType" = 'original'"#,
    )
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn clean_move_history_single(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"delete from "move_history"
where
  "move_history"."pathType" = 'original'
  and "entityId" = $1"#,
    )
    .bind(asset_id)
    .execute(executor)
    .await?;
    Ok(())
}
