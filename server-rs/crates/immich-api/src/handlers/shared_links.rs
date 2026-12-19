use crate::adapter::Req;
use http::HeaderValue;
use immich_core::error::ApiResult;
use immich_openapi::{
    AddSharedLinkAssetsRequest, CreateSharedLinkRequest, GetAllSharedLinksParams,
    GetMySharedLinkParams, GetSharedLinkByIdParams, RemoveSharedLinkAssetsRequest,
    RemoveSharedLinkParams, SharedLinkLoginRequest, UpdateSharedLinkRequest,
};
use immich_services::shared_link::{self, AssetIdsResponseDto, SharedLinkResponseDto};
use immich_services::{Auth, Ctx};

pub async fn get_all_shared_links(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetAllSharedLinksParams,
) -> ApiResult<Vec<SharedLinkResponseDto>> {
    shared_link::get_all(ctx, &auth, input.id, input.album_id).await
}

pub async fn create_shared_link(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: CreateSharedLinkRequest,
) -> ApiResult<SharedLinkResponseDto> {
    shared_link::create(ctx, &auth, &input.body).await
}

pub async fn shared_link_login(
    ctx: &Ctx,
    auth: Auth,
    req: &mut Req,
    input: SharedLinkLoginRequest,
) -> ApiResult<SharedLinkResponseDto> {
    let is_secure = req.login_details().is_secure;
    let login = shared_link::login(ctx, &auth, &input.body, &req.headers, is_secure).await?;
    if let Ok(cookie) = HeaderValue::from_str(&login.cookie) {
        req.append_cookie(cookie);
    }
    Ok(login.shared_link)
}

pub async fn get_my_shared_link(
    ctx: &Ctx,
    auth: Auth,
    req: &mut Req,
    _input: GetMySharedLinkParams,
) -> ApiResult<SharedLinkResponseDto> {
    shared_link::get_mine(ctx, &auth, &req.headers).await
}

pub async fn remove_shared_link(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: RemoveSharedLinkParams,
) -> ApiResult<()> {
    shared_link::remove(ctx, &auth, input.id).await
}

pub async fn get_shared_link_by_id(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetSharedLinkByIdParams,
) -> ApiResult<SharedLinkResponseDto> {
    shared_link::get(ctx, &auth, input.id).await
}

pub async fn update_shared_link(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UpdateSharedLinkRequest,
) -> ApiResult<SharedLinkResponseDto> {
    shared_link::update(ctx, &auth, input.params.id, &input.body).await
}

pub async fn remove_shared_link_assets(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: RemoveSharedLinkAssetsRequest,
) -> ApiResult<Vec<AssetIdsResponseDto>> {
    shared_link::remove_assets(ctx, &auth, input.params.id, &input.body).await
}

pub async fn add_shared_link_assets(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: AddSharedLinkAssetsRequest,
) -> ApiResult<Vec<AssetIdsResponseDto>> {
    shared_link::add_assets(ctx, &auth, input.params.id, &input.body).await
}
