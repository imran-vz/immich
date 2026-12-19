use crate::adapter::Req;
use axum::response::Response;
use immich_core::error::{ApiError, ApiResult};
use immich_openapi::{
    DeleteIntegrityReportParams, GetIntegrityReportCsvParams, GetIntegrityReportFileParams,
    GetIntegrityReportParams, IntegrityReportSummaryResponseDto,
    MaintenanceAuthDto, MaintenanceDetectInstallResponseDto, MaintenanceLoginRequest,
    MaintenanceStatusResponseDto, SetMaintenanceModeRequest,
};
use http::HeaderValue;
use immich_openapi::MaintenanceAction;
use immich_services::{Auth, Ctx, maintenance};

pub async fn get_integrity_report(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: GetIntegrityReportParams,
) -> ApiResult<immich_services::integrity::IntegrityReportPageDto> {
    immich_services::integrity::get_integrity_report(
        ctx,
        input.r#type,
        input.cursor.as_deref(),
        Some(input.limit),
    )
    .await
}

pub async fn delete_integrity_report(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: DeleteIntegrityReportParams,
) -> ApiResult<()> {
    immich_services::integrity::delete_integrity_report(ctx, &auth, input.id).await
}

pub async fn get_integrity_report_file(
    ctx: &Ctx,
    _auth: Auth,
    req: &mut Req,
    input: GetIntegrityReportFileParams,
) -> ApiResult<Response> {
    let request = immich_services::file_response::FileRequest {
        method: &req.method,
        headers: &req.headers,
    };
    immich_services::integrity::get_integrity_report_file(ctx, request, input.id).await
}

pub async fn get_integrity_report_csv(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: GetIntegrityReportCsvParams,
) -> ApiResult<Response> {
    immich_services::integrity::get_integrity_report_csv(ctx, input.r#type)
}

pub async fn get_integrity_report_summary(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
) -> ApiResult<IntegrityReportSummaryResponseDto> {
    immich_services::integrity::get_integrity_report_summary(ctx).await
}

pub async fn set_maintenance_mode(
    ctx: &Ctx,
    auth: Auth,
    req: &mut Req,
    input: SetMaintenanceModeRequest,
) -> ApiResult<()> {
    if input.body.action == MaintenanceAction::End {
        return Ok(());
    }
    let token = maintenance::start_maintenance(ctx, &input.body, &auth.user.name).await?;
    let cookie = maintenance::maintenance_cookie(&token, req.login_details().is_secure);
    if let Ok(value) = HeaderValue::from_str(&cookie) {
        req.append_cookie(value);
    }
    Ok(())
}

pub async fn detect_prior_install(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
) -> ApiResult<MaintenanceDetectInstallResponseDto> {
    maintenance::detect_prior_install(ctx).await
}

pub async fn maintenance_login(
    _ctx: &Ctx,
    _req: &mut Req,
    _input: MaintenanceLoginRequest,
) -> ApiResult<MaintenanceAuthDto> {
    Err(ApiError::bad_request("Not in maintenance mode"))
}

pub async fn get_maintenance_status(
    _ctx: &Ctx,
    _req: &mut Req,
) -> ApiResult<MaintenanceStatusResponseDto> {
    Ok(maintenance::get_maintenance_status())
}
