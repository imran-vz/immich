use crate::adapter::Req;
use immich_core::error::ApiResult;
use immich_openapi::{
    AssetStatsResponseDto, CalendarHeatmapResponseDto, CreateUserAdminRequest,
    DeleteUserAdminRequest, GetUserAdminParams, GetUserCalendarHeatmapAdminParams,
    GetUserPreferencesAdminParams, GetUserSessionsAdminParams, GetUserStatisticsAdminParams,
    RestoreUserAdminParams, SearchUsersAdminParams, SessionResponseDto, UpdateUserAdminRequest,
    UpdateUserPreferencesAdminRequest, UserAdminResponseDto, UserPreferencesResponseDto,
};
use immich_services::user_admin;
use immich_services::{Auth, Ctx};

pub async fn search_users_admin(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: SearchUsersAdminParams,
) -> ApiResult<Vec<UserAdminResponseDto>> {
    user_admin::search(ctx, &auth, input.id, input.with_deleted).await
}

pub async fn create_user_admin(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: CreateUserAdminRequest,
) -> ApiResult<UserAdminResponseDto> {
    user_admin::create(ctx, input.body).await
}

pub async fn delete_user_admin(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: DeleteUserAdminRequest,
) -> ApiResult<UserAdminResponseDto> {
    user_admin::delete(ctx, &auth, input.params.id, input.body).await
}

pub async fn get_user_admin(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetUserAdminParams,
) -> ApiResult<UserAdminResponseDto> {
    user_admin::get(ctx, &auth, input.id).await
}

pub async fn update_user_admin(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UpdateUserAdminRequest,
) -> ApiResult<UserAdminResponseDto> {
    user_admin::update(ctx, &auth, input.params.id, input.body).await
}

pub async fn get_user_calendar_heatmap_admin(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: GetUserCalendarHeatmapAdminParams,
) -> ApiResult<CalendarHeatmapResponseDto> {
    immich_services::timeline::get_user_calendar_heatmap_admin(
        ctx,
        input.id,
        input.from.as_deref(),
        input.to.as_deref(),
        input.r#type,
    )
    .await
}

pub async fn get_user_preferences_admin(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetUserPreferencesAdminParams,
) -> ApiResult<UserPreferencesResponseDto> {
    user_admin::get_preferences_admin(ctx, &auth, input.id).await
}

pub async fn update_user_preferences_admin(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UpdateUserPreferencesAdminRequest,
) -> ApiResult<UserPreferencesResponseDto> {
    user_admin::update_preferences_admin(ctx, &auth, input.params.id, input.body).await
}

pub async fn restore_user_admin(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: RestoreUserAdminParams,
) -> ApiResult<UserAdminResponseDto> {
    user_admin::restore(ctx, &auth, input.id).await
}

pub async fn get_user_sessions_admin(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetUserSessionsAdminParams,
) -> ApiResult<Vec<SessionResponseDto>> {
    user_admin::get_sessions(ctx, &auth, input.id).await
}

pub async fn get_user_statistics_admin(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetUserStatisticsAdminParams,
) -> ApiResult<AssetStatsResponseDto> {
    user_admin::get_statistics(
        ctx,
        &auth,
        input.id,
        input.visibility,
        input.is_favorite,
        input.is_trashed,
    )
    .await
}
