use std::collections::HashSet;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use sqlx::{AssertSqlSafe, PgConnection, PgExecutor};
use uuid::Uuid;

use super::asset::{ExifJson, TagJson};
use super::fragments::{self, EXIF_COLUMNS, TAG_COLUMNS};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AssetJson {
    pub id: Uuid,
    pub owner_id: Uuid,
    #[serde(rename = "type")]
    pub asset_type: String,
    pub original_path: String,
    pub file_created_at: String,
    pub file_modified_at: String,
    pub is_favorite: bool,
    pub duration: Option<i32>,
    pub checksum: String,
    pub live_photo_video_id: Option<Uuid>,
    pub updated_at: String,
    pub created_at: String,
    pub original_file_name: String,
    pub thumbhash: Option<String>,
    pub is_offline: bool,
    pub library_id: Option<Uuid>,
    pub is_external: bool,
    pub deleted_at: Option<String>,
    pub local_date_time: String,
    pub stack_id: Option<Uuid>,
    pub duplicate_id: Option<Uuid>,
    pub status: String,
    pub update_id: Option<Uuid>,
    pub visibility: String,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub is_edited: bool,
    pub checksum_algorithm: String,
    pub exif_info: Option<ExifJson>,
    pub tags: Option<Vec<TagJson>>,
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct StackRow {
    pub id: Uuid,
    #[sqlx(rename = "primaryAssetId")]
    pub primary_asset_id: Uuid,
    #[sqlx(rename = "ownerId")]
    pub owner_id: Uuid,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[sqlx(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
    #[sqlx(rename = "updateId")]
    pub update_id: Uuid,
    pub assets: Json<Vec<AssetJson>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::FromRow)]
pub struct StackForAssetRemoval {
    pub id: Option<Uuid>,
    #[sqlx(rename = "primaryAssetId")]
    pub primary_asset_id: Option<Uuid>,
}

#[derive(Debug, sqlx::FromRow)]
struct ExistingStack {
    id: Uuid,
    assets: Json<Vec<ExistingStackAsset>>,
}

#[derive(Debug, Deserialize)]
struct ExistingStackAsset {
    id: Uuid,
}

fn with_assets(with_tags: bool) -> String {
    let tags = if with_tags {
        format!(
            "{},\n          ",
            fragments::json_array_from(
                &format!(
                    r#"select
                  {TAG_COLUMNS}
                from
                  "tag"
                  inner join "tag_asset" on "tag"."id" = "tag_asset"."tagId"
                where
                  "tag_asset"."assetId" = "asset"."id""#
                ),
                "tags",
            )
        )
    } else {
        String::new()
    };
    fragments::json_array_from(
        &format!(
            r#"select
          "asset".*,
          {tags}to_json("exifInfo") as "exifInfo"
        from
          "asset"
          inner join lateral (
            select
              {EXIF_COLUMNS}
            from
              "asset_exif"
            where
              "asset_exif"."assetId" = "asset"."id"
          ) as "exifInfo" on true
        where
          "asset"."deletedAt" is null
          and "asset"."stackId" = "stack"."id"
          and {}
        order by
          "asset"."fileCreatedAt" asc"#,
            fragments::DEFAULT_VISIBILITY
        ),
        "assets",
    )
}

pub async fn search(
    executor: impl PgExecutor<'_>,
    owner_id: Uuid,
    primary_asset_id: Option<Uuid>,
) -> Result<Vec<StackRow>, sqlx::Error> {
    let filter = if primary_asset_id.is_some() {
        r#" and "stack"."primaryAssetId" = $2"#
    } else {
        ""
    };
    let sql = format!(
        "select\n  \"stack\".*,\n  {}\nfrom\n  \"stack\"\nwhere\n  \"stack\".\"ownerId\" = $1{filter}",
        with_assets(false)
    );
    let mut query = sqlx::query_as::<_, StackRow>(AssertSqlSafe(sql)).bind(owner_id);
    if let Some(primary_asset_id) = primary_asset_id {
        query = query.bind(primary_asset_id);
    }
    query.fetch_all(executor).await
}

pub async fn create(
    connection: &mut PgConnection,
    owner_id: Uuid,
    asset_ids: &[Uuid],
) -> Result<StackRow, sqlx::Error> {
    let existing: Vec<ExistingStack> = sqlx::query_as(
        r#"select
  "stack"."id",
  (
    select
      coalesce(json_agg(agg), '[]')
    from
      (
        select
          "asset"."id"
        from
          "asset"
        where
          "asset"."stackId" = "stack"."id"
          and "asset"."deletedAt" is null
      ) as agg
  ) as "assets"
from
  "stack"
where
  "stack"."ownerId" = $1
  and "stack"."primaryAssetId" = any ($2::uuid[])"#,
    )
    .bind(owner_id)
    .bind(asset_ids)
    .fetch_all(&mut *connection)
    .await?;

    let mut seen = HashSet::new();
    let mut unique_ids: Vec<Uuid> = asset_ids
        .iter()
        .copied()
        .filter(|id| seen.insert(*id))
        .collect();
    for stack in &existing {
        for asset in &stack.assets.0 {
            if seen.insert(asset.id) {
                unique_ids.push(asset.id);
            }
        }
    }

    if !existing.is_empty() {
        let ids: Vec<Uuid> = existing.iter().map(|stack| stack.id).collect();
        sqlx::query(r#"delete from "stack" where "id" = any ($1::uuid[])"#)
            .bind(ids)
            .execute(&mut *connection)
            .await?;
    }

    let primary_asset_id = asset_ids.first().copied().unwrap_or_default();
    let (id,): (Uuid,) = sqlx::query_as(
        r#"insert into "stack" ("ownerId", "primaryAssetId") values ($1, $2) returning "id""#,
    )
    .bind(owner_id)
    .bind(primary_asset_id)
    .fetch_one(&mut *connection)
    .await?;

    sqlx::query(
        r#"update "asset" set "stackId" = $1, "updatedAt" = $2 where "id" = any ($3::uuid[])"#,
    )
    .bind(id)
    .bind(Utc::now())
    .bind(unique_ids)
    .execute(&mut *connection)
    .await?;

    let sql = format!(
        "select\n  \"stack\".*,\n  {}\nfrom\n  \"stack\"\nwhere\n  \"id\" = $1",
        with_assets(false)
    );
    sqlx::query_as::<_, StackRow>(AssertSqlSafe(sql))
        .bind(id)
        .fetch_one(&mut *connection)
        .await
}

pub async fn delete(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(r#"delete from "stack" where "id" = $1::uuid"#)
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn delete_all(executor: impl PgExecutor<'_>, ids: &[Uuid]) -> Result<(), sqlx::Error> {
    if ids.is_empty() {
        return Ok(());
    }
    sqlx::query(r#"delete from "stack" where "id" = any ($1::uuid[])"#)
        .bind(ids)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn update(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    primary_asset_id: Option<Uuid>,
) -> Result<StackRow, sqlx::Error> {
    let set_primary = if primary_asset_id.is_some() {
        r#", "primaryAssetId" = $2"#
    } else {
        ""
    };
    let sql = format!(
        "update \"stack\"\nset\n  \"id\" = $1{set_primary}\nwhere\n  \"id\" = $1::uuid\nreturning\n  \"stack\".*,\n  {}",
        with_assets(true)
    );
    let mut query = sqlx::query_as::<_, StackRow>(AssertSqlSafe(sql)).bind(id);
    if let Some(primary_asset_id) = primary_asset_id {
        query = query.bind(primary_asset_id);
    }
    query.fetch_one(executor).await
}

pub async fn get_by_id(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<StackRow>, sqlx::Error> {
    let sql = format!(
        "select\n  *,\n  {}\nfrom\n  \"stack\"\nwhere\n  \"id\" = $1::uuid",
        with_assets(true)
    );
    sqlx::query_as::<_, StackRow>(AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(executor)
        .await
}

pub async fn get_for_asset_removal(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
) -> Result<Option<StackForAssetRemoval>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "stackId" as "id",
  "stack"."primaryAssetId"
from
  "asset"
  left join "stack" on "stack"."id" = "asset"."stackId"
where
  "asset"."id" = $1"#,
    )
    .bind(asset_id)
    .fetch_optional(executor)
    .await
}

pub async fn merge(
    executor: impl PgExecutor<'_>,
    source_id: Uuid,
    target_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(r#"update "asset" set "stackId" = $1 where "asset"."stackId" = $2"#)
        .bind(target_id)
        .bind(source_id)
        .execute(executor)
        .await?;
    Ok(())
}
