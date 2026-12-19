use serde_json::Value;
use sqlx::types::Json;
use sqlx::{PgExecutor, PgPool, Postgres, QueryBuilder};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct AssetEditRow {
    pub id: Uuid,
    pub action: String,
    pub parameters: Json<Value>,
}

pub async fn get_all(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
) -> Result<Vec<AssetEditRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "id",
  "action",
  "parameters"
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

pub async fn replace_all(
    pool: &PgPool,
    asset_id: Uuid,
    edits: &[(String, Value)],
) -> Result<Vec<AssetEditRow>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query(r#"delete from "asset_edit" where "assetId" = $1"#)
        .bind(asset_id)
        .execute(&mut *tx)
        .await?;
    let rows = if edits.is_empty() {
        Vec::new()
    } else {
        let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(
            r#"insert into "asset_edit" ("assetId", "sequence", "action", "parameters") values "#,
        );
        let mut separated = builder.separated(", ");
        for (sequence, (action, parameters)) in edits.iter().enumerate() {
            separated.push("(");
            separated.push_bind_unseparated(asset_id);
            separated.push_unseparated(", ");
            separated.push_bind_unseparated(i32::try_from(sequence).unwrap_or(i32::MAX));
            separated.push_unseparated(", ");
            separated.push_bind_unseparated(action.clone());
            separated.push_unseparated(", ");
            separated.push_bind_unseparated(Json(parameters.clone()));
            separated.push_unseparated("::jsonb)");
        }
        builder.push(r#" returning "id", "action", "parameters""#);
        builder
            .build_query_as::<AssetEditRow>()
            .fetch_all(&mut *tx)
            .await?
    };
    tx.commit().await?;
    Ok(rows)
}
