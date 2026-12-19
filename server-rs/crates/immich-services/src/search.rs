mod convert;
mod cursor;

use std::sync::{LazyLock, Mutex, PoisonError};

use immich_core::{ApiError, ApiResult};
use immich_db::repos::asset::{self as asset_repo, AssetWithRelations};
use immich_db::repos::search::{
    self as repo, AssetSearchOptions, ExifField, SearchAssetRow, SearchOptionsV3, SearchScope,
    VisibilityOption,
};
use immich_db::repos::timeline::get_partner_ids;
use immich_openapi::{
    AssetOrder, AssetVisibility, GetSearchSuggestionsParams, JsDate, MetadataSearchDto, Permission,
    RandomSearchDto, SearchLargeAssetsParams, SearchOrderField, SearchPersonParams,
    SearchPlacesParams, SearchStatisticsResponseDto, SearchSuggestionType, SmartSearchDto,
    StatisticsSearchDto,
};
use indexmap::IndexMap;
use serde::Serialize;
use uuid::Uuid;

use crate::access::{require_access, require_elevated_permission};
use crate::asset::mapper::{AssetResponseDto, MapAssetOptions, PersonResponseDto, map_asset};
use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::ml_client::{MlClient, MlConfig};
use crate::system_config::{SystemConfig, get_config};

pub use convert::{FlatSearch, apply_locked_visibility_policy, collect_album_ids, from_checksum};
pub use cursor::{
    decode_metadata_cursor, decode_smart_cursor, encode_metadata_cursor, encode_smart_cursor,
};

