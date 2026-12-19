use crate::adapter::Req;
use axum::body::Body;
use axum::response::Response;
use http::HeaderValue;
use immich_core::error::ApiResult;
use immich_openapi::{
    DatabaseBackupListResponseDto, DeleteDatabaseBackupRequest, DownloadDatabaseBackupParams,
};
use immich_services::file_response::FileRequest;
use immich_services::{Auth, Ctx, database_backup, maintenance};

pub async fn delete_database_backup(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: DeleteDatabaseBackupRequest,
) -> ApiResult<()> {
    database_backup::delete_backup(ctx, &input.body.backups).await
}

pub async fn list_database_backups(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
) -> ApiResult<DatabaseBackupListResponseDto> {
    database_backup::list_backups(ctx).await
}

pub async fn start_database_restore_flow(ctx: &Ctx, req: &mut Req) -> ApiResult<()> {
    let token = maintenance::start_restore_flow(ctx).await?;
    let cookie = maintenance::maintenance_cookie(&token, req.login_details().is_secure);
    if let Ok(value) = HeaderValue::from_str(&cookie) {
        req.append_cookie(value);
    }
    Ok(())
}

pub async fn upload_database_backup(
    ctx: &Ctx,
    _auth: Auth,
    req: &mut Req,
    body: Body,
) -> ApiResult<()> {
    database_backup::upload_backup(ctx, req.header("content-type"), body.into_data_stream()).await
}

pub async fn download_database_backup(
    ctx: &Ctx,
    _auth: Auth,
    req: &mut Req,
    input: DownloadDatabaseBackupParams,
) -> ApiResult<Response> {
    let request = FileRequest {
        method: &req.method,
        headers: &req.headers,
    };
    database_backup::download(ctx, request, &input.filename).await
}
