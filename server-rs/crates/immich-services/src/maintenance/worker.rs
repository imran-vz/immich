use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use http::HeaderMap;
use immich_core::enums::{DatabaseLock, ImmichCookie, SystemMetadataKey};
use immich_core::error::{ApiError, ApiResult};
use immich_db::HeldLock;
use immich_openapi::{MaintenanceAction, SetMaintenanceModeDto};
use serde_json::{Map, Value, json};
use tokio::sync::{broadcast, mpsc};
use tokio::task::JoinHandle;

use super::jwt;
use crate::auth::token::{cookie_value, is_cross_origin_request};
use crate::ctx::Ctx;
use crate::database_backup::{BackupError, RestoreTask, restore_database_backup};
use crate::notification::get_external_domain;
use crate::system_metadata::{get_value, set_value};

const LOG_TARGET: &str = "MaintenanceWorkerService";
const WEBSOCKET_TARGET: &str = "MaintenanceWebsocketRepository";
const APP_RESTART_CHANNEL: &str = "immich_app_restart";
pub const PUBLIC_ROOM: &str = "public";
pub const PRIVATE_ROOM: &str = "private";
pub const STATUS_EVENT: &str = "MaintenanceStatusV1";
pub const RESTART_EVENT: &str = "AppRestartV1";
const PUBLIC_ERROR: &str = "Something went wrong, see logs!";
const FUTO_BACKUPS_WAIT_ATTEMPTS: usize = 100;

#[derive(Debug, Clone, PartialEq)]
pub enum MessageTarget {
    Room(&'static str),
    Broadcast,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MaintenanceMessage {
    pub target: MessageTarget,
    pub event: &'static str,
    pub payload: Value,
}

fn action_name(action: MaintenanceAction) -> &'static str {
    match action {
        MaintenanceAction::Start => "start",
        MaintenanceAction::End => "end",
        MaintenanceAction::SelectDatabaseRestore => "select_database_restore",
        MaintenanceAction::RestoreDatabase => "restore_database",
        MaintenanceAction::Rollback => "rollback",
    }
}

pub fn status_value(action: MaintenanceAction, extra: Vec<(&str, Value)>) -> Value {
    let mut map = Map::new();
    map.insert("active".to_owned(), Value::Bool(true));
    map.insert("action".to_owned(), json!(action_name(action)));
    for (key, value) in extra {
        map.insert(key.to_owned(), value);
    }
    Value::Object(map)
}

fn progress_value(value: f64) -> Value {
    if value.is_finite() && value.fract() == 0.0 && value.abs() < 9e15 {
        json!(value as i64)
    } else {
        serde_json::Number::from_f64(value)
            .map(Value::Number)
            .unwrap_or(Value::Null)
    }
}

pub fn public_status(status: &Value) -> Value {
    let mut status = status.clone();
    if let Some(map) = status.as_object_mut()
        && map
            .get("error")
            .and_then(Value::as_str)
            .is_some_and(|error| !error.is_empty())
    {
        map.insert("error".to_owned(), json!(PUBLIC_ERROR));
    }
    status
}

pub struct FutoBackupsRollback {
    pub job_id: String,
    pub task: futures::future::BoxFuture<'static, Result<(), String>>,
    pub immich_backup_file_name: Option<String>,
}

pub trait FutoBackupsHooks: Send + Sync {
    fn restore_snapshot_inplace(
        &self,
        repository_id: String,
        snapshot_id: String,
    ) -> futures::future::BoxFuture<'static, Result<FutoBackupsRollback, String>>;
    fn pause_leadership(&self) -> bool;
    fn resume_leadership(&self, was_leader: bool) -> futures::future::BoxFuture<'static, ()>;
}

pub struct MaintenanceWorker {
    futo_backups: Mutex<Option<Arc<dyn FutoBackupsHooks>>>,
    ctx: Ctx,
    secret: String,
    status: Mutex<Value>,
    events: broadcast::Sender<MaintenanceMessage>,
    restart: mpsc::Sender<()>,
    lock: tokio::sync::Mutex<Option<HeldLock>>,
    tasks: Mutex<Vec<JoinHandle<()>>>,
    in_flight: AtomicUsize,
}

impl std::fmt::Debug for MaintenanceWorker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MaintenanceWorker")
            .field("status", &self.status())
            .finish()
    }
}

