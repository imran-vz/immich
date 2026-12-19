use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, Connection, PgConnection, PgPool, Row};

use super::sqlite;
use super::*;
use crate::ModuleConfig;

const ADMIN_URL: &str = "postgres://postgres:postgres@localhost:5440/postgres";
const DATABASE: &str = "immich_fb_legacy_test";
const R1: &str = "11111111-1111-4111-8111-111111111111";
const BACKEND: &str = "22222222-2222-4222-8222-222222222222";
const SCHEDULE: &str = "33333333-3333-4333-8333-333333333333";

async fn admin() -> PgConnection {
    PgConnection::connect(ADMIN_URL)
        .await
        .expect("admin connection")
}

async fn recreate_database() -> PgPool {
    let mut connection = admin().await;
    sqlx::query(AssertSqlSafe(format!(
        "DROP DATABASE IF EXISTS {DATABASE} WITH (FORCE)"
    )))
    .execute(&mut connection)
    .await
    .expect("drop");
    sqlx::query(AssertSqlSafe(format!("CREATE DATABASE {DATABASE}")))
        .execute(&mut connection)
        .await
        .expect("create");
    let pool = PgPool::connect(&format!(
        "postgres://postgres:postgres@localhost:5440/{DATABASE}"
    ))
    .await
    .expect("pool");
    crate::db::run_migrations(&pool).await.expect("migrations");
    pool
}

async fn drop_database(pool: PgPool) {
    pool.close().await;
    let mut connection = admin().await;
    sqlx::query(AssertSqlSafe(format!(
        "DROP DATABASE IF EXISTS {DATABASE} WITH (FORCE)"
    )))
    .execute(&mut connection)
    .await
    .expect("drop");
}

fn seed(path: &std::path::Path) {
    let connection = sqlite::create_app_database(path);
    connection
        .execute_batch(&format!(
            r#"
            PRAGMA foreign_keys = OFF;
            insert into config (key, value) values ('encryption-key', 'abcd');
            insert into config (key, value) values ('telemetry', 'full');
            insert into config (key, value) values ('restic-o-rest-connections', ' 8x');
            insert into config (key, value) values ('throttle-bytes-per-sec', '1000');
            insert into config (key, value) values ('throttle-quiet-hours', '');
            insert into config (key, value) values ('support-mode', '{{"remainingRuns":2}}');
            insert into config (key, value) values ('unknown', 'x');
            insert into backends (id, configuration) values ('{BACKEND}', '{{"type":"local","path":"/x"}}');
            insert into repositories (id, backendId, remoteId, retentionPolicy) values ('{R1}', '{BACKEND}', 'remote-1', '{{"keepLast":3}}');
            insert into repositories (id, backendId, remoteId) values ('legacy-id', '{BACKEND}', 'remote-2');
            insert into repositories (id, backendId, remoteId) values ('orphan', 'missing', 'remote-3');
            insert into repositoryPaths (id, path) values ('{R1}', '/data');
            insert into repositoryPaths (id, path) values ('orphan', '/skip');
            insert into schedules (id, name, paused, cron, ordering, lastRun, lastFinished)
              values ('{SCHEDULE}', 'Nightly', 0, '0 3 * * *', '["{R1}","legacy-id","orphan"]', '2026-01-02T03:00:00.000Z', null);
            insert into repositorySchedules (repository, schedule) values ('{R1}', '{SCHEDULE}');
            insert into repositoryIntegrationImmich (id, configuration, scheduleId)
              values ('legacy-id', '{{"dataFolders":["upload"],"libraries":"all","backupConfiguration":true}}', null);
            insert into repositoryLocalMetrics (id, sizeBytes, lastBackup, lastBackupDuration, lastBackupStatus)
              values ('{R1}', 1234, '2026-01-02T03:10:00.000Z', 600, 'complete');
            insert into jobs (id, name, repositoryId, data, status, outcome, logFilePath, queuedAt, start, "end")
              values ('job-1', 'repository-backup', 'legacy-id', '{{"repositoryId":"legacy-id","resumed":false}}', 'complete',
                      '{{"errors":[]}}', 'logs/jobs/job-1.jsonl', '', '2026-01-02T03:00:00.000Z', '2026-01-02T03:10:00.000Z');
            "#
        ))
        .expect("seed");
}

