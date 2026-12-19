use chrono::{DateTime, NaiveDate, Utc};
use futures::stream::BoxStream;
use serde_json::Value;
use sqlx::types::Json;
use sqlx::{PgExecutor, PgPool, Postgres, QueryBuilder};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct MetadataAssetRow {
    pub id: Uuid,
    pub checksum: Vec<u8>,
    #[sqlx(rename = "fileCreatedAt")]
    pub file_created_at: DateTime<Utc>,
    #[sqlx(rename = "isExternal")]
    pub is_external: bool,
    pub visibility: String,
    #[sqlx(rename = "libraryId")]
    pub library_id: Option<Uuid>,
    #[sqlx(rename = "livePhotoVideoId")]
    pub live_photo_video_id: Option<Uuid>,
    #[sqlx(rename = "originalFileName")]
    pub original_file_name: String,
    #[sqlx(rename = "originalPath")]
    pub original_path: String,
    #[sqlx(rename = "ownerId")]
    pub owner_id: Uuid,
    #[sqlx(rename = "type")]
    pub asset_type: String,
    pub width: Option<i32>,
    pub height: Option<i32>,
    #[sqlx(rename = "isEdited")]
    pub is_edited: bool,
    pub faces: Json<Value>,
    pub files: Json<Value>,
    #[sqlx(rename = "clusterGroupId")]
    pub cluster_group_id: Option<Uuid>,
}

pub async fn get_for_metadata_extraction(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<MetadataAssetRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "asset"."id",
  "asset"."checksum",
  "asset"."fileCreatedAt",
  "asset"."isExternal",
  "asset"."visibility"::text as "visibility",
  "asset"."libraryId",
  "asset"."livePhotoVideoId",
  "asset"."originalFileName",
  "asset"."originalPath",
  "asset"."ownerId",
  "asset"."type",
  "asset"."width",
  "asset"."height",
  "asset"."isEdited",
  (
    select
      coalesce(json_agg(agg), '[]')
    from
      (
        select
          "asset_face"."id",
          "asset_face"."sourceType"
        from
          "asset_face"
        where
          "asset_face"."assetId" = "asset"."id"
          and "asset_face"."deletedAt" is null
          and "asset_face"."isVisible" = true
      ) as agg
  ) as "faces",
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
          and "asset_file"."type" = 'sidecar'
      ) as agg
  ) as "files",
  "user"."clusterGroupId"
from
  "asset"
  inner join "user" on "user"."id" = "asset"."ownerId"
where
  "asset"."id" = $1"#,
    )
    .bind(id)
    .fetch_optional(executor)
    .await
}

pub fn stream_for_metadata_extraction(
    pool: &PgPool,
    force: bool,
) -> BoxStream<'_, Result<Uuid, sqlx::Error>> {
    let sql = if force {
        r#"select "asset"."id" from "asset" where "asset"."deletedAt" is null"#
    } else {
        r#"select
  "asset"."id"
from
  "asset"
  left join "asset_job_status" on "asset_job_status"."assetId" = "asset"."id"
where
  (
    "asset_job_status"."metadataExtractedAt" is null
    or "asset_job_status"."assetId" is null
  )
  and "asset"."deletedAt" is null"#
    };
    sqlx::query_scalar::<_, Uuid>(sql).fetch(pool)
}

pub fn stream_for_sidecar(pool: &PgPool, force: bool) -> BoxStream<'_, Result<Uuid, sqlx::Error>> {
    let sql = if force {
        r#"select "asset"."id" from "asset""#
    } else {
        r#"select
  "asset"."id"
from
  "asset"
where
  not exists (
    select
      "asset_file"."id"
    from
      "asset_file"
    where
      "asset_file"."assetId" = "asset"."id"
      and "asset_file"."type" = 'sidecar'
  )"#
    };
    sqlx::query_scalar::<_, Uuid>(sql).fetch(pool)
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct SidecarCheckRow {
    pub id: Uuid,
    #[sqlx(rename = "originalPath")]
    pub original_path: String,
    pub files: Json<Value>,
}

pub async fn get_for_sidecar_check(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<SidecarCheckRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "id",
  "originalPath",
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
          and "asset_file"."type" = 'sidecar'
      ) as agg
  ) as "files"
from
  "asset"
where
  "asset"."id" = $1::uuid
