use immich_core::env::Env;
use immich_db::boot;
use immich_db::ledger;
use immich_db::upgrade::{self, Assessment, PORTED_MIGRATIONS};
use immich_db::{Db, DbError};
use sqlx::{AssertSqlSafe, Connection, PgConnection, PgPool};

const TEST_DB_URL: &str = "IMMICH_RS_TEST_DB_URL";

macro_rules! node_sources {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_str!(concat!("../../../../server/src/schema/migrations/", $name, ".ts")))),*]
    };
}

const NODE_SOURCES: &[(&str, &str)] = node_sources![
    "1795125596774-AddAssetVideoIsFragmented",
    "1795460399401-AddSessionSyncCheckpointIsPendingReset",
    "1795463242422-AddAuthChallengeCodeChallenge",
    "1795654396198-AssetOriginalPathByteOrder",
    "1796032388298-ChangeKeyframeTimesAndVideoBitrateToBigint",
    "1796321788275-AddAlbumIsPinnedColumn",
    "1796376249454-KeepClipModelForExistingInstances",
    "1796382226277-InlineVectors",
    "1796389612254-RemoveBackupsBetaConfig",
    "1796659651844-MarkSetupCompleteForExistingInstances",
    "1797011494026-AddAssetVideoTimeBaseNum",
    "1797014469784-CreateAssetUploadTable",
    "1797515777101-RemoveAssetReplacePermission",
    "1797803890000-NullNonPositiveDimensions",
    "1797954110099-UpdateOcrPendingResetTrigger",
];

const SNAPSHOT_QUERIES: &[&str] = &[
    "SELECT table_name || '.' || column_name || ' ' || data_type || ' ' || coalesce(collation_name, '-') || ' ' || is_nullable || ' ' || coalesce(column_default, '-') FROM information_schema.columns WHERE table_schema = 'public' ORDER BY 1",
    "SELECT indexname || ' ' || indexdef FROM pg_indexes WHERE schemaname = 'public' ORDER BY 1",
    "SELECT conrelid::regclass::text || ' ' || conname || ' ' || pg_get_constraintdef(oid) FROM pg_constraint WHERE connamespace = 'public'::regnamespace ORDER BY 1",
    "SELECT proname || ' ' || md5(pg_get_functiondef(p.oid)) FROM pg_proc p WHERE pronamespace = 'public'::regnamespace AND prokind = 'f' AND NOT EXISTS (SELECT 1 FROM pg_depend d WHERE d.objid = p.oid AND d.deptype = 'e') ORDER BY 1",
    "SELECT tgname || ' ' || pg_get_triggerdef(oid) FROM pg_trigger WHERE NOT tgisinternal ORDER BY 1",
    "SELECT relname || ' ' || coalesce(array_to_string(reloptions, ','), '-') FROM pg_class WHERE relnamespace = 'public'::regnamespace AND relkind = 'r' ORDER BY 1",
    "SELECT name || ' ' || value::text FROM migration_overrides ORDER BY 1",
    "SELECT key || ' ' || value::text FROM system_metadata ORDER BY 1",
    "SELECT name FROM kysely_migrations ORDER BY 1",
];

