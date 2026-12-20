use std::time::Duration;

use immich_core::enums::{DatabaseExtension, DatabaseLock};
use immich_core::env::Env;
use immich_db::boot::{self, ExtensionCheck};
use immich_db::ledger::{self, LedgerState};
use immich_db::rs_migrations::{self, RS_MIGRATIONS};
use immich_db::{Db, DbError, IsolationLevel};
use sqlx::{AssertSqlSafe, Connection, PgConnection, PgPool};

const TEST_DB_URL: &str = "IMMICH_RS_TEST_DB_URL";

struct Scratch {
    admin_url: String,
    name: String,
    url: String,
    db: Db,
}

impl Scratch {
    async fn create() -> Option<Self> {
        let Ok(admin_url) = std::env::var(TEST_DB_URL) else {
            eprintln!("skipping: {TEST_DB_URL} is not set");
            return None;
        };
        let name = format!("immich_rs_test_{}", uuid::Uuid::new_v4().simple());
        let mut admin = connect(&admin_url).await;
        let created = sqlx::raw_sql(AssertSqlSafe(format!("CREATE DATABASE \"{name}\"")))
            .execute(&mut admin)
            .await;
        assert!(created.is_ok(), "create database: {created:?}");
        let _ = admin.close().await;

        let mut parsed = match url::Url::parse(&admin_url) {
            Ok(parsed) => parsed,
            Err(error) => panic!("{TEST_DB_URL}: {error}"),
        };
        parsed.set_path(&format!("/{name}"));
        let url = parsed.to_string();
        let env = Env::from_vars([
            ("DB_URL", url.as_str()),
            ("IMMICH_RS_API_DB_POOL", "4"),
            ("IMMICH_RS_JOBS_DB_POOL", "2"),
        ]);
        let env = match env {
            Ok(env) => env,
            Err(error) => panic!("env: {error}"),
        };
        let db = match Db::connect(&env).await {
            Ok(db) => db,
            Err(error) => panic!("connect: {error}"),
        };
        Some(Self {
            admin_url,
            name,
            url,
            db,
        })
    }

    fn pool(&self) -> &PgPool {
        &self.db.api
    }

    async fn exec(&self, sql: &str) {
        let result = sqlx::raw_sql(AssertSqlSafe(sql.to_owned()))
            .execute(self.pool())
            .await;
        assert!(result.is_ok(), "{sql}: {result:?}");
    }

    async fn drop_database(self) {
        self.db.close().await;
        let mut admin = connect(&self.admin_url).await;
        let dropped = sqlx::raw_sql(AssertSqlSafe(format!(
            "DROP DATABASE IF EXISTS \"{}\" WITH (FORCE)",
            self.name
        )))
        .execute(&mut admin)
        .await;
        assert!(dropped.is_ok(), "drop database: {dropped:?}");
        let _ = admin.close().await;
    }
}

async fn connect(url: &str) -> PgConnection {
    match PgConnection::connect(url).await {
        Ok(connection) => connection,
        Err(error) => panic!("connect {url}: {error}"),
    }
}

async fn other_connection_try_lock(url: &str, lock: DatabaseLock) -> bool {
    let mut connection = connect(url).await;
    let locked = immich_db::lock::acquire_try_lock(&mut connection, lock).await;
    let _ = connection.close().await;
    matches!(locked, Ok(true))
}

