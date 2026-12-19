use sqlx::PgExecutor;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct DownloadAssetRow {
    pub id: Uuid,
    #[sqlx(rename = "livePhotoVideoId")]
    pub live_photo_video_id: Option<Uuid>,
    pub size: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct DownloadMotionAssetRow {
    pub id: Uuid,
    #[sqlx(rename = "livePhotoVideoId")]
    pub live_photo_video_id: Option<Uuid>,
    pub size: Option<i64>,
    #[sqlx(rename = "originalPath")]
    pub original_path: String,
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct OriginalRow {
    pub id: Uuid,
    #[sqlx(rename = "originalFileName")]
    pub original_file_name: String,
    #[sqlx(rename = "editedPath")]
    pub edited_path: Option<String>,
    #[sqlx(rename = "originalPath")]
    pub original_path: String,
}

pub async fn download_asset_ids(
    executor: impl PgExecutor<'_>,
    ids: &[Uuid],
) -> sqlx::Result<Vec<DownloadAssetRow>> {
    sqlx::query_as(
        r#"select "asset"."id", "asset"."livePhotoVideoId", "asset_exif"."fileSizeInByte" as "size" from "asset" inner join "asset_exif" on "assetId" = "id" where "asset"."deletedAt" is null and "asset"."id" = any($1::uuid[])"#,
    )
    .persistent(false)
    .bind(ids)
    .fetch_all(executor)
    .await
}

pub async fn download_motion_asset_ids(
    executor: impl PgExecutor<'_>,
    ids: &[Uuid],
) -> sqlx::Result<Vec<DownloadMotionAssetRow>> {
    sqlx::query_as(
        r#"select "asset"."id", "asset"."livePhotoVideoId", "asset_exif"."fileSizeInByte" as "size", "asset"."originalPath" from "asset" inner join "asset_exif" on "assetId" = "id" where "asset"."deletedAt" is null and "asset"."id" = any($1::uuid[])"#,
    )
    .persistent(false)
    .bind(ids)
    .fetch_all(executor)
    .await
}

pub async fn download_album_id(
    executor: impl PgExecutor<'_>,
    album_id: Uuid,
) -> sqlx::Result<Vec<DownloadAssetRow>> {
    sqlx::query_as(
        r#"select "asset"."id", "asset"."livePhotoVideoId", "asset_exif"."fileSizeInByte" as "size" from "asset" inner join "asset_exif" on "assetId" = "id" inner join "album_asset" on "asset"."id" = "album_asset"."assetId" where "asset"."deletedAt" is null and "album_asset"."albumId" = $1"#,
    )
    .persistent(false)
    .bind(album_id)
    .fetch_all(executor)
    .await
}

pub async fn download_user_id(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
) -> sqlx::Result<Vec<DownloadAssetRow>> {
    sqlx::query_as(
        r#"select "asset"."id", "asset"."livePhotoVideoId", "asset_exif"."fileSizeInByte" as "size" from "asset" inner join "asset_exif" on "assetId" = "id" where "asset"."deletedAt" is null and "asset"."ownerId" = $1 and "asset"."visibility" != 'hidden'"#,
    )
    .persistent(false)
    .bind(user_id)
    .fetch_all(executor)
    .await
}

pub async fn get_for_originals(
    executor: impl PgExecutor<'_>,
    ids: &[Uuid],
    is_edited: bool,
) -> sqlx::Result<Vec<OriginalRow>> {
    let sql = if is_edited {
        r#"select "asset"."id", "originalFileName", "asset_file"."path" as "editedPath", "originalPath" from "asset" left join "asset_file" on "asset"."id" = "asset_file"."assetId" and "asset_file"."isEdited" = true and "asset_file"."type" = 'fullsize' where "asset"."id" = any($1::uuid[])"#
    } else {
        r#"select "asset"."id", "originalFileName", null::text as "editedPath", "originalPath" from "asset" where "asset"."id" = any($1::uuid[])"#
    };
    sqlx::query_as(sql)
        .persistent(false)
        .bind(ids)
        .fetch_all(executor)
        .await
}
