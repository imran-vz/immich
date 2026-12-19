#![forbid(unsafe_code)]

pub mod backends;
pub mod client_headers;
pub mod cloud;
pub mod consts;
pub mod db;
pub mod enums;
pub mod error;
pub mod events;
pub mod http;
pub mod immich;
pub mod jobs;
pub mod js;
pub mod legacy;
pub mod module_config;
pub mod repos;
pub mod restic;
pub mod services;
pub mod well_known;

use std::ops::Deref;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use serde_json::Value;
use sqlx::PgPool;
use tokio_util::sync::CancellationToken;

pub use error::{FutoError, FutoResult};
pub use module_config::{
    DatabaseHooks, HostInfo, ImmichDatabaseDumpConfig, ImmichHooks, ImmichIntegration, ImmichLibrary, ModuleConfig,
    PartialDumpConfig,
};

use crate::enums::BootstrapStatus;
use crate::module_config::ModuleConfigStore;

#[derive(Default)]
pub struct BootstrapState {
    status: Mutex<Option<BootstrapStatus>>,
    error: Mutex<Option<FutoError>>,
}

impl BootstrapState {
    pub fn status(&self) -> BootstrapStatus {
        self.status
            .lock()
            .ok()
            .and_then(|status| *status)
            .unwrap_or(BootstrapStatus::NotReady)
    }

    pub fn error(&self) -> Option<FutoError> {
        self.error.lock().ok().and_then(|error| error.clone())
    }

    pub fn mark_ready(&self) {
        if let Ok(mut status) = self.status.lock() {
            *status = Some(BootstrapStatus::Ready);
        }
    }

    pub fn mark_failed(&self, error: FutoError) {
        if let Ok(mut status) = self.status.lock() {
            *status = Some(BootstrapStatus::Error);
        }
        if let Ok(mut current) = self.error.lock() {
            *current = Some(error);
        }
    }
}

pub type InternalEventSink = Arc<dyn Fn(Value) + Send + Sync>;

pub struct Inner {
    pub db: PgPool,
    pub module_config: ModuleConfigStore,
    pub gateway: events::Gateway,
    pub bootstrap_state: BootstrapState,
    pub jobs: jobs::JobRuntime,
    pub schedules: services::schedule::ScheduleState,
    pub integrations: services::integrations::IntegrationsState,
    pub restic: restic::ResticState,
    pub well_known: well_known::WellKnown,
    pub cloud: cloud::CloudState,
    pub internal_events: Mutex<Option<InternalEventSink>>,
    pub shutdown: CancellationToken,
    pub pauses: Arc<AtomicUsize>,
    pub election: Mutex<Option<tokio::task::JoinHandle<()>>>,
    pub electing: tokio::sync::Mutex<()>,
    pub draining: Mutex<Option<tokio::task::JoinHandle<()>>>,
}

#[derive(Clone)]
pub struct Orchestrator(Arc<Inner>);

impl Deref for Orchestrator {
    type Target = Inner;

    fn deref(&self) -> &Inner {
        &self.0
    }
}

impl Orchestrator {
    pub fn new(db: PgPool, config: ModuleConfig) -> Self {
        let well_known = well_known::WellKnown::new(config.well_known_url.clone());
        client_headers::apply_client_headers(config.host.as_ref());
        Self(Arc::new(Inner {
            db,
            module_config: ModuleConfigStore::new(config),
            gateway: events::Gateway::default(),
            bootstrap_state: BootstrapState::default(),
            jobs: jobs::JobRuntime::default(),
            schedules: services::schedule::ScheduleState::default(),
            integrations: services::integrations::IntegrationsState::default(),
            restic: restic::ResticState::default(),
            well_known,
            cloud: cloud::CloudState::default(),
            internal_events: Mutex::new(None),
            shutdown: CancellationToken::new(),
            pauses: Arc::new(AtomicUsize::new(0)),
            election: Mutex::new(None),
            electing: tokio::sync::Mutex::new(()),
            draining: Mutex::new(None),
        }))
    }

    pub fn downgrade(&self) -> std::sync::Weak<Inner> {
        Arc::downgrade(&self.0)
    }

    pub fn upgrade(weak: &std::sync::Weak<Inner>) -> Option<Self> {
        weak.upgrade().map(Self)
    }

    pub fn config(&self) -> ModuleConfig {
        self.module_config.get()
    }

    pub fn set_internal_event_sink(&self, sink: Option<InternalEventSink>) {
        if let Ok(mut current) = self.internal_events.lock() {
            *current = sink;
        }
    }

    pub fn update_config(&self, change: impl FnOnce(&mut ModuleConfig)) {
        self.module_config.modify(change);
        client_headers::apply_client_headers(self.config().host.as_ref());
        self.on_module_config_updated();
    }

    pub fn set_external_base_url(&self, external_base_url: Option<String>) {
        self.update_config(|config| config.external_base_url = external_base_url);
    }

    pub fn set_database_hooks(&self, hooks: DatabaseHooks) {
        self.update_config(|config| config.database_hooks = Some(hooks));
    }

    pub fn set_immich_integration(&self, integration: ImmichIntegration) {
        self.update_config(|config| config.immich_integration = Some(integration));
    }

    fn on_module_config_updated(&self) {
        let orchestrator = self.clone();
        tokio::spawn(async move {
            orchestrator.cloud_on_module_config_updated().await;
            orchestrator.integrations_on_module_config_updated().await;
        });
    }

    pub fn pauses(&self) -> usize {
        self.pauses.load(Ordering::SeqCst)
    }
}
