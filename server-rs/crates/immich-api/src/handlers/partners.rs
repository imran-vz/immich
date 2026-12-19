use crate::adapter::Req;
use immich_core::error::ApiResult;
use immich_openapi::{
    CreatePartnerRequest, GetPartnersParams, PartnerResponseDto, RemovePartnerParams,
    UpdatePartnerRequest,
};
use immich_services::{Auth, Ctx, partner};

pub async fn get_partners(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetPartnersParams,
) -> ApiResult<Vec<PartnerResponseDto>> {
    partner::search(ctx, &auth, input.direction).await
}

pub async fn create_partner(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: CreatePartnerRequest,
) -> ApiResult<PartnerResponseDto> {
    partner::create(ctx, &auth, input.body).await
}

pub async fn remove_partner(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: RemovePartnerParams,
) -> ApiResult<()> {
    partner::remove(ctx, &auth, input.id).await
}

pub async fn update_partner(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UpdatePartnerRequest,
) -> ApiResult<PartnerResponseDto> {
    partner::update(ctx, &auth, input.params.id, input.body).await
}
