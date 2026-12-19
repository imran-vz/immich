use std::collections::{HashMap, HashSet};

use chrono::{DateTime, NaiveDate, Utc};
use serde::Deserialize;
use sqlx::types::Json;
use sqlx::{AssertSqlSafe, PgExecutor, Postgres, QueryBuilder};
use uuid::Uuid;

use crate::repos::asset::UserJson;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct AlbumUserJson {
    pub role: String,
    pub user: UserJson,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlbumSharedLinkJson {
    pub id: Uuid,
    pub user_id: Uuid,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct AlbumRow {
    pub id: Uuid,
    #[sqlx(rename = "albumName")]
    pub album_name: String,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[sqlx(rename = "albumThumbnailAssetId")]
    pub album_thumbnail_asset_id: Option<Uuid>,
    #[sqlx(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
    pub description: Option<String>,
    #[sqlx(rename = "deletedAt")]
    pub deleted_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "isActivityEnabled")]
    pub is_activity_enabled: bool,
    pub order: String,
    #[sqlx(rename = "isPinned")]
    pub is_pinned: bool,
    #[sqlx(rename = "albumUsers", default)]
    pub album_users: Option<Json<Vec<AlbumUserJson>>>,
    #[sqlx(rename = "sharedLinks", default)]
    pub shared_links: Option<Json<Vec<AlbumSharedLinkJson>>>,
}

impl AlbumRow {
    pub fn users(&self) -> &[AlbumUserJson] {
        self.album_users
            .as_ref()
            .map(|users| users.0.as_slice())
            .unwrap_or_default()
    }

    pub fn links(&self) -> &[AlbumSharedLinkJson] {
        self.shared_links
            .as_ref()
            .map(|links| links.0.as_slice())
            .unwrap_or_default()
    }

