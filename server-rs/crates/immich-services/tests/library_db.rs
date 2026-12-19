use std::path::{Path, PathBuf};

use immich_core::env::Env;
use immich_db::Db;
use immich_services::Ctx;
use immich_services::jobs::{JobStatus, LibraryFileJob};
use immich_services::library::jobs;
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use uuid::Uuid;

const TEST_DB_URL: &str = "IMMICH_RS_TEST_DB_URL";
const DEFAULT_ADMIN_URL: &str = "postgres://postgres:postgres@127.0.0.1:5440/postgres";
const OWNER: Uuid = Uuid::from_u128(0x1000);
const LIBRARY: Uuid = Uuid::from_u128(0x2000);
const CLUSTER: Uuid = Uuid::from_u128(0x3000);

struct TestLibrary {
    admin_url: String,
    name: String,
    media: PathBuf,
    ctx: Ctx,
}

impl TestLibrary {
    async fn create(suffix: &str) -> Option<Self> {
        let admin_url = std::env::var(TEST_DB_URL).unwrap_or_else(|_| DEFAULT_ADMIN_URL.to_owned());
        let Ok(mut admin) = PgConnection::connect(&admin_url).await else {
            eprintln!("skipping: cannot connect to {admin_url}");
            return None;
        };
        let name = format!("immich_library_test_{suffix}");
        for statement in [
            format!("DROP DATABASE IF EXISTS \"{name}\" WITH (FORCE)"),
            format!("CREATE DATABASE \"{name}\""),
        ] {
            sqlx::raw_sql(AssertSqlSafe(statement))
                .execute(&mut admin)
                .await
                .expect("recreate database");
        }
        let mut url = url::Url::parse(&admin_url).expect("database url");
        url.set_path(&format!("/{name}"));
        let media =
            std::env::temp_dir().join(format!("immich-library-{suffix}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&media);
        std::fs::create_dir_all(&media).expect("media folder");
        let media_path = media.to_string_lossy().into_owned();
        let env = Env::from_vars([
            ("DB_URL", url.as_str()),
            ("IMMICH_RS_API_DB_POOL", "2"),
            ("IMMICH_RS_JOBS_DB_POOL", "2"),
            ("IMMICH_MEDIA_LOCATION", media_path.as_str()),
        ])
        .expect("env");
        let db = Db::connect(&env).await.expect("connect");
        let ctx = Ctx::from_db(db, env);
        immich_db::ledger::apply_baseline(&ctx.db.api)
            .await
            .expect("baseline");
        immich_db::rs_migrations::run_rs_migrations(&ctx.db.api)
            .await
            .expect("rs migrations");
        let library = Self {
            admin_url,
            name,
            media,
            ctx,
        };
        library
            .exec(&format!(
                r#"insert into "cluster_group" ("id") values ('{CLUSTER}');
insert into "user" ("id", "email", "name", "password", "clusterGroupId") values ('{OWNER}', 'owner@immich.cloud', 'Owner', '', '{CLUSTER}');
insert into "library" ("id", "ownerId", "name", "importPaths", "exclusionPatterns") values ('{LIBRARY}', '{OWNER}', 'Library', '{{}}', '{{}}');"#
            ))
            .await;
        Some(library)
    }

    async fn exec(&self, sql: &str) {
        sqlx::raw_sql(AssertSqlSafe(sql.to_owned()))
            .execute(&self.ctx.db.api)
            .await
            .expect("statement");
    }

    async fn text(&self, sql: &str) -> String {
        sqlx::query_scalar(AssertSqlSafe(sql.to_owned()))
            .fetch_one(&self.ctx.db.api)
            .await
            .expect("query")
    }

    async fn state(&self) -> String {
        self.text(
            r#"select string_agg(concat_ws('|', "status", "isOffline"::text, coalesce(("deletedAt" at time zone 'UTC')::text, 'none')), ',') from "asset""#,
        )
        .await
    }

    async fn queued_jobs(&self) -> String {
        self.text(r#"select count(*)::text from "immich_rs"."job""#)
            .await
    }

    fn write(&self, name: &str) -> PathBuf {
        let path = self.media.join(name);
        std::fs::write(&path, b"image").expect("write");
        path
    }

    fn job(path: &Path) -> LibraryFileJob {
        LibraryFileJob {
            library_id: LIBRARY,
            paths: vec![path.to_string_lossy().into_owned()],
        }
    }

    async fn sync(&self, path: &Path) {
        let status = jobs::handle_sync_files(&self.ctx, &Self::job(path))
            .await
            .expect("sync files");
        assert_eq!(status, JobStatus::Success);
    }

    async fn take_offline(&self, path: &Path) {
        std::fs::remove_file(path).expect("remove");
        jobs::handle_offline_assets(&self.ctx, &Self::job(path))
            .await
            .expect("offline assets");
    }

    async fn drop(self) {
        self.ctx.db.api.close().await;
        self.ctx.db.jobs.close().await;
        let mut admin = PgConnection::connect(&self.admin_url)
            .await
            .expect("admin connection");
        sqlx::raw_sql(AssertSqlSafe(format!(
            "DROP DATABASE IF EXISTS \"{}\" WITH (FORCE)",
            self.name
        )))
        .execute(&mut admin)
        .await
        .expect("drop database");
        let _ = std::fs::remove_dir_all(&self.media);
    }
}

#[tokio::test]
async fn restores_an_offline_asset_when_its_file_comes_back() {
    let Some(library) = TestLibrary::create("restore").await else {
        return;
    };
    let path = library.write("asset.png");
    library.sync(&path).await;
    assert_eq!(library.state().await, "active|false|none");
    let queued = library.queued_jobs().await;
    let id = library.text(r#"select "id"::text from "asset""#).await;

    library.take_offline(&path).await;
    assert!(library.state().await.starts_with("active|true|2"));

    library.write("asset.png");
    library.sync(&path).await;
    assert_eq!(library.state().await, "active|false|none");
    assert_eq!(library.text(r#"select "id"::text from "asset""#).await, id);
    assert_eq!(library.queued_jobs().await, queued);
    library.drop().await;
}

#[tokio::test]
async fn keeps_a_trashed_asset_in_the_trash_when_its_file_comes_back() {
    let Some(library) = TestLibrary::create("trashed").await else {
        return;
    };
    let path = library.write("asset.png");
    library.sync(&path).await;
    library
        .exec(r#"update "asset" set "status" = 'trashed', "deletedAt" = '2026-01-01T00:00:00Z'"#)
        .await;
    library.take_offline(&path).await;
    assert_eq!(library.state().await, "trashed|true|2026-01-01 00:00:00");

    library.write("asset.png");
    library.sync(&path).await;
    assert_eq!(library.state().await, "trashed|false|2026-01-01 00:00:00");
    library.drop().await;
}

#[tokio::test]
async fn leaves_an_offline_asset_that_is_being_deleted_alone() {
    let Some(library) = TestLibrary::create("deleted").await else {
        return;
    };
    let path = library.write("asset.png");
    library.sync(&path).await;
    library
        .exec(r#"update "asset" set "status" = 'deleted', "isOffline" = true"#)
        .await;

    library.sync(&path).await;
    assert_eq!(library.state().await, "deleted|true|none");
    library.drop().await;
}

#[tokio::test]
async fn syncing_an_online_asset_again_changes_nothing() {
    let Some(library) = TestLibrary::create("again").await else {
        return;
    };
    let path = library.write("asset.png");
    library.sync(&path).await;
    let queued = library.queued_jobs().await;
    let updated = library
        .text(r#"select "updatedAt"::text from "asset""#)
        .await;

    library.sync(&path).await;
    assert_eq!(library.queued_jobs().await, queued);
    assert_eq!(
        library
            .text(r#"select "updatedAt"::text from "asset""#)
            .await,
        updated
    );
    library.drop().await;
}
