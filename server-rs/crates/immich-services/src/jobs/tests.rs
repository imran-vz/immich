use std::collections::BTreeMap;

use immich_openapi::{IntegrityReport, JobName, QueueName, WorkflowTrigger};
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, Connection, PgConnection, PgPool};
use uuid::Uuid;

use super::*;

const NODE_ON_JOB: &str = "
AssetDelete backgroundTask
AssetDeleteCheck backgroundTask
AssetDetectDuplicates duplicateDetection
AssetDetectDuplicatesQueueAll duplicateDetection
AssetDetectFaces faceDetection
AssetDetectFacesQueueAll faceDetection
AssetEditThumbnailGeneration editor
AssetEmptyTrash backgroundTask
AssetEncodeVideo videoConversion
AssetEncodeVideoQueueAll videoConversion
AssetExtractMetadata metadataExtraction
AssetExtractMetadataQueueAll metadataExtraction
AssetFileMigration migration
AssetGenerateThumbnails thumbnailGeneration
AssetGenerateThumbnailsQueueAll thumbnailGeneration
AssetUploadCleanup backgroundTask
AssetUploadCleanupQueueAll backgroundTask
AuditTableCleanup backgroundTask
AuthChallengeCleanup backgroundTask
DatabaseBackup backupDatabase
FacialRecognition facialRecognition
FacialRecognitionQueueAll facialRecognition
FileDelete backgroundTask
FileMigrationQueueAll migration
HlsSessionCleanup backgroundTask
IntegrityChecksumFiles integrityCheck
IntegrityChecksumFilesRefresh integrityCheck
IntegrityDeleteReports integrityCheck
IntegrityDeleteReportType integrityCheck
IntegrityMissingFiles integrityCheck
IntegrityMissingFilesQueueAll integrityCheck
IntegrityMissingFilesRefresh integrityCheck
IntegrityUntrackedFiles integrityCheck
IntegrityUntrackedFilesQueueAll integrityCheck
IntegrityUntrackedRefresh integrityCheck
LibraryDelete library
LibraryDeleteCheck library
LibraryOfflineAssets library
LibraryScanQueueAll library
LibrarySyncFiles library
LibrarySyncFilesQueueAll library
MemoryCleanup backgroundTask
MemoryGenerate backgroundTask
NotificationsCleanup backgroundTask
NotifyAlbumInvite notifications
NotifyAlbumUpdate notifications
NotifyUserSignup notifications
Ocr ocr
OcrQueueAll ocr
PersonCleanup backgroundTask
PersonFileMigration migration
PersonGenerateThumbnail thumbnailGeneration
SendApprise notifications
SendMail notifications
SessionCleanup backgroundTask
SidecarCheck sidecar
SidecarQueueAll sidecar
SidecarWrite sidecar
SmartSearch smartSearch
SmartSearchQueueAll smartSearch
StorageTemplateMigration storageTemplateMigration
StorageTemplateMigrationSingle storageTemplateMigration
TagCleanup backgroundTask
UserDelete backgroundTask
UserDeleteCheck backgroundTask
UserSyncUsage backgroundTask
VersionCheck backgroundTask
WorkflowAssetTrigger workflow
";

fn node_table() -> BTreeMap<String, String> {
    NODE_ON_JOB
        .lines()
        .filter_map(|line| line.split_once(' '))
        .map(|(name, queue)| (name.to_owned(), queue.to_owned()))
        .collect()
}

fn id(n: u128) -> Uuid {
    Uuid::from_u128(n)
}

