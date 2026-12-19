pub mod routes;
pub mod ssr;
pub mod ws;

use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::middleware::{from_fn, from_fn_with_state};
use futures::FutureExt;
use http::StatusCode;
use immich_services::Ctx;
use immich_services::maintenance::MaintenanceWorker;
use socketioxide::SocketIo;
use tokio::net::TcpListener;
use tokio::task::JoinHandle;
use tower_http::compression::CompressionLayer;
use tower_http::cors::{AllowHeaders, Any, CorsLayer};
use tower_http::timeout::TimeoutLayer;

use crate::app::REQUEST_TIMEOUT;
use crate::client_ip::{self, TrustProxy};
use crate::compression::{self as node_compression, NodePredicate};
use crate::handshakes::Handshakes;
use crate::helmet::{self, Helmet};
use crate::routing::{self, Canonicalizer};
use crate::{body_parser, futo_disabled, ws as api_ws};

use self::routes::MaintenanceState;
use self::ssr::MaintenanceWeb;

const EVENT_FLUSH_TIMEOUT: Duration = Duration::from_secs(2);
const EVENT_FLUSH_POLL: Duration = Duration::from_millis(10);

pub struct MaintenanceApp {
    pub router: Router,
    pub io: SocketIo,
    futo_io: SocketIo,
    worker: Arc<MaintenanceWorker>,
    handshakes: Handshakes,
    fan_out: JoinHandle<()>,
}

#[derive(Clone)]
pub struct MaintenanceCloser {
    io: SocketIo,
    futo_io: SocketIo,
    worker: Arc<MaintenanceWorker>,
    handshakes: Handshakes,
}

impl MaintenanceCloser {
    pub async fn close(self) {
        self.handshakes.refuse_new();
        let deadline = tokio::time::Instant::now() + EVENT_FLUSH_TIMEOUT;
        while self.worker.has_pending_events() && tokio::time::Instant::now() < deadline {
            tokio::time::sleep(EVENT_FLUSH_POLL).await;
        }
        self.handshakes.abort_pending();
        self.futo_io.close().await;
        self.io.close().await;
    }
}

impl MaintenanceApp {
    pub fn closer(&self) -> MaintenanceCloser {
        MaintenanceCloser {
            io: self.io.clone(),
            futo_io: self.futo_io.clone(),
            worker: self.worker.clone(),
            handshakes: self.handshakes.clone(),
        }
    }
}

impl Drop for MaintenanceApp {
    fn drop(&mut self) {
        self.fan_out.abort();
    }
}

fn cors() -> CorsLayer {
    CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([
            http::Method::GET,
            http::Method::HEAD,
            http::Method::PUT,
            http::Method::PATCH,
            http::Method::POST,
            http::Method::DELETE,
        ])
        .allow_headers(AllowHeaders::mirror_request())
}

pub fn build(ctx: &Ctx, worker: &Arc<MaintenanceWorker>) -> anyhow::Result<MaintenanceApp> {
    let env = &ctx.env;
    let helmet = Arc::new(Helmet::from_env(env)?);
    if helmet.is_enabled() {
        tracing::info!(target: "Bootstrap", "Initialized helmet middleware");
    }
    let trust = Arc::new(TrustProxy::new(&env.trusted_proxies));
    let canonicalizer = Arc::new(Canonicalizer::new(routes::ROUTE_TEMPLATES.iter().copied()));
    let handshakes = Handshakes::new(ctx.socket_gate.clone());
    let (io_layer, io, fan_out) = ws::layer(worker);
    let socket_worker = worker.clone();
    let (futo_layer, futo_io) = futo_disabled::socket_layer(Arc::new(move |headers| {
        let allowed = socket_worker.authenticate(&headers, "GET").is_ok();
        std::future::ready(allowed).boxed()
    }));
    let state = MaintenanceState {
        ctx: ctx.clone(),
        worker: worker.clone(),
    };

    let mut router = Router::new()
        .fallback_service(routes::router(state))
        .layer(CompressionLayer::new().compress_when(NodePredicate))
        .layer(from_fn(node_compression::vary_layer))
        .layer(from_fn_with_state(canonicalizer, routing::layer))
        .layer(from_fn_with_state(MaintenanceWeb::new(ctx), ssr::layer))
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
            api_ws::transport_guard,
        ));

    Ok(MaintenanceApp {
        router,
        io,
        futo_io,
        worker: worker.clone(),
        handshakes,
        fan_out,
    })
}

pub async fn serve(
    listener: TcpListener,
    app: &MaintenanceApp,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> std::io::Result<()> {
    crate::interim::serve(listener, app.router.clone(), shutdown).await
}
