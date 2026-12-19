use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use sqlx::{PgExecutor, Postgres, QueryBuilder};
use uuid::Uuid;

use super::asset::{ExifJson, UserJson};

pub const SHARED_LINK_SLUG_CONSTRAINT: &str = "shared_link_slug_uq";

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SharedLinkAssetJson {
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
    pub update_id: Uuid,
    pub visibility: String,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub is_edited: bool,
    pub checksum_algorithm: String,
    pub exif_info: Option<ExifJson>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SharedLinkAlbumUserJson {
    pub role: String,
    pub user: UserJson,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SharedLinkAlbumJson {
    pub id: Uuid,
    pub album_name: String,
    pub created_at: String,
    pub album_thumbnail_asset_id: Option<Uuid>,
    pub updated_at: String,
    pub description: Option<String>,
    pub deleted_at: Option<String>,
    pub is_activity_enabled: bool,
    pub order: String,
    pub update_id: Option<Uuid>,
    pub is_pinned: bool,
    pub album_users: Vec<SharedLinkAlbumUserJson>,
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct SharedLinkRow {
    pub id: Uuid,
    pub description: Option<String>,
    #[sqlx(rename = "userId")]
    pub user_id: Uuid,
    pub key: Vec<u8>,
    #[sqlx(rename = "type")]
    pub link_type: String,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[sqlx(rename = "expiresAt")]
    pub expires_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "allowUpload")]
    pub allow_upload: bool,
    #[sqlx(rename = "albumId")]
    pub album_id: Option<Uuid>,
    #[sqlx(rename = "allowDownload")]
    pub allow_download: bool,
    #[sqlx(rename = "showExif")]
    pub show_exif: bool,
    pub password: Option<String>,
    pub slug: Option<String>,
    #[sqlx(default)]
    pub assets: Option<Json<Vec<SharedLinkAssetJson>>>,
    #[sqlx(default)]
    pub album: Option<Json<SharedLinkAlbumJson>>,
}

impl SharedLinkRow {
    pub fn assets(&self) -> &[SharedLinkAssetJson] {
        self.assets
            .as_ref()
            .map(|json| json.0.as_slice())
            .unwrap_or_default()
    }

    pub fn album(&self) -> Option<&SharedLinkAlbumJson> {
        self.album.as_ref().map(|json| &json.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SharedLinkSearchOptions {
    pub user_id: Uuid,
    pub id: Option<Uuid>,
    pub album_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewSharedLink<'a> {
    pub key: &'a [u8],
    pub user_id: Uuid,
    pub link_type: &'a str,
    pub album_id: Option<Uuid>,
    pub asset_ids: &'a [Uuid],
    pub description: Option<&'a str>,
    pub password: Option<&'a str>,
    pub expires_at: Option<DateTime<Utc>>,
    pub allow_upload: bool,
    pub allow_download: bool,
    pub show_exif: bool,
    pub slug: Option<&'a str>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SharedLinkUpdate {
    pub user_id: Option<Uuid>,
    pub description: Option<Option<String>>,
    pub password: Option<Option<String>>,
    pub expires_at: Option<Option<DateTime<Utc>>>,
    pub allow_upload: Option<bool>,
    pub allow_download: Option<bool>,
    pub show_exif: Option<bool>,
    pub slug: Option<Option<String>>,
}

macro_rules! exif_columns {
    () => {
        r#""asset_exif"."assetId",
              "asset_exif"."autoStackId",
              "asset_exif"."bitsPerSample",
              "asset_exif"."city",
              "asset_exif"."colorspace",
              "asset_exif"."country",
              "asset_exif"."dateTimeOriginal",
              "asset_exif"."description",
              "asset_exif"."exifImageHeight",
              "asset_exif"."exifImageWidth",
              "asset_exif"."exposureTime",
              "asset_exif"."fileSizeInByte",
              "asset_exif"."fNumber",
              "asset_exif"."focalLength",
              "asset_exif"."fps",
              "asset_exif"."iso",
              "asset_exif"."latitude",
              "asset_exif"."lensModel",
              "asset_exif"."livePhotoCID",
              "asset_exif"."longitude",
              "asset_exif"."make",
              "asset_exif"."model",
              "asset_exif"."modifyDate",
              "asset_exif"."orientation",
              "asset_exif"."profileDescription",
              "asset_exif"."projectionType",
              "asset_exif"."rating",
              "asset_exif"."state",
              "asset_exif"."tags",
              "asset_exif"."timeZone""#
    };
}

macro_rules! album_lateral {
    () => {
        r#"left join lateral (
    select
      "album".*,
      (
        select
          coalesce(json_agg(agg), '[]')
        from
          (
            select
              "album_user"."role",
              (
                select
                  to_json(obj)
                from
                  (
                    select
                      "id",
                      "name",
                      "email",
                      "avatarColor",
                      "profileImagePath",
                      "profileChangedAt"
                    from
                      (
                        select
                          1
                      ) as "dummy"
                  ) as obj
              ) as "user"
            from
              "album_user"
              inner join "user" on "user"."id" = "album_user"."userId"
            where
              "album_user"."role" = 'owner'
              and "album_user"."albumId" = "album"."id"
          ) as agg
      ) as "albumUsers"
    from
      "album"
    where
      "album"."id" = "shared_link"."albumId"
      and "album"."deletedAt" is null
  ) as "album" on true"#
    };
}

const GET: &str = concat!(
    r#"select
  "shared_link".*,
  (
    select
      coalesce(json_agg(agg), '[]')
    from
      (
        select
          "asset".*,
          to_json("exifInfo") as "exifInfo"
        from
          "shared_link_asset"
          inner join "asset" on "asset"."id" = "shared_link_asset"."assetId"
          inner join lateral (
            select
              "#,
    exif_columns!(),
    r#"
            from
              "asset_exif"
            where
              "asset_exif"."assetId" = "asset"."id"
          ) as "exifInfo" on true
        where
          "shared_link"."id" = "shared_link_asset"."sharedLinkId"
          and "asset"."deletedAt" is null
        order by
          "asset"."fileCreatedAt" asc
      ) as agg
  ) as "assets",
  to_json("album") as "album"
from
  "shared_link"
  "#,
    album_lateral!(),
    r#"
where
  "shared_link"."id" = $1
  and "shared_link"."userId" = $2
  and (
    "shared_link"."type" = 'INDIVIDUAL'
    or "album"."id" is not null
  )
order by
  "shared_link"."createdAt" desc"#
);

const GET_ALL_INDIVIDUAL_IDS: &str = r#"select
  "id"
from
  "shared_link"
where
  "userId" = $1
  and "type" = 'INDIVIDUAL'"#;

const GET_ALL: &str = concat!(
    r#"select
  "shared_link".*,
  (
    select
      coalesce(json_agg(agg), '[]')
    from
      (
        select
          "asset".*
        from
          "shared_link_asset"
          inner join "asset" on "asset"."id" = "shared_link_asset"."assetId"
        where
          "shared_link_asset"."sharedLinkId" = "shared_link"."id"
          and "asset"."fileCreatedAt" = "cover"."fileCreatedAt"
          and "asset"."deletedAt" is null
        limit
          1
      ) as agg
  ) as "assets",
  to_json("album") as "album"
from
  "shared_link"
  left join (
    select
      "shared_link_asset"."sharedLinkId",
      min("asset"."fileCreatedAt") as "fileCreatedAt"
    from
      "shared_link_asset"
      inner join "asset" on "asset"."id" = "shared_link_asset"."assetId"
    where
      "shared_link_asset"."sharedLinkId" = any ($1::uuid[])
      and "asset"."deletedAt" is null
    group by
      "shared_link_asset"."sharedLinkId"
  ) as "cover" on "cover"."sharedLinkId" = "shared_link"."id"
  "#,
    album_lateral!(),
    r#"
where
  "shared_link"."userId" = $2
  and (
    "shared_link"."type" = 'INDIVIDUAL'
    or "album"."id" is not null
  )
  and ($3::uuid is null or "shared_link"."id" = $3)
order by
  "shared_link"."createdAt" desc"#
);

const GET_ALL_BY_ALBUM: &str = concat!(
    r#"select
  "shared_link".*,
  to_json("album") as "album"
from
  "shared_link"
  "#,
    album_lateral!(),
    r#"
where
  "shared_link"."userId" = $1
  and (
    "shared_link"."type" = 'INDIVIDUAL'
    or "album"."id" is not null
  )
  and "shared_link"."albumId" = $2
  and ($3::uuid is null or "shared_link"."id" = $3)
order by
  "shared_link"."createdAt" desc"#
);

const GET_SHARED_LINKS: &str = concat!(
    r#"select
  "shared_link".*,
  coalesce(
    json_agg("assets") filter (
      where
        "assets"."id" is not null
    ),
    '[]'
  ) as "assets"
from
  "shared_link"
  left join "shared_link_asset" on "shared_link_asset"."sharedLinkId" = "shared_link"."id"
  left join lateral (
    select
      "asset".*
    from
      "asset"
      inner join lateral (
        select
          "#,
    exif_columns!(),
    r#"
        from
          "asset_exif"
        where
          "asset_exif"."assetId" = "asset"."id"
      ) as "exifInfo" on true
    where
      "asset"."id" = "shared_link_asset"."assetId"
  ) as "assets" on true
where
  "shared_link"."id" = $1
group by
  "shared_link"."id""#
);

pub async fn get(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
    id: Uuid,
) -> Result<Option<SharedLinkRow>, sqlx::Error> {
    sqlx::query_as(GET)
        .bind(id)
        .bind(user_id)
        .fetch_optional(db)
        .await
}

pub async fn get_all(
    db: impl PgExecutor<'_> + Copy,
    options: SharedLinkSearchOptions,
) -> Result<Vec<SharedLinkRow>, sqlx::Error> {
    if let Some(album_id) = options.album_id {
        return sqlx::query_as(GET_ALL_BY_ALBUM)
            .bind(options.user_id)
            .bind(album_id)
            .bind(options.id)
            .fetch_all(db)
            .await;
    }

    let individual_ids: Vec<Uuid> = sqlx::query_scalar(GET_ALL_INDIVIDUAL_IDS)
        .bind(options.user_id)
        .fetch_all(db)
        .await?;

    sqlx::query_as(GET_ALL)
        .bind(individual_ids)
        .bind(options.user_id)
        .bind(options.id)
        .fetch_all(db)
        .await
}

async fn get_shared_links(db: impl PgExecutor<'_>, id: Uuid) -> Result<SharedLinkRow, sqlx::Error> {
    sqlx::query_as(GET_SHARED_LINKS)
        .bind(id)
        .fetch_one(db)
        .await
}

pub async fn insert_assets(
    db: impl PgExecutor<'_>,
    id: Uuid,
    asset_ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    if asset_ids.is_empty() {
        return Ok(());
    }
    sqlx::query(
        r#"insert into "shared_link_asset" ("assetId", "sharedLinkId") select "assetId", $2 from unnest($1::uuid[]) with ordinality as t("assetId", ord) order by ord"#,
    )
    .bind(asset_ids)
    .bind(id)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn create(
    db: impl PgExecutor<'_> + Copy,
    link: &NewSharedLink<'_>,
) -> Result<SharedLinkRow, sqlx::Error> {
    let id: Uuid = sqlx::query_scalar(
        r#"insert into "shared_link" ("key", "userId", "type", "albumId", "description", "password", "expiresAt", "allowUpload", "allowDownload", "showExif", "slug") values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) returning "id""#,
    )
    .bind(link.key)
    .bind(link.user_id)
    .bind(link.link_type)
    .bind(link.album_id)
    .bind(link.description)
    .bind(link.password)
    .bind(link.expires_at)
    .bind(link.allow_upload)
    .bind(link.allow_download)
    .bind(link.show_exif)
    .bind(link.slug)
    .fetch_one(db)
    .await?;

    insert_assets(db, id, link.asset_ids).await?;
    get_shared_links(db, id).await
}

pub async fn update(
    db: impl PgExecutor<'_> + Copy,
    id: Uuid,
    update: &SharedLinkUpdate,
) -> Result<SharedLinkRow, sqlx::Error> {
    let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(r#"update "shared_link" set "#);
    let mut set = builder.separated(", ");
    if let Some(value) = &update.description {
        set.push(r#""description" = "#)
            .push_bind_unseparated(value.clone());
    }
    if let Some(value) = &update.password {
        set.push(r#""password" = "#)
            .push_bind_unseparated(value.clone());
    }
    if let Some(value) = update.expires_at {
        set.push(r#""expiresAt" = "#).push_bind_unseparated(value);
    }
    if let Some(value) = update.allow_upload {
        set.push(r#""allowUpload" = "#).push_bind_unseparated(value);
    }
    if let Some(value) = update.allow_download {
        set.push(r#""allowDownload" = "#)
            .push_bind_unseparated(value);
    }
    if let Some(value) = update.show_exif {
        set.push(r#""showExif" = "#).push_bind_unseparated(value);
    }
    if let Some(value) = &update.slug {
        set.push(r#""slug" = "#)
            .push_bind_unseparated(value.clone());
    }
    if let Some(value) = update.user_id {
        set.push(r#""userId" = "#).push_bind_unseparated(value);
    }
    builder.push(r#" where "shared_link"."id" = "#);
    builder.push_bind(id);
    builder.push(r#" returning "id""#);
    let updated: Uuid = builder.build_query_scalar().fetch_one(db).await?;
    get_shared_links(db, updated).await
}

pub async fn remove(db: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(r#"delete from "shared_link" where "shared_link"."id" = $1"#)
        .bind(id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn remove_assets(
    db: impl PgExecutor<'_>,
    shared_link_id: Uuid,
    asset_ids: &[Uuid],
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        r#"delete from "shared_link_asset" where "shared_link_asset"."sharedLinkId" = $1 and "shared_link_asset"."assetId" = any($2::uuid[]) returning "assetId""#,
    )
    .bind(shared_link_id)
    .bind(asset_ids)
    .fetch_all(db)
    .await
}
