use chrono::{DateTime, Utc};
use sqlx::PgExecutor;
use uuid::Uuid;

pub const ASSET_CHECKSUM_CONSTRAINT: &str = "UQ_assets_owner_checksum";

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct ChecksumRow {
    pub id: Uuid,
    pub checksum: Vec<u8>,
    #[sqlx(rename = "deletedAt")]
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AssetCreate<'a> {
    pub owner_id: Uuid,
    pub checksum: &'a [u8],
    pub checksum_algorithm: &'a str,
    pub original_path: &'a str,
    pub file_created_at: DateTime<Utc>,
    pub file_modified_at: DateTime<Utc>,
    pub local_date_time: DateTime<Utc>,
    pub asset_type: &'a str,
    pub is_favorite: Option<bool>,
    pub duration: Option<i64>,
    pub visibility: &'a str,
    pub live_photo_video_id: Option<Uuid>,
    pub original_file_name: &'a str,
}

pub fn is_asset_checksum_constraint(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .and_then(|error| error.constraint())
        .is_some_and(|name| name == ASSET_CHECKSUM_CONSTRAINT)
}

pub async fn get_upload_asset_id_by_checksum(
    executor: impl PgExecutor<'_>,
    owner_id: Uuid,
    checksum: &[u8],
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        r#"select "id" from "asset" where "ownerId" = $1::uuid and "checksum" = $2 and "libraryId" is null limit 1"#,
    )
    .bind(owner_id)
    .bind(checksum)
    .fetch_optional(executor)
    .await
}

pub async fn get_by_checksums(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    checksums: &[Vec<u8>],
) -> Result<Vec<ChecksumRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select "id", "checksum", "deletedAt" from "asset" where "ownerId" = $1::uuid and "checksum" = any($2::bytea[])"#,
    )
    .bind(user_id)
    .bind(checksums)
    .fetch_all(executor)
    .await
}

pub async fn create(
    executor: impl PgExecutor<'_>,
    asset: &AssetCreate<'_>,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        r#"insert into "asset" ("ownerId", "libraryId", "checksum", "checksumAlgorithm", "originalPath", "fileCreatedAt", "fileModifiedAt", "localDateTime", "type", "isFavorite", "duration", "visibility", "livePhotoVideoId", "originalFileName")
values ($1::uuid, null, $2, $3::asset_checksum_algorithm_enum, $4, $5, $6, $7, $8, coalesce($9, false), $10::integer, $11::asset_visibility_enum, $12::uuid, $13)
returning "id""#,
    )
    .bind(asset.owner_id)
    .bind(asset.checksum)
    .bind(asset.checksum_algorithm)
    .bind(asset.original_path)
    .bind(asset.file_created_at)
    .bind(asset.file_modified_at)
    .bind(asset.local_date_time)
    .bind(asset.asset_type)
    .bind(asset.is_favorite)
    .bind(asset.duration)
    .bind(asset.visibility)
    .bind(asset.live_photo_video_id)
    .bind(asset.original_file_name)
    .fetch_one(executor)
    .await
}

pub async fn upsert_exif_file_size(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
    file_size_in_byte: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"insert into "asset_exif" ("assetId", "fileSizeInByte") values ($1::uuid, $2)
on conflict ("assetId") do update set "fileSizeInByte" = "excluded"."fileSizeInByte""#,
    )
    .bind(asset_id)
    .bind(file_size_in_byte)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn add_shared_link_assets(
    executor: impl PgExecutor<'_>,
    shared_link_id: Uuid,
    asset_ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    if asset_ids.is_empty() {
        return Ok(());
    }
    sqlx::query(
        r#"insert into "shared_link_asset" ("assetId", "sharedLinkId")
select "assetId", $2::uuid from unnest($1::uuid[]) with ordinality as t("assetId", ord) order by ord
on conflict do nothing"#,
    )
    .bind(asset_ids)
    .bind(shared_link_id)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn update_usage(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    delta: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"update "user" set "quotaUsageInBytes" = "quotaUsageInBytes" + $1, "updatedAt" = $2 where "id" = $3::uuid and "user"."deletedAt" is null"#,
    )
    .bind(delta)
    .bind(Utc::now())
    .bind(user_id)
    .execute(executor)
    .await?;
    Ok(())
}
