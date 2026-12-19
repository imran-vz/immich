use crate::adapter::Req;
use immich_core::error::ApiResult;
use immich_openapi::{
    CreateSessionRequest, DeleteSessionParams, LockSessionParams, SessionCreateResponseDto,
    SessionResponseDto, UpdateSessionRequest,
};
use immich_services::{Auth, Ctx, session};

pub async fn delete_all_sessions(ctx: &Ctx, auth: Auth, _req: &mut Req) -> ApiResult<()> {
    session::delete_all(ctx, &auth).await
}

pub async fn get_sessions(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
) -> ApiResult<Vec<SessionResponseDto>> {
    session::get_all(ctx, &auth).await
}

pub async fn create_session(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: CreateSessionRequest,
) -> ApiResult<SessionCreateResponseDto> {
    session::create(ctx, &auth, input.body).await
}

pub async fn delete_session(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: DeleteSessionParams,
) -> ApiResult<()> {
    session::delete(ctx, &auth, input.id).await
}

pub async fn update_session(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UpdateSessionRequest,
) -> ApiResult<SessionResponseDto> {
    session::update(ctx, &auth, input.params.id, input.body).await
}

pub async fn lock_session(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: LockSessionParams,
) -> ApiResult<()> {
    session::lock(ctx, &auth, input.id).await
}
