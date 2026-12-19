#![allow(dead_code)]

use std::net::SocketAddr;

use immich_core::crypto::hash_sha256;
use immich_core::env::Env;
use immich_db::Db;
use immich_db::boot::run_boot_checks;
use immich_services::Ctx;
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use tokio::net::TcpListener;
use uuid::Uuid;

pub const TEST_DB_URL: &str = "IMMICH_RS_TEST_DB_URL";

pub fn env(vars: &[(&str, &str)]) -> Env {
    let mut all = vec![
        ("IMMICH_RS_API_DB_POOL", "4"),
        ("IMMICH_RS_JOBS_DB_POOL", "2"),
    ];
    all.extend_from_slice(vars);
    match Env::from_vars(all) {
        Ok(env) => env,
        Err(error) => panic!("env: {error}"),
    }
}

pub fn lazy_ctx(vars: &[(&str, &str)]) -> Ctx {
    let mut all = vec![("DB_URL", "postgres://postgres:postgres@127.0.0.1:1/unused")];
    all.extend_from_slice(vars);
    let env = env(&all);
    let db = match Db::connect_lazy(&env) {
        Ok(db) => db,
        Err(error) => panic!("db: {error}"),
    };
    Ctx::from_db(db, env)
}

async fn connect(url: &str) -> PgConnection {
    match PgConnection::connect(url).await {
        Ok(connection) => connection,
        Err(error) => panic!("connect {url}: {error}"),
    }
}

pub struct Scratch {
    admin_url: String,
    name: String,
    pub ctx: Ctx,
    pub user_id: Uuid,
    pub session_id: Uuid,
    pub token: String,
}

impl Scratch {
    pub async fn create() -> Option<Self> {
        let Ok(admin_url) = std::env::var(TEST_DB_URL) else {
            eprintln!("skipping: {TEST_DB_URL} is not set");
            return None;
        };
        let name = format!("immich_rs_test_{}", Uuid::new_v4().simple());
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
        let env = env(&[("DB_URL", url.as_str())]);
        let db = match Db::connect(&env).await {
            Ok(db) => db,
            Err(error) => panic!("connect: {error}"),
        };
        if let Err(error) = run_boot_checks(&db, &env).await {
            panic!("boot: {error}");
        }

        let token = format!("token-{}", Uuid::new_v4().simple());
        let user: Result<(Uuid,), _> = sqlx::query_as(
            r#"with cg as (insert into cluster_group default values returning id)
               insert into "user" (email, name, "isAdmin", "clusterGroupId")
               select 'admin@example.com', 'Admin', true, id from cg returning id"#,
        )
        .fetch_one(&db.api)
        .await;
        let user_id = match user {
            Ok((id,)) => id,
            Err(error) => panic!("insert user: {error}"),
        };
        let session: Result<(Uuid,), _> =
            sqlx::query_as(r#"insert into session (token, "userId") values ($1, $2) returning id"#)
                .bind(hash_sha256(&token).to_vec())
                .bind(user_id)
                .fetch_one(&db.api)
                .await;
        let session_id = match session {
            Ok((id,)) => id,
            Err(error) => panic!("insert session: {error}"),
        };
        Some(Self {
            admin_url,
            name,
            ctx: Ctx::from_db(db, env),
            user_id,
            session_id,
            token,
        })
    }

    pub async fn drop_database(self) {
        self.ctx.db.close().await;
        let mut admin = connect(&self.admin_url).await;
        let dropped = sqlx::raw_sql(AssertSqlSafe(format!(
            "DROP DATABASE IF EXISTS \"{}\" WITH (FORCE)",
            self.name
        )))
        .execute(&mut admin)
        .await;
        assert!(dropped.is_ok(), "drop database: {dropped:?}");
    }
}

pub async fn spawn_server(ctx: &Ctx) -> SocketAddr {
    let app = match immich_api::build(ctx) {
        Ok(app) => app,
        Err(error) => panic!("build: {error}"),
    };
    let listener = match TcpListener::bind("127.0.0.1:0").await {
        Ok(listener) => listener,
        Err(error) => panic!("bind: {error}"),
    };
    let address = match listener.local_addr() {
        Ok(address) => address,
        Err(error) => panic!("address: {error}"),
    };
    tokio::spawn(async move {
        if let Err(error) = immich_api::serve(listener, &app, std::future::pending()).await {
            panic!("serve: {error}");
        }
    });
    address
}
