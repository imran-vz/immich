use crate::adapter::Req;
use immich_core::error::ApiResult;
use immich_openapi::{
    AdminOnboardingUpdateDto, ReverseGeocodingStateResponseDto, UpdateAdminOnboardingRequest,
    VersionCheckStateResponseDto,
};
use immich_services::{Auth, Ctx, system_metadata};

pub async fn get_admin_onboarding(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
) -> ApiResult<AdminOnboardingUpdateDto> {
    system_metadata::get_admin_onboarding(ctx).await
}

pub async fn update_admin_onboarding(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: UpdateAdminOnboardingRequest,
) -> ApiResult<()> {
    system_metadata::update_admin_onboarding(ctx, input.body).await
}

pub async fn get_reverse_geocoding_state(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
) -> ApiResult<ReverseGeocodingStateResponseDto> {
    system_metadata::get_reverse_geocoding_state(ctx).await
}

pub async fn get_version_check_state(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
) -> ApiResult<VersionCheckStateResponseDto> {
    system_metadata::get_version_check_state(ctx).await
}
