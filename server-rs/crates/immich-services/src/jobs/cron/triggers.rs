use std::collections::BTreeSet;
use std::sync::Arc;

use immich_core::enums::{DatabaseLock, ImmichWorker};
use immich_core::error::ApiResult;
use immich_db::lock::{acquire_try_lock, release_lock};
use sqlx::{Connection, PgConnection};
use tokio::sync::{broadcast, watch};
use tokio::task::JoinHandle;

use super::scheduler::CronScheduler;
use crate::ctx::Ctx;
use crate::jobs::item::JobItem;
use crate::jobs::payload::{BaseJob, FacialRecognitionQueueAllJob, IntegrityJob};
use crate::system_config::{ConfigEvent, ConfigEventKind, SystemConfig, get_config};

const LOG_TARGET: &str = "QueueService";

pub const NIGHTLY_JOBS: &str = "NightlyJobs";
pub const LIBRARY_SCAN: &str = "LibraryScan";
pub const VERSION_CHECK: &str = "VersionCheck";
pub const BACKUP_DATABASE: &str = "backupDatabase";
pub const INTEGRITY_UNTRACKED_FILES: &str = "integrityUntrackedFiles";
pub const INTEGRITY_MISSING_FILES: &str = "integrityMissingFiles";
pub const INTEGRITY_CHECKSUM_FILES: &str = "integrityChecksumFiles";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CronOptions {
    pub api: bool,
    pub microservices: bool,
    pub version_check_minute: Option<u32>,
}

impl CronOptions {
    pub fn for_workers(workers: &[ImmichWorker]) -> Self {
        Self {
            api: workers.contains(&ImmichWorker::Api),
            microservices: workers.contains(&ImmichWorker::Microservices),
            version_check_minute: None,
        }
    }
}

pub fn nightly_tasks_cron(start_time: &str) -> String {
    let mut parts = start_time.split(':').map(js_number);
    let hours = parts.next().unwrap_or(f64::NAN);
    let minutes = parts.next().unwrap_or(f64::NAN);
    format!("{} {} * * *", js_display(minutes), js_display(hours))
}

fn js_number(text: &str) -> f64 {
    immich_openapi::js::string_to_number(text)
}

fn js_display(value: f64) -> String {
    immich_openapi::js::number_to_string(value)
}

pub async fn handle_nightly_jobs(ctx: &Ctx) -> ApiResult<()> {
    let config = get_config(ctx, false).await?;
    super::super::queue_all(ctx, nightly_jobs(&config)).await
}

pub fn nightly_jobs(config: &SystemConfig) -> Vec<JobItem> {
    let mut jobs = Vec::new();
    if config.bool("nightlyTasks.databaseCleanup") {
        jobs.extend([
            JobItem::AssetDeleteCheck(BaseJob::default()),
            JobItem::UserDeleteCheck(BaseJob::default()),
            JobItem::PersonCleanup(BaseJob::default()),
            JobItem::MemoryCleanup(BaseJob::default()),
            JobItem::SessionCleanup(BaseJob::default()),
            JobItem::AuthChallengeCleanup(BaseJob::default()),
            JobItem::HlsSessionCleanup(BaseJob::default()),
            JobItem::AuditTableCleanup(BaseJob::default()),
        ]);
    }
    if config.bool("nightlyTasks.generateMemories") {
        jobs.push(JobItem::MemoryGenerate(BaseJob::default()));
    }
    if config.bool("nightlyTasks.syncQuotaUsage") {
        jobs.push(JobItem::UserSyncUsage(BaseJob::default()));
    }
    if config.bool("nightlyTasks.removeStaleUploads") {
        jobs.push(JobItem::AssetUploadCleanupQueueAll(BaseJob::default()));
    }
    if config.bool("nightlyTasks.missingThumbnails") {
        jobs.push(JobItem::AssetGenerateThumbnailsQueueAll(BaseJob::force(
            false,
        )));
    }
    if config.bool("nightlyTasks.clusterNewFaces") {
        jobs.push(JobItem::FacialRecognitionQueueAll(
            FacialRecognitionQueueAllJob {
                force: Some(false),
                nightly: Some(true),
                cluster_group_id: None,
            },
        ));
    }
    jobs
}

struct Trigger {
    name: &'static str,
    lock: DatabaseLock,
    expression: &'static str,
    enabled: &'static str,
    item: fn() -> JobItem,
}

