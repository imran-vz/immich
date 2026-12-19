use std::time::Duration;

use immich_db::repos::job as job_repo;
use immich_openapi::{QueueCommand, QueueCommandDto, QueueName};
use serde_json::json;

use super::*;
use crate::jobs::runtime::tests::TestDb;
use crate::jobs::{EntityJob, PersonJob};

fn command(command: QueueCommand, force: Option<bool>) -> QueueCommandDto {
    QueueCommandDto { command, force }
}

#[test]
fn start_maps_queues_to_queue_all_jobs() {
    let cases = [
        (
            QueueName::VideoConversion,
            Some("AssetEncodeVideoQueueAll"),
            json!({ "force": true }),
        ),
        (
            QueueName::StorageTemplateMigration,
            Some("StorageTemplateMigration"),
            json!({}),
        ),
        (
            QueueName::Migration,
            Some("FileMigrationQueueAll"),
            json!({}),
        ),
        (
            QueueName::SmartSearch,
            Some("SmartSearchQueueAll"),
            json!({ "force": true }),
        ),
        (
            QueueName::DuplicateDetection,
            Some("AssetDetectDuplicatesQueueAll"),
            json!({ "force": true }),
        ),
        (
            QueueName::MetadataExtraction,
            Some("AssetExtractMetadataQueueAll"),
            json!({ "force": true }),
        ),
        (
            QueueName::Sidecar,
            Some("SidecarQueueAll"),
            json!({ "force": true }),
        ),
        (
            QueueName::ThumbnailGeneration,
            Some("AssetGenerateThumbnailsQueueAll"),
            json!({ "force": true }),
        ),
        (
            QueueName::FaceDetection,
            Some("AssetDetectFacesQueueAll"),
            json!({ "force": true }),
        ),
        (
            QueueName::FacialRecognition,
            Some("FacialRecognitionQueueAll"),
            json!({ "force": true }),
        ),
        (
            QueueName::Library,
            Some("LibraryScanQueueAll"),
            json!({ "force": true }),
        ),
        (
            QueueName::BackupDatabase,
            Some("DatabaseBackup"),
            json!({ "force": true }),
        ),
        (
            QueueName::Ocr,
            Some("OcrQueueAll"),
            json!({ "force": true }),
        ),
        (QueueName::BackgroundTask, None, json!(null)),
        (QueueName::Search, None, json!(null)),
        (QueueName::Notifications, None, json!(null)),
        (QueueName::Workflow, None, json!(null)),
        (QueueName::IntegrityCheck, None, json!(null)),
        (QueueName::Editor, None, json!(null)),
    ];
    assert_eq!(cases.len(), QueueName::ALL.len());
    for (queue, name, data) in cases {
        let item = start_item(queue, Some(true));
        assert_eq!(
            item.as_ref().map(|item| item.name().as_str()),
            name,
            "{}",
            queue.as_str()
        );
        if let Some(item) = item {
            assert_eq!(item.data().unwrap_or_default(), data, "{}", queue.as_str());
            assert_eq!(item.queue(), queue);
        }
    }
    assert_eq!(
        start_item(QueueName::SmartSearch, None).and_then(|item| item.data().ok()),
        Some(json!({}))
    );
}

