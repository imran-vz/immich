use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex};

use immich_core::enums::DatabaseLock;
use sqlx::pool::PoolConnection;
use sqlx::{Connection, PgConnection, PgPool, Postgres};

#[derive(Debug, Default)]
pub struct Locks {
    local: Mutex<HashMap<DatabaseLock, Arc<tokio::sync::Mutex<()>>>>,
}

struct LockedConnection {
    connection: PoolConnection<Postgres>,
    released: bool,
}

impl Drop for LockedConnection {
    fn drop(&mut self) {
        if !self.released {
            self.connection.close_on_drop();
        }
    }
}

pub async fn acquire_lock(
    connection: &mut PgConnection,
    lock: DatabaseLock,
) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT pg_advisory_lock($1)")
        .bind(lock.id())
        .execute(connection)
        .await?;
    Ok(())
}

pub async fn acquire_try_lock(
    connection: &mut PgConnection,
    lock: DatabaseLock,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>("SELECT pg_try_advisory_lock($1)")
        .bind(lock.id())
        .fetch_one(connection)
        .await
}

pub async fn release_lock(
    connection: &mut PgConnection,
    lock: DatabaseLock,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>("SELECT pg_advisory_unlock($1)")
        .bind(lock.id())
        .fetch_one(connection)
        .await
}

impl Locks {
    pub fn new() -> Self {
        Self::default()
    }

    fn local(&self, lock: DatabaseLock) -> Arc<tokio::sync::Mutex<()>> {
        let mut map = match self.local.lock() {
            Ok(map) => map,
            Err(poisoned) => poisoned.into_inner(),
        };
        map.entry(lock).or_default().clone()
    }

    pub async fn with_lock<T, E, F, Fut>(
        &self,
        pool: &PgPool,
        lock: DatabaseLock,
        callback: F,
    ) -> Result<T, E>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<T, E>>,
        E: From<sqlx::Error>,
    {
        let local = self.local(lock);
        let _guard = local.lock().await;
        let mut locked = LockedConnection {
            connection: pool.acquire().await?,
            released: false,
        };
        acquire_lock(&mut locked.connection, lock).await?;
        let result = callback().await;
        release_lock(&mut locked.connection, lock).await?;
        locked.released = true;
        result
    }

    pub fn is_busy(&self, lock: DatabaseLock) -> bool {
        self.local(lock).try_lock().is_err()
    }

    pub async fn wait(&self, lock: DatabaseLock) {
        let local = self.local(lock);
        drop(local.lock().await);
    }
}

#[derive(Debug)]
pub struct HeldLock {
    lock: DatabaseLock,
    connection: Option<PgConnection>,
}

impl HeldLock {
    pub fn lock(&self) -> DatabaseLock {
        self.lock
    }

    pub async fn release(mut self) -> Result<(), sqlx::Error> {
        if let Some(mut connection) = self.connection.take() {
            release_lock(&mut connection, self.lock).await?;
            connection.close().await?;
        }
        Ok(())
    }
}

pub async fn try_lock(pool: &PgPool, lock: DatabaseLock) -> Result<Option<HeldLock>, sqlx::Error> {
    let mut connection = pool.acquire().await?.detach();
    if acquire_try_lock(&mut connection, lock).await? {
        Ok(Some(HeldLock {
            lock,
            connection: Some(connection),
        }))
    } else {
        connection.close().await?;
        Ok(None)
    }
}