const CONFIG_TRIGGERS: &[Trigger] = &[
    Trigger {
        name: LIBRARY_SCAN,
        lock: DatabaseLock::Library,
        expression: "library.scan.cronExpression",
        enabled: "library.scan.enabled",
        item: || JobItem::LibraryScanQueueAll(BaseJob::default()),
    },
    Trigger {
        name: BACKUP_DATABASE,
        lock: DatabaseLock::BackupDatabase,
        expression: "backup.database.cronExpression",
        enabled: "backup.database.enabled",
        item: || JobItem::DatabaseBackup(BaseJob::default()),
    },
    Trigger {
        name: INTEGRITY_UNTRACKED_FILES,
        lock: DatabaseLock::IntegrityCheck,
        expression: "integrityChecks.untrackedFiles.cronExpression",
        enabled: "integrityChecks.untrackedFiles.enabled",
        item: || JobItem::IntegrityUntrackedFilesQueueAll(IntegrityJob::default()),
    },
    Trigger {
        name: INTEGRITY_MISSING_FILES,
        lock: DatabaseLock::IntegrityCheck,
        expression: "integrityChecks.missingFiles.cronExpression",
        enabled: "integrityChecks.missingFiles.enabled",
        item: || JobItem::IntegrityMissingFilesQueueAll(IntegrityJob::default()),
    },
    Trigger {
        name: INTEGRITY_CHECKSUM_FILES,
        lock: DatabaseLock::IntegrityCheck,
        expression: "integrityChecks.checksumFiles.cronExpression",
        enabled: "integrityChecks.checksumFiles.enabled",
        item: || JobItem::IntegrityChecksumFiles(IntegrityJob::default()),
    },
];

fn enqueue_tick(
    ctx: &Ctx,
    name: &'static str,
    make: fn() -> JobItem,
) -> impl Fn() -> futures::future::BoxFuture<'static, ()> + Send + Sync + 'static {
    let ctx = ctx.clone();
    move || {
        let ctx = ctx.clone();
        Box::pin(async move {
            if let Err(error) = super::super::queue(&ctx, make()).await {
                tracing::error!(target: LOG_TARGET, "Cron job {name} failed to queue jobs: {error}");
            }
        })
    }
}

pub struct CronTriggers {
    scheduler: Arc<CronScheduler>,
    locks: Locks,
    held: BTreeSet<DatabaseLock>,
    shutdown: watch::Sender<bool>,
    listener: Option<JoinHandle<()>>,
}

impl std::fmt::Debug for CronTriggers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CronTriggers")
            .field("scheduler", &self.scheduler)
            .field("held", &self.held)
            .finish()
    }
}

#[derive(Default)]
struct Locks {
    connection: Option<PgConnection>,
    held: BTreeSet<DatabaseLock>,
}

impl Locks {
    async fn try_lock(&mut self, ctx: &Ctx, lock: DatabaseLock) -> bool {
        if self.held.contains(&lock) {
            return true;
        }
        if self.connection.is_none() {
            match ctx.db.api.acquire().await {
                Ok(connection) => self.connection = Some(connection.detach()),
                Err(error) => {
                    tracing::error!(target: LOG_TARGET, "Unable to acquire {lock:?} lock: {error}");
                    return false;
                }
            }
        }
        let Some(connection) = self.connection.as_mut() else {
            return false;
        };
        match acquire_try_lock(connection, lock).await {
            Ok(true) => {
                self.held.insert(lock);
                true
            }
            Ok(false) => false,
            Err(error) => {
                tracing::error!(target: LOG_TARGET, "Unable to acquire {lock:?} lock: {error}");
                false
            }
        }
    }

    async fn release(&mut self) {
        let Some(mut connection) = self.connection.take() else {
            return;
        };
        for lock in std::mem::take(&mut self.held) {
            if let Err(error) = release_lock(&mut connection, lock).await {
                tracing::debug!(target: LOG_TARGET, "Unable to release {lock:?} lock: {error}");
            }
        }
        let _ = connection.close().await;
    }
}

fn random_minute() -> u32 {
    u32::try_from(uuid::Uuid::new_v4().as_u128() % 60).unwrap_or(0)
}

impl CronTriggers {
    pub async fn start(ctx: &Ctx) -> Self {
        Self::start_with(ctx, CronOptions::for_workers(ctx.workers())).await
    }

