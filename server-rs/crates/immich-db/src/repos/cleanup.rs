use chrono::{DateTime, Utc};
use futures::stream::BoxStream;
use sqlx::types::Json;
use sqlx::{AssertSqlSafe, PgConnection, PgExecutor, PgPool};
use uuid::Uuid;

pub const AUDIT_TABLES: [&str; 16] = [
    "album_audit",
    "album_user_audit",
    "album_asset_audit",
    "asset_audit",
    "asset_face_audit",
    "asset_metadata_audit",
    "asset_edit_audit",
    "memory_audit",
    "memory_asset_audit",
    "partner_audit",
    "person_audit",
    "person_group_audit",
    "stack_audit",
    "user_audit",
    "user_metadata_audit",
    "asset_ocr_audit",
];

#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetDeletionFile {
    pub path: String,
    #[serde(rename = "type")]
    pub file_type: String,
    pub is_edited: bool,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct AssetDeletionRow {
    pub id: Uuid,
    #[sqlx(rename = "libraryId")]
    pub library_id: Option<Uuid>,
    #[sqlx(rename = "ownerId")]
    pub owner_id: Uuid,
    #[sqlx(rename = "livePhotoVideoId")]
    pub live_photo_video_id: Option<Uuid>,
    #[sqlx(rename = "originalPath")]
    pub original_path: String,
    #[sqlx(rename = "isOffline")]
    pub is_offline: bool,
    #[sqlx(rename = "fileSizeInByte")]
    pub file_size_in_byte: Option<i64>,
    pub files: Json<Vec<AssetDeletionFile>>,
    #[sqlx(rename = "stackId")]
    pub stack_id: Option<Uuid>,
    #[sqlx(rename = "stackPrimaryAssetId")]
    pub stack_primary_asset_id: Option<Uuid>,
    #[sqlx(rename = "stackAssetIds")]
    pub stack_asset_ids: Option<Vec<Uuid>>,
}

pub async fn get_for_asset_deletion(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<AssetDeletionRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "asset"."id",
  "asset"."libraryId",
  "asset"."ownerId",
  "asset"."livePhotoVideoId",
  "asset"."originalPath",
  "asset"."isOffline",
  "asset_exif"."fileSizeInByte",
  (
    select
      coalesce(json_agg(agg), '[]')
    from
      (
        select
          "asset_file"."id",
          "asset_file"."path",
          "asset_file"."type",
          "asset_file"."isEdited"
        from
          "asset_file"
        where
          "asset_file"."assetId" = "asset"."id"
      ) as agg
  ) as "files",
  "stack_result"."id" as "stackId",
  "stack_result"."primaryAssetId" as "stackPrimaryAssetId",
  "stack_result"."assets" as "stackAssetIds"
from
  "asset"
  left join "asset_exif" on "asset"."id" = "asset_exif"."assetId"
  left join lateral (
    select
      "stack"."id",
      "stack"."primaryAssetId",
      array(
        select
          "stack_asset"."id"
        from
          "asset" as "stack_asset"
        where
          "stack_asset"."stackId" = "stack"."id"
          and "stack_asset"."id" != "stack"."primaryAssetId"
          and "stack_asset"."visibility" = 'timeline'
          and "stack_asset"."status" != 'deleted'
      ) as "assets"
    from
      "stack"
    where
      "stack"."id" = "asset"."stackId"
  ) as "stack_result" on true
where
  "asset"."id" = $1"#,
    )
    .bind(id)
    .fetch_optional(executor)
    .await
}

pub fn stream_for_deleted_job(
    pool: &PgPool,
    trashed_before: DateTime<Utc>,
) -> BoxStream<'_, Result<Uuid, sqlx::Error>> {
    sqlx::query_scalar(r#"select "id" from "asset" where "asset"."deletedAt" <= $1"#)
        .bind(trashed_before)
        .fetch(pool)
}

pub async fn update_usage(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    delta: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"update "user"
set
  "quotaUsageInBytes" = "quotaUsageInBytes" + $1,
  "updatedAt" = $2
where
  "id" = $3::uuid
  and "user"."deletedAt" is null"#,
    )
    .bind(delta)
    .bind(Utc::now())
    .bind(user_id)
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

