use crate::adapter::Req;
use http::StatusCode;
use immich_core::error::ApiResult;
use immich_openapi::{
    ActivityStatisticsResponseDto, CreateActivityRequest, DeleteActivityParams,
    GetActivitiesParams, GetActivityStatisticsParams,
};
use immich_services::activity::{self, ActivityResponseDto};
use immich_services::{Auth, Ctx};

pub async fn get_activities(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetActivitiesParams,
) -> ApiResult<Vec<ActivityResponseDto>> {
    activity::get_all(ctx, &auth, input).await
}

pub async fn create_activity(
    ctx: &Ctx,
    auth: Auth,
    req: &mut Req,
    input: CreateActivityRequest,
) -> ApiResult<ActivityResponseDto> {
    let result = activity::create(ctx, &auth, input.body).await?;
    if result.duplicate {
        req.set_status(StatusCode::OK);
    }
    Ok(result.value)
}

pub async fn get_activity_statistics(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetActivityStatisticsParams,
) -> ApiResult<ActivityStatisticsResponseDto> {
    activity::get_statistics(ctx, &auth, input).await
}

pub async fn delete_activity(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: DeleteActivityParams,
) -> ApiResult<()> {
    activity::delete(ctx, &auth, input.id).await
}
