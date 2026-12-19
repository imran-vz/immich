use std::collections::HashSet;

use chrono::{DateTime, Datelike, Duration, NaiveDate, SecondsFormat, TimeDelta, Utc};
use futures::future::join_all;
use immich_core::enums::{DatabaseLock, SystemMetadataKey};
use immich_core::{ApiError, ApiResult};
use immich_db::repos::memory::{
    self as repo, MemoryOrder, MemoryRow, MemorySearch, MemoryUpdate, NewMemory, YearMonthDay,
};
use immich_db::repos::user::{self as user_repo, UserListFilter};
use immich_openapi::{
    BulkIdErrorReason, BulkIdResponseDto, BulkIdsDto, JsDate, MemoriesStatisticsParams,
    MemoryCreateDto, MemorySearchOrder, MemoryStatisticsResponseDto, MemoryType, MemoryUpdateDto,
    Permission, SearchMemoriesParams,
};
use rand::seq::SliceRandom;
use serde::Serialize;
use serde_json::{Map, Value, json};
use uuid::Uuid;

use crate::access::{check_access, require_access};
use crate::asset::mapper::{AssetResponseDto, MapAssetOptions};
use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::resource::{self, ResourceEvent, paths};
use crate::stack::map_asset_json;
use crate::system_metadata;

const LOG_CONTEXT: &str = "MemoryService";
const DAYS: i64 = 3;
const DAYS_UNTIL_BIRTHDAY: i64 = 3;
const BIRTHDAY_MEMORY_ASSETS_PER_YEAR: usize = 5;
const MEMORY_ASSET_LIMIT: usize = 25;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MemoryResponseDto {
    pub id: Uuid,
    #[serde(rename = "createdAt")]
    pub created_at: JsDate,
    #[serde(rename = "updatedAt")]
    pub updated_at: JsDate,
    #[serde(rename = "deletedAt", skip_serializing_if = "Option::is_none")]
    pub deleted_at: Option<JsDate>,
    #[serde(rename = "memoryAt")]
    pub memory_at: JsDate,
    #[serde(rename = "seenAt", skip_serializing_if = "Option::is_none")]
    pub seen_at: Option<JsDate>,
    #[serde(rename = "showAt", skip_serializing_if = "Option::is_none")]
    pub show_at: Option<JsDate>,
    #[serde(rename = "hideAt", skip_serializing_if = "Option::is_none")]
    pub hide_at: Option<JsDate>,
    #[serde(rename = "ownerId")]
    pub owner_id: Uuid,
    #[serde(rename = "type")]
    pub memory_type: String,
    pub data: Value,
    #[serde(rename = "isSaved")]
    pub is_saved: bool,
    pub assets: Vec<AssetResponseDto>,
}

pub fn map_memory(entity: &MemoryRow, auth: &Auth) -> MemoryResponseDto {
    let options = MapAssetOptions::for_auth(auth);
    MemoryResponseDto {
        id: entity.id,
        created_at: JsDate::from_utc(entity.created_at),
        updated_at: JsDate::from_utc(entity.updated_at),
        deleted_at: entity.deleted_at.map(JsDate::from_utc),
        memory_at: JsDate::from_utc(entity.memory_at),
        seen_at: entity.seen_at.map(JsDate::from_utc),
        show_at: entity.show_at.map(JsDate::from_utc),
        hide_at: entity.hide_at.map(JsDate::from_utc),
        owner_id: entity.owner_id,
        memory_type: entity.memory_type.clone(),
        data: entity.data.0.clone(),
        is_saved: entity.is_saved,
        assets: entity
            .assets
            .0
            .iter()
            .map(|asset| map_asset_json(asset, &options))
            .collect(),
    }
}

fn local_now_as_utc() -> DateTime<Utc> {
    chrono::Local::now().naive_local().and_utc()
}