pub async fn get_deleted_after(
    executor: impl PgExecutor<'_>,
    target: DateTime<Utc>,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(r#"select "id" from "user" where "user"."deletedAt" < $1"#)
        .bind(target)
        .fetch_all(executor)
        .await
}

pub async fn hard_delete_user(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(r#"delete from "user" where "id" = $1"#)
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn delete_expired_auth_challenges(
    executor: impl PgExecutor<'_>,
    now: DateTime<Utc>,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(r#"delete from "auth_challenge" where "expiresAt" <= $1"#)
        .bind(now)
        .execute(executor)
        .await?;
    Ok(result.rows_affected())
}

pub async fn cleanup_notifications(
    executor: impl PgExecutor<'_>,
    now: DateTime<Utc>,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        r#"delete from "notification"
where
  (
    (
      "deletedAt" is not null
      and "deletedAt" < $1
    )
    or (
      "readAt" > $2
      and "createdAt" < $3
    )
    or (
      "readAt" is null
      and "createdAt" < $4
    )
  )"#,
    )
    .bind(now - chrono::Duration::days(3))
    .bind(now - chrono::Duration::days(2))
    .bind(now - chrono::Duration::days(15))
    .bind(now - chrono::Duration::days(30))
    .execute(executor)
    .await?;
    Ok(result.rows_affected())
}

pub async fn cleanup_audit_table(
    executor: impl PgExecutor<'_>,
    table: &str,
    days: u32,
) -> Result<u64, sqlx::Error> {
    let Some(table) = AUDIT_TABLES.iter().find(|name| **name == table) else {
        return Err(sqlx::Error::Protocol(format!(
            "unknown audit table: {table}"
        )));
    };
    let result = sqlx::query(AssertSqlSafe(format!(
        r#"delete from "{table}" as "{table}" where "{table}"."deletedAt" < now() - interval '{days} days'"#
    )))
    .execute(executor)
    .await?;
    Ok(result.rows_affected())
}

pub fn stream_for_asset_upload_cleanup(
    pool: &PgPool,
    created_before: DateTime<Utc>,
) -> BoxStream<'_, Result<Uuid, sqlx::Error>> {
    sqlx::query_scalar(r#"select "id" from "asset_upload" where "createdAt" < $1"#)
        .bind(created_before)
        .fetch(pool)
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct AssetUploadCleanupRow {
    pub path: String,
    #[sqlx(rename = "sidecarPath")]
    pub sidecar_path: Option<String>,
}

pub async fn lock_for_asset_upload_cleanup(
    connection: &mut PgConnection,
    id: Uuid,
) -> Result<Option<AssetUploadCleanupRow>, sqlx::Error> {
    sqlx::query_as(r#"select "path", "sidecarPath" from "asset_upload" where "id" = $1 for update"#)
        .bind(id)
        .fetch_optional(connection)
        .await
}

pub async fn delete_asset_upload(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"with
  "upload" as (
    delete from "asset_upload"
    where
      "id" = $1
    returning
      "ownerId",
      "size"
  )
update "user"
set
  "quotaUsageInBytes" = "quotaUsageInBytes" - "upload"."size"
from
  "upload"
where
  "user"."id" = "upload"."ownerId""#,
    )
    .bind(id)
    .execute(executor)
    .await?;
    Ok(())
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ExpiredHlsSessionRow {
    pub id: Uuid,
    #[sqlx(rename = "ownerId")]
    pub owner_id: Uuid,
}

pub async fn get_expired_hls_sessions(
    executor: impl PgExecutor<'_>,
    now: DateTime<Utc>,
) -> Result<Vec<ExpiredHlsSessionRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "video_stream_session"."id",
  "asset"."ownerId"
from
  "video_stream_session"
  inner join "asset" on "asset"."id" = "video_stream_session"."assetId"
where
  "video_stream_session"."expiresAt" <= $1"#,
    )
    .bind(now)
    .fetch_all(executor)
    .await
}

pub async fn delete_hls_session(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(r#"delete from "video_stream_session" where "id" = $1"#)
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}
