use std::collections::BTreeMap;

use immich_core::env::Env;
use immich_db::Db;
use immich_db::repos::face_jobs::{self as repo, FaceEmbedding, NewFace};
use immich_services::Ctx;
use immich_services::jobs::{DeferrableJob, FacialRecognitionQueueAllJob, JobItem, JobStatus};
use serde_json::Value;
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use uuid::Uuid;

const TEST_DB_URL: &str = "IMMICH_RS_TEST_DB_URL";
const DEFAULT_ADMIN_URL: &str = "postgres://postgres:postgres@127.0.0.1:5440/postgres";
const OWNER: Uuid = Uuid::from_u128(0x1000);
const CLUSTER: Uuid = Uuid::from_u128(0x3000);

struct TestDb {
    admin_url: String,
    name: String,
    ctx: Ctx,
}

impl TestDb {
    async fn create(suffix: &str) -> Option<Self> {
        let admin_url = std::env::var(TEST_DB_URL).unwrap_or_else(|_| DEFAULT_ADMIN_URL.to_owned());
        let Ok(mut admin) = PgConnection::connect(&admin_url).await else {
            eprintln!("skipping: cannot connect to {admin_url}");
            return None;
        };
        let name = format!("immich_d2b_test_{suffix}");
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
        let media = std::env::temp_dir().join(format!("immich-d2b-{suffix}"));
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
            ctx,
        };
        db.exec(&format!(
            r#"insert into "cluster_group" ("id") values ('{CLUSTER}');
insert into "user" ("id", "email", "name", "password", "clusterGroupId") values ('{OWNER}', 'owner@immich.cloud', 'Owner', '', '{CLUSTER}');"#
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

    async fn rows(&self, sql: &str) -> Vec<(String, Option<String>)> {
        match sqlx::query_as::<_, (String, Option<String>)>(AssertSqlSafe(sql.to_owned()))
            .fetch_all(&self.ctx.db.api)
            .await
        {
            Ok(rows) => rows,
            Err(error) => panic!("{sql}: {error}"),
        }
    }

    async fn next_job(&self) -> Option<(i64, String, Value)> {
        match sqlx::query_as::<_, (i64, String, Value)>(
            r#"select "id", "name", "data" from immich_rs.job where "queue" = 'facialRecognition' order by "priority", "run_at", "id" limit 1"#,
        )
        .fetch_optional(&self.ctx.db.api)
        .await
        {
            Ok(row) => row,
            Err(error) => panic!("jobs: {error}"),
        }
    }

    async fn drop_database(self) {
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

fn embedding(axis: usize, offset: usize, weight: f64) -> String {
    let mut values = vec![0.0_f64; 512];
    values[axis] = 1.0;
    values[offset] = weight;
    let joined: Vec<String> = values.iter().map(f64::to_string).collect();
    format!("[{}]", joined.join(","))
}

async fn insert_asset(db: &TestDb, id: u128, visibility: &str) -> Uuid {
    let id = Uuid::from_u128(id);
    db.exec(&format!(
        r#"insert into "asset" ("id", "ownerId", "type", "originalPath", "fileCreatedAt", "fileModifiedAt", "checksum", "originalFileName", "localDateTime", "checksumAlgorithm", "visibility")
values ('{id}', '{OWNER}', 'IMAGE', '/data/{id}.jpg', now(), now(), decode(md5('{id}'), 'hex'), '{id}.jpg', now(), 'sha1', '{visibility}');
insert into "asset_exif" ("assetId", "exifImageWidth", "exifImageHeight") values ('{id}', 1000, 800);
insert into "asset_job_status" ("assetId") values ('{id}');
insert into "asset_file" ("assetId", "type", "path") values ('{id}', 'preview', '/data/{id}-preview.jpg');"#
    ))
    .await;
    id
}

async fn add_face(db: &TestDb, id: u128, asset: Uuid, vector: String) -> Uuid {
    let face = NewFace {
        id: Uuid::from_u128(id),
        asset_id: asset,
        image_width: 1000,
        image_height: 800,
        bounding_box_x1: 10,
        bounding_box_y1: 10,
        bounding_box_x2: 50,
        bounding_box_y2: 50,
    };
    let result = repo::refresh_faces(
        &db.ctx.db.api,
        &[face],
        &[],
        &[FaceEmbedding {
            face_id: face.id,
            embedding: vector,
        }],
    )
    .await;
    assert!(result.is_ok(), "refresh faces: {result:?}");
    face.id
}

async fn drain(db: &TestDb) -> Vec<(Uuid, JobStatus)> {
    let mut processed = Vec::new();
    while let Some((id, name, data)) = db.next_job().await {
        db.exec(&format!("delete from immich_rs.job where id = {id}"))
            .await;
        let item = match JobItem::from_parts(&name, data) {
            Ok(item) => item,
            Err(error) => panic!("job: {error}"),
        };
        let face = match &item {
            JobItem::FacialRecognition(job) => job.id,
            _ => Uuid::nil(),
        };
        let status = match item {
            JobItem::FacialRecognition(_) => {
                immich_services::face_jobs::handle_recognize_faces(db.ctx.clone(), item).await
            }
            JobItem::FacialRecognitionQueueAll(_) => {
                immich_services::face_jobs::handle_queue_recognize_faces(db.ctx.clone(), item).await
            }
            _ => continue,
        };
        match status {
            Ok(status) => processed.push((face, status)),
            Err(error) => panic!("{name}: {error:?}"),
        }
    }
    processed
}

async fn assignments(db: &TestDb) -> BTreeMap<String, Option<String>> {
    db.rows(r#"select "id"::text, "personGroupId"::text from "asset_face" order by "id""#)
        .await
        .into_iter()
        .collect()
}

#[tokio::test]
async fn clustering_creates_core_people_and_defers_non_core_faces() {
    let Some(db) = TestDb::create("cluster").await else {
        return;
    };
    let mut faces = Vec::new();
    for index in 0..4_u128 {
        let asset = insert_asset(&db, 0x100 + index, "timeline").await;
        faces.push(
            add_face(
                &db,
                0x200 + index,
                asset,
                embedding(0, 10 + index as usize, 0.05),
            )
            .await,
        );
    }
    for index in 0..3_u128 {
        let asset = insert_asset(&db, 0x110 + index, "timeline").await;
        faces.push(
            add_face(
                &db,
                0x210 + index,
                asset,
                embedding(1, 20 + index as usize, 0.05),
            )
            .await,
        );
    }
    let archived = insert_asset(&db, 0x120, "archive").await;
    let archived_face = add_face(&db, 0x220, archived, embedding(0, 30, 0.08)).await;
    let lonely = insert_asset(&db, 0x121, "timeline").await;
    let lonely_face = add_face(&db, 0x221, lonely, embedding(2, 31, 0.01)).await;

    let queued = immich_services::jobs::queue(
        &db.ctx,
        JobItem::FacialRecognitionQueueAll(FacialRecognitionQueueAllJob {
            force: Some(true),
            ..FacialRecognitionQueueAllJob::default()
        }),
    )
    .await;
    assert!(queued.is_ok());
    let processed = drain(&db).await;

    let assigned = assignments(&db).await;
    let group_of = |face: &Uuid| assigned.get(&face.to_string()).cloned().flatten();
    let first = group_of(&faces[0]);
    assert!(first.is_some());
    for face in &faces[..4] {
        assert_eq!(group_of(face), first);
    }
    let second = group_of(&faces[4]);
    assert!(second.is_some());
    assert_ne!(first, second);
    for face in &faces[4..7] {
        assert_eq!(group_of(face), second);
    }
    assert_eq!(group_of(&archived_face), first);
    assert_eq!(group_of(&lonely_face), None);

    let deferred: Vec<_> = processed
        .iter()
        .filter(|(face, _)| *face == archived_face)
        .map(|(_, status)| *status)
        .collect();
    assert_eq!(deferred, vec![JobStatus::Skipped, JobStatus::Success]);

    let people = db
        .rows(r#"select "personGroupId"::text, "faceAssetId"::text from "person" order by "createdAt""#)
        .await;
    assert_eq!(people.len(), 2);
    assert_eq!(people[0].1.as_deref(), Some(faces[0].to_string().as_str()));
    let state = db
        .rows(r#"select "key", "value"->>'lastRun' from "system_metadata" where "key" = 'facial-recognition-state'"#)
        .await;
    assert_eq!(state.len(), 1);
    assert!(
        state[0]
            .1
            .as_deref()
            .is_some_and(|value| value.ends_with('Z'))
    );

    let thumbnails = db
        .rows(r#"select "name", "data"->>'personGroupId' from immich_rs.job where "name" = 'PersonGenerateThumbnail'"#)
        .await;
    assert_eq!(thumbnails.len(), 2);

    let queued = immich_services::jobs::queue(
        &db.ctx,
        JobItem::FacialRecognitionQueueAll(FacialRecognitionQueueAllJob {
            nightly: Some(true),
            ..FacialRecognitionQueueAllJob::default()
        }),
    )
    .await;
    assert!(queued.is_ok());
    db.exec(r#"update "asset_job_status" set "facesRecognizedAt" = now() - interval '2 days'"#)
        .await;
    let nightly = drain(&db).await;
    assert_eq!(nightly, vec![(Uuid::nil(), JobStatus::Skipped)]);

    let unknown = immich_services::face_jobs::handle_recognize_faces(
        db.ctx.clone(),
        JobItem::FacialRecognition(DeferrableJob {
            id: Uuid::from_u128(0xdead),
            ..DeferrableJob::default()
        }),
    )
    .await;
    assert!(matches!(unknown, Ok(JobStatus::Failed)));

    db.drop_database().await;
}

#[tokio::test]
async fn refresh_faces_and_detection_queries_round_trip() {
    let Some(db) = TestDb::create("refresh").await else {
        return;
    };
    let asset = insert_asset(&db, 0x100, "timeline").await;
    let hidden = insert_asset(&db, 0x101, "hidden").await;
    let kept = add_face(&db, 0x200, asset, embedding(0, 1, 0.1)).await;
    let removed = add_face(&db, 0x201, asset, embedding(0, 2, 0.1)).await;

    let pending = repo::stream_for_detect_faces_job(&db.ctx.db.api, Some(false)).await;
    assert_eq!(pending.ok(), Some(vec![asset]));
    let all = repo::stream_for_detect_faces_job(&db.ctx.db.api, None).await;
    assert_eq!(all.ok(), Some(vec![asset]));
    assert!(!all_contains(&db, hidden).await);

    let row = match repo::get_for_detect_faces_job(&db.ctx.db.api, asset).await {
        Ok(Some(row)) => row,
        other => panic!("detect row: {other:?}"),
    };
    assert_eq!(row.faces.0.len(), 2);
    assert_eq!(row.exif_info.0.exif_image_width, Some(1000));
    assert_eq!(
        row.preview_file.map(|file| file.0.path),
        Some(format!("/data/{asset}-preview.jpg"))
    );

    let updated = embedding(0, 3, 0.25);
    let result = repo::refresh_faces(
        &db.ctx.db.api,
        &[],
        &[removed],
        &[FaceEmbedding {
            face_id: kept,
            embedding: updated.clone(),
        }],
    )
    .await;
    assert!(result.is_ok(), "{result:?}");
    let faces = db
        .rows(r#"select f."id"::text, s."embedding"::text from "asset_face" f join "face_search" s on s."faceId" = f."id""#)
        .await;
    assert_eq!(faces.len(), 1);
    assert_eq!(faces[0].0, kept.to_string());
    assert!(
        faces[0]
            .1
            .as_deref()
            .is_some_and(|value| value.starts_with("[1,0,0,0.25,"))
    );

    let recognized =
        repo::upsert_faces_recognized_at(&db.ctx.db.api, asset, chrono::Utc::now()).await;
    assert!(recognized.is_ok());
    let latest = repo::get_latest_face_date(&db.ctx.db.api).await;
    assert!(latest.ok().flatten().is_some());
    let pending = repo::stream_for_detect_faces_job(&db.ctx.db.api, Some(false)).await;
    assert_eq!(pending.ok(), Some(vec![]));

    let deleted = repo::delete_faces(&db.ctx.db.api, repo::SOURCE_TYPE_MACHINE_LEARNING).await;
    assert_eq!(deleted.ok(), Some(1));

    db.drop_database().await;
}

async fn all_contains(db: &TestDb, id: Uuid) -> bool {
    repo::stream_for_detect_faces_job(&db.ctx.db.api, Some(true))
        .await
        .map(|ids| ids.contains(&id))
        .unwrap_or(false)
}