fn parse_for(value: Option<&str>) -> Option<DateTime<Utc>> {
    value
        .and_then(|text| NaiveDate::parse_from_str(text, "%Y-%m-%d").ok())
        .and_then(|date| date.and_hms_opt(0, 0, 0))
        .map(|date| date.and_utc())
}

fn to_order(order: Option<MemorySearchOrder>) -> Option<MemoryOrder> {
    order.map(|order| match order {
        MemorySearchOrder::Asc => MemoryOrder::Asc,
        MemorySearchOrder::Desc => MemoryOrder::Desc,
        MemorySearchOrder::Random => MemoryOrder::Random,
    })
}

pub fn search_from_params(dto: &SearchMemoriesParams) -> MemorySearch {
    MemorySearch {
        id: dto.id,
        memory_type: dto.r#type.map(|value| value.as_str().to_owned()),
        for_date: parse_for(dto.r#for.as_deref()),
        is_trashed: dto.is_trashed,
        is_saved: dto.is_saved,
        is_upcoming: dto.is_upcoming,
        now: local_now_as_utc(),
        size: dto.size,
        page: dto.page,
        order: to_order(dto.order),
    }
}

pub fn statistics_from_params(dto: &MemoriesStatisticsParams) -> MemorySearch {
    MemorySearch {
        id: dto.id,
        memory_type: dto.r#type.map(|value| value.as_str().to_owned()),
        for_date: parse_for(dto.r#for.as_deref()),
        is_trashed: dto.is_trashed,
        is_saved: dto.is_saved,
        is_upcoming: dto.is_upcoming,
        now: local_now_as_utc(),
        size: dto.size,
        page: dto.page,
        order: to_order(dto.order),
    }
}

fn send_memory_change(ctx: &Ctx, auth: &Auth, id: Uuid) {
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user_id()],
            changed: vec![paths::memory(id)],
            deleted: Vec::new(),
        },
    );
}

async fn get_or_throw(ctx: &Ctx, id: Uuid) -> ApiResult<MemoryRow> {
    repo::get(&ctx.db.api, id)
        .await?
        .ok_or_else(|| ApiError::internal(anyhow::anyhow!("no result")))
}

async fn find_or_fail(ctx: &Ctx, id: Uuid) -> ApiResult<MemoryRow> {
    repo::get(&ctx.db.api, id)
        .await?
        .ok_or_else(|| ApiError::bad_request("Memory not found"))
}

pub async fn search(
    ctx: &Ctx,
    auth: &Auth,
    dto: &SearchMemoriesParams,
) -> ApiResult<Vec<MemoryResponseDto>> {
    let memories = repo::search(&ctx.db.api, auth.user_id(), &search_from_params(dto)).await?;
    Ok(memories
        .iter()
        .filter(|memory| !memory.assets.0.is_empty())
        .map(|memory| map_memory(memory, auth))
        .collect())
}

pub async fn statistics(
    ctx: &Ctx,
    auth: &Auth,
    dto: &MemoriesStatisticsParams,
) -> ApiResult<MemoryStatisticsResponseDto> {
    let total = repo::statistics(&ctx.db.api, auth.user_id(), &statistics_from_params(dto)).await?;
    Ok(MemoryStatisticsResponseDto { total })
}