fn sample(name: JobName) -> JobItem {
    let data = match name {
        JobName::AssetDelete => json!({ "id": id(1), "deleteOnDisk": true }),
        JobName::PersonFileMigration | JobName::PersonGenerateThumbnail => {
            json!({ "ownerId": id(1), "personGroupId": id(2) })
        }
        JobName::LibrarySyncFiles | JobName::LibraryOfflineAssets => {
            json!({ "libraryId": id(1), "paths": ["/a"] })
        }
        JobName::FileDelete => json!({ "files": ["/a", null] }),
        JobName::SendMail => json!({ "to": "a", "subject": "b", "html": "c", "text": "d" }),
        JobName::SendApprise => json!({ "recipientId": id(1), "title": "t", "body": "b" }),
        JobName::NotifyAlbumInvite => {
            json!({ "id": id(1), "recipientId": id(2), "senderName": "s" })
        }
        JobName::NotifyAlbumUpdate => json!({ "id": id(1), "recipientId": id(2) }),
        JobName::WorkflowAssetTrigger => {
            json!({ "workflowId": id(1), "assetId": id(2), "trigger": "AssetCreate" })
        }
        JobName::IntegrityUntrackedFiles => json!({ "type": "asset", "paths": [] }),
        JobName::IntegrityUntrackedRefresh
        | JobName::IntegrityMissingFiles
        | JobName::IntegrityMissingFilesRefresh
        | JobName::IntegrityChecksumFilesRefresh => json!({ "items": [] }),
        JobName::IntegrityDeleteReports => json!({ "reports": [] }),
        JobName::AssetEncodeVideo
        | JobName::AssetGenerateThumbnails
        | JobName::UserDelete
        | JobName::StorageTemplateMigrationSingle
        | JobName::AssetFileMigration
        | JobName::AssetExtractMetadata
        | JobName::SidecarCheck
        | JobName::SidecarWrite
        | JobName::AssetDetectFaces
        | JobName::FacialRecognition
        | JobName::SmartSearch
        | JobName::AssetDetectDuplicates
        | JobName::AssetUploadCleanup
        | JobName::LibrarySyncFilesQueueAll
        | JobName::LibraryDelete
        | JobName::NotifyUserSignup
        | JobName::Ocr
        | JobName::AssetEditThumbnailGeneration => json!({ "id": id(1) }),
        _ => json!({}),
    };
    match JobItem::from_parts(name.as_str(), data) {
        Ok(item) => item,
        Err(error) => panic!("{}: {error}", name.as_str()),
    }
}

fn data(item: &JobItem) -> Value {
    match item.data() {
        Ok(value) => value,
        Err(error) => panic!("{error}"),
    }
}

#[test]
fn every_job_name_maps_to_the_node_queue() {
    let node = node_table();
    assert_eq!(node.len(), JobName::ALL.len());
    for name in JobName::ALL {
        let expected = node.get(name.as_str()).map(String::as_str);
        assert_eq!(
            Some(queue_for(*name).as_str()),
            expected,
            "{}",
            name.as_str()
        );
    }
}

#[test]
fn every_job_name_has_a_variant_that_round_trips() {
    for name in JobName::ALL {
        let item = sample(*name);
        assert_eq!(item.name(), *name);
        assert_eq!(item.queue(), queue_for(*name));
        let tagged = match serde_json::to_value(&item) {
            Ok(value) => value,
            Err(error) => panic!("{error}"),
        };
        assert_eq!(tagged["name"], json!(name.as_str()));
        let back = JobItem::from_parts(name.as_str(), data(&item));
        assert_eq!(back.ok(), Some(item));
    }
}

#[test]
fn missing_data_deserializes_like_bullmq_empty_object() {
    let item = JobItem::from_parts("AuditTableCleanup", Value::Null);
    assert_eq!(
        item.ok(),
        Some(JobItem::AuditTableCleanup(BaseJob::default()))
    );
    assert_eq!(data(&JobItem::VersionCheck(BaseJob::default())), json!({}));
    assert!(JobItem::from_parts("NotAJob", json!({})).is_err());
    assert!(JobItem::from_parts("AssetGenerateThumbnails", json!({})).is_err());
}

