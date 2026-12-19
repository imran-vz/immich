use crate::adapter::Req;
use immich_core::error::ApiResult;
use immich_openapi::{RestoreAssetsRequest, TrashResponseDto};
use immich_services::{Auth, Ctx, trash};

pub async fn empty_trash(ctx: &Ctx, auth: Auth, _req: &mut Req) -> ApiResult<TrashResponseDto> {
    trash::empty(ctx, &auth).await
}

pub async fn restore_trash(ctx: &Ctx, auth: Auth, _req: &mut Req) -> ApiResult<TrashResponseDto> {
    trash::restore(ctx, &auth).await
}

pub async fn restore_assets(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: RestoreAssetsRequest,
) -> ApiResult<TrashResponseDto> {
    trash::restore_assets(ctx, &auth, &input.body).await
}
