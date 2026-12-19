use crate::adapter::Req;
use immich_core::error::ApiResult;
use immich_openapi::{
    CreateStackRequest, DeleteStackParams, DeleteStacksRequest, GetStackParams,
    RemoveAssetFromStackParams, SearchStacksParams, UpdateStackRequest,
};
use immich_services::stack::{self, StackResponseDto};
use immich_services::{Auth, Ctx};

pub async fn delete_stacks(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: DeleteStacksRequest,
) -> ApiResult<()> {
    stack::delete_all(ctx, &auth, &input.body).await
}

pub async fn search_stacks(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: SearchStacksParams,
) -> ApiResult<Vec<StackResponseDto>> {
    stack::search(ctx, &auth, input.primary_asset_id).await
}

pub async fn create_stack(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: CreateStackRequest,
) -> ApiResult<StackResponseDto> {
    stack::create(ctx, &auth, &input.body).await
}

pub async fn delete_stack(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: DeleteStackParams,
) -> ApiResult<()> {
    stack::delete(ctx, &auth, input.id).await
}

pub async fn get_stack(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetStackParams,
) -> ApiResult<StackResponseDto> {
    stack::get(ctx, &auth, input.id).await
}

pub async fn update_stack(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UpdateStackRequest,
) -> ApiResult<StackResponseDto> {
    stack::update(ctx, &auth, input.params.id, &input.body).await
}

pub async fn remove_asset_from_stack(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: RemoveAssetFromStackParams,
) -> ApiResult<()> {
    stack::remove_asset(ctx, &auth, input.id, input.asset_id).await
}
