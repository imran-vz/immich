use chrono::{DateTime, Utc};
use sqlx::PgExecutor;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub struct UploadCreate<'a> {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub shared_link_id: Option<Uuid>,
    pub checksum: &'a [u8],
    pub path: &'a str,
    pub size: i64,
    pub file_created_at: DateTime<Utc>,
    pub file_modified_at: DateTime<Utc>,
    pub original_file_name: &'a str,
    pub is_favorite: Option<bool>,
    pub visibility: Option<&'a str>,
    pub live_photo_video_id: Option<Uuid>,
    pub i_cloud_id: Option<&'a str>,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct UploadByChecksum {
    pub id: Uuid,
    pub path: String,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct UploadRow {
    pub path: String,
    pub size: Option<i64>,
    pub checksum: Vec<u8>,
    #[sqlx(rename = "fileModifiedAt")]
    pub file_modified_at: DateTime<Utc>,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct CompleteRow {
    #[sqlx(rename = "duplicateId")]
    pub duplicate_id: Option<Uuid>,
    #[sqlx(rename = "motionId")]
    pub motion_id: Option<Uuid>,
    #[sqlx(rename = "albumUserIds")]
    pub album_user_ids: Option<Vec<Uuid>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompleteSharedLink {
    pub id: Uuid,
    pub album_id: Option<Uuid>,
}

pub async fn create(
    executor: impl PgExecutor<'_>,
    upload: &UploadCreate<'_>,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        r#"with
  "upload" as (
    insert into
      "asset_upload" (
        "id",
        "ownerId",
        "sharedLinkId",
        "checksum",
        "path",
        "size",
        "fileCreatedAt",
        "fileModifiedAt",
        "originalFileName",
        "isFavorite",
        "visibility",
        "livePhotoVideoId",
        "iCloudId"
      )
    values
      (
        $1,
        $2,
        $3,
        $4,
        $5,
        $6,
        $7,
        $8,
        $9,
        coalesce($10, false),
        coalesce($11::asset_visibility_enum, 'timeline'),
        $12,
        $13
      )
    on conflict do nothing
    returning
      "id",
      "ownerId",
      "size"
  )
update "user"
set
  "quotaUsageInBytes" = "quotaUsageInBytes" + "upload"."size"
from
  "upload"
where
  "user"."id" = "upload"."ownerId"
returning
  "upload"."id""#,
    )
    .bind(upload.id)
    .bind(upload.owner_id)
    .bind(upload.shared_link_id)
    .bind(upload.checksum)
    .bind(upload.path)
    .bind(upload.size)
    .bind(upload.file_created_at)
    .bind(upload.file_modified_at)
    .bind(upload.original_file_name)
    .bind(upload.is_favorite)
    .bind(upload.visibility)
    .bind(upload.live_photo_video_id)
    .bind(upload.i_cloud_id)
    .fetch_optional(executor)
    .await
}

pub async fn update_sidecar_path(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    sidecar_path: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(r#"update "asset_upload" set "sidecarPath" = $1 where "id" = $2"#)
        .bind(sidecar_path)
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn get_by_checksum(
    executor: impl PgExecutor<'_>,
    owner_id: Uuid,
    checksum: &[u8],
    shared_link_id: Option<Uuid>,
) -> Result<Option<UploadByChecksum>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "id",
  "path",
  "createdAt"
from
  "asset_upload"
where
  "ownerId" = $1
  and "checksum" = $2
  and ($3::uuid is null or "sharedLinkId" = $3)"#,
    )
    .bind(owner_id)
    .bind(checksum)
    .bind(shared_link_id)
    .fetch_optional(executor)
    .await
}

pub async fn get(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    owner_id: Uuid,
    shared_link_id: Option<Uuid>,
) -> Result<Option<UploadRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "originalPath" as "path",
  null::bigint as "size",
  "checksum",
  "fileModifiedAt",
  "createdAt"
from
  "asset"
where
  "id" = $1
  and "ownerId" = $2
union all
select
  "path",
  "size",
  "checksum",
  "fileModifiedAt",
  "createdAt"
from
  "asset_upload"
where
  "id" = $1
  and "ownerId" = $2
  and ($3::uuid is null or "sharedLinkId" = $3)"#,
    )
    .bind(id)
    .bind(owner_id)
    .bind(shared_link_id)
    .fetch_optional(executor)
    .await
}

