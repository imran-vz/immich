use chrono::{DateTime, Utc};
use futures::stream::BoxStream;
use sqlx::{PgExecutor, PgPool};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct StorageTemplateAssetRow {
    pub id: Uuid,
    #[sqlx(rename = "ownerId")]
    pub owner_id: Uuid,
    #[sqlx(rename = "type")]
    pub asset_type: String,
    pub checksum: Vec<u8>,
    #[sqlx(rename = "originalPath")]
    pub original_path: String,
    #[sqlx(rename = "isExternal")]
    pub is_external: bool,
    pub visibility: String,
    #[sqlx(rename = "originalFileName")]
    pub original_file_name: String,
    #[sqlx(rename = "livePhotoVideoId")]
    pub live_photo_video_id: Option<Uuid>,
    #[sqlx(rename = "fileCreatedAt")]
    pub file_created_at: DateTime<Utc>,
    #[sqlx(rename = "timeZone")]
    pub time_zone: Option<String>,
    #[sqlx(rename = "fileSizeInByte")]
    pub file_size_in_byte: Option<i64>,
    pub make: Option<String>,
    pub model: Option<String>,
    #[sqlx(rename = "lensModel")]
    pub lens_model: Option<String>,
    #[sqlx(rename = "sidecarPath")]
    pub sidecar_path: Option<String>,
}

const STORAGE_TEMPLATE_ASSET_QUERY: &str = r#"select
  "asset"."id",
  "asset"."ownerId",
  "asset"."type",
  "asset"."checksum",
  "asset"."originalPath",
  "asset"."isExternal",
  "asset"."visibility"::text as "visibility",
  "asset"."originalFileName",
  "asset"."livePhotoVideoId",
  "asset"."fileCreatedAt",
  "asset_exif"."timeZone",
  "asset_exif"."fileSizeInByte",
  "asset_exif"."make",
  "asset_exif"."model",
  "asset_exif"."lensModel",
  (
    select
      "asset_file"."path"
    from
      "asset_file"
    where
      "asset_file"."assetId" = "asset"."id"
      and "asset_file"."type" = 'sidecar'
      and "asset_file"."isEdited" = false
    limit
      1
  ) as "sidecarPath"
from
  "asset"
  inner join "asset_exif" on "asset"."id" = "asset_exif"."assetId"
where
  "asset"."deletedAt" is null"#;

pub async fn get_for_storage_template_job(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    include_hidden: bool,
) -> Result<Option<StorageTemplateAssetRow>, sqlx::Error> {
    let hidden = if include_hidden {
        ""
    } else {
        r#" and "asset"."visibility" != 'hidden'"#
    };
    let sql = format!(r#"{STORAGE_TEMPLATE_ASSET_QUERY} and "asset"."id" = $1{hidden}"#);
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(executor)
        .await
}

pub fn stream_for_storage_template_job(
    pool: &PgPool,
) -> BoxStream<'_, Result<StorageTemplateAssetRow, sqlx::Error>> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        r#"{STORAGE_TEMPLATE_ASSET_QUERY} and "asset"."visibility" != 'hidden'"#
    )))
    .fetch(pool)
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct UserStorageLabelRow {
    pub id: Uuid,
    #[sqlx(rename = "storageLabel")]
    pub storage_label: Option<String>,
}

pub async fn get_user_storage_labels(
    executor: impl PgExecutor<'_>,
) -> Result<Vec<UserStorageLabelRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select "id", "storageLabel" from "user" where "user"."deletedAt" is null order by "createdAt" desc"#,
    )
    .fetch_all(executor)
    .await
}

pub async fn get_user_storage_label(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
) -> Result<Option<UserStorageLabelRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select "id", "storageLabel" from "user" where "user"."id" = $1 and "user"."deletedAt" is null"#,
    )
    .bind(user_id)
    .fetch_optional(executor)
    .await
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct AlbumNameRow {
    pub id: Uuid,
    #[sqlx(rename = "albumName")]
    pub album_name: String,
}

pub async fn get_first_album_for_asset(
    executor: impl PgExecutor<'_>,
    owner_id: Uuid,
    asset_id: Uuid,
) -> Result<Option<AlbumNameRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "album"."id",
  "album"."albumName"