async fn vector_indexes(pool: &PgPool) -> Vec<(String, String)> {
    sqlx::query_as(
        "SELECT indexname::text, indexdef FROM pg_indexes WHERE indexname IN ('clip_index', 'face_index') ORDER BY 1",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

async fn create_ledger(scratch: &Scratch) {
    scratch
        .exec(
            "CREATE TABLE public.kysely_migrations (
               name varchar(255) NOT NULL PRIMARY KEY,
               timestamp varchar(255) NOT NULL
             )",
        )
        .await;
}

async fn insert_ledger(scratch: &Scratch, names: &[&str]) {
    for name in names {
        let inserted = sqlx::query(
            "INSERT INTO public.kysely_migrations (name, timestamp) VALUES ($1, now()::text)",
        )
        .bind(*name)
        .execute(scratch.pool())
        .await;
        assert!(inserted.is_ok(), "{inserted:?}");
    }
}

#[tokio::test]
async fn pools_connect_and_transactions_work() {
    let Some(scratch) = Scratch::create().await else {
        return;
    };

    let one: Result<i32, _> = sqlx::query_scalar("SELECT 1")
        .fetch_one(&scratch.db.api)
        .await;
    assert_eq!(one.ok(), Some(1));
    let two: Result<i32, _> = sqlx::query_scalar("SELECT 2")
        .fetch_one(&scratch.db.jobs)
        .await;
    assert_eq!(two.ok(), Some(2));
    assert_eq!(scratch.db.api.options().get_max_connections(), 4);
    assert_eq!(scratch.db.jobs.options().get_max_connections(), 2);

    scratch.exec("CREATE TABLE t (v int)").await;
    let committed: Result<(), sqlx::Error> = scratch
        .db
        .transaction(|tx| {
            Box::pin(async move {
                sqlx::query("INSERT INTO t VALUES (1)")
                    .execute(&mut *tx)
                    .await?;
                Ok(())
            })
        })
        .await;
    assert!(committed.is_ok());
    let rolled_back: Result<(), sqlx::Error> = scratch
        .db
        .transaction(|tx| {
            Box::pin(async move {
                sqlx::query("INSERT INTO t VALUES (2)")
                    .execute(&mut *tx)
                    .await?;
                Err(sqlx::Error::RowNotFound)
            })
        })
        .await;
    assert!(rolled_back.is_err());
    let values: Vec<i32> = sqlx::query_scalar("SELECT v FROM t ORDER BY v")
        .fetch_all(scratch.pool())
        .await
        .unwrap_or_default();
    assert_eq!(values, vec![1]);

    let tx = scratch.db.begin_with(IsolationLevel::Serializable).await;
    assert!(tx.is_ok());
    if let Ok(mut tx) = tx {
        let level: Result<String, _> = sqlx::query_scalar("SHOW transaction_isolation")
            .fetch_one(&mut *tx)
            .await;
        assert_eq!(level.ok().as_deref(), Some("serializable"));
        let _ = tx.rollback().await;
    }

    let url_env = Env::from_vars([("DB_URL", scratch.url.as_str())]).ok();
    assert!(url_env.is_some_and(|env| Db::connect_lazy(&env).is_ok()));
    scratch.drop_database().await;
}

#[tokio::test]
async fn immich_rs_migrations_apply_once() {
    let Some(scratch) = Scratch::create().await else {
        return;
    };
    let pool = scratch.pool();

    let applied = rs_migrations::run_rs_migrations(pool).await;
    assert_eq!(
        applied.ok(),
        Some(vec![
            "0001_job_queue".to_owned(),
            "0002_job_interruptions".to_owned()
        ])
    );
    let again = rs_migrations::run_rs_migrations(pool).await;
    assert_eq!(again.ok(), Some(Vec::new()));
    let recorded = rs_migrations::applied_rs_migrations(pool)
        .await
        .unwrap_or_default();
    assert_eq!(recorded.len(), RS_MIGRATIONS.len());

    let insert = |dedup: Option<&'static str>,
                  job_key: Option<&'static str>,
                  state: &'static str| {
        sqlx::query("INSERT INTO immich_rs.job (queue, name, state, dedup_key, job_key) VALUES ('backgroundTask', 'VersionCheck', $1, $2, $3)")
            .bind(state)
            .bind(dedup)
            .bind(job_key)
            .execute(pool)
    };
    assert!(insert(Some("VersionCheck"), None, "waiting").await.is_ok());
    assert!(insert(Some("VersionCheck"), None, "waiting").await.is_err());
    assert!(insert(Some("VersionCheck"), None, "active").await.is_err());
    scratch
        .exec("UPDATE immich_rs.job SET state = 'failed' WHERE dedup_key = 'VersionCheck'")
        .await;
    assert!(insert(Some("VersionCheck"), None, "waiting").await.is_ok());

    assert!(insert(None, Some("album/user"), "waiting").await.is_ok());
    scratch
        .exec("UPDATE immich_rs.job SET state = 'failed' WHERE job_key = 'album/user'")
        .await;
    assert!(insert(None, Some("album/user"), "waiting").await.is_err());
    assert!(insert(None, None, "bogus").await.is_err());

    let paused = sqlx::query(
        "INSERT INTO immich_rs.queue_state (queue, is_paused) VALUES ('thumbnailGeneration', true)",
    )
    .execute(pool)
    .await;
    assert!(paused.is_ok());

    let plan: Vec<String> = sqlx::query_scalar(
        "EXPLAIN SELECT id FROM immich_rs.job WHERE queue = 'x' AND state IN ('waiting', 'delayed') ORDER BY priority, run_at, id",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    assert!(!plan.is_empty());

    scratch
        .exec("INSERT INTO immich_rs.migrations (name) VALUES ('9999_from_the_future')")
        .await;
    let future = rs_migrations::run_rs_migrations(pool).await;
    assert!(
        matches!(future, Err(DbError::RsMigrations(message)) if message.contains("9999_from_the_future"))
    );

    scratch.drop_database().await;
}

#[tokio::test]
async fn advisory_locks_exclude_other_sessions() {
    let Some(scratch) = Scratch::create().await else {
        return;
    };
    let db = scratch.db.clone();
    let lock = DatabaseLock::NightlyJobs;

    let held = db.try_lock(lock).await.ok().flatten();
    assert!(held.is_some());
    assert!(matches!(db.try_lock(lock).await, Ok(None)));
    assert!(!other_connection_try_lock(&scratch.url, lock).await);
    if let Some(held) = held {
        assert_eq!(held.lock(), lock);
        assert!(held.release().await.is_ok());
    }
    let again = db.try_lock(lock).await.ok().flatten();
    assert!(again.is_some());
    drop(again);

    let url = scratch.url.clone();
    let inner_db = db.clone();
    let result: Result<bool, sqlx::Error> = db
        .with_lock(DatabaseLock::Migrations, || async move {
            assert!(inner_db.is_busy(DatabaseLock::Migrations));
            assert!(!inner_db.is_busy(DatabaseLock::Library));
            Ok(other_connection_try_lock(&url, DatabaseLock::Migrations).await)
        })
        .await;
    assert_eq!(result.ok(), Some(false));
    assert!(!db.is_busy(DatabaseLock::Migrations));
    assert!(other_connection_try_lock(&scratch.url, DatabaseLock::Migrations).await);

    let failed: Result<(), sqlx::Error> = db
        .with_lock(DatabaseLock::Library, || async {
            Err(sqlx::Error::RowNotFound)
        })
        .await;
    assert!(failed.is_err());
    assert!(other_connection_try_lock(&scratch.url, DatabaseLock::Library).await);

    let cancelled = tokio::time::timeout(
        Duration::from_millis(200),
        db.with_lock(DatabaseLock::VersionCheck, || async {
            tokio::time::sleep(Duration::from_secs(60)).await;
            Ok::<(), sqlx::Error>(())
        }),
    )
    .await;
    assert!(cancelled.is_err());
    let mut released = false;
    for _ in 0..50 {
        if other_connection_try_lock(&scratch.url, DatabaseLock::VersionCheck).await {
            released = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(
        released,
        "cancelled with_lock must not leak the advisory lock"
    );
    db.wait(DatabaseLock::VersionCheck).await;

    scratch.drop_database().await;
}

#[tokio::test]
async fn ledger_check_against_synthetic_table() {
    let Some(scratch) = Scratch::create().await else {
        return;
    };
    let pool = scratch.pool();
    let expected = ledger::expected_migrations();

    assert!(matches!(
        ledger::check_ledger(pool).await,
        Ok(LedgerState::Fresh)
    ));
    create_ledger(&scratch).await;
    assert!(matches!(
        ledger::check_ledger(pool).await,
        Ok(LedgerState::Fresh)
    ));

    insert_ledger(&scratch, &expected).await;
    assert!(matches!(
        ledger::check_ledger(pool).await,
        Ok(LedgerState::Current { count }) if count == expected.len()
    ));

    insert_ledger(&scratch, &["1899999999999-FromTheFuture"]).await;
    match ledger::check_ledger(pool).await {
        Err(DbError::Ledger(mismatch)) => {
            assert!(mismatch.missing.is_empty());
            assert_eq!(
                mismatch.extra,
                vec!["1899999999999-FromTheFuture".to_owned()]
            );
        }
        other => panic!("expected mismatch, got {other:?}"),
    }

    let removed = expected.last().copied().unwrap_or_default();
    scratch
        .exec("DELETE FROM public.kysely_migrations WHERE name = '1899999999999-FromTheFuture'")
        .await;
    let deleted = sqlx::query("DELETE FROM public.kysely_migrations WHERE name = $1")
        .bind(removed)
        .execute(pool)
        .await;
    assert!(deleted.is_ok());
    match ledger::check_ledger(pool).await {
        Err(DbError::Ledger(mismatch)) => {
            assert_eq!(mismatch.missing, vec![removed.to_owned()]);
            assert!(mismatch.extra.is_empty());
        }
        other => panic!("expected mismatch, got {other:?}"),
    }

    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM public.kysely_migrations")
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    assert_eq!(usize::try_from(count).ok(), Some(expected.len() - 1));

    scratch.drop_database().await;
}

#[tokio::test]
async fn baseline_paths() {
    let Some(scratch) = Scratch::create().await else {
        return;
    };
    let pool = scratch.pool();

    if ledger::BASELINE_SQL.trim().is_empty() {
        assert!(matches!(
            ledger::apply_baseline(pool).await,
            Err(DbError::BaselineMissing)
        ));
        let env = Env::from_vars([("DB_URL", scratch.url.as_str())]);
        if let Ok(env) = env {
            let result = boot::run_boot_checks(&scratch.db, &env).await;
            assert!(
                matches!(result, Err(DbError::BaselineMissing)),
                "{result:?}"
            );
            let skip = Env::from_vars([
                ("DB_URL", scratch.url.as_str()),
                ("DB_SKIP_MIGRATIONS", "true"),
            ]);
            if let Ok(skip) = skip {
                let result = boot::run_boot_checks(&scratch.db, &skip).await;
                assert!(matches!(result, Err(DbError::Baseline(_))), "{result:?}");
            }
        }
    }

    let mut synthetic = String::from(
        "\\restrict test\nSELECT pg_catalog.set_config('search_path', '', false);\nCREATE TABLE public.kysely_migrations (name varchar(255) NOT NULL PRIMARY KEY, timestamp varchar(255) NOT NULL);\n",
    );
    for name in ledger::expected_migrations() {
        synthetic.push_str(&format!(
            "INSERT INTO public.kysely_migrations VALUES ('{name}', '0');\n"
        ));
    }
    synthetic.push_str("\\unrestrict test\n");
    let applied = ledger::apply_baseline_sql(pool, &synthetic).await;
    assert!(applied.is_ok(), "{applied:?}");
    assert!(matches!(
        ledger::check_ledger(pool).await,
        Ok(LedgerState::Current { .. })
    ));
    let search_path: Result<String, _> =
        sqlx::query_scalar("SHOW search_path").fetch_one(pool).await;
    assert_ne!(search_path.ok().as_deref(), Some(""));

    let broken = ledger::apply_baseline_sql(
        pool,
        "CREATE TABLE public.half_done (id int);\nSELECT * FROM nope;\n",
    )
    .await;
    assert!(broken.is_err());
    let exists: Result<bool, _> =
        sqlx::query_scalar("SELECT to_regclass('public.half_done') IS NOT NULL")
            .fetch_one(pool)
            .await;
    assert_eq!(exists.ok(), Some(false));

    scratch.drop_database().await;
}

#[tokio::test]
async fn boot_checks_on_existing_database() {
    let Some(scratch) = Scratch::create().await else {
        return;
    };
    let pool = scratch.pool();

    let version = boot::get_postgres_version(pool).await.unwrap_or_default();
    assert!(boot::check_postgres_version(&version).is_ok(), "{version}");
    let detected = boot::detect_vector_extension(pool, None).await;
    assert_eq!(detected.ok(), Some(DatabaseExtension::VectorChord));
    let versions = boot::get_extension_versions(pool, DatabaseExtension::VECTOR_EXTENSIONS)
        .await
        .unwrap_or_default();
    assert!(
        versions
            .iter()
            .any(|version| version.name == "vchord" && version.available_version.is_some())
    );
    assert!(matches!(
        boot::check_extension(DatabaseExtension::VectorChord, &versions),
        Ok(ExtensionCheck::NotActivated)
    ));

    create_ledger(&scratch).await;
    insert_ledger(&scratch, &ledger::expected_migrations()).await;
    let env = Env::from_vars([("DB_URL", scratch.url.as_str())]);
    let Ok(env) = env else { panic!("env") };
    scratch
        .exec(
            "CREATE EXTENSION vector;
             CREATE TABLE smart_search (\"assetId\" uuid PRIMARY KEY, embedding vector(4) NOT NULL);
             CREATE TABLE face_search (\"faceId\" uuid PRIMARY KEY, embedding vector(4) NOT NULL);",
        )
        .await;

    let report = boot::run_boot_checks(&scratch.db, &env).await;
    let Ok(report) = report else {
        panic!("boot checks failed: {report:?}")
    };
    assert_eq!(report.vector_extension, DatabaseExtension::VectorChord);
    assert!(!report.baseline_applied);
    assert_eq!(report.ledger_count, ledger::expected_migrations().len());
    assert_eq!(
        report.rs_migrations_applied,
        vec![
            "0001_job_queue".to_owned(),
            "0002_job_interruptions".to_owned()
        ]
    );
    assert!(other_connection_try_lock(&scratch.url, DatabaseLock::Migrations).await);

    let second = boot::run_boot_checks(&scratch.db, &env).await;
    assert!(second.is_ok_and(|report| report.rs_migrations_applied.is_empty()));

    scratch.drop_database().await;
}

#[tokio::test]
async fn boot_restores_vectorchord_after_a_postgres_major_upgrade() {
    let Some(scratch) = Scratch::create().await else {
        return;
    };
    let pool = scratch.pool();
    let Ok(env) = Env::from_vars([("DB_URL", scratch.url.as_str())]) else {
        panic!("env")
    };
    let first = boot::run_boot_checks(&scratch.db, &env).await;
    assert!(
        first.is_ok_and(|report| report.baseline_applied),
        "fresh boot"
    );
    let indexes = vector_indexes(pool).await;
    assert_eq!(indexes.len(), 2);

    scratch
        .exec(&format!(
            "DROP EXTENSION vchord CASCADE;
             ALTER DATABASE \"{}\" RESET vchordrq.probes",
            scratch.name
        ))
        .await;
    assert!(vector_indexes(pool).await.is_empty());

    let restored = boot::run_boot_checks(&scratch.db, &env).await;
    let Ok(restored) = restored else {
        panic!("boot checks failed: {restored:?}")
    };
    assert!(!restored.baseline_applied);
    assert!(restored.migrations_applied.is_empty());
    assert_eq!(vector_indexes(pool).await, indexes);
    let versions = boot::get_extension_versions(pool, DatabaseExtension::VECTOR_EXTENSIONS)
        .await
        .unwrap_or_default();
    assert!(matches!(
        boot::check_extension(DatabaseExtension::VectorChord, &versions),
        Ok(ExtensionCheck::Ok)
    ));
    let mut connection = connect(&scratch.url).await;
    let probes: Result<String, _> = sqlx::query_scalar("SHOW vchordrq.probes")
        .fetch_one(&mut connection)
        .await;
    assert_eq!(probes.ok().as_deref(), Some("1"));
    let _ = connection.close().await;

    scratch.drop_database().await;
}

#[tokio::test]
async fn boot_explains_how_to_activate_vectorchord_without_permission() {
    let Some(scratch) = Scratch::create().await else {
        return;
    };
    let role = format!("{}_limited", scratch.name);
    create_ledger(&scratch).await;
    insert_ledger(&scratch, &ledger::expected_migrations()).await;
    scratch
        .exec(&format!(
            "CREATE ROLE \"{role}\" LOGIN PASSWORD 'limited';
             GRANT SELECT ON public.kysely_migrations TO \"{role}\""
        ))
        .await;
    let Ok(mut url) = url::Url::parse(&scratch.url) else {
        panic!("url")
    };
    assert!(url.set_username(&role).is_ok());
    assert!(url.set_password(Some("limited")).is_ok());
    let Ok(env) = Env::from_vars([("DB_URL", url.as_str())]) else {
        panic!("env")
    };
    let db = match Db::connect(&env).await {
        Ok(db) => db,
        Err(error) => panic!("connect: {error}"),
    };

    let result = boot::run_boot_checks(&db, &env).await;
    assert!(
        matches!(&result, Err(DbError::Boot(message))
            if message.contains("CREATE EXTENSION IF NOT EXISTS vchord CASCADE")
                && message.contains("permission denied")),
        "{result:?}"
    );

    db.close().await;
    scratch.exec(&format!("DROP OWNED BY \"{role}\"")).await;
    scratch.exec(&format!("DROP ROLE \"{role}\"")).await;
    scratch.drop_database().await;
}
