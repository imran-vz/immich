use crate::adapter::Req;
use http::StatusCode;
use immich_core::error::ApiResult;
use immich_openapi::{
    AcceptClusterGroupRequestParams, ClusterGroupRegeneratePeopleParams,
    CreateClusterGroupRequestRequest, DeleteClusterGroupRequestParams,
    GetClusterGroupRequestsForGroupParams, GetClusterGroupUsersParams, LeaveClusterGroupParams,
};
use immich_services::asset::mapper::UserResponseDto;
use immich_services::cluster_group::ClusterGroupRequestResponseDto;
use immich_services::{Auth, Ctx};

pub async fn get_cluster_group_requests(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
) -> ApiResult<Vec<ClusterGroupRequestResponseDto>> {
    immich_services::cluster_group::get_requests(ctx, &auth).await
}

pub async fn delete_cluster_group_request(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: DeleteClusterGroupRequestParams,
) -> ApiResult<()> {
    immich_services::cluster_group::delete_request(ctx, &auth, input.id).await
}

pub async fn accept_cluster_group_request(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: AcceptClusterGroupRequestParams,
) -> ApiResult<()> {
    immich_services::cluster_group::accept_request(ctx, &auth, input.id).await
}

pub async fn leave_cluster_group(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: LeaveClusterGroupParams,
) -> ApiResult<()> {
    immich_services::cluster_group::leave(ctx, &auth, input.id).await
}

pub async fn cluster_group_regenerate_people(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: ClusterGroupRegeneratePeopleParams,
) -> ApiResult<()> {
    immich_services::cluster_group::regenerate_people(ctx, &auth, input.id).await
}

pub async fn get_cluster_group_requests_for_group(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetClusterGroupRequestsForGroupParams,
) -> ApiResult<Vec<ClusterGroupRequestResponseDto>> {
    immich_services::cluster_group::get_requests_for_group(ctx, &auth, input.id).await
}

pub async fn create_cluster_group_request(
    ctx: &Ctx,
    auth: Auth,
    req: &mut Req,
    input: CreateClusterGroupRequestRequest,
) -> ApiResult<ClusterGroupRequestResponseDto> {
    let (duplicate, value) = immich_services::cluster_group::create_request(
        ctx,
        &auth,
        input.params.id,
        input.body.user_id,
    )
    .await?;
    req.set_status(if duplicate {
        StatusCode::OK
    } else {
        StatusCode::CREATED
    });
    Ok(value)
}

pub async fn get_cluster_group_users(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetClusterGroupUsersParams,
) -> ApiResult<Vec<UserResponseDto>> {
    immich_services::cluster_group::get_users(ctx, &auth, input.id).await
}