from
  "album"
  inner join "album_asset" on "album_asset"."albumId" = "album"."id"
where
  exists (
    select
    from
      "album_user"
    where
      "album_user"."albumId" = "album"."id"
      and "album_user"."userId" = $1
  )
  and "album_asset"."assetId" = $2
  and "album"."deletedAt" is null
order by
  "album"."createdAt" desc
limit
  1"#,
    )
    .bind(owner_id)
    .bind(asset_id)
    .fetch_optional(executor)
    .await
}

pub async fn update_original_path(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
    original_path: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(r#"update "asset" set "originalPath" = $2 where "id" = $1::uuid"#)
        .bind(asset_id)
        .bind(original_path)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn update_person_thumbnail_path(
    executor: impl PgExecutor<'_>,
    owner_id: Uuid,
    person_group_id: Uuid,
    thumbnail_path: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"update "person" set "thumbnailPath" = $3 where "person"."ownerId" = $1 and "person"."personGroupId" = $2"#,
    )
    .bind(owner_id)
    .bind(person_group_id)
    .bind(thumbnail_path)
    .execute(executor)
    .await?;
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct MigrationFileRow {
    #[sqlx(rename = "type")]
    pub file_type: String,
    pub path: String,
    #[sqlx(rename = "isEdited")]
    pub is_edited: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct MigrationAssetRow {
    pub id: Uuid,
    #[sqlx(rename = "ownerId")]
    pub owner_id: Uuid,
}

pub async fn get_for_migration_job(
    executor: impl PgExecutor<'_> + Copy,
    id: Uuid,
) -> Result<Option<(MigrationAssetRow, Vec<MigrationFileRow>)>, sqlx::Error> {
    let asset: Option<MigrationAssetRow> = sqlx::query_as(
        r#"select "asset"."id", "asset"."ownerId" from "asset" where "asset"."id" = $1"#,
    )
    .bind(id)
    .fetch_optional(executor)
    .await?;
    let Some(asset) = asset else {
        return Ok(None);
    };
    let files = sqlx::query_as(
        r#"select "asset_file"."type", "asset_file"."path", "asset_file"."isEdited" from "asset_file" where "asset_file"."assetId" = $1"#,
    )
    .bind(id)
    .fetch_all(executor)
    .await?;
    Ok(Some((asset, files)))
}

pub fn stream_for_migration_job(pool: &PgPool) -> BoxStream<'_, Result<Uuid, sqlx::Error>> {
    sqlx::query_scalar(r#"select "id" from "asset" where "asset"."deletedAt" is null"#).fetch(pool)
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct PersonPathRow {
    #[sqlx(rename = "ownerId")]
    pub owner_id: Uuid,
    #[sqlx(rename = "personGroupId")]
    pub person_group_id: Uuid,
    #[sqlx(rename = "thumbnailPath")]
    pub thumbnail_path: String,
}

pub fn stream_people(pool: &PgPool) -> BoxStream<'_, Result<PersonPathRow, sqlx::Error>> {
    sqlx::query_as(r#"select "ownerId", "personGroupId", "thumbnailPath" from "person""#)
        .fetch(pool)
}

pub async fn get_person_by_group_id(
    executor: impl PgExecutor<'_>,
    owner_id: Uuid,
    person_group_id: Uuid,
) -> Result<Option<PersonPathRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select "ownerId", "personGroupId", "thumbnailPath" from "person" where "person"."personGroupId" = $2 and "person"."ownerId" = $1"#,
    )
    .bind(owner_id)
    .bind(person_group_id)
    .fetch_optional(executor)
    .await
}

pub async fn get_file_samples(executor: impl PgExecutor<'_>) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(r#"select "path" from "asset_file" limit 3"#)
        .fetch_all(executor)
        .await
}

pub async fn migrate_file_paths(
    pool: &PgPool,
    source_regex: &str,
    target: &str,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    for (table, column) in [
        ("asset", "originalPath"),
        ("asset_file", "path"),
        ("person", "thumbnailPath"),
        ("user", "profileImagePath"),
    ] {
        let sql =
            format!(r#"update "{table}" set "{column}" = REGEXP_REPLACE("{column}", $1, $2)"#);
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(source_regex)
            .bind(target)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await
}
