use std::time::Duration;

use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::Method;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use http::header::{ACCESS_CONTROL_ALLOW_ORIGIN, CONTENT_TYPE};
use http::{HeaderValue, StatusCode};
use immich_core::events::{ClientMessage, ClientTarget};
use immich_services::auth::{AuthRequest, AuthRoute, authenticate};
use immich_services::websocket::{Args, on_websocket_connect};
use immich_services::{ClientEvent, Ctx};
use socketioxide::extract::SocketRef;
use socketioxide::layer::SocketIoLayer;
use socketioxide::{SocketIo, TransportType};
use tokio::sync::broadcast::error::RecvError;
use tokio::task::JoinHandle;

use crate::futo_disabled;
use crate::handshakes::{self, Handshakes};

pub const SOCKET_PATH: &str = "/api/socket.io";
const LOG_CONTEXT: &str = "WebsocketRepository";

fn engine_error(code: u8, message: &str) -> Response {
    let body = serde_json::json!({ "code": code, "message": message }).to_string();
    let mut response = Response::new(Body::from(body));
    *response.status_mut() = StatusCode::BAD_REQUEST;
    let headers = response.headers_mut();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    headers.insert(ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
    response
}

pub async fn transport_guard(
    State(handshakes): State<Handshakes>,
    mut request: Request,
    next: Next,
) -> Response {
    let path = request.uri().path();
    if [SOCKET_PATH, futo_disabled::SOCKET_PATH]
        .iter()
        .any(|socket| path == *socket || path.starts_with(&format!("{socket}/")))
    {
        let query = crate::query::parse_query(request.uri().query());
        let transport = query
            .iter()
            .find(|(name, _)| name == "transport")
            .map(|(_, value)| value.as_str());
        if transport != Some("websocket") {
            return engine_error(0, "Transport unknown");
        }
        if handshakes.is_refusing() {
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        }
        handshakes.track(&mut request);
    }
    next.run(request).await
}

pub fn layer(ctx: &Ctx) -> (SocketIoLayer, SocketIo, JoinHandle<()>) {
    let (layer, io) = SocketIo::builder()
        .req_path(SOCKET_PATH)
        .transports([TransportType::Websocket])
        .ping_interval(Duration::from_secs(25))
        .ping_timeout(Duration::from_secs(20))
        .max_payload(1_000_000)
        .build_layer();
    let connect_ctx = ctx.clone();
    io.ns("/", async move |socket: SocketRef| {
        handle_connection(&connect_ctx, socket).await;
    });
    let task = tokio::spawn(fan_out(ctx.clone(), io.clone()));
    (layer, io, task)
}

async fn handle_connection(ctx: &Ctx, socket: SocketRef) {
    handshakes::complete(&socket);
    tracing::info!(target: LOG_CONTEXT, "Websocket Connect:    {}", socket.id);
    let parts = socket.req_parts();
    let request = AuthRequest {
        headers: &parts.headers,
        query: &[],
        method: &Method::GET,
        uri: SOCKET_PATH,
    };
    match authenticate(ctx, &request, &AuthRoute::websocket()).await {
        Ok(auth) => {
            let user_id = auth.user.id;
            socket.join(user_id.to_string());
            if let Some(session) = &auth.session {
                socket.join(session.id.to_string());
            }
            let disconnect_id = socket.id;
            socket.on_disconnect(async move || {
                tracing::info!(target: LOG_CONTEXT, "Websocket Disconnect: {disconnect_id}");
            });
            on_websocket_connect(ctx, user_id).await;
            immich_services::version_check::on_websocket_connect(ctx, user_id).await;
        }
        Err(error) => {
            tracing::error!(target: LOG_CONTEXT, "Websocket connection error: {error}");
            if ctx.socket_gate.is_closed() {
                tokio::select! {
                    () = socket.closed() => return,
                    () = ctx.socket_gate.reopened() => {}
                }
            }
            if let Err(error) = socket.emit("error", "unauthorized") {
                tracing::debug!(target: LOG_CONTEXT, "Unable to send websocket error: {error}");
            }
            if let Err(error) = socket.disconnect() {
                tracing::debug!(target: LOG_CONTEXT, "Unable to disconnect websocket: {error}");
            }
        }
    }
}

async fn deliver(io: &SocketIo, message: ClientMessage<ClientEvent>) {
    let name = message.payload.name();
    let args = match message.payload.args() {
        Ok(args) => Args(args),
        Err(error) => {
            tracing::error!(target: LOG_CONTEXT, "Unable to serialize {name}: {error}");
            return;
        }
    };
    let result = match message.target {
        ClientTarget::Rooms(rooms) => io.to(rooms).emit(name, &args).await,
        ClientTarget::Broadcast => io.emit(name, &args).await,
    };
    if let Err(error) = result {
        tracing::debug!(target: LOG_CONTEXT, "Unable to emit {name}: {error}");
    }
}

async fn fan_out(ctx: Ctx, io: SocketIo) {
    let mut receiver = ctx.ws.subscribe();
    loop {
        match receiver.recv().await {
            Ok(message) => deliver(&io, message).await,
            Err(RecvError::Lagged(skipped)) => {
                tracing::warn!(target: LOG_CONTEXT, "Websocket fan-out lagged, dropped {skipped} events");
            }
            Err(RecvError::Closed) => break,
        }
    }
}
