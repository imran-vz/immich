use serde::Deserialize;
use serde_json::Value;
use sqlx::types::Json;
use sqlx::{PgExecutor, Postgres, QueryBuilder};
use uuid::Uuid;

const WEB_UNSUPPORTED_IMAGE_PATTERNS: &[&str] = &[
    "%.3fr", "%.ari", "%.arw", "%.cap", "%.cin", "%.cr2", "%.cr3", "%.crw", "%.dcr", "%.dng",
    "%.erf", "%.fff", "%.iiq", "%.k25", "%.kdc", "%.mrw", "%.nef", "%.nrw", "%.orf", "%.ori",
    "%.pef", "%.psd", "%.raf", "%.raw", "%.rw2", "%.rwl", "%.sr2", "%.srf", "%.srw", "%.x3f",
    "%.heic", "%.heif", "%.hif", "%.insp", "%.jp2", "%.jpe", "%.jxl", "%.mpo", "%.svg", "%.tif",
    "%.tiff",
];

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct ThumbnailQueueRow {
    pub id: Uuid,
    #[sqlx(rename = "isEdited")]
    pub is_edited: bool,
}

pub async fn stream_for_thumbnail_job(
    executor: impl PgExecutor<'_>,
    force: bool,
    fullsize_enabled: bool,
) -> Result<Vec<ThumbnailQueueRow>, sqlx::Error> {
    let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(
        r#"select
  "asset"."id",
  "asset"."isEdited"
from
  "asset""#,
    );
    if !force {
        builder.push(
            r#"
  inner join "asset_job_status" on "asset_job_status"."assetId" = "asset"."id""#,
        );
    }
    builder.push(
        r#"
where
  "asset"."deletedAt" is null
  and "asset"."visibility" != 'hidden'"#,
    );
    if !force {
        builder.push(
            r#"
  and (
    not exists (
      select
      from
        "asset_file"
      where
        "assetId" = "asset"."id"
        and "type" = 'thumbnail'
    )
    or not exists (
      select
      from
        "asset_file"
      where
        "assetId" = "asset"."id"
        and "type" = 'preview'
    )
    or (
      "asset"."isEdited" = true
      and not exists (
        select
        from
          "asset_file"
        where
          "assetId" = "asset"."id"
          and "type" = 'fullsize'
          and "asset_file"."isEdited" = true
      )
    )
    or "asset"."thumbhash" is null"#,
        );
        if fullsize_enabled {
            builder.push(
                r#"
    or (
      not exists (
        select
        from
          "asset_file"
        where
          "assetId" = "asset"."id"
          and "type" = 'fullsize'
      )
      and f_unaccent (asset."originalFileName") like any ("#,
            );
            builder.push_bind(
                WEB_UNSUPPORTED_IMAGE_PATTERNS
                    .iter()
                    .map(|pattern| (*pattern).to_owned())
                    .collect::<Vec<_>>(),
            );
            builder.push(
                r#"::text[])
    )"#,
            );
        }
        builder.push(
            r#"
  )"#,
        );
    }
    builder.build_query_as().fetch_all(executor).await
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThumbnailFile {
    pub id: Uuid,
    pub path: String,
    #[serde(rename = "type")]
    pub file_type: String,
    pub is_edited: bool,
    pub is_progressive: bool,
    pub is_transparent: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct EditRow {
    pub action: String,
    pub parameters: Value,
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct ThumbnailAssetRow {
    pub id: Uuid,
    pub visibility: String,
    #[sqlx(rename = "originalFileName")]
    pub original_file_name: String,
    #[sqlx(rename = "originalPath")]
    pub original_path: String,
    #[sqlx(rename = "ownerId")]
    pub owner_id: Uuid,
    pub thumbhash: Option<Vec<u8>>,
    #[sqlx(rename = "type")]
    pub asset_type: String,
    pub files: Json<Vec<ThumbnailFile>>,
    pub edits: Json<Vec<EditRow>>,
    #[sqlx(rename = "exifImageWidth")]
    pub exif_image_width: Option<i32>,
    #[sqlx(rename = "exifImageHeight")]
    pub exif_image_height: Option<i32>,
    pub orientation: Option<String>,
    pub colorspace: Option<String>,
    #[sqlx(rename = "profileDescription")]
    pub profile_description: Option<String>,
    #[sqlx(rename = "bitsPerSample")]
    pub bits_per_sample: Option<i32>,
    #[sqlx(rename = "projectionType")]
    pub projection_type: Option<String>,
    #[sqlx(rename = "videoStream")]
    pub video_stream: Option<Json<Value>>,
    pub format: Option<Json<Value>>,
}

pub async fn get_for_generate_thumbnail_job(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<ThumbnailAssetRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "asset"."id",
  "asset"."visibility"::text as "visibility",
  "asset"."originalFileName",
  "asset"."originalPath",
  "asset"."ownerId",
  "asset"."thumbhash",
  "asset"."type"::text as "type",
  (
    select
      coalesce(json_agg(agg), '[]')
    from
      (
        select
          "asset_file"."id",
          "asset_file"."path",
          "asset_file"."type",
          "asset_file"."isEdited",
          "asset_file"."isProgressive",
          "asset_file"."isTransparent"
        from
          "asset_file"
        where
          "asset_file"."assetId" = "asset"."id"
          and "asset_file"."type" in ('thumbnail', 'preview', 'fullsize')
      ) as agg
  ) as "files",
  (
    select
      coalesce(json_agg(agg), '[]')
    from
      (
        select
          "asset_edit"."action",
          "asset_edit"."parameters"
        from
          "asset_edit"
        where
          "asset_edit"."assetId" = "asset"."id"
        order by
          "asset_edit"."sequence" asc
      ) as agg
  ) as "edits",
  "asset_exif"."exifImageWidth",
  "asset_exif"."exifImageHeight",
  "asset_exif"."orientation",
  "asset_exif"."colorspace",
  "asset_exif"."profileDescription",
  "asset_exif"."bitsPerSample",
  "asset_exif"."projectionType",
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
  left join "asset_video" on "asset_video"."assetId" = "asset"."id"
where
  "asset"."id" = $1"#,
    )
    .bind(id)
    .fetch_optional(executor)
    .await
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileUpsert {
    pub asset_id: Uuid,
    pub file_type: String,
    pub path: String,
    pub is_edited: bool,
    pub is_progressive: bool,
    pub is_transparent: bool,
}

pub async fn upsert_files(
    executor: impl PgExecutor<'_>,
    files: &[FileUpsert],
) -> Result<(), sqlx::Error> {
    if files.is_empty() {
        return Ok(());
    }
    let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(
        r#"insert into "asset_file" ("assetId", "path", "type", "isEdited", "isProgressive", "isTransparent") "#,
    );
    builder.push_values(files, |mut row, file| {
        row.push_bind(file.asset_id)
            .push_bind(file.path.clone())
            .push_bind(file.file_type.clone())
            .push_bind(file.is_edited)
            .push_bind(file.is_progressive)
            .push_bind(file.is_transparent);
    });
    builder.push(
        r#"
on conflict ("assetId", "type", "isEdited") do update
set
  "path" = "excluded"."path",
  "isProgressive" = "excluded"."isProgressive",
  "isTransparent" = "excluded"."isTransparent""#,
    );
    builder.build().execute(executor).await?;
    Ok(())
}

pub async fn delete_files(executor: impl PgExecutor<'_>, ids: &[Uuid]) -> Result<(), sqlx::Error> {
    if ids.is_empty() {
        return Ok(());
    }
    sqlx::query(r#"delete from "asset_file" where "id" = any ($1::uuid[])"#)
        .bind(ids)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn update_thumbhash(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    thumbhash: &[u8],
) -> Result<(), sqlx::Error> {
    sqlx::query(r#"update "asset" set "thumbhash" = $1 where "id" = $2"#)
        .bind(thumbhash)
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn update_dimensions(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    width: i32,
    height: i32,
) -> Result<(), sqlx::Error> {
    sqlx::query(r#"update "asset" set "width" = $1, "height" = $2 where "id" = $3"#)
        .bind(width)
        .bind(height)
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct PersonThumbnailQueueRow {
    #[sqlx(rename = "ownerId")]
    pub owner_id: Uuid,
    #[sqlx(rename = "personGroupId")]
    pub person_group_id: Uuid,
    #[sqlx(rename = "faceAssetId")]
    pub face_asset_id: Option<Uuid>,
}

pub async fn get_people_for_thumbnails(
    executor: impl PgExecutor<'_>,
    thumbnail_path: Option<&str>,
) -> Result<Vec<PersonThumbnailQueueRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "person"."ownerId",
  "person"."personGroupId",
  "person"."faceAssetId"
from
  "person"
where
  ($1::text is null or "person"."thumbnailPath" = $1)"#,
    )
    .bind(thumbnail_path)
    .fetch_all(executor)
    .await
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct PersonThumbnailDataRow {
    #[sqlx(rename = "ownerId")]
    pub owner_id: Uuid,
    #[sqlx(rename = "thumbnailPath")]
    pub thumbnail_path: String,
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
    #[sqlx(rename = "oldWidth")]
    pub old_width: i32,
    #[sqlx(rename = "oldHeight")]
    pub old_height: i32,
    #[sqlx(rename = "type")]
    pub asset_type: String,
    #[sqlx(rename = "originalPath")]
    pub original_path: String,
    #[sqlx(rename = "exifOrientation")]
    pub exif_orientation: Option<String>,
    #[sqlx(rename = "previewPath")]
    pub preview_path: Option<String>,
    pub edits: Json<Vec<EditRow>>,
}

pub async fn get_data_for_thumbnail_generation_job(
    executor: impl PgExecutor<'_>,
    owner_id: Uuid,
    person_group_id: Uuid,
) -> Result<Option<PersonThumbnailDataRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "person"."ownerId",
  "person"."thumbnailPath",
  "asset_face"."boundingBoxX1" as "x1",
  "asset_face"."boundingBoxY1" as "y1",
  "asset_face"."boundingBoxX2" as "x2",
  "asset_face"."boundingBoxY2" as "y2",
  "asset_face"."imageWidth" as "oldWidth",
  "asset_face"."imageHeight" as "oldHeight",
  "asset"."type"::text as "type",
  "asset"."originalPath",
  "asset_exif"."orientation" as "exifOrientation",
  (
    select
      "asset_file"."path"
    from
      "asset_file"
    where
      "asset_file"."assetId" = "asset"."id"
      and "asset_file"."type" = 'preview'
      and "asset_file"."isEdited" = false
  ) as "previewPath",
  (
    select
      coalesce(json_agg(agg), '[]')
    from
      (
        select
          "asset_edit"."action",
          "asset_edit"."parameters"
        from
          "asset_edit"
        where
          "asset_edit"."assetId" = "asset"."id"
        order by
          "asset_edit"."sequence" asc
      ) as agg
  ) as "edits"
from
  "person"
  inner join "asset_face" on "asset_face"."id" = "person"."faceAssetId"
  inner join "asset" on "asset_face"."assetId" = "asset"."id"
  left join "asset_exif" on "asset_exif"."assetId" = "asset"."id"
where
  "person"."ownerId" = $1
  and "person"."personGroupId" = $2
  and "asset_face"."deletedAt" is null"#,
    )
    .bind(owner_id)
    .bind(person_group_id)
    .fetch_optional(executor)
    .await
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct FaceVisibilityRow {
    pub id: Uuid,
    #[sqlx(rename = "boundingBoxX1")]
    pub bounding_box_x1: i32,
    #[sqlx(rename = "boundingBoxY1")]
    pub bounding_box_y1: i32,
    #[sqlx(rename = "boundingBoxX2")]
    pub bounding_box_x2: i32,
    #[sqlx(rename = "boundingBoxY2")]
    pub bounding_box_y2: i32,
    #[sqlx(rename = "imageWidth")]
    pub image_width: i32,
    #[sqlx(rename = "imageHeight")]
    pub image_height: i32,
    #[sqlx(rename = "isVisible")]
    pub is_visible: bool,
}

pub async fn get_faces(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
) -> Result<Vec<FaceVisibilityRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "asset_face"."id",
  "asset_face"."boundingBoxX1",
  "asset_face"."boundingBoxY1",
  "asset_face"."boundingBoxX2",
  "asset_face"."boundingBoxY2",
  "asset_face"."imageWidth",
  "asset_face"."imageHeight",
  "asset_face"."isVisible"
from
  "asset_face"
where
  "asset_face"."assetId" = $1
  and "asset_face"."deletedAt" is null
order by
  "asset_face"."boundingBoxX1" asc"#,
    )
    .bind(asset_id)
    .fetch_all(executor)
    .await
}

pub async fn update_face_visibility(
    pool: &sqlx::PgPool,
    visible: &[Uuid],
    hidden: &[Uuid],
) -> Result<(), sqlx::Error> {
    if visible.is_empty() && hidden.is_empty() {
        return Ok(());
    }
    let mut tx = pool.begin().await?;
    for (ids, is_visible) in [(visible, true), (hidden, false)] {
        if !ids.is_empty() {
            sqlx::query(r#"update "asset_face" set "isVisible" = $1 where "asset_face"."id" = any ($2::uuid[])"#)
                .bind(is_visible)
                .bind(ids)
                .execute(&mut *tx)
                .await?;
        }
    }
    tx.commit().await
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct OcrVisibilityRow {
    pub id: Uuid,
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    pub x3: f32,
    pub y3: f32,
    pub x4: f32,
    pub y4: f32,
    pub text: String,
    #[sqlx(rename = "isVisible")]
    pub is_visible: bool,
}

pub async fn get_ocr_by_asset_id(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
) -> Result<Vec<OcrVisibilityRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "asset_ocr"."id",
  "asset_ocr"."x1",
  "asset_ocr"."y1",
  "asset_ocr"."x2",
  "asset_ocr"."y2",
  "asset_ocr"."x3",
  "asset_ocr"."y3",
  "asset_ocr"."x4",
  "asset_ocr"."y4",
  "asset_ocr"."text",
  "asset_ocr"."isVisible"
from
  "asset_ocr"
where
  "asset_ocr"."assetId" = $1"#,
    )
    .bind(asset_id)
    .fetch_all(executor)
    .await
}

pub async fn update_ocr_visibilities(
    pool: &sqlx::PgPool,
    asset_id: Uuid,
    visible: &[Uuid],
    hidden: &[Uuid],
    search_text: &str,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    for (ids, is_visible) in [(visible, true), (hidden, false)] {
        if !ids.is_empty() {
            sqlx::query(r#"update "asset_ocr" set "isVisible" = $1 where "asset_ocr"."id" = any ($2::uuid[])"#)
                .bind(is_visible)
                .bind(ids)
                .execute(&mut *tx)
                .await?;
        }
    }
    sqlx::query(r#"update "ocr_search" set "text" = $1 where "assetId" = $2"#)
        .bind(search_text)
        .bind(asset_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await
}
