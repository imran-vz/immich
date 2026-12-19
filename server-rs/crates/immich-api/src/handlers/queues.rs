use crate::adapter::Req;
use immich_core::error::ApiResult;
use immich_openapi::{
    EmptyQueueRequest, GetQueueJobsParams, GetQueueParams, QueueJobResponseDto, QueueResponseDto,
    UpdateQueueRequest,
};
use immich_services::jobs::queues;
use immich_services::{Auth, Ctx};

pub async fn get_queues(ctx: &Ctx, auth: Auth, _req: &mut Req) -> ApiResult<Vec<QueueResponseDto>> {
    queues::get_all(ctx, &auth).await
}

pub async fn get_queue(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetQueueParams,
) -> ApiResult<QueueResponseDto> {
    queues::get(ctx, &auth, input.name).await
}

pub async fn update_queue(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UpdateQueueRequest,
) -> ApiResult<QueueResponseDto> {
    queues::update(ctx, &auth, input.params.name, input.body).await
}

pub async fn empty_queue(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: EmptyQueueRequest,
) -> ApiResult<()> {
    queues::empty_queue(ctx, &auth, input.params.name, input.body).await
}

pub async fn get_queue_jobs(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetQueueJobsParams,
) -> ApiResult<Vec<QueueJobResponseDto>> {
    queues::search_jobs(ctx, &auth, input.name, input.status).await
}
