use std::path::PathBuf;

use immich_core::env::Env;
use immich_db::Db;
use immich_services::Ctx;
use immich_services::jobs::EntityJob;
use immich_services::metadata::{service, sidecar};
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use uuid::Uuid;

const TEST_DB_URL: &str = "IMMICH_RS_TEST_DB_URL";
const DEFAULT_ADMIN_URL: &str = "postgres://postgres:postgres@127.0.0.1:5440/postgres";
const OWNER: Uuid = Uuid::from_u128(0x1000);
const CLUSTER: Uuid = Uuid::from_u128(0x3000);
const ASSET: Uuid = Uuid::from_u128(0x4000);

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
        let name = format!("immich_metadata_test_{suffix}");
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
        let media =
            std::env::temp_dir().join(format!("immich-metadata-{suffix}-{}", std::process::id()));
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

fn exiftool_available() -> bool {
    std::process::Command::new("exiftool")
        .arg("-ver")
        .output()
        .is_ok_and(|output| output.status.success())
}

#[tokio::test]
async fn keeps_a_rejected_rating_through_a_sidecar_write_and_metadata_refresh() {
    if !exiftool_available() {
        eprintln!("skipping: exiftool is not installed");
        return;
    }
    let Some(db) = TestDb::create("rejected_rating").await else {
        return;
    };
    let original_path = db.media.join("photo.png");
    let image =
        image::RgbImage::from_fn(8, 8, |x, y| image::Rgb([x as u8 * 30, y as u8 * 30, 128]));
    if let Err(error) = image.save(&original_path) {
        panic!("{}: {error}", original_path.display());
    }
    let original = original_path.to_string_lossy().into_owned();
    db.exec(&format!(
        r#"insert into "asset" ("id", "ownerId", "type", "originalPath", "fileCreatedAt", "fileModifiedAt", "checksum", "originalFileName", "localDateTime", "checksumAlgorithm")
values ('{ASSET}', '{OWNER}', 'IMAGE', '{original}', now(), now(), '\x01', 'photo.png', now(), 'sha1');
insert into "asset_exif" ("assetId", "description", "rating", "lockedProperties") values ('{ASSET}', '', -1, '{{rating}}');"#
    ))
    .await;

    let written = sidecar::handle_sidecar_write(&db.ctx, &EntityJob::new(ASSET)).await;
    assert!(written.is_ok(), "{written:?}");
    let extracted = service::handle_metadata_extraction(&db.ctx, &EntityJob::new(ASSET)).await;
    assert!(extracted.is_ok(), "{extracted:?}");

    let row: Result<(Option<i32>, Option<Vec<String>>), _> = sqlx::query_as(
        r#"select "rating", "lockedProperties"::text[] from "asset_exif" where "assetId" = $1"#,
    )
    .bind(ASSET)
    .fetch_one(&db.ctx.db.api)
    .await;
    let row = match row {
        Ok(row) => row,
        Err(error) => panic!("select: {error}"),
    };
    db.drop_database().await;
    assert_eq!(row, (Some(-1), None));
}
