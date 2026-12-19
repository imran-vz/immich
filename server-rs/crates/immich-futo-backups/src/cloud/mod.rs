pub mod announcement;
pub mod api_key;
pub mod auth;
pub mod billing;
pub mod client;
pub mod log_shipper;
pub mod proxy;
pub mod redaction;
pub mod restic_endpoint;
pub mod session;
pub mod support_mode;
pub mod support_session;
pub mod telemetry;
pub mod util;

use std::sync::Arc;

use serde_json::Value;

use crate::Orchestrator;
use crate::http::Route;
use crate::restic::ProcessObserver;

pub use telemetry::error_value;

#[derive(Default)]
pub struct CloudState {
    pub proxy_pool: proxy::ProxyPool,
    pub restic_endpoints: restic_endpoint::ResticEndpointState,
}

pub trait SupportSessionHandle: ProcessObserver {
    fn finish(self: Arc<Self>) -> futures::future::BoxFuture<'static, Value>;
}

pub fn routes() -> Vec<Route> {
    let mut routes = Vec::new();
    routes.extend(auth::routes());
    routes.extend(billing::routes());
    routes.extend(api_key::routes());
    routes.extend(restic_endpoint::routes());
    routes.extend(support_mode::routes());
    routes.extend(announcement::routes());
    routes
}

impl Orchestrator {
    pub fn proxy_pool(&self) -> &proxy::ProxyPool {
        self.cloud
            .proxy_pool
            .init_throttle(|| self.config().throttle);
        &self.cloud.proxy_pool
    }

    pub async fn cloud_on_module_config_updated(&self) {
        self.cloud
            .proxy_pool
            .on_module_config_update(self.config().throttle)
            .await;
    }

    pub async fn cloud_shutdown(&self) {
        self.restic_endpoints_shutdown().await;
        self.cloud.proxy_pool.shutdown().await;
    }
}
