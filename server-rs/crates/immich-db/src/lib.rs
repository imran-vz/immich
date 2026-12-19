#![forbid(unsafe_code)]

pub mod boot;
pub mod float4;
pub mod ledger;
pub mod lock;
pub mod pool;
#[path = "repos/mod.rs"]
pub mod repos_untimed;
pub mod repos {
    include!(concat!(env!("OUT_DIR"), "/timed_repos.rs"));
}
pub mod rs_migrations;
pub mod telemetry;
pub mod upgrade;

use std::future::Future;
use std::sync::Arc;

use futures::future::BoxFuture;
use immich_core::enums::DatabaseLock;
use immich_core::env::Env;
use sqlx::postgres::PgConnectOptions;
use sqlx::{PgConnection, PgPool, Postgres, Transaction};

pub use ledger::LedgerMismatch;
pub use lock::{HeldLock, Locks};
pub use pool::PoolSizes;

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error(transparent)]
    Sqlx(#[from] sqlx::Error),
    #[error("invalid database configuration: {0}")]
    Config(String),
    #[error("{0}")]
    Ledger(#[from] LedgerMismatch),
    #[error(
        "The database is empty and {} has not been generated. Run `cargo xtask baseline` to create it.",
        ledger::BASELINE_PATH
    )]
    BaselineMissing,
    #[error("failed to apply baseline schema: {0}")]
    Baseline(String),
    #[error("immich_rs migrations failed: {0}")]
    RsMigrations(String),
    #[error("{0}")]
    Boot(String),
}

impl From<DbError> for immich_core::ApiError {
    fn from(error: DbError) -> Self {
        immich_core::ApiError::internal(error)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IsolationLevel {
    ReadUncommitted,
    ReadCommitted,
    RepeatableRead,
    Serializable,
}

impl IsolationLevel {
    pub const fn begin_statement(self) -> &'static str {
        match self {
            IsolationLevel::ReadUncommitted => "BEGIN ISOLATION LEVEL READ UNCOMMITTED",
            IsolationLevel::ReadCommitted => "BEGIN ISOLATION LEVEL READ COMMITTED",
            IsolationLevel::RepeatableRead => "BEGIN ISOLATION LEVEL REPEATABLE READ",
            IsolationLevel::Serializable => "BEGIN ISOLATION LEVEL SERIALIZABLE",
        }
    }
}

pub type Tx = Transaction<'static, Postgres>;

pub async fn in_transaction<T, E, F>(pool: &PgPool, callback: F) -> Result<T, E>
where
    F: for<'c> FnOnce(&'c mut PgConnection) -> BoxFuture<'c, Result<T, E>>,
    E: From<sqlx::Error>,
{
    let mut transaction = pool.begin().await?;
    let value = callback(&mut transaction).await?;
    transaction.commit().await?;
    Ok(value)
}

#[derive(Debug, Clone)]
pub struct Db {
    pub api: PgPool,
    pub jobs: PgPool,
    locks: Arc<Locks>,
}

impl Db {
    pub fn from_pools(api: PgPool, jobs: PgPool) -> Self {
        Self {
            api,
            jobs,
            locks: Arc::new(Locks::new()),
        }
    }

    pub fn connect_options(env: &Env) -> Result<PgConnectOptions, DbError> {
        pool::connect_options(&env.database.connection)
    }

    pub async fn connect(env: &Env) -> Result<Self, DbError> {
        let options = Self::connect_options(env)?;
        let sizes = PoolSizes::from_env(env);
        let api = pool::connect_pool(&options, sizes.api).await?;
        let jobs = pool::connect_pool_lazy(&options, sizes.jobs);
        Ok(Self::from_pools(api, jobs))
    }

    pub fn connect_lazy(env: &Env) -> Result<Self, DbError> {
        let options = Self::connect_options(env)?;
        let sizes = PoolSizes::from_env(env);
        Ok(Self::from_pools(
            pool::connect_pool_lazy(&options, sizes.api),
            pool::connect_pool_lazy(&options, sizes.jobs),
        ))
    }

    pub async fn begin(&self) -> Result<Tx, sqlx::Error> {
        self.api.begin().await
    }

    pub async fn begin_with(&self, isolation: IsolationLevel) -> Result<Tx, sqlx::Error> {
        self.api.begin_with(isolation.begin_statement()).await
    }

    pub async fn transaction<T, E, F>(&self, callback: F) -> Result<T, E>
    where
        F: for<'c> FnOnce(&'c mut PgConnection) -> BoxFuture<'c, Result<T, E>>,
        E: From<sqlx::Error>,
    {
        in_transaction(&self.api, callback).await
    }

    pub async fn with_lock<T, E, F, Fut>(&self, lock: DatabaseLock, callback: F) -> Result<T, E>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<T, E>>,
        E: From<sqlx::Error>,
    {
        self.locks.with_lock(&self.api, lock, callback).await
    }

    pub async fn try_lock(&self, lock: DatabaseLock) -> Result<Option<HeldLock>, sqlx::Error> {
        lock::try_lock(&self.api, lock).await
    }

    pub fn is_busy(&self, lock: DatabaseLock) -> bool {
        self.locks.is_busy(lock)
    }

    pub async fn wait(&self, lock: DatabaseLock) {
        self.locks.wait(lock).await
    }

    pub async fn close(&self) {
        self.api.close().await;
        self.jobs.close().await;
    }
}
