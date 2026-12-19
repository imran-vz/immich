use crate::adapter::Req;
use immich_core::error::ApiResult;
use immich_openapi::{
    CreateFaceRequest, DeleteFaceRequest, GetFacesParams, ReassignFacesByIdRequest,
};
use immich_services::face::AssetFaceResponseDto;
use immich_services::person::PersonResponseDto;
use immich_services::{Auth, Ctx};

pub async fn get_faces(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetFacesParams,
) -> ApiResult<Vec<AssetFaceResponseDto>> {
    immich_services::face::get_faces_by_id(ctx, &auth, input.id).await
}

pub async fn create_face(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: CreateFaceRequest,
) -> ApiResult<()> {
    immich_services::face::create_face(ctx, &auth, input.body).await
}

pub async fn delete_face(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: DeleteFaceRequest,
) -> ApiResult<()> {
    immich_services::face::delete_face(ctx, &auth, input.params.id, input.body.force).await
}

pub async fn reassign_faces_by_id(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: ReassignFacesByIdRequest,
) -> ApiResult<PersonResponseDto> {
    immich_services::face::reassign_faces_by_id(ctx, &auth, input.params.id, input.body.id).await
}
