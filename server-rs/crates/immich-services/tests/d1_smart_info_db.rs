use std::sync::Arc;

use immich_core::enums::{DatabaseExtension, VectorIndex};
use immich_core::env::Env;
use immich_db::Db;
use immich_db::repos::smart_search;
use immich_services::Ctx;
use immich_services::system_config::{ConfigValidateArgs, SystemConfig, default_config};
use serde_json::Value;
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use uuid::Uuid;

const TEST_DB_URL: &str = "IMMICH_RS_TEST_DB_URL";
const DEFAULT_ADMIN_URL: &str = "postgres://postgres:postgres@127.0.0.1:5440/postgres";
const USER: Uuid = Uuid::from_u128(0x1000);
const ASSET: Uuid = Uuid::from_u128(0x2000);

fn env_for(url: &str) -> Env {
    match Env::from_vars([
        ("DB_URL", url),
        ("IMMICH_RS_API_DB_POOL", "4"),
        ("IMMICH_RS_JOBS_DB_POOL", "4"),
    ]) {
        Ok(env) => env,
        Err(error) => panic!("env: {error}"),
    }
}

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
        let name = format!("immich_d1_test_{suffix}");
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
        let env = env_for(url.as_str());
        let db = match Db::connect(&env).await {
            Ok(db) => db,
            Err(error) => panic!("connect: {error}"),
        };
        let ctx = Ctx::from_db(db, env);
        if let Err(error) = immich_db::ledger::apply_baseline(&ctx.db.api).await {
            panic!("baseline: {error}");
        }
        Some(Self {
            admin_url,
            name,
            ctx,
        })
    }

    async fn exec(&self, sql: &str) {
        let result = sqlx::raw_sql(AssertSqlSafe(sql.to_owned()))
            .execute(&self.ctx.db.api)
            .await;
        assert!(result.is_ok(), "{sql}: {result:?}");
    }

    async fn scalar_i64(&self, sql: &str) -> i64 {
        match sqlx::query_scalar::<_, i64>(AssertSqlSafe(sql.to_owned()))
            .fetch_one(&self.ctx.db.api)
            .await
        {
            Ok(value) => value,
            Err(error) => panic!("{sql}: {error}"),
        }
    }

    async fn dim_size(&self) -> i32 {
        match smart_search::get_dimension_size(&self.ctx.db.api, "smart_search", "embedding").await
        {
            Ok(size) => size,
            Err(error) => panic!("dimension size: {error}"),
        }
    }

    async fn clip_indexdef(&self) -> Option<String> {
        match sqlx::query_scalar::<_, String>(
            "select indexdef from pg_indexes where indexname = 'clip_index'",
        )
        .fetch_optional(&self.ctx.db.api)
        .await
        {
            Ok(value) => value,
            Err(error) => panic!("clip_index: {error}"),
        }
    }

    async fn embedding_count(&self) -> i64 {
        self.scalar_i64("select count(*) from smart_search").await
    }

    async fn insert_embedding(&self, dim: usize) {
        let embedding = format!("[{}]", vec!["0.5"; dim].join(","));
        if let Err(error) = smart_search::upsert(&self.ctx.db.api, ASSET, &embedding).await {
            panic!("upsert: {error}");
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

fn config_with_model(model_name: &str) -> SystemConfig {
    let base = default_config();
    let mut value = (*base.value).clone();
    if let Some(clip) = value
        .pointer_mut("/machineLearning/clip")
        .and_then(Value::as_object_mut)
    {
        clip.insert("modelName".to_owned(), Value::String(model_name.to_owned()));
    }
    let mut dto = (*base.dto).clone();
    dto.machine_learning.clip.model_name = model_name.to_owned();
    SystemConfig {
        value: Arc::new(value),
        dto: Arc::new(dto),
    }
}

async fn init(db: &TestDb, new_model: &str, old_model: Option<&str>) {
    let new_config = config_with_model(new_model);
    let old_config = old_model.map(config_with_model);
    if let Err(error) =
        immich_services::smart_info::init(&db.ctx, &new_config, old_config.as_ref()).await
    {
        panic!("init {new_model}: {error:?}");
    }
}

#[tokio::test]
async fn clip_model_change_switches_dimension_size() {
    let Some(db) = TestDb::create("clip_dim").await else {
        return;
    };
    let cluster = Uuid::from_u128(0x3000);
    db.exec(&format!(
        r#"insert into "cluster_group" ("id") values ('{cluster}');
insert into "user" ("id", "email", "name", "password", "clusterGroupId") values ('{USER}', 'user@immich.cloud', 'User', '', '{cluster}');
insert into "asset" ("id", "ownerId", "type", "originalPath", "fileCreatedAt", "fileModifiedAt", "checksum", "originalFileName", "localDateTime", "checksumAlgorithm")
values ('{ASSET}', '{USER}', 'IMAGE', '/data/a.jpg', now(), now(), decode(md5('a'), 'hex'), 'a.jpg', now(), 'sha1');"#
    ))
    .await;

    assert_eq!(db.dim_size().await, 512);
    db.insert_embedding(512).await;

    init(&db, "ViT-B-32__openai", None).await;
    assert_eq!(db.dim_size().await, 512);
    assert_eq!(db.embedding_count().await, 1);

    init(&db, "ViT-B-32__openai", Some("ViT-B-32__openai")).await;
    assert_eq!(db.embedding_count().await, 1);

    init(
        &db,
        "immich-app/ViT-B-16-SigLIP2__webli",
        Some("ViT-B-32__openai"),
    )
    .await;
    assert_eq!(db.dim_size().await, 768);
    assert_eq!(db.embedding_count().await, 0);
    let indexdef = db.clip_indexdef().await.unwrap_or_default();
    assert!(indexdef.contains("vchordrq"), "{indexdef}");
    assert!(indexdef.contains("halfvec_cosine_ops"), "{indexdef}");
    assert_eq!(
        db.scalar_i64("select count(*) from pg_constraint where conname = 'dim_size_constraint'")
            .await,
        0
    );

    db.insert_embedding(768).await;
    init(&db, "ViT-L-14__openai", Some("ViT-B-16-SigLIP2__webli")).await;
    assert_eq!(db.dim_size().await, 768);
    assert_eq!(db.embedding_count().await, 0);

    db.insert_embedding(768).await;
    init(&db, "ViT-L-14__openai", None).await;
    assert_eq!(db.embedding_count().await, 1);

    init(&db, "ViT-B-32__openai", Some("ViT-L-14__openai")).await;
    assert_eq!(db.dim_size().await, 512);
    assert_eq!(db.embedding_count().await, 0);
    db.insert_embedding(512).await;
    assert_eq!(db.embedding_count().await, 1);

    let unknown =
        immich_services::smart_info::init(&db.ctx, &config_with_model("not-a-model"), None).await;
    assert!(unknown.is_err());
    assert_eq!(db.dim_size().await, 512);

    db.drop_database().await;
}

#[tokio::test]
async fn reindex_recreates_missing_clip_index() {
    let Some(db) = TestDb::create("clip_reindex").await else {
        return;
    };
    db.exec("drop index clip_index").await;
    assert!(db.clip_indexdef().await.is_none());

    let result = immich_db::boot::reindex_vectors_if_needed(
        &db.ctx.db.api,
        DatabaseExtension::VectorChord,
        &[VectorIndex::Clip],
    )
    .await;
    assert!(result.is_ok(), "{result:?}");
    let indexdef = db.clip_indexdef().await.unwrap_or_default();
    assert!(indexdef.contains("vchordrq"), "{indexdef}");
    assert!(indexdef.contains("lists = [1]"), "{indexdef}");
    assert_eq!(db.dim_size().await, 512);

    let result = immich_db::boot::reindex_vectors_if_needed(
        &db.ctx.db.api,
        DatabaseExtension::VectorChord,
        &[VectorIndex::Clip],
    )
    .await;
    assert!(result.is_ok(), "{result:?}");

    db.drop_database().await;
}

#[tokio::test]
async fn reindex_normalizes_embeddings() {
    let Some(db) = TestDb::create("clip_normalize").await else {
        return;
    };
    let cluster = Uuid::from_u128(0x3000);
    db.exec(&format!(
        r#"insert into "cluster_group" ("id") values ('{cluster}');
insert into "user" ("id", "email", "name", "password", "clusterGroupId") values ('{USER}', 'user@immich.cloud', 'User', '', '{cluster}');
insert into "asset" ("id", "ownerId", "type", "originalPath", "fileCreatedAt", "fileModifiedAt", "checksum", "originalFileName", "localDateTime", "checksumAlgorithm")
values ('{ASSET}', '{USER}', 'IMAGE', '/data/a.jpg', now(), now(), decode(md5('a'), 'hex'), 'a.jpg', now(), 'sha1');"#
    ))
    .await;
    db.insert_embedding(512).await;
    db.exec("drop index clip_index").await;

    let result = immich_db::boot::reindex_vectors_if_needed(
        &db.ctx.db.api,
        DatabaseExtension::VectorChord,
        &[VectorIndex::Clip],
    )
    .await;
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(db.dim_size().await, 512);
    assert_eq!(db.embedding_count().await, 1);
    let norm =
        match sqlx::query_scalar::<_, f64>("select l2_norm(embedding)::float8 from smart_search")
            .fetch_one(&db.ctx.db.api)
            .await
        {
            Ok(value) => value,
            Err(error) => panic!("norm: {error}"),
        };
    assert!((norm - 1.0).abs() < 1e-3, "{norm}");

    db.drop_database().await;
}

#[test]
fn unknown_clip_model_fails_config_validation() {
    let validator = immich_services::smart_info::config_validator();
    let old_config = default_config();
    let config = config_with_model("ViT-B-32__nope");
    let result = validator(&ConfigValidateArgs {
        new_config: &config.dto,
        new_value: &config.value,
        old_config: &old_config,
    });
    assert_eq!(
        result,
        Err("Unknown CLIP model: ViT-B-32__nope. Please check the model name for typos and confirm this is a supported model.".to_owned())
    );

    let config = config_with_model("immich-app/ViT-B-32__openai");
    let result = validator(&ConfigValidateArgs {
        new_config: &config.dto,
        new_value: &config.value,
        old_config: &old_config,
    });
    assert_eq!(result, Ok(()));
}
