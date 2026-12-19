use crate::adapter::Req;
use axum::body::Body;
use axum::response::Response;
use immich_core::error::ApiResult;
use immich_openapi::{
    CalendarHeatmapResponseDto, CreateProfileImageResponseDto, GetMyCalendarHeatmapParams,
    GetProfileImageParams, GetUserParams, LicenseResponseDto, OnboardingResponseDto,
    SetUserLicenseRequest, SetUserOnboardingRequest, UpdateMyPreferencesRequest,
    UpdateMyUserRequest, UserAdminResponseDto, UserPreferencesResponseDto, UserResponseDto,
};
use immich_services::user::{self, file_response::FileRequest};
use immich_services::{Auth, Ctx};

pub async fn search_users(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
) -> ApiResult<Vec<UserResponseDto>> {
    user::search(ctx, &auth).await
}

pub async fn get_my_user(ctx: &Ctx, auth: Auth, _req: &mut Req) -> ApiResult<UserAdminResponseDto> {
    user::get_me(ctx, &auth).await
}

pub async fn update_my_user(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UpdateMyUserRequest,
) -> ApiResult<UserAdminResponseDto> {
    user::update_me(ctx, &auth, input.body).await
}

pub async fn get_my_calendar_heatmap(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetMyCalendarHeatmapParams,
) -> ApiResult<CalendarHeatmapResponseDto> {
    immich_services::timeline::get_calendar_heatmap(
        ctx,
        auth.user.id,
        input.from.as_deref(),
        input.to.as_deref(),
        input.r#type,
    )
    .await
}

pub async fn delete_user_license(ctx: &Ctx, auth: Auth, _req: &mut Req) -> ApiResult<()> {
    user::delete_license(ctx, &auth).await
}

pub async fn get_user_license(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
) -> ApiResult<LicenseResponseDto> {
    user::get_license(ctx, &auth).await
}

pub async fn set_user_license(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: SetUserLicenseRequest,
) -> ApiResult<LicenseResponseDto> {
    user::set_license(ctx, &auth, input.body).await
}

pub async fn delete_user_onboarding(ctx: &Ctx, auth: Auth, _req: &mut Req) -> ApiResult<()> {
    user::delete_onboarding(ctx, &auth).await
}

pub async fn get_user_onboarding(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
) -> ApiResult<OnboardingResponseDto> {
    user::get_onboarding(ctx, &auth).await
}

pub async fn set_user_onboarding(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: SetUserOnboardingRequest,
) -> ApiResult<OnboardingResponseDto> {
    user::set_onboarding(ctx, &auth, input.body).await
}

pub async fn get_my_preferences(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
) -> ApiResult<UserPreferencesResponseDto> {
    user::get_my_preferences(ctx, &auth).await
}

pub async fn update_my_preferences(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UpdateMyPreferencesRequest,
) -> ApiResult<UserPreferencesResponseDto> {
    user::update_my_preferences(ctx, &auth, input.body).await
}

pub async fn delete_profile_image(ctx: &Ctx, auth: Auth, _req: &mut Req) -> ApiResult<()> {
    user::delete_profile_image(ctx, &auth).await
}

pub async fn create_profile_image(
    ctx: &Ctx,
    auth: Auth,
    req: &mut Req,
    body: Body,
) -> ApiResult<CreateProfileImageResponseDto> {
    user::create_profile_image(
        ctx,
        &auth,
        req.header("content-type"),
        body.into_data_stream(),
    )
    .await
}

pub async fn get_user(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: GetUserParams,
) -> ApiResult<UserResponseDto> {
    user::get(ctx, input.id).await
}

pub async fn get_profile_image(
    ctx: &Ctx,
    _auth: Auth,
    req: &mut Req,
    input: GetProfileImageParams,
) -> ApiResult<Response> {
    let request = FileRequest {
        method: &req.method,
        headers: &req.headers,
    };
    user::get_profile_image(ctx, request, input.id).await
}
