use crate::adapter::Req;
use immich_core::error::ApiResult;
use immich_openapi::{
    LicenseResponseDto, ServerAboutResponseDto, ServerApkLinksDto, ServerConfigDto,
    ServerFeaturesDto, ServerMediaTypesResponseDto, ServerPingResponse, ServerStatsResponseDto,
    ServerStorageResponseDto, ServerVersionHistoryResponseDto, ServerVersionResponseDto,
    SetServerLicenseRequest, VersionCheckStateResponseDto,
};
use immich_services::version::server_version_response;
use immich_services::{Auth, Ctx, server_info, system_metadata};

pub async fn get_about_info(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
) -> ApiResult<ServerAboutResponseDto> {
    server_info::get_about_info(ctx).await
}

pub async fn get_apk_links(
    _ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
) -> ApiResult<ServerApkLinksDto> {
    Ok(server_info::get_apk_links())
}

pub async fn get_server_config(ctx: &Ctx, _req: &mut Req) -> ApiResult<ServerConfigDto> {
    server_info::get_server_config(ctx).await
}

pub async fn get_server_features(ctx: &Ctx, _req: &mut Req) -> ApiResult<ServerFeaturesDto> {
    server_info::get_features(ctx).await
}

pub async fn delete_server_license(ctx: &Ctx, _auth: Auth, _req: &mut Req) -> ApiResult<()> {
    server_info::delete_license(ctx).await
}

pub async fn get_server_license(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
) -> ApiResult<LicenseResponseDto> {
    server_info::get_license(ctx).await
}

pub async fn set_server_license(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: SetServerLicenseRequest,
) -> ApiResult<LicenseResponseDto> {
    server_info::set_license(ctx, input.body).await
}

pub async fn get_supported_media_types(
    _ctx: &Ctx,
    _req: &mut Req,
) -> ApiResult<ServerMediaTypesResponseDto> {
    Ok(server_info::get_supported_media_types())
}

pub async fn ping_server(_ctx: &Ctx, _req: &mut Req) -> ApiResult<ServerPingResponse> {
    Ok(ServerPingResponse {
        res: "pong".to_owned(),
    })
}

pub async fn get_server_statistics(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
) -> ApiResult<ServerStatsResponseDto> {
    server_info::get_statistics(ctx).await
}

pub async fn get_storage(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
) -> ApiResult<ServerStorageResponseDto> {
    server_info::get_storage(ctx).await
}

pub async fn get_server_version(_ctx: &Ctx, _req: &mut Req) -> ApiResult<ServerVersionResponseDto> {
    Ok(server_version_response())
}

pub async fn get_version_check(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
) -> ApiResult<VersionCheckStateResponseDto> {
    system_metadata::get_version_check_state(ctx).await
}

pub async fn get_version_history(
    ctx: &Ctx,
    _req: &mut Req,
) -> ApiResult<Vec<ServerVersionHistoryResponseDto>> {
    server_info::get_version_history(ctx).await
}
