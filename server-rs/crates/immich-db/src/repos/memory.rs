use std::collections::HashSet;

use chrono::{DateTime, Duration, Utc};
use serde::Deserialize;
use serde_json::Value;
use sqlx::types::Json;
use sqlx::{AssertSqlSafe, PgConnection, PgExecutor, Postgres, QueryBuilder};
use uuid::Uuid;

use super::fragments::{self, FILE_TYPE_PREVIEW, VISIBILITY_TIMELINE};
use super::stack::AssetJson;

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct MemoryRow {
    pub id: Uuid,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[sqlx(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
    #[sqlx(rename = "deletedAt")]
    pub deleted_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "ownerId")]
    pub owner_id: Uuid,
    #[sqlx(rename = "type")]
    pub memory_type: String,
    pub data: Json<Value>,
    #[sqlx(rename = "isSaved")]
    pub is_saved: bool,
    #[sqlx(rename = "memoryAt")]
    pub memory_at: DateTime<Utc>,
    #[sqlx(rename = "seenAt")]
    pub seen_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "showAt")]
    pub show_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "hideAt")]
    pub hide_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "updateId")]
    pub update_id: Uuid,
    pub assets: Json<Vec<AssetJson>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MemoryOrder {
    Asc,
    #[default]
    Desc,
    Random,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct MemorySearch {
    pub id: Option<Uuid>,
    pub memory_type: Option<String>,
    pub for_date: Option<DateTime<Utc>>,
    pub is_trashed: Option<bool>,
    pub is_saved: Option<bool>,
    pub is_upcoming: Option<bool>,
    pub now: DateTime<Utc>,
    pub size: Option<i64>,
    pub page: Option<i64>,
    pub order: Option<MemoryOrder>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NewMemory {
    pub owner_id: Uuid,
    pub memory_type: String,
    pub data: Value,
    pub is_saved: Option<bool>,
    pub memory_at: DateTime<Utc>,
    pub show_at: Option<DateTime<Utc>>,
    pub hide_at: Option<DateTime<Utc>>,
    pub seen_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct MemoryUpdate {
    pub is_saved: Option<bool>,
    pub memory_at: Option<DateTime<Utc>>,
    pub seen_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct YearMonthDay {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct DayOfYearRow {
    pub year: i32,
    pub assets: Json<Vec<DayOfYearAsset>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DayOfYearAsset {
    pub id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct BirthdayPersonRow {
    #[sqlx(rename = "personGroupId")]
    pub person_group_id: Uuid,
    pub name: String,
    #[sqlx(rename = "birthYear")]
    pub birth_year: i32,
    #[sqlx(rename = "birthMonth")]
    pub birth_month: i32,
    #[sqlx(rename = "birthDay")]
    pub birth_day: i32,
}

const MEMORY_ASSETS: &str = r#"select
          "asset".*
        from
          "asset"
          inner join "memory_asset" on "asset"."id" = "memory_asset"."assetId"
        where
          "memory_asset"."memoriesId" = "memory"."id"
          and "asset"."visibility" = 'timeline'
          and "asset"."deletedAt" is null"#;

fn search_assets() -> String {
    fragments::json_array_from(
        &format!(
            r#"{MEMORY_ASSETS}
          and not exists (
            select
              1 as "one"
            from
              "asset_face"
              inner join "person" on "person"."personGroupId" = "asset_face"."personGroupId"
              and "person"."ownerId" = "asset"."ownerId"
            where
              "asset_face"."assetId" = "asset"."id"
              and "person"."isHidden" = true
          )
        order by
          "asset"."fileCreatedAt" asc"#
        ),
        "assets",
    )
}

fn by_id_assets() -> String {
    fragments::json_array_from(
        &format!(
            r#"{MEMORY_ASSETS}
        order by
          "asset"."fileCreatedAt" asc"#
        ),
        "assets",
    )
}

fn push_search_filters(builder: &mut QueryBuilder<Postgres>, owner_id: Uuid, dto: &MemorySearch) {
    builder.push("\nwhere\n  true");
    if let Some(is_saved) = dto.is_saved {
        builder.push(r#" and "isSaved" = "#).push_bind(is_saved);
    }
    if let Some(memory_type) = &dto.memory_type {
        builder
            .push(r#" and "type" = "#)
            .push_bind(memory_type.clone());
    }
    if let Some(for_date) = dto.for_date {
        builder
            .push(r#" and ("showAt" is null or "showAt" <= "#)
            .push_bind(for_date)
            .push(r#") and ("hideAt" is null or "hideAt" >= "#)
            .push_bind(for_date)
            .push(")");
    }
    match dto.is_upcoming {
        Some(true) => {
            builder.push(r#" and "showAt" > "#).push_bind(dto.now);
        }
        Some(false) => {
            builder
                .push(r#" and ("showAt" is null or "showAt" <= "#)
                .push_bind(dto.now)
                .push(")");
        }
        None => {}
    }
    if dto.is_trashed == Some(true) {
        builder.push(r#" and "deletedAt" is not null"#);
    } else {
        builder.push(r#" and "deletedAt" is null"#);
    }
    builder.push(r#" and "ownerId" = "#).push_bind(owner_id);
    if let Some(id) = dto.id {
        builder.push(r#" and "id" = "#).push_bind(id);
    }
}

pub async fn statistics(
    executor: impl PgExecutor<'_>,
    owner_id: Uuid,
    dto: &MemorySearch,
) -> Result<i64, sqlx::Error> {
    let filters = MemorySearch {
        id: None,
        ..dto.clone()
    };
    let mut builder = QueryBuilder::new(r#"select count(*) as "total" from "memory""#);
    push_search_filters(&mut builder, owner_id, &filters);
    let (total,): (i64,) = builder.build_query_as().fetch_one(executor).await?;
    Ok(total)
}

pub async fn search(
    executor: impl PgExecutor<'_>,
    owner_id: Uuid,
    dto: &MemorySearch,
) -> Result<Vec<MemoryRow>, sqlx::Error> {
    let mut builder = QueryBuilder::new(format!(
        "select\n  {},\n  \"memory\".*\nfrom\n  \"memory\"",
        search_assets()
    ));
    push_search_filters(&mut builder, owner_id, dto);
    match dto.order.unwrap_or_default() {
        MemoryOrder::Random => {
            builder.push("\norder by\n  RANDOM()");
        }
        MemoryOrder::Asc => {
            builder.push("\norder by\n  \"showAt\" asc nulls last,\n  \"memoryAt\" asc");
        }
        MemoryOrder::Desc => {
            builder.push("\norder by\n  \"showAt\" desc nulls last,\n  \"memoryAt\" desc");
        }
    }
    if let Some(size) = dto.size {
        builder.push("\nlimit ").push_bind(size);
        if let Some(page) = dto.page {
            builder
                .push("\noffset ")
                .push_bind(page.saturating_sub(1).saturating_mul(size));
        }
    }
    builder
        .build_query_as::<MemoryRow>()
        .fetch_all(executor)
        .await
}

pub async fn get(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<MemoryRow>, sqlx::Error> {
    let sql = format!(
        "select\n  \"memory\".*,\n  {}\nfrom\n  \"memory\"\nwhere\n  \"id\" = $1\n  and \"deletedAt\" is null",
        by_id_assets()
    );
    sqlx::query_as::<_, MemoryRow>(AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(executor)
        .await
}

pub async fn create(
    connection: &mut PgConnection,
    memory: &NewMemory,
    asset_ids: &[Uuid],
) -> Result<Uuid, sqlx::Error> {
    let (id,): (Uuid,) = sqlx::query_as(
        r#"insert into "memory" ("ownerId", "type", "data", "isSaved", "memoryAt", "showAt", "hideAt", "seenAt")
values ($1, $2, $3, coalesce($4, false), $5, $6, $7, $8)
returning "id""#,
    )
    .bind(memory.owner_id)
    .bind(&memory.memory_type)
    .bind(Json(&memory.data))
    .bind(memory.is_saved)
    .bind(memory.memory_at)
    .bind(memory.show_at)
    .bind(memory.hide_at)
    .bind(memory.seen_at)
    .fetch_one(&mut *connection)
    .await?;
    add_asset_ids(&mut *connection, id, asset_ids).await?;
    Ok(id)
}

pub async fn update(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    update: &MemoryUpdate,
) -> Result<(), sqlx::Error> {
    let mut builder = QueryBuilder::new(r#"update "memory" set "id" = "id""#);
    if let Some(is_saved) = update.is_saved {
        builder.push(r#", "isSaved" = "#).push_bind(is_saved);
    }
    if let Some(memory_at) = update.memory_at {
        builder.push(r#", "memoryAt" = "#).push_bind(memory_at);
    }
    if let Some(seen_at) = update.seen_at {
        builder.push(r#", "seenAt" = "#).push_bind(seen_at);
    }
    if let Some(updated_at) = update.updated_at {
        builder.push(r#", "updatedAt" = "#).push_bind(updated_at);
    }
    builder.push(r#" where "id" = "#).push_bind(id);
    builder.build().execute(executor).await?;
    Ok(())
}

pub async fn delete(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(r#"delete from "memory" where "id" = $1"#)
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn get_asset_ids(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    asset_ids: &[Uuid],
) -> Result<HashSet<Uuid>, sqlx::Error> {
    if asset_ids.is_empty() {
        return Ok(HashSet::new());
    }
    let rows: Vec<Uuid> = sqlx::query_scalar(
        r#"select "assetId" from "memory_asset" where "memoriesId" = $1 and "assetId" = any ($2::uuid[])"#,
    )
    .bind(id)
    .bind(asset_ids)
    .fetch_all(executor)
    .await?;
    Ok(rows.into_iter().collect())
}

pub async fn add_asset_ids(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    asset_ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    if asset_ids.is_empty() {
        return Ok(());
    }
    sqlx::query(
        r#"insert into "memory_asset" ("memoriesId", "assetId") select $1, unnest($2::uuid[])"#,
    )
    .bind(id)
    .bind(asset_ids)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn remove_asset_ids(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    asset_ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    if asset_ids.is_empty() {
        return Ok(());
    }
    sqlx::query(
        r#"delete from "memory_asset" where "memoriesId" = $1 and "assetId" = any ($2::uuid[])"#,
    )
    .bind(id)
    .bind(asset_ids)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn cleanup(
    connection: &mut PgConnection,
    now: DateTime<Utc>,
) -> Result<u64, sqlx::Error> {
    sqlx::query(
        r#"delete from "memory_asset" using "asset" where "memory_asset"."assetId" = "asset"."id" and "asset"."visibility" != $1::asset_visibility_enum"#,
    )
    .bind(VISIBILITY_TIMELINE)
    .execute(&mut *connection)
    .await?;
    let result =
        sqlx::query(r#"delete from "memory" where "createdAt" < $1 and "isSaved" = false"#)
            .bind(now - Duration::days(30))
            .execute(&mut *connection)
            .await?;
    Ok(result.rows_affected())
}

pub async fn get_by_day_of_year(
    executor: impl PgExecutor<'_>,
    owner_ids: &[Uuid],
    date: YearMonthDay,
) -> Result<Vec<DayOfYearRow>, sqlx::Error> {
    sqlx::query_as(
        r#"with
  "res" as (
    with
      "today" as (
        select
          make_date(year::int, $1::int, $2::int) as "date"
        from
          generate_series(
            (
              select
                date_part(
                  'year',
                  min(("localDateTime" at time zone 'UTC')::date)
                )::int
              from
                asset
            ),
            $3
          ) as "year"
      )
    select
      "a".*
    from
      "today"
      inner join lateral (
        select
          "asset"."id",
          "asset"."localDateTime"
        from
          "asset"
          inner join "asset_job_status" on "asset"."id" = "asset_job_status"."assetId"
        where
          (asset."localDateTime" at time zone 'UTC')::date = today.date
          and "asset"."ownerId" = any ($4::uuid[])
          and "asset"."visibility" = $5::asset_visibility_enum
          and exists (
            select
            from
              "asset_file"
            where
              "assetId" = "asset"."id"
              and "asset_file"."type" = $6
          )
          and "asset"."deletedAt" is null
        order by
          (asset."localDateTime" at time zone 'UTC')::date desc
        limit
          $7
      ) as "a" on true
  )
select
  date_part(
    'year',
    ("localDateTime" at time zone 'UTC')::date
  )::int as "year",
  json_agg("res") as "assets"
from
  "res"
group by
  ("localDateTime" at time zone 'UTC')::date
order by
  ("localDateTime" at time zone 'UTC')::date desc"#,
    )
    .bind(i32::try_from(date.month).unwrap_or_default())
    .bind(i32::try_from(date.day).unwrap_or_default())
    .bind(date.year - 1)
    .bind(owner_ids)
    .bind(VISIBILITY_TIMELINE)
    .bind(FILE_TYPE_PREVIEW)
    .bind(20_i64)
    .fetch_all(executor)
    .await
}

pub async fn for_birthday_memories(
    executor: impl PgExecutor<'_>,
    owner_id: Uuid,
    date: YearMonthDay,
    is_leap_day_birthday: bool,
) -> Result<Vec<BirthdayPersonRow>, sqlx::Error> {
    let leap = if is_leap_day_birthday {
        r#"
    or (
      date_part('month', person."birthDate")::int = 2
      and date_part('day', person."birthDate")::int = 29
    )"#
    } else {
        ""
    };
    let sql = format!(
        r#"select
  "person"."personGroupId",
  "person"."name",
  date_part('year', person."birthDate")::int as "birthYear",
  date_part('month', person."birthDate")::int as "birthMonth",
  date_part('day', person."birthDate")::int as "birthDay"
from
  "person"
where
  "person"."ownerId" = $1
  and "person"."isHidden" = false
  and "person"."name" != ''
  and "person"."birthDate" is not null
  and (
    (
      date_part('month', person."birthDate")::int = $2
      and date_part('day', person."birthDate")::int = $3
    ){leap}
  )
  and date_part('year', person."birthDate")::int < $4"#
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(owner_id)
        .bind(i32::try_from(date.month).unwrap_or_default())
        .bind(i32::try_from(date.day).unwrap_or_default())
        .bind(date.year)
        .fetch_all(executor)
        .await
}

const PERSON_ASSETS: &str = r#"from
  "asset"
where
  "asset"."ownerId" = $1
  and "asset"."visibility" = 'timeline'
  and "asset"."deletedAt" is null
  and exists (
    select
    from
      "asset_face"
    where
      "asset_face"."assetId" = "asset"."id"
      and "asset_face"."personGroupId" = $2
      and "asset_face"."deletedAt" is null
      and "asset_face"."isVisible" is true
  )
  and exists (
    select
    from
      "asset_file"
    where
      "asset_file"."assetId" = "asset"."id"
      and "asset_file"."type" = 'preview'
  )"#;

pub async fn get_person_birthday_years(
    executor: impl PgExecutor<'_>,
    owner_id: Uuid,
    person_group_id: Uuid,
    birth_date: YearMonthDay,
    until: YearMonthDay,
) -> Result<Vec<i32>, sqlx::Error> {
    let sql = format!(
        r#"select distinct
  date_part(
    'year',
    (asset."localDateTime" at time zone 'UTC')::date
  )::int as "year"
{PERSON_ASSETS}
  and date_part(
    'month',
    (asset."localDateTime" at time zone 'UTC')::date
  )::int = $3
  and date_part(
    'day',
    (asset."localDateTime" at time zone 'UTC')::date
  )::int = $4
  and (asset."localDateTime" at time zone 'UTC')::date >= make_date($5::int, $6::int, $7::int)
  and (asset."localDateTime" at time zone 'UTC')::date < make_date($8::int, $9::int, $10::int)
order by
  year desc"#
    );
    sqlx::query_scalar(AssertSqlSafe(sql))
        .bind(owner_id)
        .bind(person_group_id)
        .bind(i32::try_from(birth_date.month).unwrap_or_default())
        .bind(i32::try_from(birth_date.day).unwrap_or_default())
        .bind(birth_date.year)
        .bind(i32::try_from(birth_date.month).unwrap_or_default())
        .bind(i32::try_from(birth_date.day).unwrap_or_default())
        .bind(until.year)
        .bind(i32::try_from(until.month).unwrap_or_default())
        .bind(i32::try_from(until.day).unwrap_or_default())
        .fetch_all(executor)
        .await
}

pub async fn get_person_assets_by_date(
    executor: impl PgExecutor<'_>,
    owner_id: Uuid,
    person_group_id: Uuid,
    date: YearMonthDay,
    limit: i64,
) -> Result<Vec<Uuid>, sqlx::Error> {
    let sql = format!(
        r#"select
  "asset"."id"
{PERSON_ASSETS}
  and (asset."localDateTime" at time zone 'UTC')::date = make_date($3::int, $4::int, $5::int)
order by
  "asset"."localDateTime" desc
limit
  $6"#
    );
    sqlx::query_scalar(AssertSqlSafe(sql))
        .bind(owner_id)
        .bind(person_group_id)
        .bind(date.year)
        .bind(i32::try_from(date.month).unwrap_or_default())
        .bind(i32::try_from(date.day).unwrap_or_default())
        .bind(limit)
        .fetch_all(executor)
        .await
}
