use chrono::{DateTime, Utc};
use sqlx::PgExecutor;
use sqlx::types::Json;
use uuid::Uuid;

pub const VIDEO_STREAM_SESSION_PK_CONSTRAINT: &str = "video_stream_session_pkey";

const VIDEO_STREAM: &str = r#"(
    select
      to_json(obj)
    from
      (
        select
          "asset_video"."index",
          "asset_video"."codecName",
          "asset_video"."profile",
          "asset_video"."level",
          "asset_video"."bitrate",
          "asset_exif"."exifImageWidth" as "width",
          "asset_exif"."exifImageHeight" as "height",
          "asset_video"."pixelFormat",
          "asset_video"."frameCount",
          "asset_exif"."fps" as "frameRate",
          "asset_video"."timeBase",
          "asset_video"."timeBaseNum",
          case
            when "asset_exif"."orientation" = '6' then -90
            when "asset_exif"."orientation" = '8' then 90
            when "asset_exif"."orientation" = '3' then 180
            else 0
          end as "rotation",
          "asset_video"."colorPrimaries",
          "asset_video"."colorMatrix",
          "asset_video"."colorTransfer",
          "asset_video"."dvProfile",
          "asset_video"."dvLevel",
          "asset_video"."dvBlSignalCompatibilityId"
        from
          (
            select
              1
          ) as "dummy"
        where
          "asset_video"."assetId" is not null
      ) as obj
  ) as "videoStream""#;

const PACKETS: &str = r#"(
    select
      to_json(obj)
    from
      (
        select
          "asset_keyframe"."pts" as "keyframePts",
          "asset_keyframe"."accDuration" as "keyframeAccDuration",
          "asset_keyframe"."ownDuration" as "keyframeOwnDuration",
          "asset_keyframe"."totalDuration",
          "asset_keyframe"."packetCount",
          "asset_keyframe"."outputFrames"
        from
          (
            select
              1
          ) as "dummy"
        where
          "asset_keyframe"."assetId" is not null
      ) as obj
  ) as "packets""#;

const AUDIO_STREAM: &str = r#"(
    select
      to_json(obj)
    from
      (
        select
          "asset_audio"."index",
          "asset_audio"."codecName",
          "asset_audio"."profile",
          "asset_audio"."bitrate"
        from
          (
            select
              1
          ) as "dummy"
        where
          "asset_audio"."assetId" is not null
      ) as obj
  ) as "audioStream""#;

const VIDEO_FORMAT: &str = r#"(
    select
      to_json(obj)
    from
      (
        select
          "asset_video"."formatName",
          "asset_video"."formatLongName",
          "asset"."duration",
          "asset_video"."bitrate",
          "asset_video"."isFragmented"
        from
          (
            select
              1
          ) as "dummy"
        where
          "asset_video"."assetId" is not null
      ) as obj
  ) as "format""#;

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct StreamInfoRow {
    #[sqlx(rename = "videoStream")]
    pub video_stream: Json<serde_json::Value>,
    pub packets: Json<serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct TranscodingRow {
    #[sqlx(rename = "originalPath")]
    pub original_path: String,
    #[sqlx(rename = "audioStream")]
    pub audio_stream: Option<Json<serde_json::Value>>,
    #[sqlx(rename = "videoStream")]
    pub video_stream: Json<serde_json::Value>,
    pub format: Json<serde_json::Value>,
    pub packets: Json<serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct SessionRow {
    pub id: Uuid,
    #[sqlx(rename = "assetId")]
    pub asset_id: Uuid,
    #[sqlx(rename = "expiresAt")]
    pub expires_at: DateTime<Utc>,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
}

pub fn is_session_pk_constraint(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .and_then(|error| error.constraint())
        .is_some_and(|name| name == VIDEO_STREAM_SESSION_PK_CONSTRAINT)
}

pub async fn create_session(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    asset_id: Uuid,
    expires_at: DateTime<Utc>,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        r#"insert into "video_stream_session" ("id", "assetId", "expiresAt") values ($1, $2, $3) returning "id""#,
    )
    .bind(id)
    .bind(asset_id)
    .bind(expires_at)
    .fetch_one(executor)
    .await
}

pub async fn get_session(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    now: DateTime<Utc>,
) -> Result<Option<SessionRow>, sqlx::Error> {
    sqlx::query_as(r#"select * from "video_stream_session" where "id" = $1 and "expiresAt" > $2"#)
        .bind(id)
        .bind(now)
        .fetch_optional(executor)
        .await
}

pub async fn extend_session(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    expires_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(r#"update "video_stream_session" set "expiresAt" = $1 where "id" = $2"#)
        .bind(expires_at)
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn delete_session(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(r#"delete from "video_stream_session" where "id" = $1"#)
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn get_for_main_playlist(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<StreamInfoRow>, sqlx::Error> {
    let sql = format!(
        r#"select
  {VIDEO_STREAM},
  {PACKETS}
from
  "asset"
  inner join "asset_exif" on "asset"."id" = "asset_exif"."assetId"
  inner join "asset_video" on "asset"."id" = "asset_video"."assetId"
  inner join "asset_keyframe" on "asset"."id" = "asset_keyframe"."assetId"
where
  "asset"."id" = $1"#
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(executor)
        .await
}

pub async fn get_for_media_playlist(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    session_id: Uuid,
    now: DateTime<Utc>,
) -> Result<Option<StreamInfoRow>, sqlx::Error> {
    let sql = format!(
        r#"select
  {VIDEO_STREAM},
  {PACKETS}
from
  "asset"
  inner join "asset_exif" on "asset"."id" = "asset_exif"."assetId"
  inner join "video_stream_session" on "asset"."id" = "video_stream_session"."assetId"
  inner join "asset_video" on "asset"."id" = "asset_video"."assetId"
  inner join "asset_keyframe" on "asset"."id" = "asset_keyframe"."assetId"
where
  "asset"."id" = $1
  and "video_stream_session"."id" = $2
  and "video_stream_session"."expiresAt" > $3"#
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(session_id)
        .bind(now)
        .fetch_optional(executor)
        .await
}

pub async fn get_for_transcoding(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<TranscodingRow>, sqlx::Error> {
    let sql = format!(
        r#"select
  "asset"."originalPath",
  {AUDIO_STREAM},
  {VIDEO_STREAM},
  {VIDEO_FORMAT},
  {PACKETS}
from
  "asset"
  inner join "asset_exif" on "asset"."id" = "asset_exif"."assetId"
  left join "asset_audio" on "asset"."id" = "asset_audio"."assetId"
  inner join "asset_video" on "asset"."id" = "asset_video"."assetId"
  inner join "asset_keyframe" on "asset"."id" = "asset_keyframe"."assetId"
where
  "asset"."id" = $1"#
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(executor)
        .await
}
