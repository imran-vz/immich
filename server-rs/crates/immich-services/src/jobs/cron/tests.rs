use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use chrono::{Local, TimeZone};
use immich_core::enums::DatabaseLock;
use serde_json::json;

use super::scheduler::{next_after, parse};
use super::triggers::{
    BACKUP_DATABASE, INTEGRITY_CHECKSUM_FILES, INTEGRITY_MISSING_FILES, INTEGRITY_UNTRACKED_FILES,
    LIBRARY_SCAN, NIGHTLY_JOBS, VERSION_CHECK,
};
use super::*;
use crate::jobs::JobItem;
use crate::jobs::runtime::tests::{TestDb, wait_until};
use crate::system_config::{ConfigEvent, ConfigEventKind, SystemConfig, default_config};

fn counter_tick(
    counter: &Arc<AtomicUsize>,
) -> impl Fn() -> std::future::Ready<()> + Send + Sync + 'static {
    let counter = counter.clone();
    move || {
        counter.fetch_add(1, Ordering::SeqCst);
        std::future::ready(())
    }
}

fn config_with(changes: &[(&[&str], serde_json::Value)]) -> Arc<SystemConfig> {
    let base = default_config();
    let mut value = base.value.as_ref().clone();
    for (path, new) in changes {
        let mut cursor = &mut value;
        for key in *path {
            cursor = &mut cursor[*key];
        }
        *cursor = new.clone();
    }
    Arc::new(SystemConfig {
        value: Arc::new(value),
        dto: base.dto.clone(),
    })
}

#[test]
fn nightly_expression_matches_node() {
    assert_eq!(nightly_tasks_cron("00:00"), "0 0 * * *");
    assert_eq!(nightly_tasks_cron("02:30"), "30 2 * * *");
    assert_eq!(nightly_tasks_cron("23:05"), "5 23 * * *");
    assert_eq!(nightly_tasks_cron("bad"), "NaN NaN * * *");
    assert!(parse(&nightly_tasks_cron("bad")).is_err());
}

#[test]
fn parses_five_and_six_field_expressions_in_local_time() {
    let five = match parse("0 02 * * *") {
        Ok(cron) => cron,
        Err(error) => panic!("{error}"),
    };
    let start = match Local.with_ymd_and_hms(2026, 3, 10, 1, 0, 0).single() {
        Some(start) => start,
        None => return,
    };
    let next = next_after(&five, &start);
    assert_eq!(
        next.map(|next| next.format("%Y-%m-%d %H:%M:%S").to_string()),
        Some("2026-03-10 02:00:00".to_owned())
    );
    let six = match parse("*/10 * * * * *") {
        Ok(cron) => cron,
        Err(error) => panic!("{error}"),
    };
    let next = next_after(&six, &start);
    assert_eq!(
        next.map(|next| next.format("%H:%M:%S").to_string()),
        Some("01:00:10".to_owned())
    );
    assert!(parse("0 0 * * 7").is_ok());
    assert!(parse("@daily").is_ok());
    assert!(parse("not a cron").is_err());
}

#[test]
fn nightly_jobs_follow_config_flags() {
    let names = |config: &SystemConfig| -> Vec<&'static str> {
        nightly_jobs(config)
            .iter()
            .map(|item| item.name().as_str())
            .collect()
    };
    assert_eq!(
        names(&default_config()),
        [
            "AssetDeleteCheck",
            "UserDeleteCheck",
            "PersonCleanup",
            "MemoryCleanup",
            "SessionCleanup",
            "AuthChallengeCleanup",
            "HlsSessionCleanup",
            "AuditTableCleanup",
            "MemoryGenerate",
            "UserSyncUsage",
            "AssetUploadCleanupQueueAll",
            "AssetGenerateThumbnailsQueueAll",
            "FacialRecognitionQueueAll",
        ]
    );
    let jobs = nightly_jobs(&default_config());
    let data: Vec<serde_json::Value> = jobs[11..]
        .iter()
        .map(|item| item.data().unwrap_or_default())
        .collect();
    assert_eq!(
        data,
        [
            json!({ "force": false }),
            json!({ "force": false, "nightly": true })
        ]
    );
    let off = config_with(&[
        (&["nightlyTasks", "databaseCleanup"], json!(false)),
        (&["nightlyTasks", "generateMemories"], json!(false)),
        (&["nightlyTasks", "missingThumbnails"], json!(false)),
    ]);
    assert_eq!(
        names(&off),
        [
            "UserSyncUsage",
            "AssetUploadCleanupQueueAll",
            "FacialRecognitionQueueAll"
        ]
    );
}

