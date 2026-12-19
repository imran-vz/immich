use crate::adapter::Req;
use axum::response::Response;
use immich_core::error::ApiResult;
use immich_openapi::{
    CreatePersonRequest, DeletePeopleRequest, DeletePersonRequest, GetAllPeopleParams,
    GetPersonParams, GetPersonStatisticsParams, GetPersonThumbnailParams, GetUsersForPeopleParams,
    MergePeopleRequest, MergePersonLegacyRequest, ReassignFacesRequest,
    RemoveUsersFromPeopleRequest, UpdatePeopleRequest, UpdatePersonRequest,
    UpsertPeopleUsersRequest,
};
use immich_services::person::mapper::PersonUsersResponseItem;
use immich_services::person::{
    BulkIdResponseDto, PeopleResponseDto, PersonResponseDto, PersonStatisticsResponseDto,
};
use immich_services::{Auth, Ctx};

pub async fn delete_people(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: DeletePeopleRequest,
) -> ApiResult<()> {
    immich_services::person::delete_all(ctx, &auth, input.body).await
}

pub async fn get_all_people(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetAllPeopleParams,
) -> ApiResult<PeopleResponseDto> {
    immich_services::person::get_all(ctx, &auth, input).await
}

pub async fn create_person(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: CreatePersonRequest,
) -> ApiResult<PersonResponseDto> {
    immich_services::person::create(ctx, &auth, input.body).await
}

pub async fn update_people(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UpdatePeopleRequest,
) -> ApiResult<Vec<BulkIdResponseDto>> {
    immich_services::person::update_all(ctx, &auth, input.body).await
}

pub async fn merge_people(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: MergePeopleRequest,
) -> ApiResult<Vec<BulkIdResponseDto>> {
    immich_services::person::merge::merge_people(ctx, &auth, &input.body.ids).await
}

pub async fn remove_users_from_people(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: RemoveUsersFromPeopleRequest,
) -> ApiResult<()> {
    immich_services::person::sharing::remove_users_from_people(ctx, &auth, input.body).await
}

pub async fn get_users_for_people(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetUsersForPeopleParams,
) -> ApiResult<Vec<PersonUsersResponseItem>> {
    immich_services::person::sharing::get_users_for_people(ctx, &auth, input).await
}

pub async fn upsert_people_users(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UpsertPeopleUsersRequest,
) -> ApiResult<()> {
    immich_services::person::sharing::upsert_people_users(ctx, &auth, input.body).await
}

pub async fn delete_person(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: DeletePersonRequest,
) -> ApiResult<()> {
    immich_services::person::delete(ctx, &auth, input.params.id, input.body.user_id).await
}

pub async fn get_person(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetPersonParams,
) -> ApiResult<PersonResponseDto> {
    immich_services::person::get_by_id(ctx, &auth, input.id).await
}

pub async fn update_person(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UpdatePersonRequest,
) -> ApiResult<PersonResponseDto> {
    immich_services::person::update(ctx, &auth, input.params.id, input.body).await
}

pub async fn merge_person_legacy(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: MergePersonLegacyRequest,
) -> ApiResult<Vec<BulkIdResponseDto>> {
    let ids: Vec<_> = std::iter::once(input.params.id)
        .chain(input.body.ids)
        .collect();
    immich_services::person::merge::merge_people(ctx, &auth, &ids).await
}

pub async fn reassign_faces(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: ReassignFacesRequest,
) -> ApiResult<Vec<PersonResponseDto>> {
    immich_services::face::reassign_faces(ctx, &auth, input.params.id, &input.body.data).await
}

pub async fn get_person_statistics(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetPersonStatisticsParams,
) -> ApiResult<PersonStatisticsResponseDto> {
    immich_services::person::get_statistics(ctx, &auth, input.id).await
}

pub async fn get_person_thumbnail(
    ctx: &Ctx,
    auth: Auth,
    req: &mut Req,
    input: GetPersonThumbnailParams,
) -> ApiResult<Response> {
    let request = immich_services::file_response::FileRequest {
        method: &req.method,
        headers: &req.headers,
    };
    immich_services::asset_media::serve::person_thumbnail(ctx, &auth, request, input.id).await
}