#[test]
fn payload_shapes_match_node() {
    let asset = id(0xa);
    let user = id(0xb);
    let cases = [
        (
            JobItem::AssetGenerateThumbnails(EntityJob {
                id: asset,
                notify: Some(true),
                ..EntityJob::default()
            }),
            json!({ "id": asset, "notify": true }),
        ),
        (
            JobItem::AssetExtractMetadata(EntityJob {
                id: asset,
                source: Some(JobSource::Upload),
                ..EntityJob::default()
            }),
            json!({ "id": asset, "source": "upload" }),
        ),
        (
            JobItem::StorageTemplateMigrationSingle(EntityJob {
                id: asset,
                source: Some(JobSource::SidecarWrite),
                ..EntityJob::default()
            }),
            json!({ "source": "sidecar-write", "id": asset }),
        ),
        (JobItem::SmartSearch(asset.into()), json!({ "id": asset })),
        (
            JobItem::AssetDelete(AssetDeleteJob {
                id: asset,
                delete_on_disk: true,
                ..AssetDeleteJob::default()
            }),
            json!({ "id": asset, "deleteOnDisk": true }),
        ),
        (
            JobItem::UserDelete(EntityJob {
                id: user,
                force: Some(false),
                ..EntityJob::default()
            }),
            json!({ "id": user, "force": false }),
        ),
        (
            JobItem::FacialRecognition(DeferrableJob {
                id: asset,
                deferred: Some(false),
                ..DeferrableJob::default()
            }),
            json!({ "id": asset, "deferred": false }),
        ),
        (
            JobItem::FacialRecognitionQueueAll(FacialRecognitionQueueAllJob {
                force: Some(false),
                nightly: Some(true),
                cluster_group_id: None,
            }),
            json!({ "force": false, "nightly": true }),
        ),
        (
            JobItem::FacialRecognitionQueueAll(FacialRecognitionQueueAllJob {
                cluster_group_id: Some(user),
                force: Some(true),
                nightly: None,
            }),
            json!({ "clusterGroupId": user, "force": true }),
        ),
        (
            JobItem::SmartSearchQueueAll(BaseJob::force(true)),
            json!({ "force": true }),
        ),
        (JobItem::AssetEmptyTrash(BaseJob::default()), json!({})),
        (
            JobItem::PersonGenerateThumbnail(PersonJob {
                owner_id: user,
                person_group_id: asset,
            }),
            json!({ "ownerId": user, "personGroupId": asset }),
        ),
        (
            JobItem::FileDelete(DeleteFilesJob {
                files: vec![Some("/a.jpg".to_owned()), None],
                force: None,
            }),
            json!({ "files": ["/a.jpg", null] }),
        ),
        (
            JobItem::FileDelete(DeleteFilesJob::new(["/b.jpg"])),
            json!({ "files": ["/b.jpg"] }),
        ),
        (
            JobItem::LibrarySyncFiles(LibraryFileJob {
                library_id: user,
                paths: vec!["/x".to_owned()],
            }),
            json!({ "libraryId": user, "paths": ["/x"] }),
        ),
        (
            JobItem::NotifyAlbumUpdate(NotifyAlbumUpdateJob {
                id: asset,
                recipient_id: user,
                delay: Some(300_000),
                ..NotifyAlbumUpdateJob::default()
            }),
            json!({ "id": asset, "recipientId": user, "delay": 300_000 }),
        ),
        (
            JobItem::NotifyAlbumInvite(NotifyAlbumInviteJob {
                id: asset,
                recipient_id: user,
                sender_name: "Admin".to_owned(),
                ..NotifyAlbumInviteJob::default()
            }),
            json!({ "id": asset, "recipientId": user, "senderName": "Admin" }),
        ),
        (
            JobItem::NotifyUserSignup(NotifySignupJob {
                id: user,
                password: Some("pw".to_owned()),
                ..NotifySignupJob::default()
            }),
            json!({ "id": user, "password": "pw" }),
        ),
        (
            JobItem::SendMail(EmailJob {
                to: "a@b".to_owned(),
                subject: "s".to_owned(),
                html: "<p/>".to_owned(),
                text: "t".to_owned(),
                image_attachments: Some(vec![EmailImageAttachment {
                    filename: "f.jpg".to_owned(),
                    path: "/f.jpg".to_owned(),
                    cid: "c".to_owned(),
                }]),
            }),
            json!({
                "to": "a@b",
                "subject": "s",
                "html": "<p/>",
                "text": "t",
                "imageAttachments": [{ "filename": "f.jpg", "path": "/f.jpg", "cid": "c" }],
            }),
        ),
        (
            JobItem::SendApprise(AppriseJob {
                recipient_id: user,
                title: "t".to_owned(),
                body: "b".to_owned(),
                kind: Some(AppriseType::Warning),
            }),
            json!({ "recipientId": user, "title": "t", "body": "b", "type": "warning" }),
        ),
        (
            JobItem::WorkflowAssetTrigger(WorkflowAssetTriggerJob {
                workflow_id: user,
                asset_id: asset,
                trigger: WorkflowTrigger::AssetCreate,
            }),
            json!({ "workflowId": user, "assetId": asset, "trigger": "AssetCreate" }),
        ),
        (
            JobItem::IntegrityDeleteReportType(IntegrityDeleteReportTypeJob {
                kind: Some(IntegrityReport::ChecksumMismatch),
            }),
            json!({ "type": "checksum_mismatch" }),
        ),
        (
            JobItem::IntegrityMissingFilesQueueAll(IntegrityJob {
                refresh_only: Some(true),
            }),
            json!({ "refreshOnly": true }),
        ),
        (
            JobItem::IntegrityUntrackedFiles(IntegrityUntrackedFilesJob {
                kind: IntegrityFileType::AssetFile,
                paths: vec!["/p".to_owned()],
            }),
            json!({ "type": "asset_file", "paths": ["/p"] }),
        ),
        (
            JobItem::IntegrityMissingFiles(IntegrityMissingFilesJob {
                items: vec![IntegrityMissingFileItem {
                    path: "/p".to_owned(),
                    report_id: None,
                    asset_id: Some(asset),
                    file_asset_id: None,
                }],
            }),
            json!({ "items": [{ "path": "/p", "assetId": asset, "fileAssetId": null, "reportId": null }] }),
        ),
        (
            JobItem::IntegrityChecksumFilesRefresh(IntegrityPathWithChecksumJob {
                items: vec![
                    IntegrityPathWithChecksum {
                        path: "/p".to_owned(),
                        report_id: Some(user),
                        checksum: None,
                    },
                    IntegrityPathWithChecksum {
                        path: "/q".to_owned(),
                        report_id: Some(user),
                        checksum: Some("00ff".to_owned()),
                    },
                ],
            }),
            json!({ "items": [
                { "path": "/p", "reportId": user },
                { "path": "/q", "reportId": user, "checksum": "00ff" },
            ] }),
        ),
        (
            JobItem::IntegrityDeleteReports(IntegrityDeleteReportsJob {
                reports: vec![IntegrityReportRef {
                    id: user,
                    asset_id: None,
                    file_asset_id: Some(asset),
                    path: "/p".to_owned(),
                }],
            }),
            json!({ "reports": [{ "id": user, "path": "/p", "assetId": null, "fileAssetId": asset }] }),
        ),
    ];
    for (item, expected) in cases {
        assert_eq!(data(&item), expected, "{}", item.name().as_str());
    }
}