type Dimensions = (Option<i32>, Option<i32>, Option<i32>, Option<i32>);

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
        let db = match Db::connect(&env(&url, false)).await {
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

    async fn snapshot(&self) -> Vec<Vec<String>> {
        let mut snapshot = Vec::new();
        for query in SNAPSHOT_QUERIES {
            let rows: Result<Vec<String>, _> = sqlx::query_scalar(AssertSqlSafe(*query))
                .fetch_all(self.pool())
                .await;
            match rows {
                Ok(rows) => snapshot.push(rows),
                Err(error) => panic!("{query}: {error}"),
            }
        }
        snapshot
    }

    async fn ledger(&self) -> Vec<(String, String)> {
        sqlx::query_as("SELECT name, timestamp FROM kysely_migrations ORDER BY name")
            .fetch_all(self.pool())
            .await
            .unwrap_or_default()
    }

    async fn downgrade(&self) {
        for (name, source) in NODE_SOURCES.iter().rev() {
            for statement in down_statements(source) {
                self.exec(&statement).await;
            }
            let deleted = sqlx::query("DELETE FROM kysely_migrations WHERE name = $1")
                .bind(*name)
                .execute(self.pool())
                .await;
            assert!(deleted.is_ok());
        }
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

fn env(url: &str, skip_migrations: bool) -> Env {
    let mut vars = vec![
        ("DB_URL", url),
        ("IMMICH_RS_API_DB_POOL", "4"),
        ("IMMICH_RS_JOBS_DB_POOL", "2"),
    ];
    if skip_migrations {
        vars.push(("DB_SKIP_MIGRATIONS", "true"));
    }
    match Env::from_vars(vars) {
        Ok(env) => env,
        Err(error) => panic!("env: {error}"),
    }
}

async fn connect(url: &str) -> PgConnection {
    match PgConnection::connect(url).await {
        Ok(connection) => connection,
        Err(error) => panic!("connect {url}: {error}"),
    }
}

fn down_statements(source: &str) -> Vec<String> {
    let start = source
        .find("export async function down")
        .unwrap_or(source.len());
    let mut statements = Vec::new();
    let mut rest = &source[start..];
    while let Some(open) = rest.find("sql`") {
        let body = &rest[open + 4..];
        let Some(close) = body.find('`') else {
            panic!("unterminated template")
        };
        statements.push(body[..close].replace("\\\\", "\\"));
        rest = &body[close + 1..];
    }
    statements
}

async fn seed_v342_data(scratch: &Scratch) {
    scratch
        .exec(
            "INSERT INTO cluster_group (id) VALUES ('00000000-0000-4000-8000-000000000003');
             INSERT INTO \"user\" (id, email, name, \"clusterGroupId\") VALUES ('00000000-0000-4000-8000-000000000001', 'admin@example.com', 'admin', '00000000-0000-4000-8000-000000000003');
             INSERT INTO api_key (id, name, key, \"userId\", permissions) VALUES ('00000000-0000-4000-8000-000000000002', 'k', '\\x01', '00000000-0000-4000-8000-000000000001', '{asset.read,asset.replace}');
             INSERT INTO system_metadata (key, value) VALUES ('system-config', '{\"backup\":{\"beta\":{\"enabled\":true},\"database\":{\"enabled\":true}}}');
             INSERT INTO asset (id, \"ownerId\", type, \"originalPath\", \"fileCreatedAt\", \"fileModifiedAt\", checksum, \"originalFileName\", \"localDateTime\", \"checksumAlgorithm\", width, height) VALUES
               ('00000000-0000-4000-8000-000000000011', '00000000-0000-4000-8000-000000000001', 'IMAGE', '/a.jpg', now(), now(), '\\x11', 'a.jpg', now(), 'sha1', 0, -1),
               ('00000000-0000-4000-8000-000000000012', '00000000-0000-4000-8000-000000000001', 'IMAGE', '/b.jpg', now(), now(), '\\x12', 'b.jpg', now(), 'sha1', 1000, 2000),
               ('00000000-0000-4000-8000-000000000013', '00000000-0000-4000-8000-000000000001', 'IMAGE', '/c.jpg', now(), now(), '\\x13', 'c.jpg', now(), 'sha1', -5, 300);
             INSERT INTO asset_exif (\"assetId\", \"exifImageWidth\", \"exifImageHeight\") VALUES
               ('00000000-0000-4000-8000-000000000011', -1, 0),
               ('00000000-0000-4000-8000-000000000012', 1000, 2000),
               ('00000000-0000-4000-8000-000000000013', 400, -7);",
        )
        .await;
}

#[tokio::test]
async fn upgrades_a_v342_database_like_node() {
    let Some(scratch) = Scratch::create().await else {
        return;
    };
    let pool = scratch.pool();
    let applied = ledger::apply_baseline(pool).await;
    assert!(applied.is_ok(), "{applied:?}");
    let expected_schema = scratch.snapshot().await;

    scratch.downgrade().await;
    seed_v342_data(&scratch).await;
    let before = scratch.ledger().await;
    let base = ledger::expected_migrations().len() - PORTED_MIGRATIONS.len();
    assert_eq!(before.len(), base);
    assert!(matches!(
        upgrade::assess(pool).await,
        Ok(Assessment::Upgrade { count, ref pending }) if count == base && pending.len() == PORTED_MIGRATIONS.len()
    ));

    let skip = boot::run_boot_checks(&scratch.db, &env(&scratch.url, true)).await;
    assert!(
        matches!(&skip, Err(DbError::Boot(message)) if message.contains("DB_SKIP_MIGRATIONS")),
        "{skip:?}"
    );
    assert_eq!(scratch.ledger().await, before);

    let report = boot::run_boot_checks(&scratch.db, &env(&scratch.url, false)).await;
    let Ok(report) = report else {
        panic!("boot failed: {report:?}")
    };
    assert_eq!(report.ledger_count, ledger::expected_migrations().len());
    assert_eq!(
        report.migrations_applied,
        PORTED_MIGRATIONS
            .iter()
            .map(|migration| migration.name.to_owned())
            .collect::<Vec<_>>()
    );

    let after = scratch.ledger().await;
    assert_eq!(&after[..base], &before[..]);
    let new_rows = &after[base..];
    let mut previous = before
        .iter()
        .map(|(name, timestamp)| upgrade::parse_executed_at(name, timestamp).unwrap_or(0))
        .max()
        .unwrap_or(0);
    for (name, timestamp) in new_rows {
        assert_eq!(timestamp.len(), 24, "{timestamp}");
        assert!(timestamp.ends_with('Z'));
        let executed_at = upgrade::parse_executed_at(name, timestamp).unwrap_or(0);
        assert!(executed_at > previous);
        previous = executed_at;
    }

    let mut upgraded = scratch.snapshot().await;
    let metadata = upgraded.remove(7);
    let mut expected = expected_schema.clone();
    expected.remove(7);
    assert_eq!(upgraded, expected);
    assert!(metadata.contains(&"setup {\"isComplete\": true}".to_owned()));
    assert!(metadata.contains(
        &"system-config {\"backup\": {\"database\": {\"enabled\": true}}, \"machineLearning\": {\"clip\": {\"modelName\": \"ViT-B-32__openai\"}}}"
            .to_owned()
    ));
    let permissions: Vec<String> =
        sqlx::query_scalar("SELECT unnest(permissions)::text FROM api_key")
            .fetch_all(pool)
            .await
            .unwrap_or_default();
    assert_eq!(permissions, vec!["asset.read".to_owned()]);
    let dimensions: Vec<Dimensions> = sqlx::query_as(
        "SELECT a.width, a.height, e.\"exifImageWidth\", e.\"exifImageHeight\" FROM asset a JOIN asset_exif e ON e.\"assetId\" = a.id ORDER BY a.id",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    assert_eq!(
        dimensions,
        vec![
            (None, None, None, None),
            (Some(1000), Some(2000), Some(1000), Some(2000)),
            (None, Some(300), Some(400), None),
        ]
    );
    let lock_rows: Vec<(String, i32)> =
        sqlx::query_as("SELECT id, is_locked FROM kysely_migrations_lock")
            .fetch_all(pool)
            .await
            .unwrap_or_default();
    assert_eq!(lock_rows, vec![("migration_lock".to_owned(), 0)]);

    let again = boot::run_boot_checks(&scratch.db, &env(&scratch.url, false)).await;
    assert!(again.is_ok_and(|report| report.migrations_applied.is_empty()));

    scratch.drop_database().await;
}

#[tokio::test]
async fn failed_upgrade_rolls_back_and_unknown_migrations_refuse() {
    let Some(scratch) = Scratch::create().await else {
        return;
    };
    let pool = scratch.pool();
    let applied = ledger::apply_baseline(pool).await;
    assert!(applied.is_ok(), "{applied:?}");
    scratch.downgrade().await;
    let before = scratch.ledger().await;

    scratch
        .exec("CREATE TABLE asset_upload (id uuid PRIMARY KEY)")
        .await;
    let failed = upgrade::run_migrations(pool).await;
    assert!(matches!(failed, Err(DbError::Sqlx(_))), "{failed:?}");
    assert_eq!(scratch.ledger().await, before);
    let column: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'asset_video' AND column_name = 'isFragmented')",
    )
    .fetch_one(pool)
    .await
    .unwrap_or(true);
    assert!(!column);
    scratch.exec("DROP TABLE asset_upload").await;

    scratch
        .exec("INSERT INTO kysely_migrations (name, timestamp) VALUES ('1899999999999-FromTheFuture', '2026-01-01T00:00:00.000Z')")
        .await;
    let assessed = upgrade::assess(pool).await;
    assert!(
        matches!(&assessed, Err(DbError::Ledger(mismatch)) if mismatch.extra == vec!["1899999999999-FromTheFuture".to_owned()]),
        "{assessed:?}"
    );
    let message = assessed.err().map(|e| e.to_string()).unwrap_or_default();
    assert!(
        message.contains("downgrades are not supported"),
        "{message}"
    );
    let refused = boot::run_boot_checks(&scratch.db, &env(&scratch.url, false)).await;
    assert!(matches!(refused, Err(DbError::Ledger(_))), "{refused:?}");
    scratch
        .exec("DELETE FROM kysely_migrations WHERE name = '1899999999999-FromTheFuture'")
        .await;

    scratch
        .exec("DELETE FROM kysely_migrations WHERE name = '1792568637987-AddAssetOwnerIdUpdateIdIndex'")
        .await;
    let older = upgrade::assess(pool).await;
    assert!(
        matches!(&older, Err(DbError::Ledger(mismatch)) if mismatch.missing.len() == PORTED_MIGRATIONS.len() + 1),
        "{older:?}"
    );
    assert!(
        older
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default()
            .contains("v3.4.x")
    );

    scratch.drop_database().await;
}