limit
  1"#,
    )
    .bind(id)
    .fetch_optional(executor)
    .await
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct SidecarWriteRow {
    pub id: Uuid,
    #[sqlx(rename = "originalPath")]
    pub original_path: String,
    pub files: Json<Value>,
    pub description: String,
    #[sqlx(rename = "dateTimeOriginal")]
    pub date_time_original: Option<DateTime<Utc>>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub rating: Option<i32>,
    pub tags: Option<Vec<String>>,
    #[sqlx(rename = "timeZone")]
    pub time_zone: Option<String>,
}

pub async fn get_for_sidecar_write(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<SidecarWriteRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "asset"."id",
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
          and "asset_file"."type" = 'sidecar'
      ) as agg
  ) as "files",
  "asset_exif"."description",
  "asset_exif"."dateTimeOriginal",
  "asset_exif"."latitude",
  "asset_exif"."longitude",
  "asset_exif"."rating",
  "asset_exif"."tags",
  "asset_exif"."timeZone"
from
  "asset"
  inner join "asset_exif" on "asset"."id" = "asset_exif"."assetId"
where
  "asset"."id" = $1::uuid
limit
  1"#,
    )
    .bind(id)
    .fetch_optional(executor)
    .await
}

pub async fn get_locked_properties(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
) -> Result<Vec<String>, sqlx::Error> {
    let row: Option<(Option<Vec<String>>,)> =
        sqlx::query_as(r#"select "asset_exif"."lockedProperties" from "asset_exif" where "asset_exif"."assetId" = $1"#)
            .bind(asset_id)
            .fetch_optional(executor)
            .await?;
    Ok(row.and_then(|(locked,)| locked).unwrap_or_default())
}

pub async fn get_exif_tags(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
) -> Result<Vec<String>, sqlx::Error> {
    let row: Option<(Option<Vec<String>>,)> = sqlx::query_as(
        r#"select "asset_exif"."tags" from "asset_exif" where "asset_exif"."assetId" = $1"#,
    )
    .bind(asset_id)
    .fetch_optional(executor)
    .await?;
    Ok(row.and_then(|(tags,)| tags).unwrap_or_default())
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExifInsert {
    pub asset_id: Uuid,
    pub date_time_original: DateTime<Utc>,
    pub modify_date: DateTime<Utc>,
    pub time_zone: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub country: Option<String>,
    pub state: Option<String>,
    pub city: Option<String>,
    pub file_size_in_byte: f64,
    pub exif_image_height: Option<f64>,
    pub exif_image_width: Option<f64>,
    pub orientation: Option<String>,
    pub projection_type: Option<String>,
    pub bits_per_sample: Option<f64>,
    pub colorspace: Option<String>,
    pub make: Option<String>,
    pub model: Option<String>,
    pub fps: Option<f64>,
    pub iso: Option<f64>,
    pub exposure_time: Option<String>,
    pub lens_model: Option<String>,
    pub f_number: Option<f64>,
    pub focal_length: Option<f64>,
    pub description: String,
    pub profile_description: Option<String>,
    pub rating: Option<f64>,
    pub live_photo_cid: Option<String>,
    pub auto_stack_id: Option<String>,
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AudioInsert {
    pub bitrate: f64,
    pub index: f64,
    pub profile: Option<i32>,
    pub codec_name: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VideoInsert {
    pub bitrate: f64,
    pub frame_count: f64,
    pub time_base: f64,
    pub time_base_num: f64,
    pub index: f64,
    pub profile: Option<i32>,
    pub level: Option<f64>,
    pub color_primaries: i32,
    pub color_transfer: i32,
    pub color_matrix: i32,
    pub dv_profile: Option<f64>,
    pub dv_level: Option<f64>,
    pub dv_bl_signal_compatibility_id: Option<f64>,
    pub codec_name: String,
    pub format_name: String,
    pub format_long_name: String,
    pub is_fragmented: bool,
    pub pixel_format: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct KeyframeInsert {
    pub total_duration: f64,
    pub packet_count: i64,
    pub output_frames: f64,
    pub pts: Vec<i64>,
    pub acc_duration: Vec<i64>,
    pub own_duration: Vec<i64>,
}

const EXIF_COLUMNS: [&str; 29] = [
    "dateTimeOriginal",
    "modifyDate",
    "timeZone",
    "latitude",
    "longitude",
    "country",
    "state",
    "city",
    "fileSizeInByte",
    "exifImageHeight",
    "exifImageWidth",
    "orientation",
    "projectionType",
    "bitsPerSample",
    "colorspace",
    "make",
    "model",
    "fps",
    "iso",
    "exposureTime",
    "lensModel",
    "fNumber",
    "focalLength",
    "description",
    "profileDescription",
    "rating",
    "livePhotoCID",
    "autoStackId",
    "tags",
];

const EXIF_UPDATE_ORDER: [&str; 29] = [
    "description",
    "exifImageWidth",
    "exifImageHeight",
    "fileSizeInByte",
    "orientation",
    "dateTimeOriginal",
    "modifyDate",
    "timeZone",
    "latitude",
    "longitude",
    "projectionType",
    "city",
    "livePhotoCID",
    "autoStackId",
    "state",
    "country",
    "make",
    "model",
    "lensModel",
    "fNumber",
    "focalLength",
    "iso",
    "exposureTime",
    "profileDescription",
    "colorspace",
    "bitsPerSample",
    "rating",
    "fps",
    "tags",
];

fn push_number(builder: &mut QueryBuilder<Postgres>, value: Option<f64>) {
    builder.push_bind(value).push("::double precision");
}

pub async fn upsert_exif(
    executor: impl PgExecutor<'_>,
    exif: &ExifInsert,
    audio: Option<&AudioInsert>,
    video: Option<&VideoInsert>,
    keyframes: Option<&KeyframeInsert>,
) -> Result<(), sqlx::Error> {
    let mut builder: QueryBuilder<Postgres> = QueryBuilder::new("");
    let mut ctes: Vec<&str> = Vec::new();
    if let Some(audio) = audio {
        builder.push(r#"with "audio" as (insert into "asset_audio" ("assetId", "bitrate", "index", "profile", "codecName") values ("#);
        builder.push_bind(exif.asset_id).push(", ");
        push_number(&mut builder, Some(audio.bitrate));
        builder.push(", ");
        push_number(&mut builder, Some(audio.index));
        builder.push(", ");
        builder.push_bind(audio.profile).push(", ");
        builder.push_bind(audio.codec_name.clone());
        builder.push(
            r#") on conflict ("assetId") do update set "bitrate" = "excluded"."bitrate", "index" = "excluded"."index", "profile" = "excluded"."profile", "codecName" = "excluded"."codecName")"#,
        );
        ctes.push("audio");
    }
    if let Some(video) = video {
        builder.push(if ctes.is_empty() { "with " } else { ", " });
        builder.push(
            r#""video" as (insert into "asset_video" ("assetId", "bitrate", "frameCount", "timeBase", "timeBaseNum", "index", "profile", "level", "colorPrimaries", "colorTransfer", "colorMatrix", "dvProfile", "dvLevel", "dvBlSignalCompatibilityId", "codecName", "formatName", "formatLongName", "isFragmented", "pixelFormat") values ("#,
        );
        builder.push_bind(exif.asset_id).push(", ");
        for value in [
            video.bitrate,
            video.frame_count,
            video.time_base,
            video.time_base_num,
            video.index,
        ] {
            push_number(&mut builder, Some(value));
            builder.push(", ");
        }
        builder.push_bind(video.profile).push(", ");
        push_number(&mut builder, video.level);
        builder.push(", ");
        builder.push_bind(video.color_primaries).push(", ");
        builder.push_bind(video.color_transfer).push(", ");
        builder.push_bind(video.color_matrix).push(", ");
        for value in [
            video.dv_profile,
            video.dv_level,
            video.dv_bl_signal_compatibility_id,
        ] {
            push_number(&mut builder, value);
            builder.push(", ");
        }
        builder.push_bind(video.codec_name.clone()).push(", ");
        builder.push_bind(video.format_name.clone()).push(", ");
        builder.push_bind(video.format_long_name.clone()).push(", ");
        builder.push_bind(video.is_fragmented).push(", ");
        builder.push_bind(video.pixel_format.clone());
        builder.push(
            r#") on conflict ("assetId") do update set "bitrate" = "excluded"."bitrate", "frameCount" = "excluded"."frameCount", "timeBase" = "excluded"."timeBase", "timeBaseNum" = "excluded"."timeBaseNum", "index" = "excluded"."index", "profile" = "excluded"."profile", "level" = "excluded"."level", "colorPrimaries" = "excluded"."colorPrimaries", "colorTransfer" = "excluded"."colorTransfer", "colorMatrix" = "excluded"."colorMatrix", "dvProfile" = "excluded"."dvProfile", "dvLevel" = "excluded"."dvLevel", "dvBlSignalCompatibilityId" = "excluded"."dvBlSignalCompatibilityId", "codecName" = "excluded"."codecName", "formatName" = "excluded"."formatName", "formatLongName" = "excluded"."formatLongName", "pixelFormat" = "excluded"."pixelFormat", "isFragmented" = "excluded"."isFragmented")"#,
        );
        ctes.push("video");
    }
    if let Some(keyframes) = keyframes {
        builder.push(if ctes.is_empty() { "with " } else { ", " });
        builder.push(
            r#""keyframe" as (insert into "asset_keyframe" ("assetId", "totalDuration", "packetCount", "outputFrames", "pts", "accDuration", "ownDuration") values ("#,
        );
        builder.push_bind(exif.asset_id).push(", ");
        push_number(&mut builder, Some(keyframes.total_duration));
        builder.push(", ");
        builder.push_bind(keyframes.packet_count).push(", ");
        push_number(&mut builder, Some(keyframes.output_frames));
        builder.push(", ");
        builder.push_bind(keyframes.pts.clone()).push(", ");
        builder.push_bind(keyframes.acc_duration.clone()).push(", ");
        builder.push_bind(keyframes.own_duration.clone());
        builder.push(
            r#") on conflict ("assetId") do update set "pts" = "excluded"."pts", "accDuration" = "excluded"."accDuration", "ownDuration" = "excluded"."ownDuration", "totalDuration" = "excluded"."totalDuration", "packetCount" = "excluded"."packetCount", "outputFrames" = "excluded"."outputFrames")"#,
        );
        ctes.push("keyframe");
    }
    if !ctes.is_empty() {
        builder.push(" ");
    }
    builder.push(r#"insert into "asset_exif" ("assetId""#);
    for column in EXIF_COLUMNS {
        builder.push(format!(r#", "{column}""#));
    }
    builder.push(") values (");
    builder.push_bind(exif.asset_id);
    builder.push(", ");
    builder.push_bind(exif.date_time_original).push(", ");
    builder.push_bind(exif.modify_date).push(", ");
    builder.push_bind(exif.time_zone.clone()).push(", ");
    push_number(&mut builder, exif.latitude);
    builder.push(", ");
    push_number(&mut builder, exif.longitude);
    builder.push(", ");
    builder.push_bind(exif.country.clone()).push(", ");
    builder.push_bind(exif.state.clone()).push(", ");
    builder.push_bind(exif.city.clone()).push(", ");
    push_number(&mut builder, Some(exif.file_size_in_byte));
    builder.push(", ");
    push_number(&mut builder, exif.exif_image_height);
    builder.push(", ");
    push_number(&mut builder, exif.exif_image_width);
    builder.push(", ");
    builder.push_bind(exif.orientation.clone()).push(", ");
    builder.push_bind(exif.projection_type.clone()).push(", ");
    push_number(&mut builder, exif.bits_per_sample);
    builder.push(", ");
    builder.push_bind(exif.colorspace.clone()).push(", ");
    builder.push_bind(exif.make.clone()).push(", ");
    builder.push_bind(exif.model.clone()).push(", ");
    push_number(&mut builder, exif.fps);
    builder.push(", ");
    push_number(&mut builder, exif.iso);
    builder.push(", ");
    builder.push_bind(exif.exposure_time.clone()).push(", ");
    builder.push_bind(exif.lens_model.clone()).push(", ");
    push_number(&mut builder, exif.f_number);
    builder.push(", ");
    push_number(&mut builder, exif.focal_length);
    builder.push(", ");
    builder.push_bind(exif.description.clone()).push(", ");
    builder
        .push_bind(exif.profile_description.clone())
        .push(", ");
    push_number(&mut builder, exif.rating);
    builder.push(", ");
    builder.push_bind(exif.live_photo_cid.clone()).push(", ");
    builder.push_bind(exif.auto_stack_id.clone()).push(", ");
    builder
        .push_bind(exif.tags.clone())
        .push("::character varying[]");
    builder.push(r#") on conflict ("assetId") do update set "#);
    for (index, column) in EXIF_UPDATE_ORDER.iter().enumerate() {
        if index > 0 {
            builder.push(", ");
        }
        builder.push(format!(
            r#""{column}" = case when '{column}' = any("asset_exif"."lockedProperties") then "asset_exif"."{column}" else "excluded"."{column}" end"#
        ));
    }
    builder.build().execute(executor).await?;
    Ok(())
}

#[derive(Debug, Clone, PartialEq)]
pub struct AssetMetadataUpdate {
    pub duration: Option<f64>,
    pub local_date_time: DateTime<Utc>,
    pub file_created_at: DateTime<Utc>,
    pub file_modified_at: DateTime<Utc>,
    pub width: Option<Option<f64>>,
    pub height: Option<Option<f64>>,
}

pub async fn update_asset_metadata(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    update: &AssetMetadataUpdate,
) -> Result<(), sqlx::Error> {
    let mut builder: QueryBuilder<Postgres> =
        QueryBuilder::new(r#"update "asset" set "duration" = "#);
    push_number(&mut builder, update.duration);
    builder
        .push(r#", "localDateTime" = "#)
        .push_bind(update.local_date_time);
    builder
        .push(r#", "fileCreatedAt" = "#)
        .push_bind(update.file_created_at);
    builder
        .push(r#", "fileModifiedAt" = "#)
        .push_bind(update.file_modified_at);
    if let Some(width) = update.width {
        builder.push(r#", "width" = "#);
        push_number(&mut builder, width);
    }
    if let Some(height) = update.height {
        builder.push(r#", "height" = "#);
        push_number(&mut builder, height);
    }
    builder.push(r#" where "id" = "#).push_bind(id);
    builder.build().execute(executor).await?;
    Ok(())
}

pub async fn set_live_photo_video_id(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    live_photo_video_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(r#"update "asset" set "livePhotoVideoId" = $2 where "id" = $1"#)
        .bind(id)
        .bind(live_photo_video_id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn hide_asset(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(r#"update "asset" set "visibility" = 'hidden' where "id" = $1"#)
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn upsert_metadata_extracted_at(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
    at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"insert into "asset_job_status" ("assetId", "metadataExtractedAt") values ($1, $2) on conflict ("assetId") do update set "metadataExtractedAt" = "excluded"."metadataExtractedAt""#,
    )
    .bind(asset_id)
    .bind(at)
    .execute(executor)
    .await?;
    Ok(())
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct LivePhotoMatch {
    pub id: Uuid,
    #[sqlx(rename = "ownerId")]
    pub owner_id: Uuid,
}

pub async fn find_live_photo_match(
    executor: impl PgExecutor<'_>,
    live_photo_cid: &str,
    owner_id: Uuid,
    library_id: Option<Uuid>,
    other_asset_id: Uuid,
    asset_type: &str,
) -> Result<Option<LivePhotoMatch>, sqlx::Error> {
    let library = if library_id.is_some() {
        r#""libraryId" = $3"#
    } else {
        r#""libraryId" is null"#
    };
    let sql = format!(
        r#"select
  "asset"."id",
  "asset"."ownerId"
from
  "asset"
  inner join "asset_exif" on "asset"."id" = "asset_exif"."assetId"
where
  "id" != $1
  and "ownerId" = $2
  and {library}
  and "type" = $4
  and "asset_exif"."livePhotoCID" = $5
limit
  1"#
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(other_asset_id)
        .bind(owner_id)
        .bind(library_id)
        .bind(asset_type)
        .bind(live_photo_cid)
        .fetch_optional(executor)
        .await
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct ChecksumAssetRow {
    pub id: Uuid,
    pub visibility: String,
    #[sqlx(rename = "originalPath")]
    pub original_path: String,
}

pub async fn get_by_checksum(
    executor: impl PgExecutor<'_>,
    owner_id: Uuid,
    library_id: Option<Uuid>,
    checksum: &[u8],
) -> Result<Option<ChecksumAssetRow>, sqlx::Error> {
    let library = if library_id.is_some() {
        r#""libraryId" = $3::uuid"#
    } else {
        r#""libraryId" is null"#
    };
    let sql = format!(
        r#"select
  "asset"."id",
  "asset"."visibility"::text as "visibility",
  "asset"."originalPath"
from
  "asset"
where
  "ownerId" = $1::uuid
  and "checksum" = $2
  and {library}
limit
  1"#
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(owner_id)
        .bind(checksum)
        .bind(library_id)
        .fetch_optional(executor)
        .await
}

pub async fn get_original_path(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar(r#"select "originalPath" from "asset" where "id" = $1"#)
        .bind(id)
        .fetch_optional(executor)
        .await
}

#[derive(Debug, Clone, PartialEq)]
pub struct MotionAssetInsert {
    pub id: Uuid,
    pub library_id: Option<Uuid>,
    pub file_created_at: DateTime<Utc>,
    pub file_modified_at: DateTime<Utc>,
    pub local_date_time: DateTime<Utc>,
    pub checksum: Vec<u8>,
    pub owner_id: Uuid,
    pub original_path: String,
    pub original_file_name: String,
}

pub async fn create_motion_asset(
    executor: impl PgExecutor<'_>,
    asset: &MotionAssetInsert,
) -> Result<ChecksumAssetRow, sqlx::Error> {
    sqlx::query_as(
        r#"insert into "asset" ("id", "libraryId", "type", "fileCreatedAt", "fileModifiedAt", "localDateTime", "checksum", "checksumAlgorithm", "ownerId", "originalPath", "originalFileName", "visibility")
values ($1, $2, 'VIDEO', $3, $4, $5, $6, 'sha1', $7, $8, $9, 'hidden')
returning "id", "visibility"::text as "visibility", "originalPath""#,
    )
    .bind(asset.id)
    .bind(asset.library_id)
    .bind(asset.file_created_at)
    .bind(asset.file_modified_at)
    .bind(asset.local_date_time)
    .bind(&asset.checksum)
    .bind(asset.owner_id)
    .bind(&asset.original_path)
    .bind(&asset.original_file_name)
    .fetch_one(executor)
    .await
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

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct PersonNameRow {
    #[sqlx(rename = "personGroupId")]
    pub person_group_id: Uuid,
    pub name: String,
}

pub async fn get_distinct_person_names(
    executor: impl PgExecutor<'_>,
    owner_id: Uuid,
) -> Result<Vec<PersonNameRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select distinct on (lower("person"."name"))
  "person"."personGroupId",
  "person"."name"
from
  "person"
where
  (
    "person"."ownerId" = $1
    and "person"."name" != ''
  )"#,
    )
    .bind(owner_id)
    .fetch_all(executor)
    .await
}

pub async fn create_person_groups(
    executor: impl PgExecutor<'_>,
    ids: &[Uuid],
    cluster_group_id: Option<Uuid>,
) -> Result<(), sqlx::Error> {
    if ids.is_empty() {
        return Ok(());
    }
    sqlx::query(r#"insert into "person_group" ("id", "clusterGroupId") select "id", $2 from unnest($1::uuid[]) as "id""#)
        .bind(ids)
        .bind(cluster_group_id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn create_persons(
    executor: impl PgExecutor<'_>,
    owner_id: Uuid,
    names: &[String],
    person_group_ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    if names.is_empty() {
        return Ok(());
    }
    sqlx::query(
        r#"insert into "person" ("name", "ownerId", "personGroupId")
select "name", $2, "personGroupId" from unnest($1::text[], $3::uuid[]) as t("name", "personGroupId")"#,
    )
    .bind(names)
    .bind(owner_id)
    .bind(person_group_ids)
    .execute(executor)
    .await?;
    Ok(())
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExifFaceInsert {
    pub id: Uuid,
    pub person_group_id: Uuid,
    pub image_width: f64,
    pub image_height: f64,
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
}

pub async fn refresh_exif_faces(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
    add: &[ExifFaceInsert],
    remove: &[Uuid],
) -> Result<(), sqlx::Error> {
    let mut builder: QueryBuilder<Postgres> = QueryBuilder::new("");
    let mut has_cte = false;
    if !add.is_empty() {
        builder.push(
            r#"with "added" as (insert into "asset_face" ("id", "personGroupId", "assetId", "imageWidth", "imageHeight", "boundingBoxX1", "boundingBoxY1", "boundingBoxX2", "boundingBoxY2", "sourceType") "#,
        );
        builder.push_values(add, |mut row, face| {
            row.push_bind(face.id)
                .push_bind(face.person_group_id)
                .push_bind(asset_id)
                .push_bind(face.image_width)
                .push_unseparated("::double precision")
                .push_bind(face.image_height)
                .push_unseparated("::double precision")
                .push_bind(face.x1)
                .push_unseparated("::double precision")
                .push_bind(face.y1)
                .push_unseparated("::double precision")
                .push_bind(face.x2)
                .push_unseparated("::double precision")
                .push_bind(face.y2)
                .push_unseparated("::double precision")
                .push("'exif'::sourcetype");
        });
        builder.push(r#" returning "id")"#);
        has_cte = true;
    }
    if !remove.is_empty() {
        builder.push(if has_cte { ", " } else { "with " });
        builder.push(r#""removed" as (delete from "asset_face" where "asset_face"."id" = any("#);
        builder.push_bind(remove.to_vec()).push("::uuid[])");
        if !add.is_empty() {
            builder.push(" and exists (select from added)");
        }
        builder.push(")");
        has_cte = true;
    }
    if !has_cte {
        return Ok(());
    }
    builder.push(r#" select from (select 1) as "dummy""#);
    builder.build().execute(executor).await?;
    Ok(())
}

pub async fn set_person_face_assets(
    executor: impl PgExecutor<'_>,
    owner_id: Uuid,
    person_group_ids: &[Uuid],
    face_asset_ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    if person_group_ids.is_empty() {
        return Ok(());
    }
    sqlx::query(
        r#"insert into "person" ("personGroupId", "ownerId", "faceAssetId")
select "personGroupId", $2, "faceAssetId" from unnest($1::uuid[], $3::uuid[]) as t("personGroupId", "faceAssetId")
on conflict ("ownerId", "personGroupId") do update set "faceAssetId" = "excluded"."faceAssetId""#,
    )
    .bind(person_group_ids)
    .bind(owner_id)
    .bind(face_asset_ids)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn search_workflow_ids(
    executor: impl PgExecutor<'_>,
    owner_id: Uuid,
    trigger: &str,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        r#"select "workflow"."id" from "workflow" where "ownerId" = $1 and "trigger" = $2 order by "createdAt" desc"#,
    )
    .bind(owner_id)
    .bind(trigger)
    .fetch_all(executor)
    .await
}

#[derive(Debug, Clone, PartialEq)]
pub struct NaturalEarthCountry {
    pub admin: String,
    pub admin_a3: String,
    pub kind: String,
    pub coordinates: String,
}

pub async fn replace_natural_earth_countries(
    pool: &PgPool,
    rows: &[NaturalEarthCountry],
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query(
        "CREATE TABLE naturalearth_countries_tmp
                (
                  LIKE naturalearth_countries INCLUDING ALL EXCLUDING INDEXES
                )",
    )
    .execute(&mut *tx)
    .await?;
    sqlx::query(r#"drop table "naturalearth_countries""#)
        .execute(&mut *tx)
        .await?;
    sqlx::query(r#"alter table "naturalearth_countries_tmp" rename to "naturalearth_countries""#)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;

    let admins: Vec<&str> = rows.iter().map(|row| row.admin.as_str()).collect();
    let admin_a3s: Vec<&str> = rows.iter().map(|row| row.admin_a3.as_str()).collect();
    let kinds: Vec<&str> = rows.iter().map(|row| row.kind.as_str()).collect();
    let coordinates: Vec<&str> = rows.iter().map(|row| row.coordinates.as_str()).collect();
    sqlx::query(
        r#"insert into "naturalearth_countries" ("admin", "admin_a3", "type", "coordinates")
select "admin", "admin_a3", "type", "coordinates"::polygon from unnest($1::text[], $2::text[], $3::text[], $4::text[]) with ordinality as t("admin", "admin_a3", "type", "coordinates", "n") order by "n""#,
    )
    .bind(&admins)
    .bind(&admin_a3s)
    .bind(&kinds)
    .bind(&coordinates)
    .execute(pool)
    .await?;
    sqlx::query("ALTER TABLE naturalearth_countries ADD PRIMARY KEY (id) WITH (FILLFACTOR = 100)")
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn prepare_geodata_places(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query(r#"drop table if exists "geodata_places_tmp""#)
        .execute(pool)
        .await?;
    let mut tx = pool.begin().await?;
    sqlx::query(
        "CREATE TABLE geodata_places_tmp
                (
                  LIKE geodata_places INCLUDING ALL EXCLUDING INDEXES
                )",
    )
    .execute(&mut *tx)
    .await?;
    sqlx::query(r#"drop table "geodata_places""#)
        .execute(&mut *tx)
        .await?;
    sqlx::query(r#"alter table "geodata_places_tmp" rename to "geodata_places""#)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    sqlx::query(r#"create index "IDX_geodata_gist_earthcoord" on "geodata_places" using gist (ll_to_earth_public(latitude, longitude))"#)
        .execute(pool)
        .await?;
    Ok(())
}

#[derive(Debug, Clone, PartialEq)]
pub struct GeodataPlace {
    pub id: i32,
    pub name: String,
    pub alternate_names: String,
    pub latitude: f64,
    pub longitude: f64,
    pub country_code: String,
    pub admin1_code: String,
    pub admin2_code: String,
    pub modification_date: Option<NaiveDate>,
    pub admin1_name: Option<String>,
    pub admin2_name: Option<String>,
}

pub async fn insert_geodata_places(
    executor: impl PgExecutor<'_>,
    places: &[GeodataPlace],
) -> Result<(), sqlx::Error> {
    if places.is_empty() {
        return Ok(());
    }
    let ids: Vec<i32> = places.iter().map(|place| place.id).collect();
    let names: Vec<&str> = places.iter().map(|place| place.name.as_str()).collect();
    let alternate_names: Vec<&str> = places
        .iter()
        .map(|place| place.alternate_names.as_str())
        .collect();
    let latitudes: Vec<f64> = places.iter().map(|place| place.latitude).collect();
    let longitudes: Vec<f64> = places.iter().map(|place| place.longitude).collect();
    let country_codes: Vec<&str> = places
        .iter()
        .map(|place| place.country_code.as_str())
        .collect();
    let admin1_codes: Vec<&str> = places
        .iter()
        .map(|place| place.admin1_code.as_str())
        .collect();
    let admin2_codes: Vec<&str> = places
        .iter()
        .map(|place| place.admin2_code.as_str())
        .collect();
    let modification_dates: Vec<Option<NaiveDate>> =
        places.iter().map(|place| place.modification_date).collect();
    let admin1_names: Vec<Option<&str>> = places
        .iter()
        .map(|place| place.admin1_name.as_deref())
        .collect();
    let admin2_names: Vec<Option<&str>> = places
        .iter()
        .map(|place| place.admin2_name.as_deref())
        .collect();
    sqlx::query(
        r#"insert into "geodata_places" ("id", "name", "alternateNames", "latitude", "longitude", "countryCode", "admin1Code", "admin2Code", "modificationDate", "admin1Name", "admin2Name")
select * from unnest($1::int[], $2::text[], $3::text[], $4::float8[], $5::float8[], $6::text[], $7::text[], $8::text[], $9::date[], $10::text[], $11::text[])"#,
    )
    .bind(&ids)
    .bind(&names)
    .bind(&alternate_names)
    .bind(&latitudes)
    .bind(&longitudes)
    .bind(&country_codes)
    .bind(&admin1_codes)
    .bind(&admin2_codes)
    .bind(&modification_dates)
    .bind(&admin1_names)
    .bind(&admin2_names)
    .execute(executor)
    .await?;
    Ok(())
}

pub const GEODATA_INDEX_STATEMENTS: [&str; 5] = [
    "ALTER TABLE geodata_places ADD PRIMARY KEY (id) WITH (FILLFACTOR = 100)",
    r#"create index "idx_geodata_places_alternate_names" on "geodata_places" using gin (f_unaccent("alternateNames") gin_trgm_ops)"#,
    r#"create index "idx_geodata_places_name" on "geodata_places" using gin (f_unaccent(name) gin_trgm_ops)"#,
    r#"create index "idx_geodata_places_admin1_name" on "geodata_places" using gin (f_unaccent("admin1Name") gin_trgm_ops)"#,
    r#"create index "idx_geodata_places_admin2_name" on "geodata_places" using gin (f_unaccent("admin2Name") gin_trgm_ops)"#,
];

pub async fn execute_statement(
    executor: impl PgExecutor<'_>,
    sql: &'static str,
) -> Result<(), sqlx::Error> {
    sqlx::query(sql).execute(executor).await?;
    Ok(())
}