#[test]
fn job_options_match_get_job_options() {
    let asset = id(0xa);
    let user = id(0xb);
    let album_update = JobItem::NotifyAlbumUpdate(NotifyAlbumUpdateJob {
        id: asset,
        recipient_id: user,
        delay: Some(300_000),
        ..NotifyAlbumUpdateJob::default()
    });
    assert_eq!(
        album_update.options(),
        JobOptions {
            job_id: Some(format!("{asset}/{user}")),
            delay: Some(300_000),
            ..JobOptions::default()
        }
    );
    assert_eq!(
        JobItem::StorageTemplateMigrationSingle(asset.into()).options(),
        JobOptions {
            job_id: Some(asset.to_string()),
            ..JobOptions::default()
        }
    );
    assert_eq!(
        sample(JobName::PersonGenerateThumbnail).options(),
        JobOptions {
            priority: Some(1),
            ..JobOptions::default()
        }
    );
    for name in [
        JobName::FacialRecognitionQueueAll,
        JobName::VersionCheck,
        JobName::DatabaseBackup,
    ] {
        assert_eq!(
            sample(name).options(),
            JobOptions {
                deduplication_id: Some(name.as_str().to_owned()),
                ..JobOptions::default()
            }
        );
    }
    let plain = JobName::ALL
        .iter()
        .filter(|name| sample(**name).options() == JobOptions::default())
        .count();
    assert_eq!(plain, JobName::ALL.len() - 6);

    let insert = match to_insert(&album_update) {
        Ok(insert) => insert,
        Err(error) => panic!("{error:?}"),
    };
    assert_eq!(insert.queue, "notifications");
    assert_eq!(insert.name, "NotifyAlbumUpdate");
    assert_eq!(insert.delay_ms, 300_000);
    assert_eq!(insert.priority, 0);
    assert_eq!(insert.job_key, Some(format!("{asset}/{user}")));
    assert_eq!(insert.dedup_key, None);
}