#[test]
fn parses_integers_like_javascript() {
    assert_eq!(parse_int(&json!("42")), json!(42));
    assert_eq!(parse_int(&json!("  -7px")), json!(-7));
    assert_eq!(parse_int(&json!("0x10")), json!(16));
    assert_eq!(parse_int(&json!("abc")), Value::Null);
    assert_eq!(parse_int(&Value::Null), Value::Null);
}

#[test]
fn recognises_zod_uuids() {
    assert!(is_uuid(&json!(R1)));
    assert!(is_uuid(&json!("00000000-0000-0000-0000-000000000000")));
    assert!(!is_uuid(&json!("11111111-1111-0111-8111-111111111111")));
    assert!(!is_uuid(&json!("legacy-id")));
    assert_eq!(to_id(&json!(R1)), R1);
    assert_ne!(to_id(&json!("legacy-id")), "legacy-id");
}

#[tokio::test]
async fn imports_legacy_state() {
    let directory = tempfile::tempdir().expect("tempdir");
    let path = directory.path().join("state.sqlite3");
    seed(&path);
    let pool = recreate_database().await;
    let orchestrator = Orchestrator::new(pool.clone(), ModuleConfig::default());
    let result = orchestrator.legacy_import_from(directory.path()).await;
    let checks = async {
        result.expect("import");
        assert!(!path.exists());
        assert!(directory.path().join("state.sqlite3.imported").exists());

        let config: Vec<(String, Value)> = sqlx::query(
            r#"SELECT "key"::text AS key, "value" FROM futo_backups_config ORDER BY "key""#,
        )
        .fetch_all(&pool)
        .await
        .expect("config")
        .iter()
        .map(|row| (row.get("key"), row.get("value")))
        .collect();
        assert_eq!(
            config,
            vec![
                ("encryption-key".to_owned(), json!({ "key": "abcd" })),
                (
                    "restic-o-rest-connections".to_owned(),
                    json!({ "connections": 8 })
                ),
                ("support-mode".to_owned(), json!({ "remainingRuns": 2 })),
                ("telemetry".to_owned(), json!({ "level": "full" })),
                ("throttle".to_owned(), json!({ "bytesPerSec": 1000 })),
            ]
        );

        let repositories = sqlx::query(
            r#"SELECT "id"::text AS id, "remoteId", "retentionPolicy" FROM futo_backups_repositories ORDER BY "remoteId""#,
        )
        .fetch_all(&pool)
        .await
        .expect("repositories");
        assert_eq!(repositories.len(), 2);
        assert_eq!(repositories[0].get::<String, _>("id"), R1);
        assert_eq!(
            repositories[0].get::<Option<Value>, _>("retentionPolicy"),
            Some(json!({ "keepLast": 3 }))
        );
        let mapped: String = repositories[1].get("id");
        assert_ne!(mapped, "legacy-id");

        let schedules = sqlx::query(
            r#"SELECT "id"::text AS id, "name", "cron", "paused", "ordering"::text[] AS ordering, "lastRun" FROM futo_backups_schedule ORDER BY "name""#,
        )
        .fetch_all(&pool)
        .await
        .expect("schedules");
        assert_eq!(schedules.len(), 2);
        assert_eq!(schedules[0].get::<String, _>("name"), "Immich Backup");
        assert_eq!(schedules[0].get::<String, _>("cron"), "0 2 * * *");
        assert!(schedules[0].get::<bool, _>("paused"));
        assert_eq!(
            schedules[0].get::<Vec<String>, _>("ordering"),
            vec![mapped.clone()]
        );
        assert_eq!(schedules[1].get::<String, _>("cron"), "@daily");
        assert!(!schedules[1].get::<bool, _>("paused"));
        assert_eq!(
            schedules[1].get::<Vec<String>, _>("ordering"),
            vec![R1.to_owned(), mapped.clone()]
        );
        let immich_schedule: String = schedules[0].get("id");

        let links: Vec<(String, String)> = sqlx::query(
            r#"SELECT "repositoryId"::text AS r, "scheduleId"::text AS s FROM futo_backups_repository_schedule ORDER BY "repositoryId" = $1::uuid DESC"#,
        )
        .bind(R1)
        .fetch_all(&pool)
        .await
        .expect("links")
        .iter()
        .map(|row| (row.get("r"), row.get("s")))
        .collect();
        assert_eq!(
            links,
            vec![
                (R1.to_owned(), SCHEDULE.to_owned()),
                (mapped.clone(), immich_schedule.clone())
            ]
        );

        let integration = sqlx::query(
            r#"SELECT "repositoryId"::text AS r, "scheduleId"::text AS s, "configuration" FROM futo_backups_integrations_immich_config"#,
        )
        .fetch_one(&pool)
        .await
        .expect("integration");
        assert_eq!(integration.get::<String, _>("r"), mapped);
        assert_eq!(integration.get::<String, _>("s"), immich_schedule);
        assert_eq!(
            integration.get::<Value, _>("configuration"),
            json!({ "dataFolders": ["upload"], "backupConfiguration": true, "libraries": ["all"] })
        );

        let paths: Vec<String> =
            sqlx::query_scalar(r#"SELECT "path" FROM futo_backups_repository_path"#)
                .fetch_all(&pool)
                .await
                .expect("paths");
        assert_eq!(paths, vec!["/data".to_owned()]);

        let metrics = sqlx::query(
            r#"SELECT "sizeBytes", "lastBackupDuration", "lastBackupStatus"::text AS status FROM futo_backups_local_metrics"#,
        )
        .fetch_one(&pool)
        .await
        .expect("metrics");
        assert_eq!(metrics.get::<i64, _>("sizeBytes"), 1234);
        assert_eq!(
            metrics.get::<Option<i32>, _>("lastBackupDuration"),
            Some(600)
        );
        assert_eq!(metrics.get::<String, _>("status"), "complete");

        let job = sqlx::query(
            r#"SELECT "id"::text AS id, "repositoryId", "data", "status"::text AS status, "outcome",
                      to_char("queuedAt" AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS') AS queued
               FROM futo_backups_jobs"#,
        )
        .fetch_one(&pool)
        .await
        .expect("job");
        assert_ne!(job.get::<String, _>("id"), "job-1");
        assert_eq!(job.get::<String, _>("repositoryId"), mapped);
        assert_eq!(
            job.get::<Value, _>("data"),
            json!({ "repositoryId": mapped, "resumed": false })
        );
        assert_eq!(job.get::<String, _>("status"), "complete");
        assert_eq!(
            job.get::<Option<Value>, _>("outcome"),
            Some(json!({ "errors": [] }))
        );
        assert_eq!(job.get::<String, _>("queued"), "2026-01-02T03:00:00");

        std::fs::write(&path, b"again").expect("recreate");
        orchestrator
            .legacy_import_from(directory.path())
            .await
            .expect("second import");
        assert!(!path.exists());
    };
    checks.await;
    drop(orchestrator);
    drop_database(pool).await;
}

#[tokio::test]
async fn skips_missing_state() {
    let directory = tempfile::tempdir().expect("tempdir");
    let pool = PgPool::connect_lazy(ADMIN_URL).expect("lazy pool");
    let orchestrator = Orchestrator::new(pool, ModuleConfig::default());
    orchestrator
        .legacy_import_from(directory.path())
        .await
        .expect("no-op");
}
