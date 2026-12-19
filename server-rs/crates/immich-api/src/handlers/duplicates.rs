use crate::adapter::Req;
use immich_core::error::ApiResult;
use immich_openapi::{
    BulkIdResponseDto, DeleteDuplicateParams, DeleteDuplicatesRequest, ResolveDuplicatesRequest,
};
use immich_services::duplicate::{self, DuplicateResponseDto};
use immich_services::{Auth, Ctx};

pub async fn delete_duplicates(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: DeleteDuplicatesRequest,
) -> ApiResult<()> {
    duplicate::delete_all(ctx, &auth, &input.body).await
}

pub async fn get_asset_duplicates(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
) -> ApiResult<Vec<DuplicateResponseDto>> {
    duplicate::get_duplicates(ctx, &auth).await
}

pub async fn resolve_duplicates(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: ResolveDuplicatesRequest,
) -> ApiResult<Vec<BulkIdResponseDto>> {
    duplicate::resolve(ctx, &auth, &input.body).await
}

pub async fn delete_duplicate(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: DeleteDuplicateParams,
) -> ApiResult<()> {
    duplicate::delete(ctx, &auth, input.id).await
}
