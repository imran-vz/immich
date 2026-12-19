use std::collections::HashSet;

use chrono::{DateTime, Utc};
use sqlx::{PgExecutor, PgPool};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct TagRow {
    pub id: Uuid,
    pub value: String,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[sqlx(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
    pub color: Option<String>,
    #[sqlx(rename = "parentId")]
    pub parent_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct TagAssetIdsRow {
    #[sqlx(rename = "tagId")]
    pub tag_id: Uuid,
    #[sqlx(rename = "assetIds")]
    pub asset_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, sqlx::FromRow)]
pub struct TagAssetRow {
    #[sqlx(rename = "assetId")]
    pub asset_id: Uuid,
    #[sqlx(rename = "tagId")]
    pub tag_id: Uuid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NewTag<'a> {
    pub user_id: Uuid,
    pub value: &'a str,
    pub color: Option<&'a str>,
    pub parent_id: Option<Uuid>,
}

macro_rules! tag_columns {
    () => {
        r#""tag"."id", "tag"."value", "tag"."createdAt", "tag"."updatedAt", "tag"."color", "tag"."parentId""#
    };
}

macro_rules! insert_closures {
    () => {
        r#",
  "created_tag_closures" as (
    insert into "tag_closure" ("id_ancestor", "id_descendant")
    select "created_tag"."id" as "id_ancestor", "created_tag"."id" as "id_descendant"
    from "created_tag"
    union all
    select "tag_closure"."id_ancestor", "created_tag"."id" as "id_descendant"
    from "created_tag"
    inner join "tag_closure" on "tag_closure"."id_descendant" = "created_tag"."parentId"
    on conflict do nothing
  )
select * from "created_tag""#
    };
}

pub async fn get(db: impl PgExecutor<'_>, id: Uuid) -> Result<Option<TagRow>, sqlx::Error> {
    sqlx::query_as(concat!(
        r#"select "#,
        tag_columns!(),
        r#" from "tag" where "id" = $1"#
    ))
    .bind(id)
    .fetch_optional(db)
    .await
}

pub async fn get_by_value(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
    value: &str,
) -> Result<Option<TagRow>, sqlx::Error> {
    sqlx::query_as(concat!(
        r#"select "#,
        tag_columns!(),
        r#" from "tag" where "userId" = $1 and "value" = $2"#
    ))
    .bind(user_id)
    .bind(value)
    .fetch_optional(db)
    .await
}

pub async fn get_asset_ids_by_tag_id(
    db: impl PgExecutor<'_>,
    tag_id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        r#"select distinct "tag_asset"."assetId"
from "tag_closure"
inner join "tag_asset" on "tag_asset"."tagId" = "tag_closure"."id_descendant"
where "tag_closure"."id_ancestor" = $1"#,
    )
    .bind(tag_id)
    .fetch_all(db)
    .await
}

pub async fn upsert_value(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
    value: &str,
    parent_id: Option<Uuid>,
) -> Result<TagRow, sqlx::Error> {
    sqlx::query_as(concat!(
        r#"with
  "created_tag" as (
    insert into "tag" ("userId", "value", "parentId")
    values ($1, $2, $3)
    on conflict ("userId", "value") do update set "parentId" = $3
    returning *
  )"#,
        insert_closures!()
    ))
    .bind(user_id)
    .bind(value)
    .bind(parent_id)
    .fetch_one(db)
    .await
}

pub async fn get_all(db: impl PgExecutor<'_>, user_id: Uuid) -> Result<Vec<TagRow>, sqlx::Error> {
    sqlx::query_as(concat!(
        r#"select "#,
        tag_columns!(),
        r#" from "tag" where "userId" = $1 order by "value""#
    ))
    .bind(user_id)
    .fetch_all(db)
    .await
}

pub async fn get_ids_for_assets(
    db: impl PgExecutor<'_>,
    asset_ids: &[Uuid],
) -> Result<Vec<TagAssetIdsRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select "tagId", array_agg("assetId") as "assetIds"
from "tag_asset"
where "assetId" = any($1::uuid[])
group by "tagId""#,
    )
    .bind(asset_ids)
    .fetch_all(db)
    .await
}

pub async fn create(db: impl PgExecutor<'_>, tag: NewTag<'_>) -> Result<TagRow, sqlx::Error> {
    sqlx::query_as(concat!(
        r#"with
  "created_tag" as (
    insert into "tag" ("userId", "color", "value", "parentId")
    values ($1, $2, $3, $4)
    returning *
  )"#,
        insert_closures!()
    ))
    .bind(tag.user_id)
    .bind(tag.color)
    .bind(tag.value)
    .bind(tag.parent_id)
    .fetch_one(db)
    .await
}

const UPDATE_DESCENDANTS: &str = r#"with recursive "descendants"("id", "value") as (
  select "child"."id" as "id", concat(cast($1 as text), cast('/' as text), regexp_replace("child"."value", '^.*/', '')) as "value"
  from "tag" as "child"
  where "child"."parentId" = $2
  union all
  select "child"."id" as "id", concat("parent"."value", cast('/' as text), regexp_replace("child"."value", '^.*/', '')) as "value"
  from "tag" as "child"
  inner join "descendants" as "parent" on "parent"."id" = "child"."parentId"
)
update "tag" set "value" = "descendants"."value"
from "descendants"
where "tag"."id" = "descendants"."id""#;