const TEST_DB_URL: &str = "IMMICH_RS_TEST_DB_URL";
const DEFAULT_ADMIN_URL: &str = "postgres://postgres:postgres@127.0.0.1:5440/postgres";

struct TestDb {
    admin_url: String,
    name: String,
    pool: PgPool,
}

impl TestDb {
    async fn create(suffix: &str) -> Option<Self> {
        let admin_url = std::env::var(TEST_DB_URL).unwrap_or_else(|_| DEFAULT_ADMIN_URL.to_owned());
        let Ok(mut admin) = PgConnection::connect(&admin_url).await else {
            eprintln!("skipping: cannot connect to {admin_url}");
            return None;
        };
        let name = format!("immich_c1a_test_{suffix}");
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
        let pool = match PgPool::connect(url.as_str()).await {
            Ok(pool) => pool,
            Err(error) => panic!("connect: {error}"),
        };
        if let Err(error) = immich_db::rs_migrations::run_rs_migrations(&pool).await {
            panic!("rs migrations: {error}");
        }
        Some(Self {
            admin_url,
            name,
            pool,
        })
    }

    async fn rows(&self) -> Vec<JobRow> {
        match sqlx::query_as("select * from immich_rs.job order by id")
            .fetch_all(&self.pool)
            .await
        {
            Ok(rows) => rows,
            Err(error) => panic!("{error}"),
        }
    }

    async fn exec(&self, sql: &str) {
        let result = sqlx::raw_sql(AssertSqlSafe(sql.to_owned()))
            .execute(&self.pool)
            .await;
        assert!(result.is_ok(), "{sql}: {result:?}");
    }