impl MaintenanceWorker {
    pub async fn init(ctx: &Ctx, restart: mpsc::Sender<()>) -> ApiResult<Arc<Self>> {
        let state = get_value(ctx, SystemMetadataKey::MaintenanceMode)
            .await?
            .unwrap_or(Value::Null);
        let secret = match state.get("secret") {
            Some(Value::String(secret)) => secret.clone(),
            _ => String::new(),
        };
        let action: Option<SetMaintenanceModeDto> = state
            .get("action")
            .filter(|action| !action.is_null())
            .and_then(|action| serde_json::from_value(action.clone()).ok());
        let current = action
            .as_ref()
            .map(|action| action.action)
            .unwrap_or(MaintenanceAction::Start);

        crate::storage::set_media_location(ctx.env.detect_media_location());
        let (events, _) = broadcast::channel(256);
        let worker = Arc::new(Self {
            futo_backups: Mutex::new(None),
            ctx: ctx.clone(),
            secret,
            status: Mutex::new(status_value(current, Vec::new())),
            events,
            restart,
            lock: tokio::sync::Mutex::new(None),
            tasks: Mutex::new(Vec::new()),
            in_flight: AtomicUsize::new(0),
        });
        worker.log_secret().await;
        if let Some(action) = action {
            worker.spawn_action(action);
        }
        Ok(worker)
    }

    pub fn subscribe(&self) -> broadcast::Receiver<MaintenanceMessage> {
        self.events.subscribe()
    }

    pub fn status(&self) -> Value {
        match self.status.lock() {
            Ok(status) => status.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        }
    }

    pub fn public_status(&self) -> Value {
        public_status(&self.status())
    }

    async fn log_secret(&self) {
        let config = self.ctx.config.config().await;
        let base_url = get_external_domain(&config.dto.server);
        let mut data = Map::new();
        data.insert("username".to_owned(), json!("immich-admin"));
        let token = jwt::sign(&self.secret, &data, chrono::Utc::now().timestamp());
        tracing::info!(
            target: LOG_TARGET,
            "\n\n\u{1f6a7} Immich is in maintenance mode, you can log in using the following URL:\n{base_url}/maintenance?token={token}\n"
        );
    }

    pub fn login(&self, token: Option<&str>) -> ApiResult<Map<String, Value>> {
        let Some(token) = token.filter(|token| !token.is_empty()) else {
            return Err(ApiError::unauthorized("Missing JWT Token"));
        };
        jwt::verify(token, &self.secret, chrono::Utc::now().timestamp())
            .ok_or_else(|| ApiError::unauthorized("Invalid JWT Token"))
    }

    pub fn authenticate(&self, headers: &HeaderMap, method: &str) -> ApiResult<Map<String, Value>> {
        if is_cross_origin_request(headers, Some(method)) {
            return Err(ApiError::forbidden("Cross-origin request blocked"));
        }
        self.login(Self::cookie_token(headers).as_deref())
    }

    pub fn cookie_token(headers: &HeaderMap) -> Option<String> {
        cookie_value(headers, ImmichCookie::MaintenanceToken.as_str())
    }

    pub fn status_for(&self, token: Option<&str>) -> Value {
        match self.login(token) {
            Ok(_) => self.status(),
            Err(_) => self.public_status(),
        }
    }

    pub fn connect_status(&self, is_authenticated: bool) -> Value {
        if is_authenticated {
            self.status()
        } else {
            self.public_status()
        }
    }

    fn send(&self, target: MessageTarget, event: &'static str, payload: Value) {
        self.in_flight.fetch_add(1, Ordering::SeqCst);
        let sent = self.events.send(MaintenanceMessage {
            target,
            event,
            payload,
        });
        if sent.is_err() {
            self.delivered(1);
        }
    }

    pub fn delivered(&self, count: usize) {
        let mut current = self.in_flight.load(Ordering::SeqCst);
        while let Err(actual) = self.in_flight.compare_exchange_weak(
            current,
            current.saturating_sub(count),
            Ordering::SeqCst,
            Ordering::SeqCst,
        ) {
            current = actual;
        }
    }

    pub fn set_futo_backups(&self, hooks: Arc<dyn FutoBackupsHooks>) {
        match self.futo_backups.lock() {
            Ok(mut current) => *current = Some(hooks),
            Err(poisoned) => *poisoned.into_inner() = Some(hooks),
        }
    }

    fn futo_backups(&self) -> Option<Arc<dyn FutoBackupsHooks>> {
        match self.futo_backups.lock() {
            Ok(current) => current.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        }
    }

