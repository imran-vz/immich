use futures::stream::BoxStream;
use serde_json::Value;
use sqlx::types::Json;
use sqlx::{PgExecutor, PgPool};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct VideoConversionRow {
    pub id: Uuid,
    #[sqlx(rename = "ownerId")]
    pub owner_id: Uuid,
    #[sqlx(rename = "originalPath")]
    pub original_path: String,
    pub files: Json<Value>,
    #[sqlx(rename = "audioStream")]
    pub audio_stream: Option<Json<Value>>,
    #[sqlx(rename = "videoStream")]
    pub video_stream: Option<Json<Value>>,
    pub format: Option<Json<Value>>,
}

pub fn stream_for_video_conversion(
    pool: &PgPool,
    force: bool,
) -> BoxStream<'_, Result<Uuid, sqlx::Error>> {
    let sql = if force {
        r#"select "asset"."id" from "asset" where "asset"."type" = 'VIDEO' and "asset"."deletedAt" is null"#
    } else {
        r#"select
  "asset"."id"
from
  "asset"
where
  "asset"."type" = 'VIDEO'
  and not exists (
    select
      "asset_file"."id"
    from
      "asset_file"
    where
      "asset_file"."assetId" = "asset"."id"
      and "asset_file"."type" = 'encoded_video'
  )
  and "asset"."deletedAt" is null"#
    };
    sqlx::query_scalar::<_, Uuid>(sql).fetch(pool)
}

pub async fn get_for_video_conversion(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<VideoConversionRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "asset"."id",
  "asset"."ownerId",
  "asset"."originalPath",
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
  (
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
  ) as "audioStream",
  (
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
  ) as "videoStream",
  (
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
  ) as "format"
from
  "asset"
  inner join "asset_exif" on "asset"."id" = "asset_exif"."assetId"
  inner join "asset_video" on "asset_video"."assetId" = "asset"."id"
  left join "asset_audio" on "asset_audio"."assetId" = "asset"."id"
where
  "asset"."id" = $1
  and "asset"."type" = 'VIDEO'"#,
    )
    .bind(id)
    .fetch_optional(executor)
    .await
}

pub async fn upsert_file(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
    file_type: &str,
    path: &str,
    is_edited: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"insert into "asset_file" ("assetId", "type", "path", "isEdited") values ($1, $2, $3, $4) on conflict ("assetId", "type", "isEdited") do update set "path" = "excluded"."path""#,
    )
    .bind(asset_id)
    .bind(file_type)
    .bind(path)
    .bind(is_edited)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn delete_files(executor: impl PgExecutor<'_>, ids: &[Uuid]) -> Result<(), sqlx::Error> {
    if ids.is_empty() {
        return Ok(());
    }
    sqlx::query(r#"delete from "asset_file" where "id" = any($1::uuid[])"#)
        .bind(ids)
        .execute(executor)
        .await?;
    Ok(())
}