#[test]
fn manual_jobs_match_as_job_item() {
    let expected = [
        (ManualJobName::PersonCleanup, "PersonCleanup", json!({})),
        (ManualJobName::TagCleanup, "TagCleanup", json!({})),
        (ManualJobName::UserCleanup, "UserDeleteCheck", json!({})),
        (ManualJobName::MemoryCleanup, "MemoryCleanup", json!({})),
        (ManualJobName::MemoryCreate, "MemoryGenerate", json!({})),
        (ManualJobName::BackupDatabase, "DatabaseBackup", json!({})),
        (
            ManualJobName::IntegrityMissingFiles,
            "IntegrityMissingFilesQueueAll",
            json!({}),
        ),
        (
            ManualJobName::IntegrityUntrackedFiles,
            "IntegrityUntrackedFilesQueueAll",
            json!({}),
        ),
        (
            ManualJobName::IntegrityChecksumMismatch,
            "IntegrityChecksumFiles",
            json!({}),
        ),
        (
            ManualJobName::IntegrityMissingFilesRefresh,
            "IntegrityMissingFilesQueueAll",
            json!({ "refreshOnly": true }),
        ),
        (
            ManualJobName::IntegrityUntrackedFilesRefresh,
            "IntegrityUntrackedFilesQueueAll",
            json!({ "refreshOnly": true }),
        ),
        (
            ManualJobName::IntegrityChecksumMismatchRefresh,
            "IntegrityChecksumFiles",
            json!({ "refreshOnly": true }),
        ),
        (
            ManualJobName::IntegrityMissingFilesDeleteAll,
            "IntegrityDeleteReportType",
            json!({ "type": "missing_file" }),
        ),
        (
            ManualJobName::IntegrityUntrackedFilesDeleteAll,
            "IntegrityDeleteReportType",
            json!({ "type": "untracked_file" }),
        ),
        (
            ManualJobName::IntegrityChecksumMismatchDeleteAll,
            "IntegrityDeleteReportType",
            json!({ "type": "checksum_mismatch" }),
        ),
    ];
    assert_eq!(expected.len(), ManualJobName::ALL.len());
    for (manual, name, data) in expected {
        let item = manual_job_item(manual);
        assert_eq!(item.name().as_str(), name);
        assert_eq!(item.data().unwrap_or_default(), data, "{}", manual.as_str());
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn commands_counts_and_resource_events() {
    let Some(db) = TestDb::create("queues", true).await else {
        return;
    };
    let ctx = &db.ctx;
    db.exec(
        r#"with cg as (insert into cluster_group default values returning id)
           insert into "user" (id, email, name, "isAdmin", "clusterGroupId")
           select '00000000-0000-0000-0000-0000000000aa', 'admin@x.y', 'a', true, id from cg"#,
    )
    .await;
    let mut events = ctx.ws.subscribe();

    let paused = run_command_legacy(
        ctx,
        QueueName::MetadataExtraction,
        command(QueueCommand::Pause, None),
    )
    .await;
    assert!(
        paused
            .as_ref()
            .is_ok_and(|response| response.queue_status.is_paused)
    );
    match tokio::time::timeout(Duration::from_secs(1), events.recv()).await {
        Ok(Ok(message)) => {
            assert_eq!(
                message.target,
                immich_core::events::ClientTarget::Rooms(vec![
                    "00000000-0000-0000-0000-0000000000aa".to_owned()
                ])
            );
            let args = message.payload.args().unwrap_or_default();
            assert_eq!(
                args[0]["changed"],
                json!(["/queues/metadataExtraction", "/jobs"])
            );
        }
        other => panic!("{other:?}"),
    }

    db.enqueue(vec![
        JobItem::SmartSearch(EntityJob::new(uuid::Uuid::from_u128(1))),
        JobItem::SmartSearch(EntityJob::new(uuid::Uuid::from_u128(2))),
        JobItem::PersonGenerateThumbnail(PersonJob::default()),
    ])
    .await;
    db.exec(
        "insert into immich_rs.job (queue, name, data, state, run_at) values
           ('smartSearch', 'SmartSearch', '{\"id\":\"00000000-0000-0000-0000-000000000003\"}', 'delayed', now() + interval '1 hour'),
           ('smartSearch', 'SmartSearch', '{\"id\":\"00000000-0000-0000-0000-000000000004\"}', 'failed', now()),
           ('smartSearch', 'SmartSearch', '{\"id\":\"00000000-0000-0000-0000-000000000005\"}', 'active', now())",
    )
    .await;

    let started = run_command_legacy(
        ctx,
        QueueName::SmartSearch,
        command(QueueCommand::Start, Some(true)),
    )
    .await;
    assert_eq!(
        started.err().map(|error| error.to_string()).as_deref(),
        Some("400 Bad Request: Job is already running")
    );
    let invalid =
        run_command_legacy(ctx, QueueName::Editor, command(QueueCommand::Start, None)).await;
    assert_eq!(
        invalid.err().map(|error| error.to_string()).as_deref(),
        Some("400 Bad Request: Invalid job name: editor")
    );

    let counts = get_many(
        ctx,
        &[
            QueueName::SmartSearch,
            QueueName::ThumbnailGeneration,
            QueueName::MetadataExtraction,
        ],
    )
    .await;
    let counts = match counts {
        Ok(counts) => counts,
        Err(error) => panic!("{error:?}"),
    };
    let summary: Vec<(QueueName, bool, i64, i64, i64, i64, i64)> = counts
        .iter()
        .map(|queue| {
            let stats = &queue.statistics;
            (
                queue.name,
                queue.is_paused,
                stats.active,
                stats.waiting,
                stats.delayed,
                stats.failed,
                stats.completed,
            )
        })
        .collect();
    assert_eq!(
        summary,
        [
            (QueueName::SmartSearch, false, 1, 2, 1, 1, 0),
            (QueueName::ThumbnailGeneration, false, 0, 0, 0, 0, 0),
            (QueueName::MetadataExtraction, true, 0, 0, 0, 0, 0),
        ]
    );

    let listed = job_repo::search_jobs(
        &ctx.db.api,
        "smartSearch",
        &["waiting", "failed"],
        SEARCH_LIMIT,
    )
    .await;
    let listed: Vec<(String, String)> = match listed {
        Ok(rows) => rows
            .into_iter()
            .map(|row| {
                (
                    row.state,
                    row.data.0["id"].as_str().unwrap_or_default().to_owned(),
                )
            })
            .collect(),
        Err(error) => panic!("{error}"),
    };
    assert_eq!(
        listed,
        [
            (
                "waiting".to_owned(),
                "00000000-0000-0000-0000-000000000002".to_owned()
            ),
            (
                "waiting".to_owned(),
                "00000000-0000-0000-0000-000000000001".to_owned()
            ),
            (
                "failed".to_owned(),
                "00000000-0000-0000-0000-000000000004".to_owned()
            ),
        ]
    );

    let emptied = run_command_legacy(
        ctx,
        QueueName::SmartSearch,
        command(QueueCommand::Empty, None),
    )
    .await;
    assert!(
        emptied
            .as_ref()
            .is_ok_and(|response| response.job_counts.waiting == 0
                && response.job_counts.delayed == 1
                && response.job_counts.failed == 1
                && response.queue_status.is_active)
    );
    let cleared = run_command_legacy(
        ctx,
        QueueName::SmartSearch,
        command(QueueCommand::ClearFailed, None),
    )
    .await;
    assert!(cleared.is_ok_and(|response| response.job_counts.failed == 0));
    let thumbnails = empty(ctx, QueueName::ThumbnailGeneration).await;
    assert_eq!(thumbnails.ok(), Some(1));

    for n in 0..1001u32 {
        let id = format!("00000000-0000-0000-0000-{n:012}");
        db.exec(&format!(
            "insert into immich_rs.job (queue, name, data, state) values ('ocr', 'Ocr', '{{\"id\":\"{id}\"}}', 'failed')"
        ))
        .await;
    }
    assert_eq!(clear_failed(ctx, QueueName::Ocr).await.ok(), Some(1001));

    assert!(
        create_manual_job(
            ctx,
            JobCreateDto {
                name: ManualJobName::BackupDatabase
            }
        )
        .await
        .is_ok()
    );
    assert!(
        create_manual_job(
            ctx,
            JobCreateDto {
                name: ManualJobName::BackupDatabase
            }
        )
        .await
        .is_ok()
    );
    let backups = job_repo::get_job_counts(&ctx.db.api, &["backupDatabase"]).await;
    assert_eq!(backups.ok().map(|counts| counts[0].waiting), Some(1));
    db.drop().await;
}
