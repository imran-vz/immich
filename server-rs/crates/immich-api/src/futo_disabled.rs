use std::sync::Arc;
use std::time::Duration;

use axum::response::Response;
use futures::FutureExt;
use futures::future::BoxFuture;
use http::{HeaderMap, Method, StatusCode, Uri};
use immich_core::{ApiError, ApiResult};
use immich_openapi::Permission;
use immich_services::Ctx;
use immich_services::auth::{AuthRequest, AuthRoute, authenticate};
use serde_json::{Value, json};
use socketioxide::extract::SocketRef;
use socketioxide::layer::SocketIoLayer;
use socketioxide::{SocketIo, TransportType};

use crate::{express, handshakes};

pub const PREFIX: &str = "/api/futo-backups";
pub const SOCKET_PATH: &str = "/api/futo-backups/socket.io";
pub const DISABLED_MESSAGE: &str = "FUTO Backups is disabled on this server";

fn unconfigured(path: &str) -> Option<Value> {
    let body = match path {
        "announcements" => json!({ "items": [] }),
        "backend" => json!({ "backends": [] }),
        "backend/features" => json!({ "features": {} }),
        "backend/usage" => json!({ "billableBytes": 0 }),
        "config" => json!({
            "bandwidth": { "bytesPerSec": 0 },
            "connections": { "override": null, "placements": [], "min": 1, "max": 128 },
        }),
        "integrations" => json!({}),
        "integrations/immich/status" => json!({ "resticAvailable": true }),
        "jobs" => json!({ "jobs": [] }),
        "onboarding" => json!({
            "status": "ready",
            "hasTelemetry": "none",
            "requiresAuthentication": false,
            "isAuthenticated": false,
            "hasOnboardedKey": false,
            "hasBackend": false,
            "hasBackup": false,
            "hasSchedule": false,
            "hasSkippedExtraConfig": false,
        }),
        "onboarding/recovery-key" => json!({ "recoveryKey": "" }),
        "repository" | "repository/inspect" => json!({ "repositories": [] }),
        "restic-endpoint" => json!({ "enabled": false, "endpoints": [] }),
        "schedule" => json!({
            "schedules": [],
            "defaults": { "daily": "0 3 * * *", "weekly": "0 3 * * 0", "monthly": "0 3 1 * *" },
            "tz": "Etc/UTC",
        }),
        "support-mode" => json!({
            "remainingRuns": 0,
            "streamToFuto": false,
            "includePaths": false,
            "streamingAvailable": false,
        }),
        _ => return None,
    };
    Some(body)
}

pub fn respond(method: &Method, uri: &Uri) -> ApiResult<Response> {
    if method != Method::GET && method != Method::HEAD {
        return Err(ApiError::bad_request(DISABLED_MESSAGE));
    }
    let path = uri
        .path()
        .strip_prefix(PREFIX)
        .unwrap_or_default()
        .trim_matches('/');
    unconfigured(path)
        .map(|body| express::json(StatusCode::OK, &body))
        .ok_or_else(|| ApiError::not_found(DISABLED_MESSAGE))
}

pub async fn require_admin(
    ctx: &Ctx,
    headers: &HeaderMap,
    method: &Method,
    uri: &Uri,
) -> ApiResult<()> {
    let route = AuthRoute {
        admin: true,
        shared_link: false,
        permission: Some(Permission::All),
    };
    let query = crate::query::parse_query(uri.query());
    let request = AuthRequest {
        headers,
        query: &query,
        method,
        uri: uri.path(),
    };
    authenticate(ctx, &request, &route).await.map(|_| ())
}

pub type SocketGuard = Arc<dyn Fn(HeaderMap) -> BoxFuture<'static, bool> + Send + Sync>;

pub fn admin_socket_guard(ctx: &Ctx) -> SocketGuard {
    let ctx = ctx.clone();
    Arc::new(move |headers| {
        let ctx = ctx.clone();
        async move {
            let uri = Uri::from_static(SOCKET_PATH);
            require_admin(&ctx, &headers, &Method::GET, &uri)
                .await
                .is_ok()
        }
        .boxed()
    })
}

pub fn socket_layer(guard: SocketGuard) -> (SocketIoLayer, SocketIo) {
    let (layer, io) = SocketIo::builder()
        .req_path(SOCKET_PATH)
        .transports([TransportType::Websocket])
        .ping_interval(Duration::from_secs(25))
        .ping_timeout(Duration::from_secs(20))
        .build_layer();
    io.ns("/", async move |socket: SocketRef| {
        handshakes::complete(&socket);
        if !guard(socket.req_parts().headers.clone()).await {
            let _ = socket.disconnect();
        }
    });
    (layer, io)
}

#[cfg(test)]
mod tests {
    use axum::response::IntoResponse;

    use super::*;

    fn status(method: Method, path: &'static str) -> StatusCode {
        respond(&method, &Uri::from_static(path))
            .unwrap_or_else(IntoResponse::into_response)
            .status()
    }

    #[test]
    fn reads_look_unconfigured() {
        for path in [
            "/api/futo-backups/onboarding",
            "/api/futo-backups/onboarding/recovery-key",
            "/api/futo-backups/backend",
            "/api/futo-backups/integrations/immich/status",
            "/api/futo-backups/announcements?app=immich",
            "/api/futo-backups/repository?metrics=true",
        ] {
            assert_eq!(status(Method::GET, path), StatusCode::OK, "{path}");
        }
    }

    #[test]
    fn changes_and_file_listings_are_refused() {
        assert_eq!(
            status(Method::POST, "/api/futo-backups/backend/local"),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            status(Method::GET, "/api/futo-backups/fs?path=/"),
            StatusCode::NOT_FOUND
        );
    }
}
