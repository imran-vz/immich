use crate::adapter::Req;
use immich_core::error::ApiResult;
use immich_openapi::{
    ApiKeyCreateResponseDto, ApiKeyResponseDto, CreateApiKeyRequest, DeleteApiKeyParams,
    GetApiKeyParams, RotateApiKeyParams, UpdateApiKeyRequest,
};
use immich_services::{Auth, Ctx, api_key};

pub async fn get_api_keys(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
) -> ApiResult<Vec<ApiKeyResponseDto>> {
    api_key::get_all(ctx, &auth).await
}

pub async fn create_api_key(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: CreateApiKeyRequest,
) -> ApiResult<ApiKeyCreateResponseDto> {
    api_key::create(ctx, &auth, input.body).await
}

pub async fn get_my_api_key(ctx: &Ctx, auth: Auth, _req: &mut Req) -> ApiResult<ApiKeyResponseDto> {
    api_key::get_mine(ctx, &auth).await
}

pub async fn delete_api_key(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: DeleteApiKeyParams,
) -> ApiResult<()> {
    api_key::delete(ctx, &auth, input.id).await
}

pub async fn get_api_key(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetApiKeyParams,
) -> ApiResult<ApiKeyResponseDto> {
    api_key::get_by_id(ctx, &auth, input.id).await
}

pub async fn update_api_key(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UpdateApiKeyRequest,
) -> ApiResult<ApiKeyResponseDto> {
    api_key::update(ctx, &auth, input.params.id, input.body).await
}

pub async fn rotate_api_key(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: RotateApiKeyParams,
) -> ApiResult<ApiKeyCreateResponseDto> {
    api_key::rotate(ctx, &auth, input.id).await
}
