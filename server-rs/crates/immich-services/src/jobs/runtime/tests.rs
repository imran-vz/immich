use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use immich_core::env::Env;
use immich_core::error::ApiError;
use immich_db::Db;
use immich_db::repos::job::{self as job_repo, JobRow};
use immich_openapi::{JobName, QueueName};
use serde_json::json;
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use tokio::runtime::Handle;
use tokio::sync::{Semaphore, SemaphorePermit};
use uuid::Uuid;

use super::*;
use crate::jobs::{
    BaseJob, EntityJob, JobItem, JobSource, JobStatus, NotifyAlbumUpdateJob, queue_in,
};
use crate::ml_client::MlError;
use crate::system_config::{ConfigEvent, ConfigEventKind, SystemConfig, default_config};

const TEST_DB_URL: &str = "IMMICH_RS_TEST_DB_URL";
const DEFAULT_ADMIN_URL: &str = "postgres://postgres:postgres@127.0.0.1:5440/postgres";

static DB_SLOTS: Semaphore = Semaphore::const_new(2);

pub(crate) struct TestDb {
    admin_url: String,
    name: String,
    pub ctx: Ctx,
    _slot: SemaphorePermit<'static>,
}

impl TestDb {
    pub(crate) async fn create(suffix: &str, baseline: bool) -> Option<Self> {
        let slot = match DB_SLOTS.acquire().await {
            Ok(slot) => slot,
            Err(error) => panic!("{error}"),
        };
        let admin_url = std::env::var(TEST_DB_URL).unwrap_or_else(|_| DEFAULT_ADMIN_URL.to_owned());
        let Ok(mut admin) = PgConnection::connect(&admin_url).await else {
            eprintln!("skipping: cannot connect to {admin_url}");
            return None;
        };
        let name = format!("immich_c1b_test_{suffix}");
        for statement in [
            format!("DROP DATABASE IF EXISTS \"{name}\" WITH (FORCE)"),
            format!("CREATE DATABASE \"{name}\""),
        ] {
            let result = sqlx::raw_sql(AssertSqlSafe(statement.clone()))
                .execute(&mut admin)
                .await;
            assert!(result.is_ok(), "{statement}: {result:?}");
        }
        let _ = admin.close().await;
        let mut url = match url::Url::parse(&admin_url) {
            Ok(url) => url,
            Err(error) => panic!("{admin_url}: {error}"),
        };
        url.set_path(&format!("/{name}"));
        let env = match Env::from_vars([
            ("DB_URL", url.as_str()),
            ("IMMICH_RS_API_DB_POOL", "2"),
            ("IMMICH_RS_JOBS_DB_POOL", "4"),
        ]) {
            Ok(env) => env,
            Err(error) => panic!("env: {error}"),
        };
        let db = match Db::connect(&env).await {
            Ok(db) => db,
            Err(error) => panic!("connect: {error}"),
        };
        if baseline && let Err(error) = immich_db::ledger::apply_baseline(&db.api).await {
            panic!("baseline: {error}");
        }
        if let Err(error) = immich_db::rs_migrations::run_rs_migrations(&db.api).await {
            panic!("rs migrations: {error}");
        }
        Some(Self {
            admin_url,
            name,
            ctx: Ctx::from_db(db, env),
            _slot: slot,
        })
    }

    pub(crate) async fn rows(&self) -> Vec<JobRow> {
        match sqlx::query_as("select * from immich_rs.job order by id")
            .fetch_all(&self.ctx.db.api)
            .await
        {
            Ok(rows) => rows,
            Err(error) => panic!("{error}"),
        }
    }

    pub(crate) async fn exec(&self, sql: &str) {
        let result = sqlx::raw_sql(AssertSqlSafe(sql.to_owned()))
            .execute(&self.ctx.db.api)
            .await;
        assert!(result.is_ok(), "{sql}: {result:?}");
    }