    pub fn user_ids(&self) -> Vec<Uuid> {
        self.users()
            .iter()
            .map(|album_user| album_user.user.id)
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct AlbumMetadataRow {
    #[sqlx(rename = "albumId")]
    pub album_id: Uuid,
    #[sqlx(rename = "startDate")]
    pub start_date: Option<NaiveDate>,
    #[sqlx(rename = "endDate")]
    pub end_date: Option<NaiveDate>,
    #[sqlx(rename = "lastModifiedAssetTimestamp")]
    pub last_modified_asset_timestamp: Option<DateTime<Utc>>,
    #[sqlx(rename = "assetCount")]
    pub asset_count: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::FromRow)]
pub struct ContributorCountRow {
    #[sqlx(rename = "userId")]
    pub user_id: Uuid,
    #[sqlx(rename = "assetCount")]
    pub asset_count: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AlbumListOptions<'a> {
    pub id: Option<Uuid>,
    pub is_owned: Option<bool>,
    pub is_shared: Option<bool>,
    pub name: Option<&'a str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewAlbum<'a> {
    pub album_name: &'a str,
    pub description: Option<&'a str>,
    pub album_thumbnail_asset_id: Option<Uuid>,
    pub order: &'a str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewAlbumUser<'a> {
    pub user_id: Uuid,
    pub role: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AlbumUpdate<'a> {
    pub album_name: Option<&'a str>,
    pub description: Option<Option<&'a str>>,
    pub album_thumbnail_asset_id: Option<Uuid>,
    pub is_activity_enabled: Option<bool>,
    pub is_pinned: Option<bool>,
    pub order: Option<&'a str>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AlbumAssetValue {
    pub album_id: Uuid,
    pub asset_id: Uuid,
}

fn with_album_users(auth_user_param: Option<&str>) -> String {
    let auth_order = auth_user_param
        .map(|param| format!(r#""album_user"."userId" = {param} desc,"#))
        .unwrap_or_default();
    format!(
        r#"(
    select coalesce(json_agg(agg), '[]')
    from (
      select
        "album_user"."role",
        (
          select to_json(obj)
          from (
            select "id", "name", "email", "avatarColor", "profileImagePath", "profileChangedAt"
            from (select 1) as "dummy"
          ) as obj
        ) as "user"
      from "album_user"
      inner join "user" on "user"."id" = "album_user"."userId"
      where "album_user"."albumId" = "album"."id"
      order by "album_user"."role", {auth_order} "user"."name" asc
    ) as agg
  ) as "albumUsers""#
    )
}

const WITH_SHARED_LINK: &str = r#"(
    select coalesce(json_agg(agg), '[]')
    from (
      select "shared_link".*
      from "shared_link"
      where "shared_link"."albumId" = "album"."id"
    ) as agg
  ) as "sharedLinks""#;

pub async fn get_by_id(
    db: impl PgExecutor<'_>,
    id: Uuid,
    auth_user_id: Option<Uuid>,
) -> Result<Option<AlbumRow>, sqlx::Error> {
    let sql = format!(
        r#"with "album_user" as (
  select * from "album_user" where "album_user"."albumId" = $1
)
select "album".*, {}, {WITH_SHARED_LINK}
from "album"
where "album"."id" = $1 and "album"."deletedAt" is null"#,
        with_album_users(auth_user_id.map(|_| "$2"))
    );
    let mut query = sqlx::query_as(AssertSqlSafe(sql)).bind(id);
    if let Some(auth_user_id) = auth_user_id {
        query = query.bind(auth_user_id);
    }
    query.fetch_optional(db).await
}

pub async fn get_user_ids(db: impl PgExecutor<'_>, id: Uuid) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        r#"select "album_user"."userId"
from "album_user"
inner join "album" on "album"."id" = "album_user"."albumId"
where "album_user"."albumId" = $1 and "album"."deletedAt" is null"#,
    )
    .bind(id)
    .fetch_all(db)
    .await
}

pub async fn get_by_asset_id(
    db: impl PgExecutor<'_>,
    owner_id: Uuid,
    asset_id: Uuid,
) -> Result<Vec<AlbumRow>, sqlx::Error> {
    let sql = format!(
        r#"select "album".*, {}
from "album"
inner join "album_asset" on "album_asset"."albumId" = "album"."id"
where exists (
    select from "album_user"
    where "album_user"."albumId" = "album"."id" and "album_user"."userId" = $1
  )
  and "album_asset"."assetId" = $2
  and "album"."deletedAt" is null
order by "album"."createdAt" desc"#,
        with_album_users(Some("$1"))
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(owner_id)
        .bind(asset_id)
        .fetch_all(db)
        .await
}

pub async fn get_by_asset_ids(
    db: impl PgExecutor<'_>,
    owner_id: Uuid,
    asset_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<Uuid>>, sqlx::Error> {
    if asset_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<(Uuid, Uuid)> = sqlx::query_as(
        r#"select "album"."id", "album_asset"."assetId"
from "album"
inner join "album_asset" on "album_asset"."albumId" = "album"."id"
where exists (
    select from "album_user"
    where "album_user"."albumId" = "album"."id" and "album_user"."userId" = $1
  )
  and "album_asset"."assetId" = any($2::uuid[])
  and "album"."deletedAt" is null"#,
    )
    .bind(owner_id)
    .bind(asset_ids)
    .fetch_all(db)
    .await?;
    let mut map: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for (album_id, asset_id) in rows {
        map.entry(asset_id).or_default().push(album_id);
    }
    Ok(map)
}

pub async fn get_metadata_for_ids(
    db: impl PgExecutor<'_>,
    ids: &[Uuid],
) -> Result<Vec<AlbumMetadataRow>, sqlx::Error> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    sqlx::query_as(
        r#"select
  "album_asset"."albumId" as "albumId",
  min(("asset"."localDateTime" AT TIME ZONE 'UTC'::text)::date) as "startDate",
  max(("asset"."localDateTime" AT TIME ZONE 'UTC'::text)::date) as "endDate",
  max("asset"."updatedAt") as "lastModifiedAssetTimestamp",
  count("asset"."id")::int as "assetCount"
from "asset"
inner join "album_asset" on "album_asset"."assetId" = "asset"."id"
where "asset"."visibility" in ('archive', 'timeline')
  and "album_asset"."albumId" = any($1::uuid[])
  and "asset"."deletedAt" is null
group by "album_asset"."albumId""#,
    )
    .bind(ids)
    .fetch_all(db)
    .await
}

fn push_album_base_query(
    builder: &mut QueryBuilder<Postgres>,
    owner_id: Uuid,
    is_owned: Option<bool>,
    is_shared: Option<bool>,
) {
    builder.push(
        r#"
from "album"
inner join "album_user" on "album_user"."albumId" = "album"."id" and "album_user"."userId" = "#,
    );
    builder.push_bind(owner_id);
    builder.push(r#" where "album"."deletedAt" is null"#);
    match is_owned {
        Some(true) => {
            builder.push(r#" and "album_user"."role" = 'owner'"#);
        }
        Some(false) => {
            builder.push(r#" and "album_user"."role" != 'owner'"#);
        }
        None => {}
    }
    if let Some(is_shared) = is_shared {
        let condition = r#"(
    exists (select from "album_user" as "au" where "au"."albumId" = "album"."id" and "au"."role" != 'owner')
    or exists (select from "shared_link" where "shared_link"."albumId" = "album"."id")
  )"#;
        builder.push(" and ");
        if !is_shared {
            builder.push("not ");
        }
        builder.push(condition);
    }
}

pub async fn get_all(
    db: impl PgExecutor<'_>,
    owner_id: Uuid,
    options: AlbumListOptions<'_>,
) -> Result<Vec<AlbumRow>, sqlx::Error> {
    let mut builder = QueryBuilder::<Postgres>::new(r#"select "album".*, "#);
    builder.push(with_album_users(Some("$1")));
    builder.push(", ");
    builder.push(WITH_SHARED_LINK);
    push_album_base_query(&mut builder, owner_id, options.is_owned, options.is_shared);
    if let Some(id) = options.id {
        builder.push(r#" and "album"."id" = "#).push_bind(id);
    }
    if let Some(name) = options.name.filter(|name| !name.is_empty()) {
        builder
            .push(r#" and "album"."albumName" = "#)
            .push_bind(name);
    }
    builder.push(r#" order by "album"."createdAt" desc"#);
    builder.build_query_as().fetch_all(db).await
}

pub async fn get_all_ids(
    db: impl PgExecutor<'_>,
    owner_id: Uuid,
    is_owned: Option<bool>,
    is_shared: Option<bool>,
) -> Result<Vec<Uuid>, sqlx::Error> {
    let mut builder = QueryBuilder::<Postgres>::new(r#"select "album"."id""#);
    push_album_base_query(&mut builder, owner_id, is_owned, is_shared);
    builder.push(r#" order by "album"."createdAt" desc"#);
    builder.build_query_scalar().fetch_all(db).await
}

const IS_ALBUM_OWNED: &str = r#"exists (
    select from "album_user"
    where "album_user"."albumId" = "album"."id"
      and "album_user"."role" = 'owner'
      and "album_user"."userId" = $1
  )"#;

pub async fn restore_all(db: impl PgExecutor<'_>, user_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(AssertSqlSafe(format!(
        r#"update "album" set "deletedAt" = null where {IS_ALBUM_OWNED}"#
    )))
    .bind(user_id)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn soft_delete_all(db: impl PgExecutor<'_>, user_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(AssertSqlSafe(format!(
        r#"update "album" set "deletedAt" = now() where {IS_ALBUM_OWNED}"#
    )))
    .bind(user_id)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn delete_all(db: impl PgExecutor<'_>, user_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(AssertSqlSafe(format!(
        r#"delete from "album" where {IS_ALBUM_OWNED}"#
    )))
    .bind(user_id)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn remove_assets_from_all(
    db: impl PgExecutor<'_>,
    asset_ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    if asset_ids.is_empty() {
        return Ok(());
    }
    sqlx::query(r#"delete from "album_asset" where "album_asset"."assetId" = any($1::uuid[])"#)
        .bind(asset_ids)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn remove_asset_ids(
    db: impl PgExecutor<'_>,
    album_id: Uuid,
    asset_ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    if asset_ids.is_empty() {
        return Ok(());
    }
    sqlx::query(
        r#"delete from "album_asset"
where "album_asset"."albumId" = $1 and "album_asset"."assetId" = any($2::uuid[])"#,
    )
    .bind(album_id)
    .bind(asset_ids)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn get_asset_ids(
    db: impl PgExecutor<'_>,
    album_id: Uuid,
    asset_ids: &[Uuid],
) -> Result<HashSet<Uuid>, sqlx::Error> {
    if asset_ids.is_empty() {
        return Ok(HashSet::new());
    }
    let rows: Vec<Uuid> = sqlx::query_scalar(
        r#"select "album_asset"."assetId"
from "album_asset"
where "album_asset"."albumId" = $1 and "album_asset"."assetId" = any($2::uuid[])"#,
    )
    .bind(album_id)
    .bind(asset_ids)
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().collect())
}

pub async fn add_asset_ids(
    db: impl PgExecutor<'_>,
    album_id: Uuid,
    asset_ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    if asset_ids.is_empty() {
        return Ok(());
    }
    sqlx::query(
        r#"insert into "album_asset"
select $1::uuid as "albumId", unnest($2::uuid[]) as "assetId"
on conflict do nothing"#,
    )
    .bind(album_id)
    .bind(asset_ids)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn create(
    db: impl PgExecutor<'_>,
    album: &NewAlbum<'_>,
    asset_ids: &[Uuid],
    album_users: &[NewAlbumUser<'_>],
    auth_user_id: Uuid,
) -> Result<AlbumRow, sqlx::Error> {
    let user_ids: Vec<Uuid> = album_users.iter().map(|user| user.user_id).collect();
    let roles: Vec<&str> = album_users.iter().map(|user| user.role).collect();
    let sql = format!(
        r#"with
  "album" as (
    insert into "album" ("albumName", "description", "albumThumbnailAssetId", "order")
    values ($1, $2, $3, $4)
    returning *
  ),
  "album_user" as (
    insert into "album_user"
    select "album"."id" as "albumId", unnest($5::uuid[]) as "userId", unnest($6::album_user_role_enum[]) as "role"
    from "album"
    returning "album_user"."albumId", "album_user"."userId", "album_user"."role"
  ),
  "album_asset" as (
    insert into "album_asset"
    select "album"."id" as "albumId", unnest($7::uuid[]) as "assetId"
    from "album"
    on conflict do nothing
    returning "album_asset"."albumId", "album_asset"."assetId"
  )
select "album".*, {}
from "album""#,
        with_album_users(Some("$8"))
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(album.album_name)
        .bind(album.description)
        .bind(album.album_thumbnail_asset_id)
        .bind(album.order)
        .bind(&user_ids)
        .bind(&roles)
        .bind(asset_ids)
        .bind(auth_user_id)
        .fetch_one(db)
        .await
}

pub async fn update(
    db: impl PgExecutor<'_>,
    id: Uuid,
    album: &AlbumUpdate<'_>,
    auth_user_id: Uuid,
) -> Result<AlbumRow, sqlx::Error> {
    let mut builder = QueryBuilder::<Postgres>::new(r#"with "auth_user" as (select "#);
    builder.push_bind(auth_user_id);
    builder.push(r#"::uuid as "id") update "album" set "id" = "album"."id""#);
    if let Some(name) = album.album_name {
        builder.push(r#", "albumName" = "#).push_bind(name);
    }
    if let Some(description) = album.description {
        builder.push(r#", "description" = "#).push_bind(description);
    }
    if let Some(thumbnail) = album.album_thumbnail_asset_id {
        builder
            .push(r#", "albumThumbnailAssetId" = "#)
            .push_bind(thumbnail);
    }
    if let Some(enabled) = album.is_activity_enabled {
        builder
            .push(r#", "isActivityEnabled" = "#)
            .push_bind(enabled);
    }
    if let Some(pinned) = album.is_pinned {
        builder.push(r#", "isPinned" = "#).push_bind(pinned);
    }
    if let Some(order) = album.order {
        builder.push(r#", "order" = "#).push_bind(order);
    }
    if let Some(updated_at) = album.updated_at {
        builder.push(r#", "updatedAt" = "#).push_bind(updated_at);
    }
    builder.push(r#" where "album"."id" = "#).push_bind(id);
    builder.push(r#" returning "album".*, "#);
    builder.push(WITH_SHARED_LINK);
    builder.push(", ");
    builder.push(with_album_users(Some(r#"(select "id" from "auth_user")"#)));
    builder.build_query_as().fetch_one(db).await
}

pub async fn delete(db: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(r#"delete from "album" where "id" = $1"#)
        .bind(id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn add_asset_ids_to_albums(
    db: impl PgExecutor<'_>,
    values: &[AlbumAssetValue],
) -> Result<(), sqlx::Error> {
    if values.is_empty() {
        return Ok(());
    }
    let album_ids: Vec<Uuid> = values.iter().map(|value| value.album_id).collect();
    let asset_ids: Vec<Uuid> = values.iter().map(|value| value.asset_id).collect();
    sqlx::query(
        r#"insert into "album_asset" ("albumId", "assetId")
select * from unnest($1::uuid[], $2::uuid[])
on conflict ("albumId", "assetId") do nothing"#,
    )
    .bind(&album_ids)
    .bind(&asset_ids)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn update_thumbnails(db: impl PgExecutor<'_>) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        r#"update "album"
set "albumThumbnailAssetId" = (
  select "album_asset"."assetId"
  from "album_asset"
  inner join "asset" on "album_asset"."assetId" = "asset"."id" and "asset"."deletedAt" is null
  where "album_asset"."albumId" = "album"."id"
  order by "asset"."fileCreatedAt" desc
  limit 1
)
where (
    "albumThumbnailAssetId" is null
    and exists (
      select 1 as "1"
      from "album_asset"
      inner join "asset" on "album_asset"."assetId" = "asset"."id" and "asset"."deletedAt" is null
      where "album_asset"."albumId" = "album"."id"
    )
  )
  or (
    "albumThumbnailAssetId" is not null
    and not exists (
      select 1 as "1"
      from "album_asset"
      inner join "asset" on "album_asset"."assetId" = "asset"."id" and "asset"."deletedAt" is null
      where "album_asset"."albumId" = "album"."id"
        and "album"."albumThumbnailAssetId" = "album_asset"."assetId"
    )
  )"#,
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected())
}

pub async fn get_contributor_counts(
    db: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Vec<ContributorCountRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select "asset"."ownerId" as "userId", count(*) as "assetCount"
from "album_asset"
inner join "asset" on "asset"."id" = "assetId"
where "asset"."deletedAt" is null and "album_asset"."albumId" = $1
group by "asset"."ownerId"
order by "assetCount" desc"#,
    )
    .bind(id)
    .fetch_all(db)
    .await
}

pub async fn copy_albums(
    db: impl PgExecutor<'_>,
    source_asset_id: Uuid,
    target_asset_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"insert into "album_asset"
select "album_asset"."albumId", $1 as "assetId"
from "album_asset"
where "album_asset"."assetId" = $2
on conflict do nothing"#,
    )
    .bind(target_asset_id)
    .bind(source_asset_id)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn sort_asset_ids_owner_first(
    db: impl PgExecutor<'_>,
    owner_id: Uuid,
    asset_ids: &[Uuid],
) -> Result<Vec<Uuid>, sqlx::Error> {
    if asset_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<(Uuid, bool)> = sqlx::query_as(
        r#"select "asset"."id", "asset"."ownerId" = $2 as "owned"
from "asset"
where "asset"."id" = any($1::uuid[])"#,
    )
    .bind(asset_ids)
    .bind(owner_id)
    .fetch_all(db)
    .await?;
    let (owned, other): (Vec<_>, Vec<_>) = rows.into_iter().partition(|(_, owned)| *owned);
    Ok(owned.into_iter().chain(other).map(|(id, _)| id).collect())
}
