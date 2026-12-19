use serde_json::Value;
use sqlx::types::Json;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct AssetEditSyncRow {
    pub id: Uuid,
    #[sqlx(rename = "assetId")]
    pub asset_id: Uuid,
    pub sequence: i32,
    pub action: String,
    pub parameters: Json<Value>,
}

pub async fn get_asset_edits_with_sync_info(
    executor: impl sqlx::PgExecutor<'_>,
    asset_id: Uuid,
) -> Result<Vec<AssetEditSyncRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "asset_edit"."id",
  "asset_edit"."assetId",
  "asset_edit"."sequence",
  "asset_edit"."action"::text as "action",
  "asset_edit"."parameters"
from
  "asset_edit"
where
  "assetId" = $1
order by
  "sequence" asc"#,
    )
    .bind(asset_id)
    .fetch_all(executor)
    .await
}
