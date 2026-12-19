use crate::adapter::Req;
use axum::response::Response;
use immich_core::error::ApiResult;
use immich_openapi::{
    AssetFileResponseDto, DeleteAssetFileParams, DownloadAssetFileParams, GetAssetFileParams,
    SearchAssetFilesParams,
};
use immich_services::{Auth, Ctx};

pub async fn search_asset_files(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: SearchAssetFilesParams,
) -> ApiResult<Vec<AssetFileResponseDto>> {
    immich_services::asset_file::search(ctx, &auth, &input).await
}

pub async fn delete_asset_file(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: DeleteAssetFileParams,
) -> ApiResult<()> {
    immich_services::asset_file::delete(ctx, &auth, input.id).await
}

pub async fn get_asset_file(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetAssetFileParams,
) -> ApiResult<AssetFileResponseDto> {
    immich_services::asset_file::get(ctx, &auth, input.id).await
}

pub async fn download_asset_file(
    ctx: &Ctx,
    auth: Auth,
    req: &mut Req,
    input: DownloadAssetFileParams,
) -> ApiResult<Response> {
    let request = immich_services::file_response::FileRequest {
        method: &req.method,
        headers: &req.headers,
    };
    immich_services::asset_file::download(ctx, &auth, request, input.id).await
}
