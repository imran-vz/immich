use chrono::{DateTime, Utc};
use sqlx::{PgExecutor, Postgres, QueryBuilder};
use uuid::Uuid;

use super::asset::PgText;

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct AssetFileRow {
    pub id: Uuid,
    #[sqlx(rename = "assetId")]
    pub asset_id: Uuid,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[sqlx(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
    #[sqlx(rename = "type")]
    pub file_type: PgText,
    pub path: String,
    #[sqlx(rename = "updateId")]
    pub update_id: Uuid,
    #[sqlx(rename = "isEdited")]
    pub is_edited: bool,
    #[sqlx(rename = "isProgressive")]
    pub is_progressive: bool,
    #[sqlx(rename = "isTransparent")]
    pub is_transparent: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AssetFileSearch {
    pub asset_id: Uuid,
    pub file_type: Option<String>,
    pub is_edited: Option<bool>,
    pub is_progressive: Option<bool>,
    pub is_transparent: Option<bool>,
}

pub async fn get(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<AssetFileRow>, sqlx::Error> {
    sqlx::query_as(r#"select * from "asset_file" where "id" = $1"#)
        .bind(id)
        .fetch_optional(executor)
        .await
}

pub async fn search(
    executor: impl PgExecutor<'_>,
    search: &AssetFileSearch,
) -> Result<Vec<AssetFileRow>, sqlx::Error> {
    let mut builder: QueryBuilder<Postgres> =
        QueryBuilder::new(r#"select * from "asset_file" where "assetId" = "#);
    builder.push_bind(search.asset_id);
    if let Some(file_type) = &search.file_type {
        builder.push(r#" and "type" = "#);
        builder.push_bind(file_type.clone());
    }
    if let Some(value) = search.is_edited {
        builder.push(r#" and "isEdited" = "#);
        builder.push_bind(value);
    }
    if let Some(value) = search.is_progressive {
        builder.push(r#" and "isProgressive" = "#);
        builder.push_bind(value);
    }
    if let Some(value) = search.is_transparent {
        builder.push(r#" and "isTransparent" = "#);
        builder.push_bind(value);
    }
    builder
        .build_query_as::<AssetFileRow>()
        .fetch_all(executor)
        .await
}

pub async fn delete(executor: impl PgExecutor<'_>, id: Uuid) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(r#"delete from "asset_file" where "id" = $1"#)
        .bind(id)
        .execute(executor)
        .await?;
    Ok(result.rows_affected() == 1)
}