pub async fn get(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<MemoryResponseDto> {
    require_access(ctx, auth, Permission::MemoryRead, &[id]).await?;
    let memory = find_or_fail(ctx, id).await?;
    Ok(map_memory(&memory, auth))
}

pub async fn create(ctx: &Ctx, auth: &Auth, dto: &MemoryCreateDto) -> ApiResult<MemoryResponseDto> {
    let asset_ids = dto.asset_ids.clone().unwrap_or_default();
    let allowed = check_access(ctx, auth, Permission::AssetUpdate, &asset_ids).await?;
    let allowed: Vec<Uuid> = asset_ids
        .iter()
        .copied()
        .filter(|id| allowed.contains(id))
        .collect::<UniqueIds>()
        .0;
    let memory = NewMemory {
        owner_id: auth.user_id(),
        memory_type: dto.r#type.as_str().to_owned(),
        data: serde_json::to_value(&dto.data).map_err(ApiError::internal)?,
        is_saved: dto.is_saved,
        memory_at: dto.memory_at.0,
        show_at: dto.show_at.map(|date| date.0),
        hide_at: dto.hide_at.map(|date| date.0),
        seen_at: dto.seen_at.map(|date| date.0),
    };
    let id = create_memory(ctx, &memory, &allowed).await?;
    let created = get_or_throw(ctx, id).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user_id()],
            changed: vec![paths::memories()],
            deleted: Vec::new(),
        },
    );
    Ok(map_memory(&created, auth))
}

pub async fn update(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    dto: &MemoryUpdateDto,
) -> ApiResult<MemoryResponseDto> {
    require_access(ctx, auth, Permission::MemoryUpdate, &[id]).await?;
    repo::update(
        &ctx.db.api,
        id,
        &MemoryUpdate {
            is_saved: dto.is_saved,
            memory_at: dto.memory_at.map(|date| date.0),
            seen_at: dto.seen_at.map(|date| date.0),
            updated_at: None,
        },
    )
    .await?;
    let memory = get_or_throw(ctx, id).await?;
    send_memory_change(ctx, auth, id);
    Ok(map_memory(&memory, auth))
}

pub async fn remove(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<()> {
    require_access(ctx, auth, Permission::MemoryDelete, &[id]).await?;
    repo::delete(&ctx.db.api, id).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user_id()],
            changed: Vec::new(),
            deleted: vec![paths::memory(id)],
        },
    );
    Ok(())
}

fn bulk_result(id: Uuid, error: Option<BulkIdErrorReason>) -> BulkIdResponseDto {
    BulkIdResponseDto {
        id,
        success: error.is_none(),
        error,
        error_message: None,
    }
}

fn successful_ids(results: &[BulkIdResponseDto]) -> Vec<Uuid> {
    results
        .iter()
        .filter(|result| result.success)
        .map(|result| result.id)
        .collect()
}

