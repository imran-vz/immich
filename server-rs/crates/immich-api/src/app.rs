use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::extract::Request;
use axum::middleware::{from_fn, from_fn_with_state};
use axum::response::Response;
use http::{Method, StatusCode};
use immich_core::correlation::{self, CorrelationId};
use immich_core::events::ClientBus;
use immich_services::{ClientEvent, Ctx};
use socketioxide::SocketIo;
use tokio::net::TcpListener;
use tower_http::compression::CompressionLayer;
use tower_http::cors::{AllowHeaders, Any, CorsLayer};
use tower_http::timeout::TimeoutLayer;

use crate::client_ip::TrustProxy;
use crate::compression::{self as node_compression, NodePredicate};
use crate::express::{self, OriginalUri};
use crate::handshakes::Handshakes;
use crate::helmet::Helmet;
use crate::routing::Canonicalizer;
use crate::web::{Web, WebState};
use crate::{app_routes, body_parser, client_ip, futo_disabled, generated, helmet, routing, web, ws};

pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(24 * 60 * 60);

const EVENT_FLUSH_TIMEOUT: Duration = Duration::from_secs(2);
const EVENT_FLUSH_POLL: Duration = Duration::from_millis(10);

pub struct App {
    pub router: Router,
    pub io: SocketIo,
    futo_io: SocketIo,
    ws: ClientBus<ClientEvent>,
    handshakes: Handshakes,
    fan_out: tokio::task::JoinHandle<()>,
}

#[derive(Clone)]
pub struct AppCloser {
    io: SocketIo,
    futo_io: SocketIo,
    ws: ClientBus<ClientEvent>,
    handshakes: Handshakes,
}

impl AppCloser {
    pub async fn close(self) {
        self.handshakes.refuse_new();
        let deadline = tokio::time::Instant::now() + EVENT_FLUSH_TIMEOUT;
        while self.ws.pending() > 0 && tokio::time::Instant::now() < deadline {
            tokio::time::sleep(EVENT_FLUSH_POLL).await;
        }
        tokio::time::sleep(EVENT_FLUSH_POLL).await;
        self.handshakes.abort_pending();
        self.futo_io.close().await;
        self.io.close().await;
    }
}

impl App {
    pub fn closer(&self) -> AppCloser {
        AppCloser {
            io: self.io.clone(),
            futo_io: self.futo_io.clone(),
            ws: self.ws.clone(),
            handshakes: self.handshakes.clone(),
        }
    }
}

impl Drop for App {
    fn drop(&mut self) {
        self.fan_out.abort();
    }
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

fn route_templates() -> impl Iterator<Item = &'static str> {
    generated::routes::ROUTE_TEMPLATES
        .iter()
        .chain(app_routes::ROUTE_TEMPLATES)
        .copied()
}

fn cors() -> CorsLayer {
    CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([
            Method::GET,
            Method::HEAD,
            Method::PUT,
            Method::PATCH,
            Method::POST,
            Method::DELETE,
        ])
        .allow_headers(AllowHeaders::mirror_request())
}

pub fn api_router(ctx: &Ctx) -> Router {
    generated::routes::router()
        .route_layer(correlation::layer())
        .merge(app_routes::router())
        .fallback(not_found)
        .method_not_allowed_fallback(not_found)
        .with_state(ctx.clone())
}

pub fn build(ctx: &Ctx) -> anyhow::Result<App> {
    let env = &ctx.env;
    let helmet = Arc::new(Helmet::from_env(env)?);
    if helmet.is_enabled() {
        tracing::info!(target: "Bootstrap", "Initialized helmet middleware");
    }
    let trust = Arc::new(TrustProxy::new(&env.trusted_proxies));
    let web = Arc::new(Web::new(
        &env.resource_paths.web.root,
        &env.resource_paths.web.index_html,
    ));
    let canonicalizer = Arc::new(Canonicalizer::new(route_templates()));
    let handshakes = Handshakes::new(ctx.socket_gate.clone());
    let (io_layer, io, fan_out) = ws::layer(ctx);
    let (futo_layer, futo_io) =
        futo_disabled::socket_layer(futo_disabled::admin_socket_guard(ctx));

    let mut router = Router::new()
        .fallback_service(api_router(ctx))
        .layer(from_fn(crate::detach::layer))
        .layer(CompressionLayer::new().compress_when(NodePredicate))
        .layer(from_fn(node_compression::vary_layer))
        .layer(from_fn_with_state(canonicalizer, routing::layer))
        .layer(from_fn_with_state(
            WebState {
                web,
                ctx: ctx.clone(),
            },
            web::layer,
        ))
        .layer(from_fn(body_parser::layer))
        .layer(from_fn_with_state(trust, client_ip::layer));
    if env.is_dev() {
        router = router.layer(cors());
    }
    let router = router
        .layer(from_fn_with_state(helmet, helmet::layer))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            REQUEST_TIMEOUT,
        ))
        .layer(io_layer)
        .layer(futo_layer)
        .layer(from_fn_with_state(
            handshakes.clone(),
            ws::transport_guard,
        ));

    Ok(App {
        router,
        io,
        futo_io,
        ws: ctx.ws.clone(),
        handshakes,
        fan_out,
    })
}

pub async fn serve(
    listener: TcpListener,
    app: &App,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> std::io::Result<()> {
    crate::interim::serve(listener, app.router.clone(), shutdown).await
}
