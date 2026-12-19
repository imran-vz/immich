use std::time::Duration;

use immich_db::repos::job as job_repo;
use sqlx::{Connection, PgConnection};

use super::LOG_TARGET;
use crate::ctx::Ctx;

pub const RECOVERY_LOCK: i64 = 0x0069_6d6d_6a6f_6273;
const LOCK_ATTEMPTS: u32 = 20;
const LOCK_RETRY_DELAY: Duration = Duration::from_millis(250);

pub(crate) struct WorkerGuard {
    connection: PgConnection,
}

impl WorkerGuard {
    pub async fn release(mut self) {
        let unlocked = sqlx::query("select pg_advisory_unlock_shared($1)")
            .bind(RECOVERY_LOCK)
            .execute(&mut self.connection)
            .await;
        if let Err(error) = unlocked {
            tracing::debug!(target: LOG_TARGET, "Unable to release job worker lock: {error}");
        }
        let _ = self.connection.close().await;
    }
}

async fn acquire_exclusive(connection: &mut PgConnection) -> Result<bool, sqlx::Error> {
    for attempt in 1..=LOCK_ATTEMPTS {
        let exclusive: bool = sqlx::query_scalar("select pg_try_advisory_lock($1)")
            .bind(RECOVERY_LOCK)
            .fetch_one(&mut *connection)
            .await?;
        if exclusive {
            return Ok(true);
        }
        if attempt < LOCK_ATTEMPTS {
            tokio::time::sleep(LOCK_RETRY_DELAY).await;
        }
    }
    Ok(false)
}

async fn try_recover(connection: &mut PgConnection) -> Result<Vec<String>, sqlx::Error> {
    if !acquire_exclusive(connection).await? {
        tracing::debug!(target: LOG_TARGET, "Another job worker is running; leaving active jobs alone");
        return Ok(Vec::new());
    }
    let requeued = job_repo::requeue_active(&mut *connection, None).await;
    sqlx::query("select pg_advisory_unlock($1)")
        .bind(RECOVERY_LOCK)
        .execute(&mut *connection)
        .await?;
    requeued
}

pub(crate) async fn recover(ctx: &Ctx) -> Option<WorkerGuard> {
    let mut connection = match ctx.db.jobs.acquire().await {
        Ok(connection) => connection.detach(),
        Err(error) => {
            tracing::error!(target: LOG_TARGET, "Unable to recover interrupted jobs: {error}");
            return None;
        }
    };
    match try_recover(&mut connection).await {
        Ok(queues) if !queues.is_empty() => {
            tracing::warn!(
                target: LOG_TARGET,
                "Moved interrupted jobs back to waiting in: {}",
                queues.join(", ")
            );
        }
        Ok(_) => {}
        Err(error) => {
            tracing::error!(target: LOG_TARGET, "Unable to recover interrupted jobs: {error}");
        }
    }
    match sqlx::query("select pg_advisory_lock_shared($1)")
        .bind(RECOVERY_LOCK)
        .execute(&mut connection)
        .await
    {
        Ok(_) => Some(WorkerGuard { connection }),
        Err(error) => {
            tracing::error!(target: LOG_TARGET, "Unable to register job worker: {error}");
            let _ = connection.close().await;
            None
        }
    }
}
