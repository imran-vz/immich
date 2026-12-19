use crate::adapter::Req;
use immich_core::error::ApiResult;
use immich_openapi::GetAssetsByOriginalPathParams;
use immich_services::asset::mapper::AssetResponseDto;
use immich_services::{Auth, Ctx, view};

pub async fn get_assets_by_original_path(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetAssetsByOriginalPathParams,
) -> ApiResult<Vec<AssetResponseDto>> {
    view::get_assets_by_original_path(ctx, &auth, &input.path).await
}

pub async fn get_unique_original_paths(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
) -> ApiResult<Vec<String>> {
    view::get_unique_original_paths(ctx, &auth).await
}
