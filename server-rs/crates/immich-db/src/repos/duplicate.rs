use chrono::{DateTime, Utc};
use immich_core::enums::VectorIndex;
use sqlx::types::Json;
use sqlx::{AssertSqlSafe, PgExecutor, PgPool};
use uuid::Uuid;

use super::smart_search::probes;
use super::stack::AssetJson;

pub const DUPLICATE_SEARCH_LIMIT: i64 = 64;

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct DuplicateGroupRow {
    #[sqlx(rename = "duplicateId")]
    pub duplicate_id: Uuid,
    pub assets: Json<Vec<AssetJson>>,
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct DuplicateSearchRow {
    #[sqlx(rename = "assetId")]
    pub asset_id: Uuid,
    #[sqlx(rename = "duplicateId")]
    pub duplicate_id: Option<Uuid>,
    pub distance: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct SearchDuplicatesAsset {
    pub id: Uuid,
    #[sqlx(rename = "type")]
    pub asset_type: String,
    #[sqlx(rename = "ownerId")]
    pub owner_id: Uuid,
    #[sqlx(rename = "duplicateId")]
    pub duplicate_id: Option<Uuid>,
    #[sqlx(rename = "stackId")]
    pub stack_id: Option<Uuid>,
    pub visibility: String,
    pub embedding: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DuplicateSearch<'a> {
    pub asset_id: Uuid,
    pub embedding: &'a str,
    pub max_distance: f64,
    pub asset_type: &'a str,
    pub user_ids: &'a [Uuid],
}

const GROUP_SELECT: &str = r#"select
      "asset"."duplicateId",
      json_agg(
        "asset2"
        order by
          "asset"."localDateTime" asc
      ) as "assets"
    from
      "asset"
      inner join lateral (
        select
          "asset".*,
          to_json("asset_exif") as "exifInfo",
          (
            select
              coalesce(json_agg(agg), '[]')
            from
              (
                select
                  "tag"."id",
                  "tag"."value",
                  "tag"."createdAt",
                  "tag"."updatedAt",
                  "tag"."color",
                  "tag"."parentId"
                from
                  "tag"
                  inner join "tag_asset" on "tag"."id" = "tag_asset"."tagId"
                where
                  "tag_asset"."assetId" = "asset"."id"
              ) as agg
          ) as "tags"
        from
          "asset_exif"
        where
          "asset_exif"."assetId" = "asset"."id"
      ) as "asset2" on true"#;

pub async fn get_all(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
) -> Result<Vec<DuplicateGroupRow>, sqlx::Error> {
    sqlx::query_as(AssertSqlSafe(format!(
        r#"with
  "duplicates" as (
    {GROUP_SELECT}
    where
      "asset"."visibility" in ('archive', 'timeline')
      and "asset"."ownerId" = $1::uuid
      and "asset"."duplicateId" is not null
      and "asset"."deletedAt" is null
      and "asset"."stackId" is null
    group by
      "asset"."duplicateId"
  )
select
  *
from
  "duplicates"
where
  json_array_length("assets") > $2"#
    )))
    .bind(user_id)
    .bind(1_i32)
    .fetch_all(executor)
    .await
}

pub async fn cleanup_singleton_groups(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"with
  "singletons" as (
    select
      "duplicateId"
    from
      "asset"
    where
      "ownerId" = $1::uuid
      and "duplicateId" is not null
      and "deletedAt" is null
      and "stackId" is null
    group by
      "duplicateId"
    having
      count("id") = $2
  )
update "asset"
set
  "duplicateId" = $3
from
  "singletons"
where
  "asset"."duplicateId" = "singletons"."duplicateId""#,
    )
    .bind(user_id)
    .bind(1_i64)
    .bind(None::<Uuid>)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn get(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    duplicate_id: Uuid,
) -> Result<Option<DuplicateGroupRow>, sqlx::Error> {
    sqlx::query_as(AssertSqlSafe(format!(
        r#"{GROUP_SELECT}
where
  "asset"."visibility" in ('archive', 'timeline')
  and "asset"."ownerId" = $1::uuid
  and "asset"."duplicateId" = $2::uuid
  and "asset"."deletedAt" is null
  and "asset"."stackId" is null
group by
  "asset"."duplicateId""#
    )))
    .bind(user_id)
    .bind(duplicate_id)
    .fetch_optional(executor)
    .await
}

pub async fn delete(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"update "asset" set "duplicateId" = $1 where "ownerId" = $2 and "duplicateId" = $3"#,
    )
    .bind(None::<Uuid>)
    .bind(user_id)
    .bind(id)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn delete_all(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    if ids.is_empty() {
        return Ok(());
    }
    sqlx::query(
        r#"update "asset" set "duplicateId" = $1 where "ownerId" = $2 and "duplicateId" = any($3::uuid[])"#,
    )
    .bind(None::<Uuid>)
    .bind(user_id)
    .bind(ids)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn search(
    pool: &PgPool,
    options: &DuplicateSearch<'_>,
) -> Result<Vec<DuplicateSearchRow>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::raw_sql(AssertSqlSafe(format!(
        "set local vchordrq.probes = {}",
        probes(VectorIndex::Clip)
    )))
    .execute(&mut *tx)
    .await?;
    let rows = sqlx::query_as(
        r#"with
  "cte" as (
    select
      "asset"."id" as "assetId",
      "asset"."duplicateId",
      smart_search.embedding <=> $1::halfvec as "distance"
    from
      "asset"
      inner join "smart_search" on "asset"."id" = "smart_search"."assetId"
    where
      "asset"."visibility" in ('archive', 'timeline')
      and "asset"."ownerId" = any ($2::uuid[])
      and "asset"."deletedAt" is null
      and "asset"."type" = $3
      and "asset"."id" != $4::uuid
      and "asset"."stackId" is null
    order by
      "distance"
    limit
      $5
  )
select
  "assetId",
  "duplicateId",
  "distance"::float8 as "distance"
from
  "cte"
where
  "cte"."distance" <= $6"#,
    )
    .bind(options.embedding)
    .bind(options.user_ids)
    .bind(options.asset_type)
    .bind(options.asset_id)
    .bind(DUPLICATE_SEARCH_LIMIT)
    .bind(options.max_distance)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(rows)
}

pub async fn merge(
    executor: impl PgExecutor<'_>,
    target_id: Option<Uuid>,
    asset_ids: &[Uuid],
    source_ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"update "asset" set "duplicateId" = $1 where ("duplicateId" = any ($2::uuid[]) or "id" = any ($3::uuid[]))"#,
    )
    .bind(target_id)
    .bind(source_ids)
    .bind(asset_ids)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn get_for_search_duplicates_job(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<SearchDuplicatesAsset>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "id",
  "type",
  "ownerId",
  "duplicateId",
  "stackId",
  "visibility"::text as "visibility",
  "smart_search"."embedding"::text as "embedding"
from
  "asset"
  left join "smart_search" on "asset"."id" = "smart_search"."assetId"
where
  "asset"."id" = $1::uuid
limit
  $2"#,
    )
    .bind(id)
    .bind(1_i64)
    .fetch_optional(executor)
    .await
}

pub async fn stream_for_search_duplicates(
    executor: impl PgExecutor<'_>,
    force: bool,
) -> Result<Vec<Uuid>, sqlx::Error> {
    let (join, filter) = if force {
        ("", "")
    } else {
        (
            "\n  inner join \"asset_job_status\" as \"job_status\" on \"job_status\".\"assetId\" = \"asset\".\"id\"",
            "\n  and \"job_status\".\"duplicatesDetectedAt\" is null",
        )
    };
    sqlx::query_scalar(AssertSqlSafe(format!(
        r#"select
  "asset"."id"
from
  "asset"
  inner join "smart_search" on "asset"."id" = "smart_search"."assetId"{join}
where
  "asset"."deletedAt" is null
  and "asset"."visibility" in ('archive', 'timeline'){filter}"#
    )))
    .fetch_all(executor)
    .await
}

pub async fn upsert_duplicates_detected_at(
    executor: impl PgExecutor<'_>,
    asset_ids: &[Uuid],
    detected_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    if asset_ids.is_empty() {
        return Ok(());
    }
    sqlx::query(
        r#"insert into "asset_job_status" ("assetId", "duplicatesDetectedAt")
select "assetId", $2 from unnest($1::uuid[]) as "assetId"
on conflict ("assetId") do update set "duplicatesDetectedAt" = "excluded"."duplicatesDetectedAt""#,
    )
    .bind(asset_ids)
    .bind(detected_at)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn update_all_exif_tags(
    executor: impl PgExecutor<'_>,
    ids: &[Uuid],
    tags: &[String],
) -> Result<(), sqlx::Error> {
    if ids.is_empty() {
        return Ok(());
    }
    sqlx::query(
        r#"update "asset_exif"
set
  "tags" = $1,
  "lockedProperties" = nullif(array(select distinct unnest("asset_exif"."lockedProperties" || $2::varchar[])), '{}')
where
  "assetId" = any ($3::uuid[])"#,
    )
    .bind(tags)
    .bind(vec!["tags".to_owned()])
    .bind(ids)
    .execute(executor)
    .await?;
    Ok(())
}