#[tokio::test]
async fn scheduler_fires_every_second_and_can_be_updated() {
    let scheduler = CronScheduler::new();
    let counter = Arc::new(AtomicUsize::new(0));
    assert!(
        scheduler
            .create("tick", "* * * * * *", true, counter_tick(&counter))
            .is_ok()
    );
    assert!(matches!(
        scheduler.create("tick", "* * * * * *", true, counter_tick(&counter)),
        Err(CronError::Exists(_))
    ));
    assert!(
        wait_until(Duration::from_millis(2600), || async {
            counter.load(Ordering::SeqCst) >= 2
        })
        .await
    );

    assert!(scheduler.update("tick", None, Some(false)).is_ok());
    assert!(!scheduler.is_running("tick"));
    tokio::time::sleep(Duration::from_millis(50)).await;
    let stopped_at = counter.load(Ordering::SeqCst);
    tokio::time::sleep(Duration::from_millis(1300)).await;
    assert_eq!(counter.load(Ordering::SeqCst), stopped_at);

    assert!(
        scheduler
            .update("tick", Some("0 0 1 1 *"), Some(true))
            .is_ok()
    );
    assert_eq!(scheduler.expression("tick").as_deref(), Some("0 0 1 1 *"));
    assert!(scheduler.is_running("tick"));
    tokio::time::sleep(Duration::from_millis(1300)).await;
    assert_eq!(counter.load(Ordering::SeqCst), stopped_at);

    assert!(scheduler.update("tick", Some("* * * * * *"), None).is_ok());
    assert!(
        wait_until(Duration::from_millis(2600), || async {
            counter.load(Ordering::SeqCst) > stopped_at
        })
        .await
    );
    assert!(matches!(
        scheduler.update("tick", Some("nope"), None),
        Err(CronError::Invalid { .. })
    ));
    assert!(matches!(
        scheduler.update("missing", None, Some(true)),
        Err(CronError::NotFound(_))
    ));

    let idle = Arc::new(AtomicUsize::new(0));
    assert!(
        scheduler
            .create("idle", "* * * * * *", false, counter_tick(&idle))
            .is_ok()
    );
    tokio::time::sleep(Duration::from_millis(1300)).await;
    assert_eq!(idle.load(Ordering::SeqCst), 0);
    scheduler.stop_all();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn triggers_register_crons_and_follow_config_updates() {
    let Some(db) = TestDb::create("cron", true).await else {
        return;
    };
    let triggers = CronTriggers::start_with(
        &db.ctx,
        CronOptions {
            api: true,
            microservices: true,
            version_check_minute: Some(7),
        },
    )
    .await;
    let scheduler = triggers.scheduler();
    assert_eq!(
        scheduler.names(),
        [
            LIBRARY_SCAN,
            NIGHTLY_JOBS,
            VERSION_CHECK,
            BACKUP_DATABASE,
            INTEGRITY_CHECKSUM_FILES,
            INTEGRITY_MISSING_FILES,
            INTEGRITY_UNTRACKED_FILES,
        ]
    );
    assert_eq!(
        scheduler.expression(NIGHTLY_JOBS).as_deref(),
        Some("0 0 * * *")
    );
    assert_eq!(
        scheduler.expression(VERSION_CHECK).as_deref(),
        Some("7 * * * *")
    );
    assert_eq!(
        scheduler.expression(LIBRARY_SCAN).as_deref(),
        Some("0 0 * * *")
    );
    assert_eq!(
        scheduler.expression(BACKUP_DATABASE).as_deref(),
        Some("0 02 * * *")
    );
    assert!(scheduler.is_running(BACKUP_DATABASE));
    for lock in [
        DatabaseLock::NightlyJobs,
        DatabaseLock::Library,
        DatabaseLock::BackupDatabase,
        DatabaseLock::IntegrityCheck,
        DatabaseLock::VersionCheck,
    ] {
        assert!(triggers.holds_lock(lock), "{lock:?}");
    }
    let rows = db.rows().await;
    assert_eq!(
        rows.iter().map(|row| row.name.as_str()).collect::<Vec<_>>(),
        ["VersionCheck"]
    );
    db.exec("delete from immich_rs.job").await;

    let second = CronTriggers::start_with(
        &db.ctx,
        CronOptions {
            api: true,
            microservices: true,
            version_check_minute: Some(7),
        },
    )
    .await;
    assert!(second.scheduler().names().is_empty());
    second.shutdown().await;

    db.ctx.config.emit(ConfigEvent {
        kind: ConfigEventKind::Update,
        old_config: Some(config_with(&[(
            &["newVersionCheck", "enabled"],
            json!(false),
        )])),
        new_config: config_with(&[
            (&["nightlyTasks", "startTime"], json!("03:15")),
            (&["backup", "database", "enabled"], json!(false)),
            (&["library", "scan", "cronExpression"], json!("* * * * * *")),
        ]),
    });
    let updated = wait_until(Duration::from_secs(2), || async {
        scheduler.expression(NIGHTLY_JOBS).as_deref() == Some("15 3 * * *")
    })
    .await;
    assert!(updated);
    assert!(!scheduler.is_running(BACKUP_DATABASE));
    assert!(scheduler.is_running(LIBRARY_SCAN));
    let fired = wait_until(Duration::from_secs(3), || async {
        let rows = db.rows().await;
        rows.iter().any(|row| row.name == "LibraryScanQueueAll")
            && rows.iter().any(|row| row.name == "VersionCheck")
    })
    .await;
    assert!(fired);

    let nightly = handle_nightly_jobs(&db.ctx).await;
    assert!(nightly.is_ok(), "{nightly:?}");
    let rows = db.rows().await;
    assert!(rows.iter().any(|row| row.name == "AuditTableCleanup"));
    assert!(
        rows.iter()
            .any(|row| row.name == "FacialRecognitionQueueAll")
    );
    let item = JobItem::from_parts(
        "FacialRecognitionQueueAll",
        json!({ "force": false, "nightly": true }),
    );
    assert!(item.is_ok());

    triggers.shutdown().await;
    let third = CronTriggers::start_with(
        &db.ctx,
        CronOptions {
            api: true,
            microservices: false,
            version_check_minute: None,
        },
    )
    .await;
    assert_eq!(third.scheduler().names(), [NIGHTLY_JOBS]);
    third.shutdown().await;
    db.drop().await;
}