    pub async fn start_with(ctx: &Ctx, options: CronOptions) -> Self {
        let scheduler = Arc::new(CronScheduler::new());
        let mut locks = Locks::default();
        let events = ctx.config.subscribe();
        let config = ctx.config.config().await;

        if options.api && locks.try_lock(ctx, DatabaseLock::NightlyJobs).await {
            let expression = nightly_tasks_cron(config.str("nightlyTasks.startTime"));
            tracing::debug!(target: LOG_TARGET, "Scheduling nightly jobs for {expression}");
            let tick_ctx = ctx.clone();
            let created = scheduler.create(NIGHTLY_JOBS, &expression, true, move || {
                let ctx = tick_ctx.clone();
                async move {
                    if let Err(error) = handle_nightly_jobs(&ctx).await {
                        tracing::error!(target: LOG_TARGET, "Unable to queue nightly jobs: {error}");
                    }
                }
            });
            if let Err(error) = created {
                tracing::error!(target: LOG_TARGET, "{error}");
            }
        }

        if options.microservices {
            for trigger in CONFIG_TRIGGERS {
                if !locks.try_lock(ctx, trigger.lock).await {
                    continue;
                }
                let created = scheduler.create(
                    trigger.name,
                    config.str(trigger.expression),
                    config.bool(trigger.enabled),
                    enqueue_tick(ctx, trigger.name, trigger.item),
                );
                if let Err(error) = created {
                    tracing::error!(target: "CronRepository", "{error}");
                }
            }

            if locks.try_lock(ctx, DatabaseLock::VersionCheck).await {
                if let Err(error) =
                    super::super::queue(ctx, JobItem::VersionCheck(BaseJob::default())).await
                {
                    tracing::error!(target: "VersionService", "Unable to queue version check: {error}");
                }
                let minute = options.version_check_minute.unwrap_or_else(random_minute);
                let expression = format!("{minute} * * * *");
                tracing::debug!(target: "VersionService", "Scheduling version check for cron {expression}");
                let created = scheduler.create(
                    VERSION_CHECK,
                    &expression,
                    true,
                    enqueue_tick(ctx, VERSION_CHECK, || {
                        JobItem::VersionCheck(BaseJob::default())
                    }),
                );
                if let Err(error) = created {
                    tracing::error!(target: "CronRepository", "{error}");
                }
            }
        }

        let held = locks.held.clone();
        let (shutdown, receiver) = watch::channel(false);
        let listener = tokio::spawn(watch_config(
            ctx.clone(),
            scheduler.clone(),
            held.clone(),
            events,
            receiver,
        ));
        Self {
            scheduler,
            locks,
            held,
            shutdown,
            listener: Some(listener),
        }
    }

    pub fn scheduler(&self) -> &CronScheduler {
        &self.scheduler
    }

    pub fn holds_lock(&self, lock: DatabaseLock) -> bool {
        self.held.contains(&lock)
    }

    pub async fn shutdown(mut self) {
        let _ = self.shutdown.send(true);
        if let Some(listener) = self.listener.take() {
            let _ = listener.await;
        }
        self.scheduler.stop_all();
        self.locks.release().await;
    }
}

impl Drop for CronTriggers {
    fn drop(&mut self) {
        let _ = self.shutdown.send(true);
        self.scheduler.stop_all();
    }
}

pub fn apply_config(
    scheduler: &CronScheduler,
    held: &BTreeSet<DatabaseLock>,
    config: &SystemConfig,
) {
    if held.contains(&DatabaseLock::NightlyJobs) {
        let expression = nightly_tasks_cron(config.str("nightlyTasks.startTime"));
        tracing::debug!(target: LOG_TARGET, "Scheduling nightly jobs for {expression}");
        if let Err(error) = scheduler.update(NIGHTLY_JOBS, Some(&expression), Some(true)) {
            tracing::error!(target: "CronRepository", "{error}");
        }
    }
    for trigger in CONFIG_TRIGGERS {
        if !held.contains(&trigger.lock) {
            continue;
        }
        let updated = scheduler.update(
            trigger.name,
            Some(config.str(trigger.expression)),
            Some(config.bool(trigger.enabled)),
        );
        if let Err(error) = updated {
            tracing::error!(target: "CronRepository", "{error}");
        }
    }
}

async fn on_config_update(
    ctx: &Ctx,
    scheduler: &CronScheduler,
    held: &BTreeSet<DatabaseLock>,
    event: &ConfigEvent,
) {
    if event.kind != ConfigEventKind::Update {
        return;
    }
    apply_config(scheduler, held, &event.new_config);
    let was_enabled = event
        .old_config
        .as_ref()
        .is_some_and(|old| old.bool("newVersionCheck.enabled"));
    if !was_enabled
        && event.new_config.bool("newVersionCheck.enabled")
        && let Err(error) =
            super::super::queue(ctx, JobItem::VersionCheck(BaseJob::default())).await
    {
        tracing::error!(target: "VersionService", "Unable to queue version check: {error}");
    }
}

async fn watch_config(
    ctx: Ctx,
    scheduler: Arc<CronScheduler>,
    held: BTreeSet<DatabaseLock>,
    mut events: broadcast::Receiver<ConfigEvent>,
    mut shutdown: watch::Receiver<bool>,
) {
    loop {
        tokio::select! {
            changed = shutdown.changed() => {
                if changed.is_err() || *shutdown.borrow() {
                    return;
                }
            }
            event = events.recv() => match event {
                Ok(event) => on_config_update(&ctx, &scheduler, &held, &event).await,
                Err(broadcast::error::RecvError::Lagged(_)) => {
                    apply_config(&scheduler, &held, ctx.config.config().await.as_ref());
                }
                Err(broadcast::error::RecvError::Closed) => return,
            },
        }
    }
}
