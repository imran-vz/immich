use std::time::Instant;

use axum::Router;
use axum::extract::{Request, State};
use axum::response::{IntoResponse, Response};
use axum::routing::{any, get};
use http::StatusCode;
use immich_core::error::{ApiError, apply_route_failure_message};
use immich_services::Ctx;
use serde_json::json;

use crate::adapter::redact_url;
use crate::client_ip::ClientInfo;
use crate::{express, futo_disabled};

pub const ROUTE_TEMPLATES: &[&str] = &[
    "/.well-known/immich",
    "/.well-known/webauthn",
    "/custom.css",
];

async fn reply(
    request: Request,
    error_message: &str,
    response: Result<Response, ApiError>,
) -> Response {
    let start = Instant::now();
    let ok = response.is_ok();
    let response = match response {
        Ok(response) => response,
        Err(error) => express::mark(apply_route_failure_message(
            error.into_response(),
            error_message,
        )),
    };
    let url = request
        .uri()
        .path_and_query()
        .map(|value| value.as_str())
        .unwrap_or_else(|| request.uri().path());
    let ip = request
        .extensions()
        .get::<ClientInfo>()
        .map(|client| client.ip.as_str())
        .unwrap_or_default();
    let status = if ok { response.status().as_u16() } else { 200 };
    tracing::debug!(
        target: "LoggingInterceptor",
        "{} {} {} {:.2}ms {}",
        request.method(),
        redact_url(url),
        status,
        start.elapsed().as_secs_f64() * 1000.0,
        ip
    );
    express::finalize(request.method(), request.headers(), response).await
}

async fn immich_well_known(request: Request) -> Response {
    let body = express::json(StatusCode::OK, &json!({ "api": { "endpoint": "/api" } }));
    reply(request, "Failed to get immich well known", Ok(body)).await
}

async fn webauthn_well_known(State(ctx): State<Ctx>, request: Request) -> Response {
    let config = ctx.config.config().await;
    let result = match immich_services::passkey::well_known_origins(&config.dto.passkey) {
        Some(Ok(origins)) => Ok(express::json(
            StatusCode::OK,
            &json!({ "origins": origins }),
        )),
        Some(Err(error)) => Err(ApiError::internal(anyhow::anyhow!(error))),
        None => Err(ApiError::not_found("Not Found")),
    };
    reply(request, "Failed to get web authn well known", result).await
}

async fn custom_css(State(ctx): State<Ctx>, request: Request) -> Response {
    let css = ctx.config.custom_css().await;
    let body = express::text(StatusCode::OK, "text/css", css);
    reply(request, "Failed to get custom css", Ok(body)).await
}

async fn futo_backups(State(ctx): State<Ctx>, request: Request) -> Response {
    let (method, uri) = (request.method(), request.uri());
    let result = match futo_disabled::require_admin(&ctx, request.headers(), method, uri).await {
        Ok(()) => futo_disabled::respond(method, uri),
        Err(error) => Err(error),
    };
    reply(request, "Failed to get futo backups", result).await
}

pub fn router() -> Router<Ctx> {
    Router::new()
        .route("/.well-known/immich", get(immich_well_known))
        .route("/.well-known/webauthn", get(webauthn_well_known))
        .route("/custom.css", get(custom_css))
        .route("/api/futo-backups/{*path}", any(futo_backups))
}