const SHARED_LINK_ALBUM_ONLY: &str =
    "Shared link access is only allowed in combination with an albumIds filter";

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SearchAssetResponseDto {
    pub count: usize,
    pub items: Vec<AssetResponseDto>,
    #[serde(rename = "nextPage")]
    pub next_page: Option<String>,
    #[serde(rename = "nextCursor")]
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SearchResponseDto {
    pub assets: SearchAssetResponseDto,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SearchExploreItem {
    pub value: String,
    pub data: AssetResponseDto,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SearchExploreResponseDto {
    #[serde(rename = "fieldName")]
    pub field_name: String,
    pub items: Vec<SearchExploreItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlacesResponseDto {
    pub name: String,
    #[serde(serialize_with = "immich_openapi::js::number")]
    pub latitude: f64,
    #[serde(serialize_with = "immich_openapi::js::number")]
    pub longitude: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub admin1name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub admin2name: Option<String>,
}

const EMBEDDING_CACHE_SIZE: usize = 100;

static EMBEDDING_CACHE: LazyLock<Mutex<IndexMap<String, String>>> =
    LazyLock::new(|| Mutex::new(IndexMap::new()));

fn cached_embedding(key: &str) -> Option<String> {
    let mut cache = EMBEDDING_CACHE
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    let value = cache.shift_remove(key)?;
    cache.insert(key.to_owned(), value.clone());
    Some(value)
}

fn cache_embedding(key: String, value: String) {
    let mut cache = EMBEDDING_CACHE
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    cache.shift_remove(&key);
    cache.insert(key, value);
    while cache.len() > EMBEDDING_CACHE_SIZE {
        cache.shift_remove_index(0);
    }
}

fn map_assets<'a>(
    assets: impl IntoIterator<Item = &'a AssetWithRelations>,
    options: &MapAssetOptions,
) -> Vec<AssetResponseDto> {
    assets
        .into_iter()
        .map(|asset| map_asset(asset, options))
        .collect()
}

fn map_response(
    assets: &[AssetWithRelations],
    auth: &Auth,
    next_page: Option<String>,
    next_cursor: Option<String>,
) -> SearchResponseDto {
    let items = map_assets(assets, &MapAssetOptions::for_auth(auth));
    SearchResponseDto {
        assets: SearchAssetResponseDto {
            count: items.len(),
            items,
            next_page,
            next_cursor,
        },
    }
}

async fn get_user_ids_to_search(
    ctx: &Ctx,
    auth: &Auth,
    visibility: Option<AssetVisibility>,
) -> ApiResult<Vec<Uuid>> {
    if visibility == Some(AssetVisibility::Locked) {
        return Ok(vec![auth.user.id]);
    }
    let mut ids = vec![auth.user.id];
    ids.extend(get_partner_ids(&ctx.db.api, auth.user.id, true).await?);
    Ok(ids)
}

fn default_visibility(
    auth: &Auth,
    visibility: Option<AssetVisibility>,
) -> Option<VisibilityOption> {
    match visibility {
        Some(value) => Some(VisibilityOption::Is(value.as_str())),
        None if auth.has_elevated_permission() => None,
        None => Some(VisibilityOption::NotLocked),
    }
}

fn require_unlocked(auth: &Auth, visibility: Option<AssetVisibility>) -> ApiResult<()> {
    if visibility == Some(AssetVisibility::Locked) {
        require_elevated_permission(auth)?;
    }
    Ok(())
}

pub async fn search_person(
    ctx: &Ctx,
    auth: &Auth,
    dto: &SearchPersonParams,
) -> ApiResult<Vec<PersonResponseDto>> {
    let people = repo::get_people_by_name(
        &ctx.db.api,
        auth.user.id,
        &dto.name,
        dto.with_hidden.unwrap_or(false),
    )
    .await?;
    Ok(people.into_iter().map(convert::map_person).collect())
}

pub async fn search_places(
    ctx: &Ctx,
    dto: &SearchPlacesParams,
) -> ApiResult<Vec<PlacesResponseDto>> {
    let places = repo::search_places(&ctx.db.api, &dto.name).await?;
    Ok(places
        .into_iter()
        .map(|place| PlacesResponseDto {
            name: place.name,
            latitude: place.latitude,
            longitude: place.longitude,
            admin1name: place.admin1_name,
            admin2name: place.admin2_name,
        })
        .collect())
}

pub async fn get_explore_data(ctx: &Ctx, auth: &Auth) -> ApiResult<Vec<SearchExploreResponseDto>> {
    const MAX_FIELDS: i64 = 12;
    const MIN_ASSETS_PER_FIELD: i64 = 5;
    let options = MapAssetOptions::for_auth(auth);

    let cities =
        repo::get_asset_id_by_city(&ctx.db.api, auth.user.id, MIN_ASSETS_PER_FIELD, MAX_FIELDS)
            .await?;
    let city_ids: Vec<Uuid> = cities.iter().map(|row| row.data).collect();
    let city_assets = asset_repo::get_by_ids_with_all_relations_but_stacks(
        &ctx.db.api,
        &city_ids,
        Some(auth.user.id),
    )
    .await?;
    let city_items = city_assets
        .iter()
        .map(|asset| SearchExploreItem {
            value: asset
                .exif()
                .and_then(|exif| exif.city.clone())
                .unwrap_or_default(),
            data: map_asset(asset, &options),
        })
        .collect();

    let recents =
        repo::get_recently_created_asset_ids(&ctx.db.api, auth.user.id, MAX_FIELDS).await?;
    let recent_ids: Vec<Uuid> = recents.iter().map(|row| row.data).collect();
    let recent_assets = asset_repo::get_by_ids_with_all_relations_but_stacks(
        &ctx.db.api,
        &recent_ids,
        Some(auth.user.id),
    )
    .await?;
    let recent_items = recent_assets
        .iter()
        .map(|asset| SearchExploreItem {
            value: JsDate::from_utc(asset.asset.created_at).to_iso_string(),
            data: map_asset(asset, &options),
        })
        .collect();

    Ok(vec![
        SearchExploreResponseDto {
            field_name: "exifInfo.city".to_owned(),
            items: city_items,
        },
        SearchExploreResponseDto {
            field_name: "createdAt".to_owned(),
            items: recent_items,
        },
    ])
}

fn legacy_options(
    flat: &FlatSearch,
    auth: &Auth,
    user_ids: Option<Vec<Uuid>>,
) -> AssetSearchOptions {
    let mut options = flat.to_options();
    options.visibility = default_visibility(auth, flat.visibility);
    options.user_ids = user_ids;
    options.viewing_user_id = Some(auth.user.id);
    options
}

pub async fn search_metadata(
    ctx: &Ctx,
    auth: &Auth,
    dto: &MetadataSearchDto,
) -> ApiResult<SearchResponseDto> {
    if dto.filter.is_some() || dto.order_by.is_some() || dto.cursor.is_some() {
        return search_metadata_v3(ctx, auth, dto).await;
    }
    let flat = FlatSearch::from_dto(dto)?;
    require_unlocked(auth, flat.visibility)?;

    let mut user_ids = None;
    match flat.album_ids.as_ref().filter(|ids| !ids.is_empty()) {
        Some(album_ids) => require_access(ctx, auth, Permission::AlbumRead, album_ids).await?,
        None if auth.shared_link.is_some() => {
            return Err(ApiError::bad_request(SHARED_LINK_ALBUM_ONLY));
        }
        None => user_ids = Some(get_user_ids_to_search(ctx, auth, flat.visibility).await?),
    }

    let page = flat.page.unwrap_or(1);
    let size = flat.size.unwrap_or(250);
    let options = legacy_options(&flat, auth, user_ids);
    let descending = flat.order != Some(AssetOrder::Asc);
    let result = repo::search_metadata(&ctx.db.api, page, size, &options, descending).await?;
    let next_page = result.has_next_page.then(|| (page + 1).to_string());
    Ok(map_response(&result.items, auth, next_page, None))
}

pub async fn search_statistics(
    ctx: &Ctx,
    auth: &Auth,
    dto: &StatisticsSearchDto,
) -> ApiResult<SearchStatisticsResponseDto> {
    if dto.filter.is_some() {
        let (filter, scope) = resolve_search_scope_v3(ctx, auth, dto.filter.as_ref()).await?;
        let options = SearchOptionsV3 {
            filter,
            ..SearchOptionsV3::default()
        };
        let total = repo::search_statistics_v3(&ctx.db.api, &options, &scope).await?;
        return Ok(SearchStatisticsResponseDto { total });
    }
    let mut flat = FlatSearch::from_dto(dto)?;
    flat.description = flat
        .description
        .map(|text| immich_openapi::js::trim(&text).to_owned());
    let user_ids = get_user_ids_to_search(ctx, auth, flat.visibility).await?;
    require_unlocked(auth, flat.visibility)?;
    let options = legacy_options(&flat, auth, Some(user_ids));
    let total = repo::search_statistics(&ctx.db.api, &options).await?;
    Ok(SearchStatisticsResponseDto { total })
}

pub async fn search_random(
    ctx: &Ctx,
    auth: &Auth,
    dto: &RandomSearchDto,
) -> ApiResult<Vec<AssetResponseDto>> {
    let size = dto.size.unwrap_or(250);
    if dto.filter.is_some() {
        let (filter, scope) = resolve_search_scope_v3(ctx, auth, dto.filter.as_ref()).await?;
        let options = SearchOptionsV3 {
            filter,
            with_exif: dto.with_exif.unwrap_or(false),
            with_people: dto.with_people.unwrap_or(false),
            with_stacked: dto.with_stacked,
            ..SearchOptionsV3::default()
        };
        let items = repo::search_random_v3(&ctx.db.api, size, &options, &scope).await?;
        return Ok(map_assets(&items, &MapAssetOptions::for_auth(auth)));
    }
    let flat = FlatSearch::from_dto(dto)?;
    require_unlocked(auth, flat.visibility)?;
    let user_ids = get_user_ids_to_search(ctx, auth, flat.visibility).await?;
    let options = legacy_options(&flat, auth, Some(user_ids));
    let items = repo::search_random(&ctx.db.api, size, &options).await?;
    Ok(map_assets(&items, &MapAssetOptions::for_auth(auth)))
}

pub async fn search_large_assets(
    ctx: &Ctx,
    auth: &Auth,
    dto: &SearchLargeAssetsParams,
) -> ApiResult<Vec<AssetResponseDto>> {
    let flat = FlatSearch::from_dto(dto)?;
    require_unlocked(auth, flat.visibility)?;
    let user_ids = get_user_ids_to_search(ctx, auth, flat.visibility).await?;
    let options = legacy_options(&flat, auth, Some(user_ids));
    let items =
        repo::search_large_assets(&ctx.db.api, dto.size, &options, dto.min_file_size).await?;
    Ok(map_assets(&items, &MapAssetOptions::for_auth(auth)))
}

fn is_smart_search_enabled(config: &SystemConfig) -> bool {
    config.bool("machineLearning.enabled") && config.bool("machineLearning.clip.enabled")
}

async fn smart_search_config(ctx: &Ctx) -> ApiResult<std::sync::Arc<SystemConfig>> {
    let config = get_config(ctx, false).await?;
    if !is_smart_search_enabled(&config) {
        return Err(ApiError::bad_request("Smart search is not enabled"));
    }
    Ok(config)
}

pub async fn search_smart(
    ctx: &Ctx,
    auth: &Auth,
    dto: &SmartSearchDto,
) -> ApiResult<SearchResponseDto> {
    if dto.filter.is_some() || dto.cursor.is_some() {
        return search_smart_v3(ctx, auth, dto).await;
    }
    let flat = FlatSearch::from_dto(dto)?;
    require_unlocked(auth, flat.visibility)?;
    let config = smart_search_config(ctx).await?;
    let user_ids = get_user_ids_to_search(ctx, auth, flat.visibility).await?;
    let embedding = resolve_embedding(ctx, auth, dto, &config).await?;
    let page = flat.page.unwrap_or(1);
    let size = dto.size.unwrap_or(100);
    let options = legacy_options(&flat, auth, Some(user_ids));
    let result = repo::search_smart(&ctx.db.api, page, size, &options, &embedding).await?;
    let next_page = result.has_next_page.then(|| (page + 1).to_string());
    Ok(map_response(&result.items, auth, next_page, None))
}

pub async fn get_assets_by_city(ctx: &Ctx, auth: &Auth) -> ApiResult<Vec<AssetResponseDto>> {
    let user_ids = get_user_ids_to_search(ctx, auth, None).await?;
    let assets = repo::get_assets_by_city(&ctx.db.api, &user_ids).await?;
    Ok(map_assets(&assets, &MapAssetOptions::default()))
}

pub async fn get_search_suggestions(
    ctx: &Ctx,
    auth: &Auth,
    dto: &GetSearchSuggestionsParams,
) -> ApiResult<Vec<Option<String>>> {
    let user_ids = get_user_ids_to_search(ctx, auth, None).await?;
    let text = |value: &Option<String>| value.clone().unwrap_or_default();
    let (field, filters) = match dto.r#type {
        SearchSuggestionType::Country => (ExifField::Country, vec![]),
        SearchSuggestionType::State => (
            ExifField::State,
            vec![(ExifField::Country, text(&dto.country))],
        ),
        SearchSuggestionType::City => (
            ExifField::City,
            vec![
                (ExifField::Country, text(&dto.country)),
                (ExifField::State, text(&dto.state)),
            ],
        ),
        SearchSuggestionType::CameraMake => (
            ExifField::Make,
            vec![
                (ExifField::Model, text(&dto.model)),
                (ExifField::LensModel, text(&dto.lens_model)),
            ],
        ),
        SearchSuggestionType::CameraModel => (
            ExifField::Model,
            vec![
                (ExifField::Make, text(&dto.make)),
                (ExifField::LensModel, text(&dto.lens_model)),
            ],
        ),
        SearchSuggestionType::CameraLensModel => (
            ExifField::LensModel,
            vec![
                (ExifField::Make, text(&dto.make)),
                (ExifField::Model, text(&dto.model)),
            ],
        ),
    };
    let filters: Vec<(ExifField, &str)> = filters
        .iter()
        .map(|(field, value)| (*field, value.as_str()))
        .collect();
    let mut suggestions: Vec<Option<String>> =
        repo::get_exif_field(&ctx.db.api, field, &user_ids, &filters)
            .await?
            .into_iter()
            .map(Some)
            .collect();
    if dto.include_null == Some(true) {
        suggestions.push(None);
    }
    Ok(suggestions)
}

async fn resolve_search_scope_v3(
    ctx: &Ctx,
    auth: &Auth,
    filter: Option<&immich_openapi::SearchFilter>,
) -> ApiResult<(repo::SearchFilter, SearchScope)> {
    let filter = filter.map(convert::search_filter).unwrap_or_default();
    let effective = apply_locked_visibility_policy(auth, filter)?;
    let fully_confined = effective.is_fully_album_confined();
    if auth.shared_link.is_some() && !fully_confined {
        return Err(ApiError::bad_request(SHARED_LINK_ALBUM_ONLY));
    }
    let album_ids = collect_album_ids(&effective);
    let user_ids = if fully_confined {
        vec![auth.user.id]
    } else {
        get_user_ids_to_search(ctx, auth, None).await?
    };
    if !album_ids.is_empty() {
        require_access(ctx, auth, Permission::AlbumRead, &album_ids).await?;
    }
    Ok((
        effective,
        SearchScope {
            user_ids,
            locked_owner_id: auth.user.id,
            viewing_user_id: Some(auth.user.id),
        },
    ))
}

fn order_field(field: SearchOrderField) -> repo::OrderField {
    match field {
        SearchOrderField::FileCreatedAt => repo::OrderField::FileCreatedAt,
        SearchOrderField::LocalDateTime => repo::OrderField::LocalDateTime,
        SearchOrderField::FileSizeInBytes => repo::OrderField::FileSizeInBytes,
        SearchOrderField::Rating => repo::OrderField::Rating,
    }
}

fn rows_to_assets(rows: &[SearchAssetRow]) -> Vec<AssetWithRelations> {
    rows.iter().map(|row| row.asset.clone()).collect()
}

async fn search_metadata_v3(
    ctx: &Ctx,
    auth: &Auth,
    dto: &MetadataSearchDto,
) -> ApiResult<SearchResponseDto> {
    let order = dto.order_by.clone().unwrap_or_default();
    let field = order.field.unwrap_or(SearchOrderField::FileCreatedAt);
    let direction = order.direction.unwrap_or(AssetOrder::Desc);
    let cursor = decode_metadata_cursor(field, direction, dto.cursor.as_deref())?;
    let (filter, scope) = resolve_search_scope_v3(ctx, auth, dto.filter.as_ref()).await?;
    let options = SearchOptionsV3 {
        filter,
        with_exif: dto.with_exif.unwrap_or(false),
        with_people: dto.with_people.unwrap_or(false),
        with_stacked: dto.with_stacked,
        order_field: order_field(field),
        descending: direction == AssetOrder::Desc,
    };
    let take = dto.size.unwrap_or(250);
    let result = repo::search_metadata_v3(&ctx.db.api, take, cursor, &options, &scope).await?;
    let next_cursor = match (result.has_next_page, result.items.last()) {
        (true, Some(last)) => Some(encode_metadata_cursor(field, direction, last)?),
        _ => None,
    };
    Ok(map_response(
        &rows_to_assets(&result.items),
        auth,
        None,
        next_cursor,
    ))
}

async fn search_smart_v3(
    ctx: &Ctx,
    auth: &Auth,
    dto: &SmartSearchDto,
) -> ApiResult<SearchResponseDto> {
    let config = smart_search_config(ctx).await?;
    let cursor = decode_smart_cursor(dto.cursor.as_deref())?;
    let (filter, scope) = resolve_search_scope_v3(ctx, auth, dto.filter.as_ref()).await?;
    let embedding = resolve_embedding(ctx, auth, dto, &config).await?;
    let options = SearchOptionsV3 {
        filter,
        with_exif: dto.with_exif.unwrap_or(false),
        ..SearchOptionsV3::default()
    };
    let take = dto.size.unwrap_or(100);
    let result =
        repo::search_smart_v3(&ctx.db.api, take, cursor, &options, &scope, &embedding).await?;
    let next_cursor = match (result.has_next_page, result.items.last()) {
        (true, Some(last)) => Some(encode_smart_cursor(last.distance.unwrap_or_default())),
        _ => None,
    };
    Ok(map_response(
        &rows_to_assets(&result.items),
        auth,
        None,
        next_cursor,
    ))
}

async fn resolve_embedding(
    ctx: &Ctx,
    auth: &Auth,
    dto: &SmartSearchDto,
    config: &SystemConfig,
) -> ApiResult<String> {
    let query = dto
        .query
        .as_deref()
        .map(immich_openapi::js::trim)
        .unwrap_or_default();
    if !query.is_empty() {
        let model_name = config.str("machineLearning.clip.modelName");
        let language = dto.language.as_deref();
        let key = format!("{model_name}{query}{}", language.unwrap_or("undefined"));
        if let Some(embedding) = cached_embedding(&key) {
            return Ok(embedding);
        }
        let client = MlClient::global();
        client.setup(MlConfig::from_system_config(config));
        let embedding = client.encode_text(query, model_name, language).await?;
        cache_embedding(key, embedding.clone());
        return Ok(embedding);
    }

    if let Some(asset_id) = dto.query_asset_id {
        require_access(ctx, auth, Permission::AssetRead, &[asset_id]).await?;
        return repo::get_embedding(&ctx.db.api, asset_id)
            .await?
            .ok_or_else(|| ApiError::bad_request(format!("Asset {asset_id} has no embedding")));
    }

    Err(ApiError::bad_request(
        "Either `query` or `queryAssetId` must be set",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedding_cache_is_lru() {
        for i in 0..EMBEDDING_CACHE_SIZE + 5 {
            cache_embedding(format!("lru-test-{i}"), format!("[{i}]"));
        }
        assert!(cached_embedding("lru-test-0").is_none());
        assert_eq!(cached_embedding("lru-test-5").as_deref(), Some("[5]"));
        cache_embedding("lru-test-new".to_owned(), "[x]".to_owned());
        assert_eq!(cached_embedding("lru-test-5").as_deref(), Some("[5]"));
        assert!(cached_embedding("lru-test-6").is_none());
    }

    #[test]
    fn places_serialize_like_node() {
        let place = PlacesResponseDto {
            name: "Paris".to_owned(),
            latitude: 48.0,
            longitude: 2.5,
            admin1name: Some("Île-de-France".to_owned()),
            admin2name: None,
        };
        assert_eq!(
            serde_json::to_string(&place).expect("serializable"),
            r#"{"name":"Paris","latitude":48,"longitude":2.5,"admin1name":"Île-de-France"}"#
        );
    }

    #[test]
    fn search_response_key_order() {
        let response = SearchResponseDto {
            assets: SearchAssetResponseDto {
                count: 0,
                items: vec![],
                next_page: Some("2".to_owned()),
                next_cursor: None,
            },
        };
        assert_eq!(
            serde_json::to_string(&response).expect("serializable"),
            r#"{"assets":{"count":0,"items":[],"nextPage":"2","nextCursor":null}}"#
        );
    }
}
