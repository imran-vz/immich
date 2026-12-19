use std::path::PathBuf;
use std::sync::{Arc, RwLock};

use futures::future::BoxFuture;
use http::{HeaderMap, Method};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio_util::sync::CancellationToken;

use crate::db::HeldLock;
use crate::error::FutoResult;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Throttle {
    pub bytes_per_sec: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quiet_hours: Option<Value>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImmichDatabaseDumpConfig {
    pub enabled: bool,
    #[serde(rename = "keepLastAmount")]
    pub keep_last_amount: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PartialDumpConfig {
    pub enabled: Option<Value>,
    pub keep_last_amount: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImmichLibrary {
    pub id: String,
    pub name: String,
    pub import_paths: Vec<String>,
    pub exclusion_patterns: Vec<String>,
}

pub type DumpFn = Arc<dyn Fn(CancellationToken) -> BoxFuture<'static, FutoResult<String>> + Send + Sync>;
pub type CleanupFn = Arc<dyn Fn() -> BoxFuture<'static, FutoResult<()>> + Send + Sync>;
pub type RestoreFn = Arc<dyn Fn(String) -> BoxFuture<'static, FutoResult<()>> + Send + Sync>;

#[derive(Clone)]
pub struct DatabaseHooks {
    pub tag_name: String,
    pub dump: DumpFn,
    pub cleanup: Option<CleanupFn>,
    pub restore: RestoreFn,
}

pub type GetDumpConfigFn = Arc<dyn Fn() -> BoxFuture<'static, FutoResult<ImmichDatabaseDumpConfig>> + Send + Sync>;
pub type ConfigureDumpFn = Arc<dyn Fn(PartialDumpConfig) -> BoxFuture<'static, FutoResult<()>> + Send + Sync>;
pub type EnterRollbackFn =
    Arc<dyn Fn(String, String, Option<String>) -> BoxFuture<'static, FutoResult<String>> + Send + Sync>;

#[derive(Clone)]
pub struct ImmichHooks {
    pub get_immich_database_dump_config: GetDumpConfigFn,
    pub configure_immich_database_dump: ConfigureDumpFn,
    pub enter_maintenance_rollback: EnterRollbackFn,
}

#[derive(Clone)]
pub struct ImmichIntegration {
    pub data_path: String,
    pub data_folders: Vec<String>,
    pub libraries: Vec<ImmichLibrary>,
    pub hooks: ImmichHooks,
}

impl PartialEq for ImmichIntegration {
    fn eq(&self, other: &Self) -> bool {
        self.data_path == other.data_path
            && self.data_folders == other.data_folders
            && self.libraries == other.libraries
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostInfo {
    pub app: String,
    pub version: String,
}

#[derive(Debug, Clone)]
pub struct ResticEndpointsConfig {
    pub listen: String,
    pub public_url: Option<String>,
}

#[derive(Debug, Clone)]
pub struct WsHandshake {
    pub headers: HeaderMap,
    pub method: Method,
}

pub type AuthenticateFn = Arc<dyn Fn(WsHandshake) -> BoxFuture<'static, FutoResult<bool>> + Send + Sync>;

#[derive(Clone, Default)]
pub struct ModuleConfig {
    pub state_path: PathBuf,
    pub cache_path: Option<PathBuf>,
    pub restic_walk_concurrency: Option<u32>,
    pub well_known_url: Option<String>,
    pub external_base_url: Option<String>,
    pub require_ws_auth: bool,
    pub require_session: bool,
    pub require_lock: bool,
    pub development_mode: bool,
    pub throttle: Option<Throttle>,
    pub throttle_value: Option<Value>,
    pub restic_endpoints: Option<ResticEndpointsConfig>,
    pub authenticate: Option<AuthenticateFn>,
    pub clustered_events: bool,
    pub database_hooks: Option<DatabaseHooks>,
    pub immich_integration: Option<ImmichIntegration>,
    pub host: Option<HostInfo>,
}

#[derive(Default)]
pub struct ModuleConfigStore {
    config: RwLock<ModuleConfig>,
    lock: tokio::sync::Mutex<Option<HeldLock>>,
    has_lock: std::sync::atomic::AtomicBool,
}

impl ModuleConfigStore {
    pub fn new(config: ModuleConfig) -> Self {
        Self {
            config: RwLock::new(config),
            lock: tokio::sync::Mutex::new(None),
            has_lock: std::sync::atomic::AtomicBool::new(false),
        }
    }

    pub fn get(&self) -> ModuleConfig {
        match self.config.read() {
            Ok(config) => config.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        }
    }

    pub fn modify(&self, change: impl FnOnce(&mut ModuleConfig)) {
        match self.config.write() {
            Ok(mut config) => change(&mut config),
            Err(poisoned) => change(&mut poisoned.into_inner()),
        }
    }

    pub async fn acquire_lock(&self, lock: HeldLock) {
        *self.lock.lock().await = Some(lock);
        self.has_lock.store(true, std::sync::atomic::Ordering::SeqCst);
    }

    pub fn lose_lock(&self) {
        self.has_lock.store(false, std::sync::atomic::Ordering::SeqCst);
        if let Ok(mut lock) = self.lock.try_lock()
            && let Some(held) = lock.take()
        {
            drop(held);
        }
    }

    pub async fn release_held_lock(&self) {
        self.has_lock.store(false, std::sync::atomic::Ordering::SeqCst);
        let held = self.lock.lock().await.take();
        if let Some(held) = held {
            held.release().await;
        }
    }

    pub fn is_clustered(&self) -> bool {
        let config = self.get();
        config.require_lock && config.clustered_events
    }

    pub fn has_lock(&self) -> bool {
        self.has_lock.load(std::sync::atomic::Ordering::SeqCst) || !self.get().require_lock
    }

    pub fn holds_lock_handle(&self) -> bool {
        self.has_lock.load(std::sync::atomic::Ordering::SeqCst)
    }
}
