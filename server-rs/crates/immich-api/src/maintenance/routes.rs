use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::{Request, State};
use axum::response::{IntoResponse, Response};
use axum::routing::{any, get, post};
use http::{HeaderValue, StatusCode};
use immich_core::correlation::{self, CorrelationId};
use immich_core::error::ApiResult;
use immich_openapi::{
    DeleteDatabaseBackupRequest, DownloadDatabaseBackupParams, MaintenanceLoginRequest,
    OperationId, SetMaintenanceModeRequest,
};
use immich_services::file_response::FileRequest;
use immich_services::maintenance::MaintenanceWorker;
use immich_services::{Ctx, database_backup, maintenance};
use serde_json::json;

use crate::adapter::Call;
use crate::express::{self, OriginalUri};
use crate::{futo_disabled, handlers};

pub const ROUTE_TEMPLATES: &[&str] = &[
    "/api/admin/database-backups",
    "/api/admin/database-backups/upload",
    "/api/admin/database-backups/{filename}",
    "/api/admin/maintenance",
    "/api/admin/maintenance/detect-install",
    "/api/admin/maintenance/login",
    "/api/admin/maintenance/status",
    "/api/server/config",
    "/api/server/ping",
    "/api/server/version",
];

#[derive(Clone)]
pub struct MaintenanceState {
    pub ctx: Ctx,
    pub worker: Arc<MaintenanceWorker>,
}

macro_rules! maintenance_route {
    ($name:ident, $inner:ident, $operation:expr) => {
        async fn $name(State(state): State<MaintenanceState>, request: Request) -> Response {
            let call = Call::new($operation, request).await;
            run(state, call, $inner).await
        }
    };
}

async fn run<F>(state: MaintenanceState, mut call: Call, inner: F) -> Response
where
    F: AsyncFnOnce(&MaintenanceState, &mut Call) -> ApiResult<Response>,
{
    let correlation_id = call.correlation_id();
    let result =
        immich_services::resource::with_correlation_id(correlation_id, inner(&state, &mut call))
            .await;
    call.finish(result).await
}

fn void_response(status: StatusCode) -> Response {
    let mut response = Response::new(Body::from_stream(futures::stream::empty::<
        Result<bytes::Bytes, std::io::Error>,
    >()));
    *response.status_mut() = status;
    response
}

fn authenticate(state: &MaintenanceState, call: &Call) -> ApiResult<()> {
    state
        .worker
        .authenticate(&call.req.headers, call.req.method.as_str())
        .map(|_| ())
}

async fn server_config_inner(state: &MaintenanceState, call: &mut Call) -> ApiResult<Response> {
    call.public(&state.ctx).await?;
    call.raw(express::json(
        StatusCode::OK,
        &json!({ "maintenanceMode": true }),
    ))
}

async fn ping_inner(state: &MaintenanceState, call: &mut Call) -> ApiResult<Response> {
    call.public(&state.ctx).await?;
    let output = handlers::server::ping_server(&state.ctx, &mut call.req).await?;
    call.json(&state.ctx, &output)
}

async fn version_inner(state: &MaintenanceState, call: &mut Call) -> ApiResult<Response> {
    call.public(&state.ctx).await?;
    let output = handlers::server::get_server_version(&state.ctx, &mut call.req).await?;
    call.json(&state.ctx, &output)
}

async fn list_backups_inner(state: &MaintenanceState, call: &mut Call) -> ApiResult<Response> {
    call.public(&state.ctx).await?;
    authenticate(state, call)?;
    let output = database_backup::list_backups(&state.ctx).await?;
    call.json(&state.ctx, &output)
}

async fn download_backup_inner(state: &MaintenanceState, call: &mut Call) -> ApiResult<Response> {
    call.public(&state.ctx).await?;
    authenticate(state, call)?;
    let input = call.params(DownloadDatabaseBackupParams::parse)?;
    let request = FileRequest {
        method: &call.req.method,
        headers: &call.req.headers,
    };
    let response = database_backup::download(&state.ctx, request, &input.filename).await?;
    call.raw(response)
}

async fn download_upload_inner(state: &MaintenanceState, call: &mut Call) -> ApiResult<Response> {
    call.public(&state.ctx).await?;
    authenticate(state, call)?;
    let request = FileRequest {
        method: &call.req.method,
        headers: &call.req.headers,
    };
    let response = database_backup::download(&state.ctx, request, "upload").await?;
    call.raw(response)
}

async fn delete_backup_inner(state: &MaintenanceState, call: &mut Call) -> ApiResult<Response> {
    call.public(&state.ctx).await?;
    authenticate(state, call)?;
    let input = call.parse(DeleteDatabaseBackupRequest::parse)?;
    database_backup::delete_backup(&state.ctx, &input.body.backups).await?;
    call.raw(void_response(StatusCode::OK))
}

async fn upload_backup_inner(state: &MaintenanceState, call: &mut Call) -> ApiResult<Response> {
    call.public(&state.ctx).await?;
    authenticate(state, call)?;
    let body = call.take_body();
    let content_type = call.req.header("content-type").map(str::to_owned);
    database_backup::upload_backup(&state.ctx, content_type.as_deref(), body.into_data_stream())
        .await?;
    call.raw(void_response(StatusCode::CREATED))
}

