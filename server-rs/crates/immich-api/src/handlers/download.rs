use crate::adapter::Req;
use axum::response::Response;
use immich_core::error::ApiResult;
use immich_openapi::{DownloadArchiveRequest, DownloadResponseDto, GetDownloadInfoRequest};
use immich_services::{Auth, Ctx, download};

pub async fn download_archive(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: DownloadArchiveRequest,
) -> ApiResult<Response> {
    download::download_archive(ctx, &auth, input.body).await
}

pub async fn get_download_info(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetDownloadInfoRequest,
) -> ApiResult<DownloadResponseDto> {
    download::get_download_info(ctx, &auth, input.body).await
}