async fn touch(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<()> {
    repo::update(
        &ctx.db.api,
        id,
        &MemoryUpdate {
            updated_at: Some(Utc::now()),
            ..MemoryUpdate::default()
        },
    )
    .await?;
    get_or_throw(ctx, id).await?;
    send_memory_change(ctx, auth, id);
    Ok(())
}

pub async fn add_assets(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    dto: &BulkIdsDto,
) -> ApiResult<Vec<BulkIdResponseDto>> {
    require_access(ctx, auth, Permission::MemoryRead, &[id]).await?;

    let mut existing = repo::get_asset_ids(&ctx.db.api, id, &dto.ids).await?;
    let not_present: Vec<Uuid> = dto
        .ids
        .iter()
        .copied()
        .filter(|asset_id| !existing.contains(asset_id))
        .collect();
    let allowed = check_access(ctx, auth, Permission::AssetUpdate, &not_present).await?;

    let mut results = Vec::with_capacity(dto.ids.len());
    for asset_id in &dto.ids {
        if existing.contains(asset_id) {
            results.push(bulk_result(*asset_id, Some(BulkIdErrorReason::Duplicate)));
            continue;
        }
        if !allowed.contains(asset_id) {
            results.push(bulk_result(
                *asset_id,
                Some(BulkIdErrorReason::NoPermission),
            ));
            continue;
        }
        existing.insert(*asset_id);
        results.push(bulk_result(*asset_id, None));
    }

    let added = successful_ids(&results);
    if !added.is_empty() {
        repo::add_asset_ids(&ctx.db.api, id, &added).await?;
        touch(ctx, auth, id).await?;
    }

    Ok(results)
}

pub async fn remove_assets(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    dto: &BulkIdsDto,
) -> ApiResult<Vec<BulkIdResponseDto>> {
    require_access(ctx, auth, Permission::MemoryUpdate, &[id]).await?;

    let can_always_remove = check_access(ctx, auth, Permission::MemoryDelete, &[id]).await?;
    let mut existing = repo::get_asset_ids(&ctx.db.api, id, &dto.ids).await?;
    let allowed = if can_always_remove.contains(&id) {
        existing.clone()
    } else {
        let existing_ids: Vec<Uuid> = existing.iter().copied().collect();
        check_access(ctx, auth, Permission::AssetShare, &existing_ids).await?
    };

    let mut results = Vec::with_capacity(dto.ids.len());
    for asset_id in &dto.ids {
        if !existing.contains(asset_id) {
            results.push(bulk_result(*asset_id, Some(BulkIdErrorReason::NotFound)));
            continue;
        }
        if !allowed.contains(asset_id) {
            results.push(bulk_result(
                *asset_id,
                Some(BulkIdErrorReason::NoPermission),
            ));
            continue;
        }
        existing.remove(asset_id);
        results.push(bulk_result(*asset_id, None));
    }

    let removed = successful_ids(&results);
    if !removed.is_empty() {
        repo::remove_asset_ids(&ctx.db.api, id, &removed).await?;
        touch(ctx, auth, id).await?;
    }

    Ok(results)
}

struct UniqueIds(Vec<Uuid>);

impl FromIterator<Uuid> for UniqueIds {
    fn from_iter<I: IntoIterator<Item = Uuid>>(iter: I) -> Self {
        let mut seen = HashSet::new();
        Self(iter.into_iter().filter(|id| seen.insert(*id)).collect())
    }
}

async fn create_memory(ctx: &Ctx, memory: &NewMemory, asset_ids: &[Uuid]) -> ApiResult<Uuid> {
    let mut tx = ctx.db.begin().await?;
    let id = repo::create(&mut tx, memory, asset_ids).await?;
    tx.commit().await?;
    Ok(id)
}

fn start_of_day(date: DateTime<Utc>) -> DateTime<Utc> {
    date.date_naive()
        .and_hms_opt(0, 0, 0)
        .map_or(date, |naive| naive.and_utc())
}

fn end_of_day(date: DateTime<Utc>) -> DateTime<Utc> {
    start_of_day(date) + TimeDelta::days(1) - TimeDelta::milliseconds(1)
}

fn to_iso(date: DateTime<Utc>) -> String {
    date.to_rfc3339_opts(SecondsFormat::Millis, true)
}

fn ymd(date: DateTime<Utc>) -> YearMonthDay {
    YearMonthDay {
        year: date.year(),
        month: date.month(),
        day: date.day(),
    }
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub fn is_leap_day_observed(date: YearMonthDay) -> bool {
    date.month == 2 && date.day == 28 && !is_leap_year(date.year)
}

fn with_year(date: DateTime<Utc>, year: i32) -> DateTime<Utc> {
    date.with_year(year).unwrap_or_else(|| {
        let first = date.with_day(1).and_then(|first| first.with_year(year));
        first.map_or(date, |first| {
            first + TimeDelta::days(i64::from(date.day()) - 1)
        })
    })
}

fn parse_iso(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|date| date.with_timezone(&Utc))
}

pub async fn memory_generate(ctx: &Ctx) -> ApiResult<()> {
    memory_generate_at(ctx, Utc::now()).await
}

pub async fn memory_generate_at(ctx: &Ctx, now: DateTime<Utc>) -> ApiResult<()> {
    let users = user_repo::get_list(
        &ctx.db.jobs,
        &UserListFilter {
            with_deleted: false,
            ..UserListFilter::default()
        },
    )
    .await?;
    let owner_ids: Vec<Uuid> = users.iter().map(|user| user.id).collect();

    ctx.db
        .with_lock(DatabaseLock::MemoryCreation, || async {
            let state = system_metadata::get_value(ctx, SystemMetadataKey::MemoriesState).await?;
            let start = start_of_day(now) - Duration::days(DAYS);
            let last_on_this_day = state
                .as_ref()
                .and_then(|state| state.get("lastOnThisDayDate"))
                .and_then(Value::as_str)
                .and_then(parse_iso)
                .unwrap_or(start);

            for offset in 0..=DAYS * 2 {
                let target = start + Duration::days(offset);
                if last_on_this_day >= target {
                    continue;
                }

                tracing::info!(target: LOG_CONTEXT, "Creating memories for {}", to_iso(target));
                let results = join_all(owner_ids.iter().map(|owner_id| async move {
                    let (on_this_day, birthday) = futures::join!(
                        create_on_this_day_memories(ctx, *owner_id, target),
                        create_birthday_memories(ctx, *owner_id, target)
                    );
                    on_this_day.and(birthday)
                }))
                .await;
                if let Some(Err(error)) = results.into_iter().find(Result::is_err) {
                    tracing::error!(
                        target: LOG_CONTEXT,
                        "Failed to create memories for {}: {error}",
                        to_iso(target)
                    );
                }

                let mut next = match &state {
                    Some(Value::Object(map)) => map.clone(),
                    _ => Map::new(),
                };
                next.insert("lastOnThisDayDate".to_owned(), json!(to_iso(target)));
                system_metadata::set_value(
                    ctx,
                    SystemMetadataKey::MemoriesState,
                    &Value::Object(next),
                )
                .await?;
            }
            Ok::<(), ApiError>(())
        })
        .await
}

async fn create_on_this_day_memories(
    ctx: &Ctx,
    owner_id: Uuid,
    target: DateTime<Utc>,
) -> ApiResult<()> {
    let show_at = start_of_day(target);
    let hide_at = end_of_day(target);
    let memories = repo::get_by_day_of_year(&ctx.db.jobs, &[owner_id], ymd(target)).await?;
    let creates = memories.iter().map(|row| {
        let asset_ids = row
            .assets
            .0
            .iter()
            .map(|asset| asset.id)
            .collect::<UniqueIds>()
            .0;
        let memory = NewMemory {
            owner_id,
            memory_type: MemoryType::OnThisDay.as_str().to_owned(),
            data: json!({ "year": row.year }),
            is_saved: None,
            memory_at: with_year(target, row.year),
            show_at: Some(show_at),
            hide_at: Some(hide_at),
            seen_at: None,
        };
        async move { create_memory(ctx, &memory, &asset_ids).await }
    });
    join_all(creates)
        .await
        .into_iter()
        .collect::<ApiResult<Vec<_>>>()?;
    Ok(())
}

async fn create_birthday_memories(
    ctx: &Ctx,
    owner_id: Uuid,
    target: DateTime<Utc>,
) -> ApiResult<()> {
    let date = ymd(target);
    let people =
        repo::for_birthday_memories(&ctx.db.jobs, owner_id, date, is_leap_day_observed(date))
            .await?;
    if people.is_empty() {
        return Ok(());
    }

    let show_at = start_of_day(target - Duration::days(DAYS_UNTIL_BIRTHDAY));
    let hide_at = end_of_day(target);

    let creates = people.iter().map(|person| async move {
        let birth_date = YearMonthDay {
            year: person.birth_year,
            month: u32::try_from(person.birth_month).unwrap_or_default(),
            day: u32::try_from(person.birth_day).unwrap_or_default(),
        };
        let assets =
            get_birthday_assets(ctx, owner_id, person.person_group_id, birth_date, date).await?;
        if assets.is_empty() {
            return Ok(());
        }
        let memory = NewMemory {
            owner_id,
            memory_type: MemoryType::Birthday.as_str().to_owned(),
            data: json!({
                "personId": person.person_group_id,
                "personName": person.name,
                "year": birth_date.year,
            }),
            is_saved: None,
            memory_at: start_of_day(target),
            show_at: Some(show_at),
            hide_at: Some(hide_at),
            seen_at: None,
        };
        let asset_ids = assets.into_iter().collect::<UniqueIds>().0;
        create_memory(ctx, &memory, &asset_ids).await.map(|_| ())
    });
    join_all(creates)
        .await
        .into_iter()
        .collect::<ApiResult<Vec<_>>>()?;
    Ok(())
}

async fn get_birthday_assets(
    ctx: &Ctx,
    owner_id: Uuid,
    person_group_id: Uuid,
    birth_date: YearMonthDay,
    until: YearMonthDay,
) -> ApiResult<Vec<Uuid>> {
    let years =
        repo::get_person_birthday_years(&ctx.db.jobs, owner_id, person_group_id, birth_date, until)
            .await?;
    if years.is_empty() {
        return Ok(Vec::new());
    }

    let mut birthday_years = years.clone();
    let mut assets_per_year = BIRTHDAY_MEMORY_ASSETS_PER_YEAR.min(MEMORY_ASSET_LIMIT / years.len());

    if years.len() > MEMORY_ASSET_LIMIT {
        birthday_years.shuffle(&mut rand::rng());
        birthday_years.truncate(MEMORY_ASSET_LIMIT);
        birthday_years.sort_by(|a, b| b.cmp(a));
        assets_per_year = 1;
    }

    let limit = i64::try_from(assets_per_year).unwrap_or(i64::MAX);
    let assets = join_all(birthday_years.iter().map(|year| {
        repo::get_person_assets_by_date(
            &ctx.db.jobs,
            owner_id,
            person_group_id,
            YearMonthDay {
                year: *year,
                ..birth_date
            },
            limit,
        )
    }))
    .await;

    let mut flattened = Vec::new();
    for ids in assets {
        flattened.extend(ids?);
    }
    Ok(flattened)
}

pub async fn memory_cleanup(ctx: &Ctx) -> ApiResult<()> {
    let mut connection = ctx.db.jobs.acquire().await?;
    repo::cleanup(&mut connection, Utc::now()).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(text: &str) -> DateTime<Utc> {
        parse_iso(text).expect("valid test fixture")
    }

    #[test]
    fn day_bounds_match_luxon() {
        let target = date("2026-12-19T13:45:00.123Z");
        assert_eq!(to_iso(start_of_day(target)), "2026-12-19T00:00:00.000Z");
        assert_eq!(to_iso(end_of_day(target)), "2026-12-19T23:59:59.999Z");
    }

    #[test]
    fn leap_day_observed() {
        assert!(is_leap_day_observed(YearMonthDay {
            year: 2025,
            month: 2,
            day: 28
        }));
        assert!(!is_leap_day_observed(YearMonthDay {
            year: 2024,
            month: 2,
            day: 28
        }));
        assert!(!is_leap_day_observed(YearMonthDay {
            year: 2025,
            month: 3,
            day: 1
        }));
    }

    #[test]
    fn with_year_overflows_like_luxon() {
        assert_eq!(
            to_iso(with_year(date("2024-02-29T00:00:00Z"), 2023)),
            "2023-03-01T00:00:00.000Z"
        );
        assert_eq!(
            to_iso(with_year(date("2026-12-19T00:00:00Z"), 2020)),
            "2020-12-19T00:00:00.000Z"
        );
    }

    #[test]
    fn parses_for_as_utc_midnight() {
        assert_eq!(
            parse_for(Some("2024-01-01")).map(to_iso),
            Some("2024-01-01T00:00:00.000Z".to_owned())
        );
        assert_eq!(parse_for(None), None);
    }

    #[test]
    fn unique_ids_keep_first_occurrence() {
        let a = Uuid::from_u128(1);
        let b = Uuid::from_u128(2);
        assert_eq!([a, b, a].into_iter().collect::<UniqueIds>().0, vec![a, b]);
    }
}
