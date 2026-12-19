use crate::adapter::Req;
use immich_core::error::ApiResult;
use immich_openapi::{
    CreateJobRequest, QueueResponseLegacyDto, QueuesResponseLegacyDto, RunQueueCommandLegacyRequest,
};
use immich_services::jobs::queues;
use immich_services::{Auth, Ctx};

pub async fn get_queues_legacy(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
) -> ApiResult<QueuesResponseLegacyDto> {
    queues::get_all_legacy(ctx, &auth).await
}

pub async fn create_job(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: CreateJobRequest,
) -> ApiResult<()> {
    queues::create_manual_job(ctx, input.body).await
}

pub async fn run_queue_command_legacy(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: RunQueueCommandLegacyRequest,
) -> ApiResult<QueueResponseLegacyDto> {
    queues::run_command_legacy(ctx, input.params.name, input.body).await
}