    async fn wait_for_futo_backups(&self) -> Option<Arc<dyn FutoBackupsHooks>> {
        for _ in 0..FUTO_BACKUPS_WAIT_ATTEMPTS {
            if let Some(hooks) = self.futo_backups() {
                return Some(hooks);
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
        self.futo_backups()
    }

    pub fn has_pending_events(&self) -> bool {
        self.in_flight.load(Ordering::SeqCst) > 0
    }

    pub fn set_status(&self, status: Value) {
        match self.status.lock() {
            Ok(mut current) => *current = status.clone(),
            Err(poisoned) => *poisoned.into_inner() = status.clone(),
        }
        self.send(
            MessageTarget::Room(PRIVATE_ROOM),
            STATUS_EVENT,
            status.clone(),
        );
        self.send(
            MessageTarget::Room(PUBLIC_ROOM),
            STATUS_EVENT,
            public_status(&status),
        );
    }

    fn spawn_action(self: &Arc<Self>, action: SetMaintenanceModeDto) {
        let worker = self.clone();
        let task = tokio::spawn(async move {
            if let Err(error) = worker.run_action(&action).await {
                tracing::error!(target: LOG_TARGET, "{error}");
            }
        });
        match self.tasks.lock() {
            Ok(mut tasks) => tasks.push(task),
            Err(poisoned) => poisoned.into_inner().push(task),
        }
    }

    pub fn set_action(self: &Arc<Self>, action: SetMaintenanceModeDto) {
        self.set_status(status_value(action.action, Vec::new()));
        self.spawn_action(action);
    }

    async fn run_action(&self, action: &SetMaintenanceModeDto) -> ApiResult<()> {
        match action.action {
            MaintenanceAction::Start | MaintenanceAction::SelectDatabaseRestore => Ok(()),
            MaintenanceAction::End => self.end_maintenance().await,
            MaintenanceAction::RestoreDatabase => self.run_restore_database(action).await,
            MaintenanceAction::Rollback => self.run_rollback(action).await,
        }
    }

    async fn acquire_lock(&self) -> ApiResult<bool> {
        let mut held = self.lock.lock().await;
        if held.is_some() {
            return Ok(true);
        }
        match self
            .ctx
            .db
            .try_lock(DatabaseLock::MaintenanceOperation)
            .await?
        {
            Some(lock) => {
                *held = Some(lock);
                Ok(true)
            }
            None => Ok(false),
        }
    }

    async fn begin_operation(&self, action: &SetMaintenanceModeDto) -> ApiResult<bool> {
        if !self.acquire_lock().await? {
            return Ok(false);
        }
        tracing::info!(target: LOG_TARGET, "Running maintenance action {}", action_name(action.action));
        set_value(
            &self.ctx,
            SystemMetadataKey::MaintenanceMode,
            &json!({
                "isMaintenanceMode": true,
                "secret": self.secret,
                "action": { "action": "start" },
            }),
        )
        .await?;
        Ok(true)
    }

    fn report_error(&self, action: MaintenanceAction, error: &BackupError) {
        tracing::error!(target: LOG_TARGET, "Encountered error running action: {error}");
        self.set_status(status_value(
            action,
            vec![
                ("task", json!("error")),
                ("error", json!(error.to_string())),
            ],
        ));
    }

    async fn run_restore_database(&self, action: &SetMaintenanceModeDto) -> ApiResult<()> {
        if !self.begin_operation(action).await? {
            return Ok(());
        }
        let result = match action.restore_backup_filename.as_deref() {
            Some(filename) if !filename.is_empty() => self.restore_backup(filename).await,
            _ => Err(BackupError::Message(
                "Expected restoreBackupFilename but it's missing!".to_owned(),
            )),
        };
        if let Err(error) = result {
            self.report_error(action.action, &error);
        }
        Ok(())
    }

    async fn restore_backup(&self, filename: &str) -> Result<(), BackupError> {
        self.set_status(status_value(
            MaintenanceAction::RestoreDatabase,
            vec![("task", json!("ready")), ("progress", json!(0))],
        ));
        let futo_backups = self.futo_backups();
        let was_leader = futo_backups
            .as_ref()
            .is_some_and(|hooks| hooks.pause_leadership());
        let restored =
            restore_database_backup(&self.ctx, filename, |task: RestoreTask, progress: f64| {
                self.set_status(status_value(
                    MaintenanceAction::RestoreDatabase,
                    vec![
                        ("progress", progress_value(progress)),
                        ("task", json!(task.as_str())),
                    ],
                ));
            })
            .await;
        if let Some(hooks) = futo_backups {
            hooks.resume_leadership(was_leader).await;
        }
        restored?;
        self.set_status(status_value(MaintenanceAction::End, Vec::new()));
        self.end_maintenance()
            .await
            .map_err(|error| BackupError::Message(error.to_string()))
    }

    async fn run_rollback(&self, action: &SetMaintenanceModeDto) -> ApiResult<()> {
        if !self.begin_operation(action).await? {
            return Ok(());
        }
        let result = match (
            action.rollback_repository_id.as_deref(),
            action.rollback_snapshot_id.as_deref(),
        ) {
            (Some(repository_id), Some(snapshot_id)) => {
                self.rollback(repository_id, snapshot_id).await
            }
            _ => Err(BackupError::Message(
                "Expected rollbackRepositoryId and rollbackSnapshotId but they're missing!"
                    .to_owned(),
            )),
        };
        if let Err(error) = result {
            tracing::error!(target: LOG_TARGET, "Encountered error running action: {error}");
            let job_id = self.status().get("futoBackupsJobId").cloned();
            let mut extra = vec![
                ("task", json!("error")),
                ("error", json!(error.to_string())),
            ];
            if let Some(job_id) = job_id {
                extra.push(("futoBackupsJobId", job_id));
            }
            self.set_status(status_value(action.action, extra));
        }
        Ok(())
    }

    async fn rollback(&self, repository_id: &str, snapshot_id: &str) -> Result<(), BackupError> {
        self.set_status(status_value(MaintenanceAction::Rollback, Vec::new()));
        let hooks = self.wait_for_futo_backups().await.ok_or_else(|| {
            BackupError::Message("FUTO backups are not supported by this server".to_owned())
        })?;
        let started = hooks
            .restore_snapshot_inplace(repository_id.to_owned(), snapshot_id.to_owned())
            .await
            .map_err(BackupError::Message)?;
        self.set_status(status_value(
            MaintenanceAction::Rollback,
            vec![("futoBackupsJobId", json!(started.job_id))],
        ));
        started.task.await.map_err(BackupError::Message)?;
        let Some(file_name) = started.immich_backup_file_name else {
            self.set_status(status_value(
                MaintenanceAction::SelectDatabaseRestore,
                Vec::new(),
            ));
            return Ok(());
        };
        let file_name = std::path::Path::new(&file_name).file_name().map_or_else(
            || file_name.clone(),
            |name| name.to_string_lossy().into_owned(),
        );
        self.restore_backup(&file_name).await
    }

    async fn end_maintenance(&self) -> ApiResult<()> {
        let state = json!({ "isMaintenanceMode": false });
        set_value(&self.ctx, SystemMetadataKey::MaintenanceMode, &state).await?;
        self.restart_with(state);
        Ok(())
    }

    fn restart_with(&self, state: Value) {
        self.send(MessageTarget::Broadcast, RESTART_EVENT, state);
        if self.restart.try_send(()).is_err() {
            tracing::debug!(target: LOG_TARGET, "Restart already pending");
        }
    }

    pub fn listen_for_restart(self: &Arc<Self>) {
        let worker = self.clone();
        let pool = self.ctx.db.api.clone();
        let task = tokio::spawn(async move {
            let mut listener = match sqlx::postgres::PgListener::connect_with(&pool).await {
                Ok(listener) => listener,
                Err(error) => {
                    tracing::error!(target: WEBSOCKET_TARGET, "Unable to listen for restart notifications: {error}");
                    return;
                }
            };
            if let Err(error) = listener.listen(APP_RESTART_CHANNEL).await {
                tracing::error!(target: WEBSOCKET_TARGET, "Unable to listen for restart notifications: {error}");
                return;
            }
            while let Ok(notification) = listener.recv().await {
                let state = serde_json::from_str::<Value>(notification.payload())
                    .unwrap_or_else(|_| json!({ "isMaintenanceMode": false }));
                tracing::info!(target: WEBSOCKET_TARGET, "Restarting due to event... {state}");
                worker.restart_with(state);
            }
        });
        match self.tasks.lock() {
            Ok(mut tasks) => tasks.push(task),
            Err(poisoned) => poisoned.into_inner().push(task),
        }
    }

    pub async fn shutdown(&self) {
        let tasks = match self.tasks.lock() {
            Ok(mut tasks) => std::mem::take(&mut *tasks),
            Err(poisoned) => std::mem::take(&mut *poisoned.into_inner()),
        };
        for task in tasks {
            task.abort();
        }
        if let Some(lock) = self.lock.lock().await.take()
            && let Err(error) = lock.release().await
        {
            tracing::debug!(target: LOG_TARGET, "Unable to release maintenance lock: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statuses_keep_node_key_order() {
        let status = status_value(
            MaintenanceAction::RestoreDatabase,
            vec![
                ("progress", progress_value(0.05)),
                ("task", json!("backup")),
            ],
        );
        assert_eq!(
            status.to_string(),
            r#"{"active":true,"action":"restore_database","progress":0.05,"task":"backup"}"#
        );
        let error = status_value(
            MaintenanceAction::RestoreDatabase,
            vec![
                ("task", json!("error")),
                ("error", json!("Error: IM CORRUPTED")),
            ],
        );
        assert_eq!(
            public_status(&error).to_string(),
            r#"{"active":true,"action":"restore_database","task":"error","error":"Something went wrong, see logs!"}"#
        );
        assert_eq!(progress_value(1.0), json!(1));
        assert_eq!(progress_value(f64::NAN), Value::Null);
    }
}