    async fn drop(self) {
        self.pool.close().await;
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

async fn enqueue(db: &TestDb, items: Vec<JobItem>) -> u64 {
    match queue_in(&db.pool, items).await {
        Ok(count) => count,
        Err(error) => panic!("{error:?}"),
    }
}

#[tokio::test]
async fn queue_inserts_plain_jobs_in_order_and_notifies() {
    let Some(db) = TestDb::create("plain").await else {
        return;
    };
    let mut listener = match sqlx::postgres::PgListener::connect_with(&db.pool).await {
        Ok(listener) => listener,
        Err(error) => panic!("{error}"),
    };
    assert!(listener.listen(NOTIFY_CHANNEL).await.is_ok());

    assert_eq!(enqueue(&db, Vec::new()).await, 0);
    let first = id(1);
    let second = id(2);
    let inserted = enqueue(
        &db,
        vec![
            JobItem::AssetGenerateThumbnails(first.into()),
            JobItem::AssetGenerateThumbnails(first.into()),
            JobItem::SmartSearch(second.into()),
            JobItem::AuditTableCleanup(BaseJob::default()),
        ],
    )
    .await;
    assert_eq!(inserted, 4);

    let rows = db.rows().await;
    let summary: Vec<(&str, &str, &str, i32)> = rows
        .iter()
        .map(|row| {
            (
                row.queue.as_str(),
                row.name.as_str(),
                row.state.as_str(),
                row.priority,
            )
        })
        .collect();
    assert_eq!(
        summary,
        vec![
            (
                "thumbnailGeneration",
                "AssetGenerateThumbnails",
                "waiting",
                0
            ),
            (
                "thumbnailGeneration",
                "AssetGenerateThumbnails",
                "waiting",
                0
            ),
            ("smartSearch", "SmartSearch", "waiting", 0),
            ("backgroundTask", "AuditTableCleanup", "waiting", 0),
        ]
    );
    assert_eq!(rows[0].data.0, json!({ "id": first }));
    assert_eq!(rows[3].data.0, json!({}));
    assert!(
        rows.iter()
            .all(|row| row.job_key.is_none() && row.dedup_key.is_none())
    );
    assert_eq!(rows[0].job_id(), rows[0].id.to_string());
    let restored = JobItem::from_parts(&rows[2].name, rows[2].data.0.clone());
    assert_eq!(restored.ok(), Some(JobItem::SmartSearch(second.into())));

    let mut notified = std::collections::BTreeSet::new();
    for _ in 0..3 {
        match tokio::time::timeout(std::time::Duration::from_secs(5), listener.recv()).await {
            Ok(Ok(notification)) => {
                assert_eq!(notification.channel(), NOTIFY_CHANNEL);
                notified.insert(notification.payload().to_owned());
            }
            other => panic!("no notification: {other:?}"),
        }
    }
    assert_eq!(
        notified.into_iter().collect::<Vec<_>>(),
        vec!["backgroundTask", "smartSearch", "thumbnailGeneration"]
    );
    drop(listener);
    db.drop().await;
}

#[tokio::test]
async fn deduplication_only_while_pending_or_active() {
    let Some(db) = TestDb::create("dedup").await else {
        return;
    };
    let check = || JobItem::VersionCheck(BaseJob::default());
    assert_eq!(enqueue(&db, vec![check(), check()]).await, 1);
    assert_eq!(enqueue(&db, vec![check()]).await, 0);
    db.exec("update immich_rs.job set state = 'active'").await;
    assert_eq!(enqueue(&db, vec![check()]).await, 0);
    db.exec("update immich_rs.job set state = 'failed'").await;
    assert_eq!(enqueue(&db, vec![check()]).await, 1);
    db.exec("update immich_rs.job set state = 'delayed' where state = 'waiting'")
        .await;
    assert_eq!(enqueue(&db, vec![check()]).await, 0);
    db.exec("delete from immich_rs.job").await;
    assert_eq!(enqueue(&db, vec![check()]).await, 1);

    let backup = JobItem::DatabaseBackup(BaseJob::force(true));
    let faces = JobItem::FacialRecognitionQueueAll(FacialRecognitionQueueAllJob::default());
    assert_eq!(
        enqueue(&db, vec![backup.clone(), faces.clone(), backup, faces]).await,
        2
    );
    let rows = db.rows().await;
    let keys: Vec<Option<&str>> = rows.iter().map(|row| row.dedup_key.as_deref()).collect();
    assert_eq!(
        keys,
        vec![
            Some("VersionCheck"),
            Some("DatabaseBackup"),
            Some("FacialRecognitionQueueAll")
        ]
    );
    assert_eq!(rows[1].queue, "backupDatabase");
    assert_eq!(rows[1].data.0, json!({ "force": true }));
    db.drop().await;
}

#[tokio::test]
async fn job_id_blocks_until_removed_in_every_state() {
    let Some(db) = TestDb::create("jobid").await else {
        return;
    };
    let asset = id(7);
    let single = || JobItem::StorageTemplateMigrationSingle(asset.into());
    assert_eq!(enqueue(&db, vec![single(), single()]).await, 1);
    for state in ["active", "failed", "completed"] {
        db.exec(&format!("update immich_rs.job set state = '{state}'"))
            .await;
        assert_eq!(enqueue(&db, vec![single()]).await, 0, "{state}");
    }
    let row =
        match job_repo::get_job(&db.pool, "storageTemplateMigration", &asset.to_string()).await {
            Ok(Some(row)) => row,
            other => panic!("{other:?}"),
        };
    assert_eq!(row.job_id(), asset.to_string());
    assert_eq!(row.state, "completed");
    assert!(
        remove_job_in(
            &db.pool,
            JobName::StorageTemplateMigrationSingle,
            &asset.to_string()
        )
        .await
        .is_ok()
    );
    assert_eq!(enqueue(&db, vec![single()]).await, 1);
    db.drop().await;
}

#[tokio::test]
async fn priority_is_set_for_person_thumbnails() {
    let Some(db) = TestDb::create("priority").await else {
        return;
    };
    let person = JobItem::PersonGenerateThumbnail(PersonJob {
        owner_id: id(1),
        person_group_id: id(2),
    });
    let thumb = JobItem::AssetGenerateThumbnails(id(3).into());
    assert_eq!(enqueue(&db, vec![person.clone(), thumb, person]).await, 3);
    let rows = db.rows().await;
    let priorities: Vec<(String, i32)> = rows
        .iter()
        .cloned()
        .map(|row| (row.name, row.priority))
        .collect();
    assert_eq!(
        priorities,
        vec![
            ("PersonGenerateThumbnail".to_owned(), 1),
            ("AssetGenerateThumbnails".to_owned(), 0),
            ("PersonGenerateThumbnail".to_owned(), 1),
        ]
    );
    let fetch_order: Vec<i64> = match sqlx::query_scalar(
        "select id from immich_rs.job where queue = 'thumbnailGeneration' order by priority, run_at, id",
    )
    .fetch_all(&db.pool)
    .await
    {
        Ok(ids) => ids,
        Err(error) => panic!("{error}"),
    };
    assert_eq!(fetch_order, vec![rows[1].id, rows[0].id, rows[2].id]);
    db.drop().await;
}

#[tokio::test]
async fn album_update_is_delayed_and_replaced() {
    let Some(db) = TestDb::create("delay").await else {
        return;
    };
    let album = id(10);
    let recipient = id(11);
    let job_id = format!("{album}/{recipient}");
    let update = |delay: Option<u64>| {
        JobItem::NotifyAlbumUpdate(NotifyAlbumUpdateJob {
            id: album,
            recipient_id: recipient,
            delay,
            ..NotifyAlbumUpdateJob::default()
        })
    };

    assert_eq!(enqueue(&db, vec![update(Some(300_000))]).await, 1);
    assert_eq!(enqueue(&db, vec![update(Some(300_000))]).await, 0);
    let delayed_ms: f64 = match sqlx::query_scalar(
        "select (extract(epoch from (run_at - created_at)) * 1000)::float8 from immich_rs.job",
    )
    .fetch_one(&db.pool)
    .await
    {
        Ok(value) => value,
        Err(error) => panic!("{error}"),
    };
    assert!((delayed_ms - 300_000.0).abs() < 1.0, "{delayed_ms}");
    let rows = db.rows().await;
    assert_eq!(rows[0].state, "delayed");
    assert_eq!(rows[0].job_key.as_deref(), Some(job_id.as_str()));
    assert_eq!(
        rows[0].data.0,
        json!({ "id": album, "recipientId": recipient, "delay": 300_000 })
    );
    let first_id = rows[0].id;

    assert!(
        remove_job_in(&db.pool, JobName::NotifyAlbumUpdate, &job_id)
            .await
            .is_ok()
    );
    assert_eq!(enqueue(&db, vec![update(Some(300_000))]).await, 1);
    let rows = db.rows().await;
    assert_eq!(rows.len(), 1);
    assert!(rows[0].id > first_id);

    db.exec("update immich_rs.job set state = 'active'").await;
    assert!(
        remove_job_in(&db.pool, JobName::NotifyAlbumUpdate, &job_id)
            .await
            .is_err()
    );
    assert_eq!(
        job_repo::remove_job(&db.pool, "notifications", &job_id)
            .await
            .ok(),
        Some(job_repo::RemoveOutcome::Locked)
    );
    db.exec("delete from immich_rs.job").await;
    assert_eq!(
        job_repo::remove_job(&db.pool, "notifications", &job_id)
            .await
            .ok(),
        Some(job_repo::RemoveOutcome::NotFound)
    );

    assert_eq!(enqueue(&db, vec![update(None)]).await, 1);
    let rows = db.rows().await;
    assert_eq!(rows[0].state, "waiting");
    assert_eq!(rows[0].run_at, rows[0].created_at);
    db.drop().await;
}

#[tokio::test]
async fn remove_and_get_by_numeric_id() {
    let Some(db) = TestDb::create("numeric").await else {
        return;
    };
    assert_eq!(
        enqueue(&db, vec![JobItem::SmartSearch(id(1).into())]).await,
        1
    );
    let row = &db.rows().await[0];
    let numeric = row.id.to_string();
    let found = job_repo::get_job(&db.pool, "smartSearch", &numeric).await;
    assert_eq!(found.ok().flatten().map(|row| row.id), Some(row.id));
    assert_eq!(
        job_repo::get_job(&db.pool, "backgroundTask", &numeric)
            .await
            .ok()
            .flatten(),
        None
    );
    assert!(
        remove_job_in(&db.pool, JobName::SmartSearch, &numeric)
            .await
            .is_ok()
    );
    assert!(db.rows().await.is_empty());
    db.drop().await;
}

#[tokio::test]
async fn queue_in_transaction_rolls_back() {
    let Some(db) = TestDb::create("tx").await else {
        return;
    };
    let mut tx = match db.pool.begin().await {
        Ok(tx) => tx,
        Err(error) => panic!("{error}"),
    };
    let queued = queue_in(&mut *tx, [JobItem::TagCleanup(BaseJob::default())]).await;
    assert_eq!(queued.ok(), Some(1));
    assert!(tx.rollback().await.is_ok());
    assert!(db.rows().await.is_empty());
    db.drop().await;
}

#[tokio::test]
async fn pause_state_defaults_to_running() {
    let Some(db) = TestDb::create("paused").await else {
        return;
    };
    let queue = QueueName::ThumbnailGeneration.as_str();
    assert_eq!(job_repo::is_paused(&db.pool, queue).await.ok(), Some(false));
    assert!(job_repo::set_paused(&db.pool, queue, true).await.is_ok());
    assert_eq!(job_repo::is_paused(&db.pool, queue).await.ok(), Some(true));
    assert_eq!(
        job_repo::is_paused(&db.pool, QueueName::Library.as_str())
            .await
            .ok(),
        Some(false)
    );
    assert!(job_repo::set_paused(&db.pool, queue, false).await.is_ok());
    assert_eq!(job_repo::is_paused(&db.pool, queue).await.ok(), Some(false));
    db.drop().await;
}
