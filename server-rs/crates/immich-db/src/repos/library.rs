use chrono::{DateTime, Utc};
use futures::stream::BoxStream;
use sqlx::{PgExecutor, PgPool, Postgres, QueryBuilder};
use uuid::Uuid;

pub const LIBRARY_PAGINATION_SIZE: i64 = 10_000;
pub const CHECKSUM_ALGORITHM_SHA1_PATH: &str = "sha1-path";

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct LibraryRow {
    pub id: Uuid,
    pub name: String,
    #[sqlx(rename = "ownerId")]
    pub owner_id: Uuid,
    #[sqlx(rename = "importPaths")]
    pub import_paths: Vec<String>,
    #[sqlx(rename = "exclusionPatterns")]
    pub exclusion_patterns: Vec<String>,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[sqlx(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
    #[sqlx(rename = "deletedAt")]
    pub deleted_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "refreshedAt")]
    pub refreshed_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "updateId")]
    pub update_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryCreate {
    pub owner_id: Uuid,
    pub name: String,
    pub import_paths: Vec<String>,
    pub exclusion_patterns: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LibraryUpdate {
    pub name: Option<String>,
    pub import_paths: Option<Vec<String>>,
    pub exclusion_patterns: Option<Vec<String>>,
    pub refreshed_at: Option<DateTime<Utc>>,
}

impl LibraryUpdate {
    pub fn is_empty(&self) -> bool {
        self.name.is_none()
            && self.import_paths.is_none()
            && self.exclusion_patterns.is_none()
            && self.refreshed_at.is_none()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::FromRow)]
pub struct LibraryStatistics {
    pub photos: i64,
    pub videos: i64,
    pub usage: i64,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct LibraryScanAsset {
    pub id: Uuid,
    #[sqlx(rename = "originalPath")]
    pub original_path: String,
    #[sqlx(rename = "isOffline")]
    pub is_offline: bool,
    pub status: String,
    #[sqlx(rename = "fileModifiedAt")]
    pub file_modified_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryAssetInsert {
    pub checksum: Vec<u8>,
    pub original_path: String,
    pub modified_at: DateTime<Utc>,
    pub asset_type: String,
    pub original_file_name: String,
}

pub async fn get(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    with_deleted: bool,
) -> Result<Option<LibraryRow>, sqlx::Error> {
    let query = if with_deleted {
        sqlx::query_as(r#"select "library".* from "library" where "library"."id" = $1"#)
    } else {
        sqlx::query_as(
            r#"select "library".* from "library" where "library"."id" = $1 and "library"."deletedAt" is null"#,
        )
    };
    query.bind(id).fetch_optional(executor).await
}

pub async fn get_all(
    executor: impl PgExecutor<'_>,
    with_deleted: bool,
) -> Result<Vec<LibraryRow>, sqlx::Error> {
    let query = if with_deleted {
        sqlx::query_as(r#"select "library".* from "library" order by "createdAt" asc"#)
    } else {
        sqlx::query_as(
            r#"select "library".* from "library" where "library"."deletedAt" is null order by "createdAt" asc"#,
        )
    };
    query.fetch_all(executor).await
}

pub async fn get_all_deleted(
    executor: impl PgExecutor<'_>,
) -> Result<Vec<LibraryRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select "library".* from "library" where "library"."deletedAt" is not null order by "createdAt" asc"#,
    )
    .fetch_all(executor)
    .await
}

pub async fn create(
    executor: impl PgExecutor<'_>,
    library: &LibraryCreate,
) -> Result<LibraryRow, sqlx::Error> {
    sqlx::query_as(
        r#"insert into "library" ("ownerId", "name", "importPaths", "exclusionPatterns") values ($1, $2, $3, $4) returning *"#,
    )
    .bind(library.owner_id)
    .bind(&library.name)
    .bind(&library.import_paths)
    .bind(&library.exclusion_patterns)
    .fetch_one(executor)
    .await
}

pub async fn delete(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(r#"delete from "library" where "library"."id" = $1"#)
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn soft_delete(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    deleted_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(r#"update "library" set "deletedAt" = $1 where "library"."id" = $2"#)
        .bind(deleted_at)
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn update(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    library: &LibraryUpdate,
) -> Result<LibraryRow, sqlx::Error> {
    let mut query: QueryBuilder<Postgres> = QueryBuilder::new(r#"update "library" set "#);
    let mut set = query.separated(", ");
    if let Some(name) = &library.name {
        set.push(r#""name" = "#).push_bind_unseparated(name.clone());
    }
    if let Some(import_paths) = &library.import_paths {
        set.push(r#""importPaths" = "#)
            .push_bind_unseparated(import_paths.clone());
    }
    if let Some(exclusion_patterns) = &library.exclusion_patterns {
        set.push(r#""exclusionPatterns" = "#)
            .push_bind_unseparated(exclusion_patterns.clone());
    }
    if let Some(refreshed_at) = library.refreshed_at {
        set.push(r#""refreshedAt" = "#)
            .push_bind_unseparated(refreshed_at);
    }
    query.push(r#" where "library"."id" = "#);
    query.push_bind(id);
    query.push(" returning *");
    query.build_query_as().fetch_one(executor).await
}

pub async fn get_statistics(
    executor: impl PgExecutor<'_> + Copy,
    id: Uuid,
) -> Result<Option<LibraryStatistics>, sqlx::Error> {
    let stats: Option<(i64, i64, i64)> = sqlx::query_as(
        r#"select
  count(*) filter (
    where
      (
        "asset"."type" = 'IMAGE'
        and "asset"."visibility" != 'hidden'
      )
  ) as "photos",
  count(*) filter (
    where
      (
        "asset"."type" = 'VIDEO'
        and "asset"."visibility" != 'hidden'
      )
  ) as "videos",
  coalesce(sum("asset_exif"."fileSizeInByte"), 0)::bigint as "usage"
from
  "library"
  inner join "asset" on "asset"."libraryId" = "library"."id"
  left join "asset_exif" on "asset_exif"."assetId" = "asset"."id"
where
  "asset"."deletedAt" is null
  and "library"."id" = $1
group by
  "library"."id""#,
    )
    .bind(id)
    .fetch_optional(executor)
    .await?;

    if let Some((photos, videos, usage)) = stats {
        return Ok(Some(LibraryStatistics {
            photos,
            videos,
            usage,
            total: photos + videos,
        }));
    }

    sqlx::query_as(
        r#"select
  0::bigint as "photos",
  0::bigint as "videos",
  0::bigint as "usage",
  0::bigint as "total"
from
  "library"
where
  "library"."id" = $1"#,
    )
    .bind(id)
    .fetch_optional(executor)
    .await
}

pub fn stream_asset_ids(
    pool: &PgPool,
    library_id: Uuid,
) -> BoxStream<'_, Result<Uuid, sqlx::Error>> {
    sqlx::query_scalar::<_, Uuid>(r#"select "id" from "asset" where "libraryId" = $1"#)
        .bind(library_id)
        .fetch(pool)
}

pub async fn get_library_scan_page(
    executor: impl PgExecutor<'_>,
    library_id: Uuid,
    after: &str,
) -> Result<Vec<LibraryScanAsset>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "id",
  "originalPath",
  "isOffline",
  "status"::text as "status",
  "fileModifiedAt"
from
  "asset"
where
  "libraryId" = $1
  and "isExternal" = $2
  and "originalPath" > $3
order by
  "originalPath"
limit
  $4"#,
    )
    .bind(library_id)
    .bind(true)
    .bind(after)
    .bind(LIBRARY_PAGINATION_SIZE)
    .fetch_all(executor)
    .await
}

pub async fn set_offline(
    executor: impl PgExecutor<'_>,
    ids: &[Uuid],
    created_before: DateTime<Utc>,
) -> Result<u64, sqlx::Error> {
    if ids.is_empty() {
        return Ok(0);
    }
    let result = sqlx::query(
        r#"update "asset"
set
  "isOffline" = $1,
  "deletedAt" = coalesce("deletedAt", $2)
where
  "id" = any ($3::uuid[])
  and "createdAt" < $4"#,
    )
    .bind(true)
    .bind(created_before)
    .bind(ids)
    .bind(created_before)
    .execute(executor)
    .await?;
    Ok(result.rows_affected())
}

pub async fn set_online(executor: impl PgExecutor<'_>, ids: &[Uuid]) -> Result<u64, sqlx::Error> {
    if ids.is_empty() {
        return Ok(0);
    }
    let result = sqlx::query(
        r#"update "asset"
set
  "isOffline" = $1,
  "deletedAt" = case
    when "status" = 'trashed' then "deletedAt"
  end
where
  "id" = any ($2::uuid[])"#,
    )
    .bind(false)
    .bind(ids)
    .execute(executor)
    .await?;
    Ok(result.rows_affected())
}

pub async fn create_all(
    executor: impl PgExecutor<'_>,
    owner_id: Uuid,
    library_id: Uuid,
    assets: &[LibraryAssetInsert],
) -> Result<Vec<Uuid>, sqlx::Error> {
    if assets.is_empty() {
        return Ok(Vec::new());
    }
    let checksums: Vec<&[u8]> = assets
        .iter()
        .map(|asset| asset.checksum.as_slice())
        .collect();
    let paths: Vec<&str> = assets
        .iter()
        .map(|asset| asset.original_path.as_str())
        .collect();
    let modified: Vec<DateTime<Utc>> = assets.iter().map(|asset| asset.modified_at).collect();
    let types: Vec<&str> = assets
        .iter()
        .map(|asset| asset.asset_type.as_str())
        .collect();
    let names: Vec<&str> = assets
        .iter()
        .map(|asset| asset.original_file_name.as_str())
        .collect();
    sqlx::query_scalar(
        r#"with "inserted" as (
insert into "asset" (
  "ownerId",
  "libraryId",
  "checksum",
  "checksumAlgorithm",
  "originalPath",
  "fileCreatedAt",
  "fileModifiedAt",
  "localDateTime",
  "type",
  "originalFileName",
  "isExternal",
  "livePhotoVideoId"
)
select
  $1,
  $2,
  "item"."checksum",
  $3::asset_checksum_algorithm_enum,
  "item"."path",
  "item"."modified",
  "item"."modified",
  "item"."modified",
  "item"."type",
  "item"."name",
  true,
  null
from
  unnest($4::bytea[], $5::text[], $6::timestamptz[], $7::text[], $8::text[]) with ordinality as "item" ("checksum", "path", "modified", "type", "name", "position")
order by
  "item"."position"
on conflict ("ownerId", "libraryId", "checksum")
where
  "libraryId" is not null do update
set
  "isOffline" = false,
  "deletedAt" = case
    when "asset"."status" = 'trashed' then "asset"."deletedAt"
  end
where
  "asset"."isOffline" = true
  and "asset"."status" != 'deleted'
returning
  "id",
  xmax = 0 as "isNew"
)
select
  "id"
from
  "inserted"
where
  "isNew" = true"#,
    )
    .bind(owner_id)
    .bind(library_id)
    .bind(CHECKSUM_ALGORITHM_SHA1_PATH)
    .bind(checksums)
    .bind(paths)
    .bind(modified)
    .bind(types)
    .bind(names)
    .fetch_all(executor)
    .await
}

pub async fn set_assets_deleted_at(
    executor: impl PgExecutor<'_>,
    library_id: Uuid,
    deleted_at: DateTime<Utc>,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(r#"update "asset" set "deletedAt" = $1 where "libraryId" = $2::uuid"#)
        .bind(deleted_at)
        .bind(library_id)
        .execute(executor)
        .await?;
    Ok(result.rows_affected())
}

pub async fn get_asset_id_by_original_path(
    executor: impl PgExecutor<'_>,
    library_id: Uuid,
    original_path: &str,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        r#"select "asset"."id" from "asset" where "libraryId" = $1::uuid and "originalPath" = $2 limit 1"#,
    )
    .bind(library_id)
    .bind(original_path)
    .fetch_optional(executor)
    .await
}