async fn status_inner(state: &MaintenanceState, call: &mut Call) -> ApiResult<Response> {
    call.public(&state.ctx).await?;
    let token = MaintenanceWorker::cookie_token(&call.req.headers);
    let status = state.worker.status_for(token.as_deref());
    call.raw(express::json(StatusCode::OK, &status))
}

async fn detect_install_inner(state: &MaintenanceState, call: &mut Call) -> ApiResult<Response> {
    call.public(&state.ctx).await?;
    let output = maintenance::detect_prior_install(&state.ctx).await?;
    call.json(&state.ctx, &output)
}

async fn login_inner(state: &MaintenanceState, call: &mut Call) -> ApiResult<Response> {
    call.public(&state.ctx).await?;
    let input = call.parse(MaintenanceLoginRequest::parse)?;
    let token = input
        .body
        .token
        .or_else(|| MaintenanceWorker::cookie_token(&call.req.headers));
    let payload = state.worker.login(token.as_deref())?;
    let cookie = maintenance::maintenance_cookie(
        token.as_deref().unwrap_or_default(),
        call.req.login_details().is_secure,
    );
    if let Ok(value) = HeaderValue::from_str(&cookie) {
        call.req.append_cookie(value);
    }
    call.raw(express::json(StatusCode::CREATED, &payload))
}

async fn set_mode_inner(state: &MaintenanceState, call: &mut Call) -> ApiResult<Response> {
    call.public(&state.ctx).await?;
    authenticate(state, call)?;
    let input = call.parse(SetMaintenanceModeRequest::parse)?;
    state.worker.set_action(input.body);
    call.raw(void_response(StatusCode::CREATED))
}

maintenance_route!(
    server_config,
    server_config_inner,
    OperationId::GetServerConfig
);
maintenance_route!(ping, ping_inner, OperationId::PingServer);
maintenance_route!(version, version_inner, OperationId::GetServerVersion);
maintenance_route!(
    list_backups,
    list_backups_inner,
    OperationId::ListDatabaseBackups
);
maintenance_route!(
    download_backup,
    download_backup_inner,
    OperationId::DownloadDatabaseBackup
);
maintenance_route!(
    download_upload,
    download_upload_inner,
    OperationId::DownloadDatabaseBackup
);
maintenance_route!(
    delete_backup,
    delete_backup_inner,
    OperationId::DeleteDatabaseBackup
);
maintenance_route!(
    upload_backup,
    upload_backup_inner,
    OperationId::UploadDatabaseBackup
);
maintenance_route!(
    detect_install,
    detect_install_inner,
    OperationId::DetectPriorInstall
);
maintenance_route!(login, login_inner, OperationId::MaintenanceLogin);
maintenance_route!(set_mode, set_mode_inner, OperationId::SetMaintenanceMode);

async fn status(State(state): State<MaintenanceState>, request: Request) -> Response {
    let call = Call::new(OperationId::GetMaintenanceStatus, request)
        .await
        .with_handler_name("maintenanceStatus");
    run(state, call, status_inner).await
}

async fn futo_backups(State(state): State<MaintenanceState>, request: Request) -> Response {
    let (method, uri) = (request.method(), request.uri());
    let response = state
        .worker
        .authenticate(request.headers(), method.as_str())
        .and_then(|_| futo_disabled::respond(method, uri))
        .unwrap_or_else(|error| express::mark(error.into_response()));
    express::finalize(method, request.headers(), response).await
}

async fn not_found(request: Request) -> Response {
    let uri = request
        .extensions()
        .get::<OriginalUri>()
        .map(|original| original.0.clone())
        .unwrap_or_else(|| request.uri().clone());
    let method = request.method();
    if express::is_nest_path(uri.path()) {
        let correlation = request
            .extensions()
            .get::<CorrelationId>()
            .cloned()
            .or_else(|| CorrelationId::from_headers(request.headers()));
        let response = express::nest_not_found(method, &uri, correlation.as_ref());
        express::finalize(method, request.headers(), response).await
    } else {
        express::express_not_found(method, &uri)
    }
}

pub fn router(state: MaintenanceState) -> Router {
    Router::new()
        .route("/api/server/config", get(server_config))
        .route("/api/server/ping", get(ping))
        .route("/api/server/version", get(version))
        .route(
            "/api/admin/database-backups",
            get(list_backups).delete(delete_backup),
        )
        .route(
            "/api/admin/database-backups/upload",
            post(upload_backup).get(download_upload),
        )
        .route(
            "/api/admin/database-backups/{filename}",
            get(download_backup),
        )
        .route("/api/admin/maintenance", post(set_mode))
        .route("/api/admin/maintenance/status", get(status))
        .route("/api/admin/maintenance/detect-install", get(detect_install))
        .route("/api/admin/maintenance/login", post(login))
        .route("/api/futo-backups/{*path}", any(futo_backups))
        .route_layer(correlation::layer())
        .fallback(not_found)
        .method_not_allowed_fallback(not_found)
        .with_state(state)
}
