use std::path::{Path, PathBuf};

use immich_core::env::Env;
use immich_db::Db;
use immich_services::Ctx;
use immich_services::jobs::{AssetDeleteJob, DeleteFilesJob, EntityJob, JobStatus};
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use uuid::Uuid;

const TEST_DB_URL: &str = "IMMICH_RS_TEST_DB_URL";
const DEFAULT_ADMIN_URL: &str = "postgres://postgres:postgres@127.0.0.1:5440/postgres";
const OWNER: Uuid = Uuid::from_u128(0x1000);
const CLUSTER: Uuid = Uuid::from_u128(0x3000);

struct TestDb {
    admin_url: String,
    name: String,
    media: PathBuf,
    ctx: Ctx,
}

impl TestDb {
    async fn create(suffix: &str) -> Option<Self> {
        let admin_url = std::env::var(TEST_DB_URL).unwrap_or_else(|_| DEFAULT_ADMIN_URL.to_owned());
        let Ok(mut admin) = PgConnection::connect(&admin_url).await else {
            eprintln!("skipping: cannot connect to {admin_url}");
            return None;
        };
        let name = format!("immich_c7_test_{suffix}");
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
        let media = std::env::temp_dir().join(format!("immich-c7-{suffix}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&media);
        if let Err(error) = std::fs::create_dir_all(&media) {
            panic!("{}: {error}", media.display());
        }
        let media_str = media.to_string_lossy().into_owned();
        let env = match Env::from_vars([
            ("DB_URL", url.as_str()),
            ("IMMICH_RS_API_DB_POOL", "2"),
            ("IMMICH_RS_JOBS_DB_POOL", "2"),
            ("IMMICH_MEDIA_LOCATION", media_str.as_str()),
        ]) {
            Ok(env) => env,
            Err(error) => panic!("env: {error}"),
        };
        let db = match Db::connect(&env).await {
            Ok(db) => db,
            Err(error) => panic!("connect: {error}"),
        };
        let ctx = Ctx::from_db(db, env);
        if let Err(error) = immich_db::ledger::apply_baseline(&ctx.db.api).await {
            panic!("baseline: {error}");
        }
        if let Err(error) = immich_db::rs_migrations::run_rs_migrations(&ctx.db.api).await {
            panic!("rs migrations: {error}");
        }
        let db = Self {
            admin_url,
            name,
            media,
            ctx,
        };
        db.exec(&format!(
            r#"insert into "cluster_group" ("id") values ('{CLUSTER}');
insert into "user" ("id", "email", "name", "password", "clusterGroupId", "quotaUsageInBytes") values ('{OWNER}', 'owner@immich.cloud', 'Owner', '', '{CLUSTER}', 1000);"#
        ))
        .await;
        Some(db)
    }

    async fn exec(&self, sql: &str) {
        let result = sqlx::raw_sql(AssertSqlSafe(sql.to_owned()))
            .execute(&self.ctx.db.api)
            .await;
        assert!(result.is_ok(), "{sql}: {result:?}");
    }

    async fn strings(&self, sql: &str) -> Vec<String> {
        match sqlx::query_scalar::<_, String>(AssertSqlSafe(sql.to_owned()))
            .fetch_all(&self.ctx.db.api)
            .await
        {
            Ok(rows) => rows,
            Err(error) => panic!("{sql}: {error}"),
        }
    }

    async fn count(&self, sql: &str) -> i64 {
        match sqlx::query_scalar::<_, i64>(AssertSqlSafe(sql.to_owned()))
            .fetch_one(&self.ctx.db.api)
            .await
        {
            Ok(count) => count,
            Err(error) => panic!("{sql}: {error}"),
        }
    }

    async fn jobs(&self) -> Vec<(String, Value)> {
        match sqlx::query_as::<_, (String, Value)>(
            r#"select "name", "data" from immich_rs.job order by "id""#,
        )
        .fetch_all(&self.ctx.db.api)
        .await
        {
            Ok(rows) => rows,
            Err(error) => panic!("jobs: {error}"),
        }
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.media.join(relative)
    }

    async fn drop_database(self) {
        self.ctx.db.close().await;
        let _ = std::fs::remove_dir_all(&self.media);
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

fn touch(path: &Path) {
    if let Some(parent) = path.parent()
        && let Err(error) = std::fs::create_dir_all(parent)
    {
        panic!("{}: {error}", parent.display());
    }
    if let Err(error) = std::fs::write(path, b"x") {
        panic!("{}: {error}", path.display());
    }
}

async fn insert_asset(db: &TestDb, id: u128, size: i64, visibility: &str) -> Uuid {
    let id = Uuid::from_u128(id);
    db.exec(&format!(
        r#"insert into "asset" ("id", "ownerId", "type", "originalPath", "fileCreatedAt", "fileModifiedAt", "checksum", "originalFileName", "localDateTime", "checksumAlgorithm", "visibility")
values ('{id}', '{OWNER}', 'IMAGE', '/data/{id}.jpg', now(), now(), decode(md5('{id}'), 'hex'), '{id}.jpg', now(), 'sha1', '{visibility}');
insert into "asset_exif" ("assetId", "fileSizeInByte") values ('{id}', {size});
insert into "asset_file" ("assetId", "type", "path") values ('{id}', 'thumbnail', '/data/{id}-thumb.webp'), ('{id}', 'preview', '/data/{id}-preview.jpg'), ('{id}', 'sidecar', '/data/{id}.jpg.xmp');"#
    ))
    .await;
    id
}

async fn delete(db: &TestDb, id: Uuid, delete_on_disk: bool) -> JobStatus {
    let job = AssetDeleteJob {
        id,
        delete_on_disk,
        ..AssetDeleteJob::default()
    };
    match immich_services::cleanup::handle_asset_deletion(&db.ctx, &job).await {
        Ok(status) => status,
        Err(error) => panic!("asset deletion: {error:?}"),
    }
}

#[tokio::test]
async fn asset_deletion_promotes_stack_primary_and_queues_files() {
    let Some(db) = TestDb::create("asset_stack").await else {
        return;
    };
    let a = insert_asset(&db, 1, 100, "timeline").await;
    let b = insert_asset(&db, 2, 0, "timeline").await;
    let c = insert_asset(&db, 3, 0, "timeline").await;
    let stack = Uuid::from_u128(0x50);
    db.exec(&format!(
        r#"insert into "stack" ("id", "primaryAssetId", "ownerId") values ('{stack}', '{a}', '{OWNER}');
update "asset" set "stackId" = '{stack}' where "id" in ('{a}', '{b}', '{c}');
insert into "move_history" ("entityId", "pathType", "oldPath", "newPath") values ('{a}', 'original', '/o', '/n'), ('{a}', 'preview', '/op', '/np');"#
    ))
    .await;

    assert_eq!(delete(&db, a, true).await, JobStatus::Success);

    assert_eq!(
        db.strings(&format!(
            r#"select "primaryAssetId"::text from "stack" where "id" = '{stack}'"#
        ))
        .await,
        [b.to_string()]
    );
    assert_eq!(
        db.count(&format!(
            r#"select count(*) from "asset" where "id" = '{a}'"#
        ))
        .await,
        0
    );
    assert_eq!(
        db.count(r#"select "quotaUsageInBytes" from "user""#).await,
        900
    );
    assert_eq!(
        db.strings(r#"select "pathType" from "move_history""#).await,
        ["preview"]
    );
    assert_eq!(
        db.jobs().await,
        [(
            "FileDelete".to_owned(),
            json!({ "files": [
                format!("/data/{a}-thumb.webp"),
                format!("/data/{a}-preview.jpg"),
                format!("/data/{a}.jpg.xmp"),
                format!("/data/{a}.jpg"),
            ] })
        )]
    );

    assert_eq!(delete(&db, c, true).await, JobStatus::Success);
    assert_eq!(db.count(r#"select count(*) from "stack""#).await, 0);
    assert_eq!(delete(&db, c, true).await, JobStatus::Failed);

    db.drop_database().await;
}

#[tokio::test]
async fn asset_deletion_handles_live_photos_offline_and_library_assets() {
    let Some(db) = TestDb::create("asset_live").await else {
        return;
    };
    let motion = insert_asset(&db, 10, 5, "hidden").await;
    let still = insert_asset(&db, 11, 50, "timeline").await;
    let other = insert_asset(&db, 12, 50, "timeline").await;
    db.exec(&format!(
        r#"update "asset" set "livePhotoVideoId" = '{motion}' where "id" in ('{still}', '{other}');
update "asset" set "isOffline" = true, "libraryId" = null where "id" = '{other}';"#
    ))
    .await;

    assert_eq!(delete(&db, still, true).await, JobStatus::Success);
    let jobs = db.jobs().await;
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].0, "FileDelete");

    assert_eq!(delete(&db, other, true).await, JobStatus::Success);
    let jobs = db.jobs().await;
    assert_eq!(
        jobs[1..],
        [
            (
                "AssetDelete".to_owned(),
                json!({ "id": motion, "deleteOnDisk": false })
            ),
            (
                "FileDelete".to_owned(),
                json!({ "files": [
                    format!("/data/{other}-thumb.webp"),
                    format!("/data/{other}-preview.jpg"),
                ] })
            ),
        ]
    );
    assert_eq!(
        db.count(r#"select "quotaUsageInBytes" from "user""#).await,
        900
    );

    db.drop_database().await;
}

#[tokio::test]
async fn file_delete_removes_files_and_ignores_missing() {
    let Some(db) = TestDb::create("file_delete").await else {
        return;
    };
    let present = db.path("thumbs/a.webp");
    touch(&present);
    let job = DeleteFilesJob {
        files: vec![
            Some(present.to_string_lossy().into_owned()),
            Some(db.path("missing.jpg").to_string_lossy().into_owned()),
            None,
            Some(String::new()),
        ],
        force: None,
    };
    let status = immich_services::cleanup::handle_delete_files(&db.ctx, &job).await;
    assert!(matches!(status, Ok(JobStatus::Success)), "{status:?}");
    assert!(!present.exists());
    db.drop_database().await;
}

#[tokio::test]
async fn user_delete_removes_folders_albums_and_row() {
    let Some(db) = TestDb::create("user_delete").await else {
        return;
    };
    let ready = Uuid::from_u128(0x2001);
    let recent = Uuid::from_u128(0x2002);
    let album = Uuid::from_u128(0x2003);
    db.exec(&format!(
        r#"insert into "user" ("id", "email", "name", "password", "storageLabel", "deletedAt", "clusterGroupId") values
  ('{ready}', 'ready@immich.cloud', 'Ready', '', 'label', now() - interval '8 days', '{CLUSTER}'),
  ('{recent}', 'recent@immich.cloud', 'Recent', '', null, now() - interval '1 day', '{CLUSTER}');
insert into "album" ("id", "albumName") values ('{album}', 'ready album');
insert into "album_user" ("albumId", "userId", "role") values ('{album}', '{ready}', 'owner');"#
    ))
    .await;
    for folder in [
        "library/label".to_owned(),
        format!("upload/{ready}"),
        format!("profile/{ready}"),
        format!("thumbs/{ready}"),
        format!("encoded-video/{ready}"),
        format!("upload/{recent}"),
    ] {
        touch(&db.path(&format!("{folder}/aa/file.jpg")));
    }

    let check = immich_services::cleanup::handle_user_delete_check(&db.ctx).await;
    assert!(matches!(check, Ok(JobStatus::Success)), "{check:?}");
    assert_eq!(
        db.jobs().await,
        [("UserDelete".to_owned(), json!({ "id": ready }))]
    );

    let skipped =
        immich_services::cleanup::handle_user_delete(&db.ctx, &EntityJob::new(recent)).await;
    assert!(matches!(skipped, Ok(JobStatus::Skipped)), "{skipped:?}");
    assert!(db.path(&format!("upload/{recent}")).exists());

    let deleted =
        immich_services::cleanup::handle_user_delete(&db.ctx, &EntityJob::new(ready)).await;
    assert!(matches!(deleted, Ok(JobStatus::Success)), "{deleted:?}");
    for folder in [
        "library/label".to_owned(),
        format!("upload/{ready}"),
        format!("profile/{ready}"),
        format!("thumbs/{ready}"),
        format!("encoded-video/{ready}"),
    ] {
        assert!(!db.path(&folder).exists(), "{folder}");
    }
    assert_eq!(
        db.count(&format!(
            r#"select count(*) from "user" where "id" = '{ready}'"#
        ))
        .await,
        0
    );
    assert_eq!(db.count(r#"select count(*) from "album""#).await, 0);

    let forced = immich_services::cleanup::handle_user_delete(
        &db.ctx,
        &EntityJob {
            force: Some(true),
            ..EntityJob::new(recent)
        },
    )
    .await;
    assert!(matches!(forced, Ok(JobStatus::Success)), "{forced:?}");
    assert!(!db.path(&format!("upload/{recent}")).exists());

    db.drop_database().await;
}

#[tokio::test]
async fn database_cleanup_jobs_match_node_predicates() {
    let Some(db) = TestDb::create("db_cleanup").await else {
        return;
    };
    db.exec(&format!(
        r#"insert into "notification" ("userId", "title", "createdAt", "deletedAt", "readAt") values
  ('{OWNER}', 'soft-old', now(), now() - interval '4 days', null),
  ('{OWNER}', 'soft-new', now(), now() - interval '1 day', null),
  ('{OWNER}', 'read-recent-old', now() - interval '20 days', null, now() - interval '1 day'),
  ('{OWNER}', 'read-long-ago-old', now() - interval '20 days', null, now() - interval '5 days'),
  ('{OWNER}', 'unread-ancient', now() - interval '31 days', null, null),
  ('{OWNER}', 'unread-recent', now() - interval '10 days', null, null);
insert into "auth_challenge" ("type", "challenge", "expiresAt") values ('passkey', 'old', now() - interval '1 minute'), ('passkey', 'new', now() + interval '1 day');
insert into "asset_audit" ("assetId", "ownerId", "deletedAt") values (gen_random_uuid(), '{OWNER}', now() - interval '40 days'), (gen_random_uuid(), '{OWNER}', now() - interval '10 days');
insert into "user_audit" ("userId", "deletedAt") values (gen_random_uuid(), now() - interval '100 days');
insert into "album_audit" ("albumId", "userId", "deletedAt") values (gen_random_uuid(), '{OWNER}', now() - interval '30 days');
insert into "person_audit" ("ownerId", "personGroupId", "deletedAt") values ('{OWNER}', gen_random_uuid(), now() - interval '31 days 1 hour');"#
    ))
    .await;

    let ctx = &db.ctx;
    let results = [
        immich_services::cleanup::handle_notifications_cleanup(ctx).await,
        immich_services::cleanup::handle_auth_challenge_cleanup(ctx).await,
        immich_services::cleanup::handle_audit_table_cleanup(ctx).await,
    ];
    for result in results {
        assert!(matches!(result, Ok(JobStatus::Success)), "{result:?}");
    }

    assert_eq!(
        db.strings(r#"select "title" from "notification" order by 1"#)
            .await,
        ["read-long-ago-old", "soft-new", "unread-recent"]
    );
    assert_eq!(
        db.strings(r#"select "challenge" from "auth_challenge""#)
            .await,
        ["new"]
    );
    assert_eq!(db.count(r#"select count(*) from "asset_audit""#).await, 1);
    assert_eq!(db.count(r#"select count(*) from "user_audit""#).await, 0);
    assert_eq!(db.count(r#"select count(*) from "album_audit""#).await, 1);
    assert_eq!(db.count(r#"select count(*) from "person_audit""#).await, 0);

    db.drop_database().await;
}

#[tokio::test]
async fn stale_upload_and_hls_cleanup_remove_files_and_rows() {
    let Some(db) = TestDb::create("uploads").await else {
        return;
    };
    let stale = Uuid::from_u128(0x4001);
    let fresh = Uuid::from_u128(0x4002);
    let stale_path = db.path(&format!("upload/{OWNER}/40/01/{stale}.jpg"));
    let sidecar_path = db.path(&format!("upload/{OWNER}/40/01/{stale}.jpg.xmp"));
    touch(&stale_path);
    touch(&sidecar_path);
    let asset = insert_asset(&db, 0x60, 0, "timeline").await;
    let expired = Uuid::from_u128(0x7001);
    let active = Uuid::from_u128(0x7002);
    let expired_dir = db.path(&format!("encoded-video/{OWNER}/00/00/{expired}"));
    touch(&expired_dir.join("0/seg.ts"));
    db.exec(&format!(
        r#"insert into "asset_upload" ("id", "ownerId", "size", "fileCreatedAt", "fileModifiedAt", "createdAt", "checksum", "path", "originalFileName", "sidecarPath") values
  ('{stale}', '{OWNER}', 100, now(), now(), now() - interval '4 days', '\x01', '{}', 'stale.jpg', '{}'),
  ('{fresh}', '{OWNER}', 100, now(), now(), now(), '\x02', '/data/fresh.jpg', 'fresh.jpg', null);
insert into "video_stream_session" ("id", "assetId", "expiresAt") values ('{expired}', '{asset}', now() - interval '1 hour'), ('{active}', '{asset}', now() + interval '1 hour');"#,
        stale_path.display(),
        sidecar_path.display()
    ))
    .await;

    let queued = immich_services::cleanup::handle_asset_upload_cleanup_queue_all(&db.ctx).await;
    assert!(matches!(queued, Ok(JobStatus::Success)), "{queued:?}");
    assert_eq!(
        db.jobs().await,
        [("AssetUploadCleanup".to_owned(), json!({ "id": stale }))]
    );

    let cleaned =
        immich_services::cleanup::handle_asset_upload_cleanup(&db.ctx, &EntityJob::new(stale))
            .await;
    assert!(matches!(cleaned, Ok(JobStatus::Success)), "{cleaned:?}");
    assert!(!stale_path.exists());
    assert!(!sidecar_path.exists());
    assert_eq!(
        db.strings(r#"select "id"::text from "asset_upload""#).await,
        [fresh.to_string()]
    );
    assert_eq!(
        db.count(r#"select "quotaUsageInBytes" from "user""#).await,
        900
    );

    let again =
        immich_services::cleanup::handle_asset_upload_cleanup(&db.ctx, &EntityJob::new(stale))
            .await;
    assert!(matches!(again, Ok(JobStatus::Skipped)), "{again:?}");

    let hls = immich_services::cleanup::handle_hls_session_cleanup(&db.ctx).await;
    assert!(matches!(hls, Ok(JobStatus::Success)), "{hls:?}");
    assert!(!expired_dir.exists());
    assert_eq!(
        db.strings(r#"select "id"::text from "video_stream_session""#)
            .await,
        [active.to_string()]
    );

    db.drop_database().await;
}