    pub(crate) async fn enqueue(&self, items: Vec<JobItem>) {
        if let Err(error) = queue_in(&self.ctx.db.api, items).await {
            panic!("{error:?}");
        }
    }

    pub(crate) async fn drop(self) {
        self.ctx.db.close().await;
        if let Ok(mut admin) = PgConnection::connect(&self.admin_url).await {
            let _ = sqlx::raw_sql(AssertSqlSafe(format!(
                "DROP DATABASE IF EXISTS \"{}\" WITH (FORCE)",
                self.name
            )))
            .execute(&mut admin)
            .await;
        }
    }
}

pub(crate) async fn wait_until<F, Fut>(timeout: Duration, mut check: F) -> bool
where
    F: FnMut() -> Fut,
    Fut: Future<Output = bool>,
{
    let deadline = tokio::time::Instant::now() + timeout;
    loop {
        if check().await {
            return true;
        }
        if tokio::time::Instant::now() >= deadline {
            return false;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
}

fn options(queues: &[QueueName]) -> RuntimeOptions {
    RuntimeOptions {
        poll_interval: Duration::from_secs(60),
        shutdown_grace: Duration::from_millis(200),
        ml_retry_delay: Duration::from_millis(50),
        worker_threads: 2,
        queues: queues.to_vec(),
    }
}

#[derive(Clone, Default)]
struct Probe {
    running: Arc<AtomicUsize>,
    max: Arc<AtomicUsize>,
    done: Arc<AtomicUsize>,
}

impl Probe {
    fn register(&self, registry: &mut JobRegistry, name: JobName, hold: Duration) {
        let probe = self.clone();
        let result = registry.register(name, "Probe.run", move |_, _| {
            let probe = probe.clone();
            async move {
                let now = probe.running.fetch_add(1, Ordering::SeqCst) + 1;
                probe.max.fetch_max(now, Ordering::SeqCst);
                tokio::time::sleep(hold).await;
                probe.running.fetch_sub(1, Ordering::SeqCst);
                probe.done.fetch_add(1, Ordering::SeqCst);
                Ok(JobStatus::Success)
            }
        });
        assert!(result.is_ok());
    }

    fn done(&self) -> usize {
        self.done.load(Ordering::SeqCst)
    }

    fn max(&self) -> usize {
        self.max.load(Ordering::SeqCst)
    }
}

fn entity(n: u128) -> EntityJob {
    EntityJob::new(Uuid::from_u128(n))
}

fn config_with(path: &[&str], value: serde_json::Value) -> Arc<SystemConfig> {
    let base = default_config();
    let mut json = base.value.as_ref().clone();
    let mut cursor = &mut json;
    for key in path {
        cursor = &mut cursor[*key];
    }
    *cursor = value;
    Arc::new(SystemConfig {
        value: Arc::new(json),
        dto: base.dto.clone(),
    })
}

#[test]
fn concurrency_matches_queue_service_defaults() {
    let config = default_config();
    let expected = [
        (QueueName::ThumbnailGeneration, 3),
        (QueueName::MetadataExtraction, 5),
        (QueueName::VideoConversion, 1),
        (QueueName::FaceDetection, 2),
        (QueueName::FacialRecognition, 1),
        (QueueName::SmartSearch, 2),
        (QueueName::DuplicateDetection, 1),
        (QueueName::BackgroundTask, 5),
        (QueueName::StorageTemplateMigration, 1),
        (QueueName::Migration, 5),
        (QueueName::Search, 5),
        (QueueName::Sidecar, 5),
        (QueueName::Library, 5),
        (QueueName::Notifications, 5),
        (QueueName::BackupDatabase, 1),
        (QueueName::Ocr, 1),
        (QueueName::Workflow, 5),
        (QueueName::IntegrityCheck, 1),
        (QueueName::Editor, 2),
    ];
    assert_eq!(expected.len(), QueueName::ALL.len());
    for (queue, concurrency) in expected {
        assert_eq!(
            concurrency_for(&config, queue),
            concurrency,
            "{}",
            queue.as_str()
        );
    }
    let changed = config_with(&["job", "facialRecognition"], json!({ "concurrency": 9 }));
    assert_eq!(concurrency_for(&changed, QueueName::FacialRecognition), 1);
    let changed = config_with(&["job", "smartSearch", "concurrency"], json!(7));
    assert_eq!(concurrency_for(&changed, QueueName::SmartSearch), 7);
}

#[test]
fn registry_rejects_duplicates_and_lists_missing() {
    let mut registry = JobRegistry::new();
    assert!(
        registry
            .register(JobName::TagCleanup, "A", |_, _| async {
                Ok(JobStatus::Success)
            })
            .is_ok()
    );
    let duplicate = registry
        .register(JobName::TagCleanup, "B", |_, _| async {
            Ok(JobStatus::Success)
        })
        .err();
    assert_eq!(
        duplicate.map(|error| error.to_string()).as_deref(),
        Some("Failed to add job handler for B. JobName.TagCleanup is already handled by A.")
    );
    assert_eq!(registry.unregistered().len(), JobName::ALL.len() - 1);
    assert!(!registry.unregistered().contains(&JobName::TagCleanup));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrency_limit_is_honored_and_resized() {
    let Some(db) = TestDb::create("concurrency", false).await else {
        return;
    };
    let probe = Probe::default();
    let mut registry = JobRegistry::new();
    probe.register(
        &mut registry,
        JobName::SmartSearch,
        Duration::from_millis(150),
    );
    let runtime = JobRuntime::start_on(
        &Handle::current(),
        db.ctx.clone(),
        registry,
        options(&[QueueName::SmartSearch]),
    );
    db.enqueue((0..8).map(|n| JobItem::SmartSearch(entity(n))).collect())
        .await;
    assert!(wait_until(Duration::from_secs(10), || async { probe.done() == 8 }).await);
    assert_eq!(probe.max(), 2);

    tokio::time::sleep(Duration::from_millis(100)).await;
    db.ctx.config.emit(ConfigEvent {
        kind: ConfigEventKind::Update,
        old_config: Some(default_config()),
        new_config: config_with(&["job", "smartSearch", "concurrency"], json!(5)),
    });
    tokio::time::sleep(Duration::from_millis(100)).await;
    probe.max.store(0, Ordering::SeqCst);
    db.enqueue((10..20).map(|n| JobItem::SmartSearch(entity(n))).collect())
        .await;
    assert!(wait_until(Duration::from_secs(10), || async { probe.done() == 18 }).await);
    assert_eq!(probe.max(), 5);
    assert!(
        wait_until(Duration::from_secs(5), || async {
            db.rows().await.is_empty()
        })
        .await
    );

    runtime.shutdown().await;
    db.drop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn non_concurrent_queue_runs_one_at_a_time() {
    let Some(db) = TestDb::create("serial", false).await else {
        return;
    };
    let probe = Probe::default();
    let mut registry = JobRegistry::new();
    probe.register(
        &mut registry,
        JobName::AssetDetectDuplicates,
        Duration::from_millis(50),
    );
    let runtime = JobRuntime::start_on(
        &Handle::current(),
        db.ctx.clone(),
        registry,
        options(&[QueueName::DuplicateDetection]),
    );
    db.enqueue(
        (0..5)
            .map(|n| JobItem::AssetDetectDuplicates(entity(n)))
            .collect(),
    )
    .await;
    assert!(wait_until(Duration::from_secs(10), || async { probe.done() == 5 }).await);
    assert_eq!(probe.max(), 1);
    runtime.shutdown().await;
    db.drop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn notify_wakes_idle_workers_and_pause_resume_work() {
    let Some(db) = TestDb::create("pause", false).await else {
        return;
    };
    let probe = Probe::default();
    let mut registry = JobRegistry::new();
    probe.register(&mut registry, JobName::Ocr, Duration::ZERO);
    let runtime = JobRuntime::start_on(
        &Handle::current(),
        db.ctx.clone(),
        registry,
        options(&[QueueName::Ocr]),
    );
    tokio::time::sleep(Duration::from_millis(300)).await;
    db.enqueue(vec![JobItem::Ocr(entity(1))]).await;
    assert!(wait_until(Duration::from_secs(3), || async { probe.done() == 1 }).await);

    assert!(job_repo::pause(&db.ctx.db.api, "ocr").await.is_ok());
    db.enqueue(vec![JobItem::Ocr(entity(2)), JobItem::Ocr(entity(3))])
        .await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(probe.done(), 1);
    let counts = job_repo::get_job_counts(&db.ctx.db.api, &["ocr"]).await;
    let counts = match counts {
        Ok(mut counts) => counts.remove(0),
        Err(error) => panic!("{error}"),
    };
    assert_eq!(
        (counts.waiting, counts.active, counts.is_paused),
        (2, 0, true)
    );

    assert!(job_repo::resume(&db.ctx.db.api, "ocr").await.is_ok());
    assert!(wait_until(Duration::from_secs(3), || async { probe.done() == 3 }).await);
    runtime.shutdown().await;
    db.drop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn delayed_jobs_are_promoted_when_due() {
    let Some(db) = TestDb::create("delayed", false).await else {
        return;
    };
    let probe = Probe::default();
    let mut registry = JobRegistry::new();
    probe.register(&mut registry, JobName::NotifyAlbumUpdate, Duration::ZERO);
    let runtime = JobRuntime::start_on(
        &Handle::current(),
        db.ctx.clone(),
        registry,
        options(&[QueueName::Notifications]),
    );
    tokio::time::sleep(Duration::from_millis(200)).await;
    db.enqueue(vec![JobItem::NotifyAlbumUpdate(NotifyAlbumUpdateJob {
        id: Uuid::from_u128(1),
        recipient_id: Uuid::from_u128(2),
        delay: Some(800),
        ..NotifyAlbumUpdateJob::default()
    })])
    .await;
    let rows = db.rows().await;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].state, "delayed");
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert_eq!(probe.done(), 0);
    assert!(wait_until(Duration::from_secs(3), || async { probe.done() == 1 }).await);
    assert!(
        wait_until(Duration::from_secs(2), || async {
            db.rows().await.is_empty()
        })
        .await
    );
    runtime.shutdown().await;
    db.drop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn promote_delayed_reports_no_due_time_without_delayed_jobs() {
    let Some(db) = TestDb::create("next_due", false).await else {
        return;
    };
    let pool = &db.ctx.db.jobs;
    let idle = job_repo::promote_delayed(pool, "notifications").await;
    assert!(matches!(idle, Ok(None)), "{idle:?}");

    db.enqueue(vec![JobItem::NotifyAlbumUpdate(NotifyAlbumUpdateJob {
        id: Uuid::from_u128(1),
        recipient_id: Uuid::from_u128(2),
        delay: Some(60_000),
        ..NotifyAlbumUpdateJob::default()
    })])
    .await;
    let delayed = job_repo::promote_delayed(pool, "notifications").await;
    assert!(
        matches!(delayed, Ok(Some(ms)) if (1..=60_000).contains(&ms)),
        "{delayed:?}"
    );
    db.drop().await;
}

async fn committed_transactions(db: &TestDb) -> i64 {
    let committed = sqlx::query_scalar(
        "select pg_stat_get_db_xact_commit(oid) from pg_database where datname = current_database()",
    )
    .fetch_one(&db.ctx.db.api)
    .await;
    match committed {
        Ok(committed) => committed,
        Err(error) => panic!("{error}"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn idle_queues_do_not_poll_the_database() {
    let Some(db) = TestDb::create("idle", false).await else {
        return;
    };
    assert!(job_repo::pause(&db.ctx.db.api, "ocr").await.is_ok());
    let runtime = JobRuntime::start_on(
        &Handle::current(),
        db.ctx.clone(),
        JobRegistry::new(),
        options(QueueName::ALL),
    );
    tokio::time::sleep(Duration::from_millis(2500)).await;
    let before = committed_transactions(&db).await;
    tokio::time::sleep(Duration::from_secs(3)).await;
    let polled = committed_transactions(&db).await - before;
    runtime.shutdown().await;
    db.drop().await;
    assert!(polled < 20, "idle queues ran {polled} transactions in 3s");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn failures_are_kept_with_error_text() {
    let Some(db) = TestDb::create("failures", false).await else {
        return;
    };
    let mut registry = JobRegistry::new();
    let hooked = Arc::new(AtomicUsize::new(0));
    let hook_count = hooked.clone();
    registry.on_error(move |_, _, _| {
        let hook_count = hook_count.clone();
        async move {
            hook_count.fetch_add(1, Ordering::SeqCst);
        }
    });
    let registered = registry
        .register(JobName::TagCleanup, "Fail.error", |_, _| async {
            Err(ApiError::bad_request("tag cleanup exploded"))
        })
        .and_then(|registry| {
            registry.register(JobName::PersonCleanup, "Fail.panic", |_, _| async {
                if Uuid::nil().is_nil() {
                    panic!("person cleanup panicked");
                }
                Ok(JobStatus::Success)
            })
        })
        .and_then(|registry| {
            registry.register(JobName::SessionCleanup, "Fail.status", |_, _| async {
                Ok(JobStatus::Failed)
            })
        });
    assert!(registered.is_ok());
    let runtime = JobRuntime::start_on(
        &Handle::current(),
        db.ctx.clone(),
        registry,
        options(&[QueueName::BackgroundTask]),
    );
    db.enqueue(vec![
        JobItem::TagCleanup(BaseJob::default()),
        JobItem::PersonCleanup(BaseJob::default()),
        JobItem::SessionCleanup(BaseJob::default()),
        JobItem::AuditTableCleanup(BaseJob::default()),
    ])
    .await;
    db.exec(
        "insert into immich_rs.job (queue, name, data) values ('backgroundTask', 'UserDelete', '{}')",
    )
    .await;
    db.exec("select pg_notify('immich_rs_job', 'backgroundTask')")
        .await;
    let settled = wait_until(Duration::from_secs(5), || async {
        db.rows().await.iter().all(|row| row.state == "failed")
    })
    .await;
    assert!(settled);
    let rows = db.rows().await;
    let failed: Vec<(&str, Option<&str>)> = rows
        .iter()
        .map(|row| (row.name.as_str(), row.error.as_deref()))
        .collect();
    assert_eq!(failed.len(), 3, "{failed:?}");
    assert!(failed.contains(&("TagCleanup", Some("400 Bad Request: tag cleanup exploded"))));
    assert!(failed.contains(&("PersonCleanup", Some("person cleanup panicked"))));
    let invalid = failed.iter().find(|(name, _)| *name == "UserDelete");
    assert!(
        invalid
            .and_then(|(_, error)| *error)
            .is_some_and(|error| error.starts_with("Invalid job data: missing field `id`"))
    );
    assert!(rows.iter().all(|row| row.finished_at.is_some()));
    assert_eq!(hooked.load(Ordering::SeqCst), 2);

    let counts = match job_repo::get_job_counts(&db.ctx.db.api, &["backgroundTask"]).await {
        Ok(mut counts) => counts.remove(0),
        Err(error) => panic!("{error}"),
    };
    assert_eq!((counts.failed, counts.completed, counts.waiting), (3, 0, 0));
    runtime.shutdown().await;
    db.drop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn on_done_chains_follow_up_jobs() {
    let Some(db) = TestDb::create("chain", false).await else {
        return;
    };
    let probe = Probe::default();
    let mut registry = JobRegistry::new();
    probe.register(&mut registry, JobName::AssetExtractMetadata, Duration::ZERO);
    let skipped = registry.register(JobName::SidecarCheck, "Sidecar.skip", |_, _| async {
        Ok(JobStatus::Skipped)
    });
    assert!(skipped.is_ok());
    let failed = registry.register(JobName::SidecarWrite, "Sidecar.fail", |_, _| async {
        Ok(JobStatus::Failed)
    });
    assert!(failed.is_ok());
    let duplicates = Probe::default();
    duplicates.register(
        &mut registry,
        JobName::AssetDetectDuplicates,
        Duration::ZERO,
    );
    let runtime = JobRuntime::start_on(
        &Handle::current(),
        db.ctx.clone(),
        registry,
        options(&[
            QueueName::Sidecar,
            QueueName::MetadataExtraction,
            QueueName::SmartSearch,
            QueueName::DuplicateDetection,
        ]),
    );
    db.enqueue(vec![
        JobItem::SidecarCheck(entity(1)),
        JobItem::SidecarWrite(entity(2)),
        JobItem::SmartSearch(EntityJob {
            source: Some(JobSource::Upload),
            ..entity(3)
        }),
        JobItem::SmartSearch(entity(4)),
    ])
    .await;
    assert!(wait_until(Duration::from_secs(5), || async { probe.done() == 1 }).await);
    assert!(wait_until(Duration::from_secs(5), || async { duplicates.done() == 1 }).await);
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(probe.done(), 1);
    assert_eq!(duplicates.done(), 1);
    assert!(db.rows().await.is_empty());
    runtime.shutdown().await;
    db.drop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn stale_active_rows_are_recovered_at_boot() {
    let Some(db) = TestDb::create("recovery", false).await else {
        return;
    };
    db.exec(
        "insert into immich_rs.job (queue, name, data, state, started_at) values
           ('backgroundTask', 'TagCleanup', '{}', 'active', now()),
           ('backgroundTask', 'TagCleanup', '{}', 'active', now())",
    )
    .await;

    let mut other = match db.ctx.db.api.acquire().await {
        Ok(connection) => connection.detach(),
        Err(error) => panic!("{error}"),
    };
    assert!(
        sqlx::query("select pg_advisory_lock_shared($1)")
            .bind(RECOVERY_LOCK)
            .execute(&mut other)
            .await
            .is_ok()
    );
    let probe = Probe::default();
    let mut registry = JobRegistry::new();
    probe.register(&mut registry, JobName::TagCleanup, Duration::ZERO);
    let runtime = JobRuntime::start_on(
        &Handle::current(),
        db.ctx.clone(),
        registry.clone(),
        options(&[QueueName::BackgroundTask]),
    );
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(probe.done(), 0);
    assert!(db.rows().await.iter().all(|row| row.state == "active"));
    runtime.shutdown().await;
    let _ = other.close().await;

    let runtime = JobRuntime::start_on(
        &Handle::current(),
        db.ctx.clone(),
        registry,
        options(&[QueueName::BackgroundTask]),
    );
    assert!(wait_until(Duration::from_secs(5), || async { probe.done() == 2 }).await);
    assert!(
        wait_until(Duration::from_secs(2), || async {
            db.rows().await.is_empty()
        })
        .await
    );
    runtime.shutdown().await;
    db.drop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn jobs_that_keep_crashing_the_server_are_given_up() {
    let Some(db) = TestDb::create("crashes", false).await else {
        return;
    };
    db.exec(
        "insert into immich_rs.job (queue, name, data, state, started_at, crashes) values
           ('backgroundTask', 'TagCleanup', '{}', 'active', now(), 0),
           ('backgroundTask', 'PersonCleanup', '{}', 'active', now(), 1),
           ('backgroundTask', 'SessionCleanup', '{}', 'active', now(), 2)",
    )
    .await;
    let survivors = Probe::default();
    let crasher = Probe::default();
    let mut registry = JobRegistry::new();
    survivors.register(&mut registry, JobName::TagCleanup, Duration::ZERO);
    survivors.register(&mut registry, JobName::PersonCleanup, Duration::ZERO);
    crasher.register(&mut registry, JobName::SessionCleanup, Duration::ZERO);
    let runtime = JobRuntime::start_on(
        &Handle::current(),
        db.ctx.clone(),
        registry,
        options(&[QueueName::BackgroundTask]),
    );
    assert!(
        wait_until(Duration::from_secs(5), || async {
            db.rows().await.len() == 1
        })
        .await
    );
    runtime.shutdown().await;
    assert_eq!(survivors.done(), 2);
    assert_eq!(crasher.done(), 0);
    let rows = db.rows().await;
    assert_eq!(rows[0].name, "SessionCleanup");
    assert_eq!(rows[0].state, "failed");
    assert_eq!(
        rows[0].error.as_deref(),
        Some("The server stopped unexpectedly 3 times while this job was running")
    );
    assert!(rows[0].finished_at.is_some());
    db.drop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn machine_learning_outages_are_retried_once() {
    let Some(db) = TestDb::create("ml_retry", false).await else {
        return;
    };
    let recovering = Arc::new(AtomicUsize::new(0));
    let broken = Arc::new(AtomicUsize::new(0));
    let unrelated = Arc::new(AtomicUsize::new(0));
    let hooked = Arc::new(AtomicUsize::new(0));
    let mut registry = JobRegistry::new();
    let hook_count = hooked.clone();
    registry.on_error(move |_, _, _| {
        let hook_count = hook_count.clone();
        async move {
            hook_count.fetch_add(1, Ordering::SeqCst);
        }
    });
    let (first, second, third) = (recovering.clone(), broken.clone(), unrelated.clone());
    let registered = registry
        .register(JobName::TagCleanup, "Ml.recovers", move |_, _| {
            let run = first.fetch_add(1, Ordering::SeqCst);
            async move {
                if run == 0 {
                    return Err(MlError::TimedOut(Duration::from_secs(300)).into());
                }
                Ok(JobStatus::Success)
            }
        })
        .and_then(|registry| {
            registry.register(JobName::PersonCleanup, "Ml.broken", move |_, _| {
                second.fetch_add(1, Ordering::SeqCst);
                async { Err(MlError::AllFailed("request".to_owned()).into()) }
            })
        })
        .and_then(|registry| {
            registry.register(JobName::SessionCleanup, "Ml.misconfigured", move |_, _| {
                third.fetch_add(1, Ordering::SeqCst);
                async { Err(MlError::NotSetup.into()) }
            })
        });
    assert!(registered.is_ok());
    let runtime = JobRuntime::start_on(
        &Handle::current(),
        db.ctx.clone(),
        registry,
        options(&[QueueName::BackgroundTask]),
    );
    db.enqueue(vec![
        JobItem::TagCleanup(BaseJob::default()),
        JobItem::PersonCleanup(BaseJob::default()),
        JobItem::SessionCleanup(BaseJob::default()),
    ])
    .await;
    let settled = wait_until(Duration::from_secs(5), || async {
        let rows = db.rows().await;
        rows.len() == 2 && rows.iter().all(|row| row.state == "failed")
    })
    .await;
    runtime.shutdown().await;
    assert!(settled, "{:?}", db.rows().await);
    assert_eq!(recovering.load(Ordering::SeqCst), 2);
    assert_eq!(broken.load(Ordering::SeqCst), 2);
    assert_eq!(unrelated.load(Ordering::SeqCst), 1);
    assert_eq!(hooked.load(Ordering::SeqCst), 2);
    db.drop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn shutdown_requeues_interrupted_jobs() {
    let Some(db) = TestDb::create("shutdown", false).await else {
        return;
    };
    let probe = Probe::default();
    let mut registry = JobRegistry::new();
    probe.register(&mut registry, JobName::TagCleanup, Duration::from_secs(30));
    let runtime = JobRuntime::start_on(
        &Handle::current(),
        db.ctx.clone(),
        registry,
        options(&[QueueName::BackgroundTask]),
    );
    db.enqueue(vec![JobItem::TagCleanup(BaseJob::default())])
        .await;
    assert!(
        wait_until(Duration::from_secs(3), || async {
            probe.running.load(Ordering::SeqCst) == 1
        })
        .await
    );
    runtime.shutdown().await;
    let rows = db.rows().await;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].state, "waiting");
    assert_eq!(rows[0].crashes, 0);
    assert_eq!(probe.done(), 0);
    db.drop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dedicated_runtime_processes_jobs_and_unknown_jobs_are_skipped() {
    let Some(db) = TestDb::create("dedicated", false).await else {
        return;
    };
    let probe = Probe::default();
    let mut registry = JobRegistry::new();
    probe.register(&mut registry, JobName::TagCleanup, Duration::ZERO);
    let runtime = match JobRuntime::start_dedicated(
        db.ctx.clone(),
        registry,
        options(&[QueueName::BackgroundTask]),
    ) {
        Ok(runtime) => runtime,
        Err(error) => panic!("{error}"),
    };
    db.enqueue(vec![
        JobItem::TagCleanup(BaseJob::default()),
        JobItem::AuditTableCleanup(BaseJob::default()),
    ])
    .await;
    assert!(wait_until(Duration::from_secs(5), || async { probe.done() == 1 }).await);
    assert!(
        wait_until(Duration::from_secs(5), || async {
            db.rows().await.is_empty()
        })
        .await
    );
    runtime.shutdown().await;
    db.drop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn thumbnail_completion_queues_ml_jobs_and_notifies() {
    let Some(db) = TestDb::create("thumbs", true).await else {
        return;
    };
    let owner = Uuid::from_u128(0xa1);
    let asset = Uuid::from_u128(0xb1);
    db.exec(&format!(
        r#"with cg as (insert into cluster_group default values returning id)
             insert into "user" (id, email, name, "clusterGroupId") select '{owner}', 'a@b.c', 'a', id from cg;
           insert into asset (id, "ownerId", type, "originalPath", "fileCreatedAt", "fileModifiedAt", "localDateTime", checksum, "checksumAlgorithm", "originalFileName")
             values ('{asset}', '{owner}', 'VIDEO', '/x.mp4', now(), now(), now(), '\x01', 'sha1', 'x.mp4');
           insert into asset_exif ("assetId", make) values ('{asset}', 'Acme');"#
    ))
    .await;
    let mut events = db.ctx.ws.subscribe();
    let mut registry = JobRegistry::new();
    let done = registry.register(
        JobName::AssetGenerateThumbnails,
        "Media.thumbs",
        |_, _| async { Ok(JobStatus::Success) },
    );
    assert!(done.is_ok());
    let runtime = JobRuntime::start_on(
        &Handle::current(),
        db.ctx.clone(),
        registry,
        options(&[QueueName::ThumbnailGeneration]),
    );
    db.enqueue(vec![JobItem::AssetGenerateThumbnails(EntityJob {
        source: Some(JobSource::Upload),
        ..EntityJob::new(asset)
    })])
    .await;
    let queued = wait_until(Duration::from_secs(5), || async {
        db.rows().await.len() == 4
    })
    .await;
    assert!(queued);
    let mut names: Vec<String> = db.rows().await.into_iter().map(|row| row.name).collect();
    names.sort();
    assert_eq!(
        names,
        ["AssetDetectFaces", "AssetEncodeVideo", "Ocr", "SmartSearch"]
    );
    let mut seen = Vec::new();
    for _ in 0..2 {
        match tokio::time::timeout(Duration::from_secs(2), events.recv()).await {
            Ok(Ok(message)) => seen.push(message.payload.name()),
            other => panic!("{other:?}"),
        }
    }
    assert_eq!(seen, ["on_upload_success", "AssetUploadReadyV2"]);
    runtime.shutdown().await;
    db.drop().await;
}