pub async fn update(
    pool: &PgPool,
    id: Uuid,
    value: &str,
    color: Option<Option<&str>>,
) -> Result<TagRow, sqlx::Error> {
    let mut tx = pool.begin().await?;

    let previous: Option<String> =
        sqlx::query_scalar(r#"select "value" from "tag" where "id" = $1"#)
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?;

    let mut builder = sqlx::QueryBuilder::<sqlx::Postgres>::new(r#"update "tag" set "value" = "#);
    builder.push_bind(value);
    if let Some(color) = color {
        builder.push(r#", "color" = "#).push_bind(color);
    }
    builder
        .push(r#" where "id" = "#)
        .push_bind(id)
        .push(" returning *");
    let updated: TagRow = builder.build_query_as().fetch_one(&mut *tx).await?;

    if previous.is_some_and(|previous| previous != value) {
        sqlx::query(UPDATE_DESCENDANTS)
            .bind(&updated.value)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }

    tx.commit().await?;
    Ok(updated)
}

pub async fn delete(db: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(r#"delete from "tag" where "id" = $1"#)
        .bind(id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn get_asset_ids(
    db: impl PgExecutor<'_>,
    tag_id: Uuid,
    asset_ids: &[Uuid],
) -> Result<HashSet<Uuid>, sqlx::Error> {
    if asset_ids.is_empty() {
        return Ok(HashSet::new());
    }
    let rows: Vec<Uuid> = sqlx::query_scalar(
        r#"select "assetId" as "assetId" from "tag_asset" where "tagId" = $1 and "assetId" = any($2::uuid[])"#,
    )
    .bind(tag_id)
    .bind(asset_ids)
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().collect())
}

pub async fn add_asset_ids(
    db: impl PgExecutor<'_>,
    tag_id: Uuid,
    asset_ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    if asset_ids.is_empty() {
        return Ok(());
    }
    sqlx::query(
        r#"insert into "tag_asset" ("tagId", "assetId") select $1, "assetId" from unnest($2::uuid[]) as "assetId""#,
    )
    .bind(tag_id)
    .bind(asset_ids)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn remove_asset_ids(
    db: impl PgExecutor<'_>,
    tag_id: Uuid,
    asset_ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    if asset_ids.is_empty() {
        return Ok(());
    }
    sqlx::query(r#"delete from "tag_asset" where "tagId" = $1 and "assetId" = any($2::uuid[])"#)
        .bind(tag_id)
        .bind(asset_ids)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn upsert_asset_ids(
    db: impl PgExecutor<'_>,
    items: &[TagAssetRow],
) -> Result<Vec<TagAssetRow>, sqlx::Error> {
    if items.is_empty() {
        return Ok(Vec::new());
    }
    let asset_ids: Vec<Uuid> = items.iter().map(|item| item.asset_id).collect();
    let tag_ids: Vec<Uuid> = items.iter().map(|item| item.tag_id).collect();
    sqlx::query_as(
        r#"insert into "tag_asset" ("assetId", "tagId")
select * from unnest($1::uuid[], $2::uuid[])
on conflict do nothing
returning *"#,
    )
    .bind(asset_ids)
    .bind(tag_ids)
    .fetch_all(db)
    .await
}

pub async fn delete_asset_ids(
    db: impl PgExecutor<'_>,
    tag_ids: &[Uuid],
    asset_ids: &[Uuid],
) -> Result<Vec<TagAssetRow>, sqlx::Error> {
    if tag_ids.is_empty() || asset_ids.is_empty() {
        return Ok(Vec::new());
    }
    sqlx::query_as(
        r#"delete from "tag_asset" where "tagId" = any($1::uuid[]) and "assetId" = any($2::uuid[]) returning *"#,
    )
    .bind(tag_ids)
    .bind(asset_ids)
    .fetch_all(db)
    .await
}

pub async fn replace_asset_tags(
    pool: &PgPool,
    asset_id: Uuid,
    tag_ids: &[Uuid],
) -> Result<Vec<TagAssetRow>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query(r#"delete from "tag_asset" where "assetId" = $1"#)
        .bind(asset_id)
        .execute(&mut *tx)
        .await?;
    let rows = if tag_ids.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as(
            r#"insert into "tag_asset" ("tagId", "assetId")
select "tagId", $2 from unnest($1::uuid[]) as "tagId"
on conflict do nothing
returning *"#,
        )
        .bind(tag_ids)
        .bind(asset_id)
        .fetch_all(&mut *tx)
        .await?
    };
    tx.commit().await?;
    Ok(rows)
}

pub async fn delete_empty_tags(db: impl PgExecutor<'_>) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        r#"delete from "tag"
where not exists (
  select from "tag_closure"
  inner join "tag_asset" on "tag_closure"."id_descendant" = "tag_asset"."tagId"
  where "tag"."id" = "tag_closure"."id_ancestor"
)"#,
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected())
}

pub async fn get_for_update_tags(
    db: impl PgExecutor<'_>,
    asset_id: Uuid,
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(
        r#"select coalesce(array(
  select "tag"."value"
  from "tag"
  inner join "tag_asset" on "tag"."id" = "tag_asset"."tagId"
  where "asset"."id" = "tag_asset"."assetId"
), '{}') as "tags"
from "asset"
where "asset"."id" = $1"#,
    )
    .bind(asset_id)
    .fetch_one(db)
    .await
}

pub async fn upsert_exif_tags(
    db: impl PgExecutor<'_>,
    asset_id: Uuid,
    tags: &[String],
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"insert into "asset_exif" ("assetId", "tags", "lockedProperties")
values ($1, $2, $3)
on conflict ("assetId") do update
set
  "tags" = "excluded"."tags",
  "lockedProperties" = nullif(array(select distinct unnest("asset_exif"."lockedProperties" || $3)), '{}')"#,
    )
    .bind(asset_id)
    .bind(tags)
    .bind(["tags"].as_slice())
    .execute(db)
    .await?;
    Ok(())
}
