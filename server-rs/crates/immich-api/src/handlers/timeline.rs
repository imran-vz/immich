use crate::adapter::Req;
use immich_core::error::ApiResult;
use immich_openapi::{GetTimeBucketParams, GetTimeBucketsParams, TimeBucketsResponseDto};
use immich_services::timeline::TimeBucketAssetsResponse;
use immich_services::{Auth, Ctx, timeline};

pub async fn get_time_bucket(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetTimeBucketParams,
) -> ApiResult<TimeBucketAssetsResponse> {
    timeline::get_time_bucket(ctx, &auth, input).await
}

pub async fn get_time_buckets(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetTimeBucketsParams,
) -> ApiResult<Vec<TimeBucketsResponseDto>> {
    timeline::get_time_buckets(ctx, &auth, input).await
}