pub async fn complete(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    asset_type: &str,
    shared_link: Option<CompleteSharedLink>,
) -> Result<CompleteRow, sqlx::Error> {
    let album_id = shared_link.and_then(|link| link.album_id);
    let link_id = shared_link
        .filter(|link| link.album_id.is_none())
        .map(|link| link.id);
    sqlx::query_as(
        r#"with
  "pending" as (
    select
      "asset"."id" as "duplicateId"
    from
      "asset_upload"
      left join "asset" on "asset"."ownerId" = "asset_upload"."ownerId"
      and "asset"."checksum" = "asset_upload"."checksum"
      and "asset"."libraryId" is null
    where
      "asset_upload"."id" = $1
  ),
  "upload" as (
    delete from "asset_upload" using "pending"
    where
      "asset_upload"."id" = $1
      and "pending"."duplicateId" is null
    returning
      "asset_upload".*
  ),
  "new_asset" as (
    insert into
      "asset" (
        "id",
        "ownerId",
        "checksum",
        "checksumAlgorithm",
        "originalPath",
        "originalFileName",
        "type",
        "fileCreatedAt",
        "fileModifiedAt",
        "localDateTime",
        "isFavorite",
        "visibility",
        "livePhotoVideoId"
      )
    select
      "upload"."id",
      "upload"."ownerId",
      "upload"."checksum",
      'sha1' as "checksumAlgorithm",
      "upload"."path",
      "upload"."originalFileName",
      $2 as "type",
      "upload"."fileCreatedAt",
      "upload"."fileModifiedAt",
      "upload"."fileCreatedAt" as "localDateTime",
      "upload"."isFavorite",
      "upload"."visibility",
      (
        select
          "asset"."id"
        from
          "asset"
        where
          "asset"."id" = "upload"."livePhotoVideoId"
          and "asset"."ownerId" = "upload"."ownerId"
          and "asset"."type" = 'VIDEO'
      ) as "livePhotoVideoId"
    from
      "upload"
    returning
      "id",
      "livePhotoVideoId"
  ),
  "exif" as (
    insert into
      "asset_exif" ("assetId", "fileSizeInByte")
    select
      "upload"."id",
      "upload"."size"
    from
      "upload"
  ),
  "metadata" as (
    insert into
      "asset_metadata" ("assetId", "key", "value")
    select
      "upload"."id",
      'mobile-app' as "key",
      jsonb_build_object('iCloudId', "upload"."iCloudId") as "value"
    from
      "upload"
    where
      "upload"."iCloudId" is not null
  ),
  "sidecar" as (
    insert into
      "asset_file" ("assetId", "type", "path")
    select
      "upload"."id",
      'sidecar' as "type",
      "upload"."sidecarPath"
    from
      "upload"
    where
      "upload"."sidecarPath" is not null
  ),
  "motion_asset" as (
    update "asset"
    set
      "visibility" = 'hidden'
    where
      "asset"."id" = (
        select
          "new_asset"."livePhotoVideoId"
        from
          "new_asset"
      )
      and "asset"."visibility" = 'timeline'
    returning
      "asset"."id"
  ),
  "album" as (
    insert into
      "album_asset" ("albumId", "assetId")
    select
      $3::uuid as "albumId",
      "id"
    from
      "new_asset"
    where
      $3::uuid is not null
  ),
  "shared_link" as (
    insert into
      "shared_link_asset" ("sharedLinkId", "assetId")
    select
      $4::uuid as "sharedLinkId",
      "id"
    from
      "new_asset"
    where
      $4::uuid is not null
  )
select
  "pending".*,
  (
    select
      "motion_asset"."id"
    from
      "motion_asset"
  ) as "motionId",
  case
    when $3::uuid is null then null
    else array(
      (
        select
          "album_user"."userId"
        from
          "album_user"
        where
          "album_user"."albumId" = $3::uuid
      )
    )
  end as "albumUserIds"
from
  "pending""#,
    )
    .bind(id)
    .bind(asset_type)
    .bind(album_id)
    .bind(link_id)
    .fetch_one(executor)
    .await
}

pub async fn get_sidecar_path(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<Option<String>>, sqlx::Error> {
    sqlx::query_scalar(r#"select "sidecarPath" from "asset_upload" where "id" = $1"#)
        .bind(id)
        .fetch_optional(executor)
        .await
}

pub async fn delete(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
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
