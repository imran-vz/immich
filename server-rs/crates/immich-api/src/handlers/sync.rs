use crate::adapter::Req;
use axum::response::Response;
use immich_core::error::ApiResult;
use immich_openapi::{DeleteSyncAckRequest, GetSyncStreamRequest, SendSyncAckRequest};
use immich_services::sync::{self, SyncAckItem};
use immich_services::{Auth, Ctx};

pub async fn delete_sync_ack(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: DeleteSyncAckRequest,
) -> ApiResult<()> {
    sync::delete_acks(ctx, &auth, input.body).await
}

pub async fn get_sync_ack(ctx: &Ctx, auth: Auth, _req: &mut Req) -> ApiResult<Vec<SyncAckItem>> {
    sync::get_acks(ctx, &auth).await
}

pub async fn send_sync_ack(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: SendSyncAckRequest,
) -> ApiResult<()> {
    sync::set_acks(ctx, &auth, input.body).await
}

pub async fn get_sync_stream(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetSyncStreamRequest,
) -> ApiResult<Response> {
    sync::get_sync_stream(ctx, &auth, input.body).await
}
