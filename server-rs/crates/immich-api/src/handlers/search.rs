use crate::adapter::Req;
use immich_core::error::ApiResult;
use immich_openapi::{
    GetSearchSuggestionsParams, SearchAssetStatisticsRequest, SearchAssetsRequest,
    SearchLargeAssetsParams, SearchPersonParams, SearchPlacesParams, SearchRandomRequest,
    SearchSmartRequest, SearchStatisticsResponseDto,
};
use immich_services::asset::mapper::{AssetResponseDto, PersonResponseDto};
use immich_services::search::{
    self, PlacesResponseDto, SearchExploreResponseDto, SearchResponseDto,
};
use immich_services::{Auth, Ctx};

pub async fn get_assets_by_city(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
) -> ApiResult<Vec<AssetResponseDto>> {
    search::get_assets_by_city(ctx, &auth).await
}

pub async fn get_explore_data(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
) -> ApiResult<Vec<SearchExploreResponseDto>> {
    search::get_explore_data(ctx, &auth).await
}

pub async fn search_large_assets(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: SearchLargeAssetsParams,
) -> ApiResult<Vec<AssetResponseDto>> {
    search::search_large_assets(ctx, &auth, &input).await
}

pub async fn search_assets(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: SearchAssetsRequest,
) -> ApiResult<SearchResponseDto> {
    search::search_metadata(ctx, &auth, &input.body).await
}

pub async fn search_person(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: SearchPersonParams,
) -> ApiResult<Vec<PersonResponseDto>> {
    search::search_person(ctx, &auth, &input).await
}

pub async fn search_places(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: SearchPlacesParams,
) -> ApiResult<Vec<PlacesResponseDto>> {
    search::search_places(ctx, &input).await
}

pub async fn search_random(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: SearchRandomRequest,
) -> ApiResult<Vec<AssetResponseDto>> {
    search::search_random(ctx, &auth, &input.body).await
}

pub async fn search_smart(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: SearchSmartRequest,
) -> ApiResult<SearchResponseDto> {
    search::search_smart(ctx, &auth, &input.body).await
}

pub async fn search_asset_statistics(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: SearchAssetStatisticsRequest,
) -> ApiResult<SearchStatisticsResponseDto> {
    search::search_statistics(ctx, &auth, &input.body).await
}

pub async fn get_search_suggestions(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetSearchSuggestionsParams,
) -> ApiResult<Vec<Option<String>>> {
    search::get_search_suggestions(ctx, &auth, &input).await
}
