mod item;
mod payload;
pub mod cron;
pub mod handlers;
pub mod on_done;
pub mod queues;
pub mod registry;
pub mod runtime;
#[cfg(test)]
mod tests;

use immich_core::error::{ApiError, ApiResult};
use immich_db::repos::job::{self as job_repo, JobInsert, JobRow, RemoveOutcome};
use immich_openapi::{JobName, QueueName};

use crate::ctx::Ctx;

pub use item::{JobItem, JobOptions, queue_for};
pub use job_repo::NOTIFY_CHANNEL;
pub use payload::*;
pub use registry::{JobRegistry, JobResult, JobStatus};
pub use runtime::{JobRuntime, RuntimeOptions};

pub async fn queue(ctx: &Ctx, item: JobItem) -> ApiResult<()> {
    queue_all(ctx, [item]).await
}

pub async fn queue_all(ctx: &Ctx, items: impl IntoIterator<Item = JobItem>) -> ApiResult<()> {
    queue_in(&ctx.db.api, items).await?;
    Ok(())
}

pub async fn queue_in(
    executor: impl sqlx::PgExecutor<'_>,
    items: impl IntoIterator<Item = JobItem>,
) -> ApiResult<u64> {
    let inserts = items
        .into_iter()
        .map(|item| to_insert(&item))
        .collect::<ApiResult<Vec<_>>>()?;
    if inserts.is_empty() {
        return Ok(0);
    }
    let counts = job_repo::queue_all(executor, &inserts).await?;
    Ok(counts
        .iter()
        .map(|count| u64::try_from(count.count).unwrap_or(0))
        .sum())
}

pub fn to_insert(item: &JobItem) -> ApiResult<JobInsert> {
    let options = item.options();
    Ok(JobInsert {
        queue: item.queue().as_str(),
        name: item.name().as_str(),
        data: item.data().map_err(ApiError::internal)?,
        priority: options
            .priority
            .and_then(|priority| i32::try_from(priority).ok())
            .unwrap_or(0),
        delay_ms: options
            .delay
            .and_then(|delay| i64::try_from(delay).ok())
            .unwrap_or(0),
        job_key: options.job_id,
        dedup_key: options.deduplication_id,
    })
}

pub async fn get_job(ctx: &Ctx, name: JobName, job_id: &str) -> ApiResult<Option<JobRow>> {
    Ok(job_repo::get_job(&ctx.db.api, queue_for(name).as_str(), job_id).await?)
}

pub async fn remove_job(ctx: &Ctx, name: JobName, job_id: &str) -> ApiResult<()> {
    remove_job_in(&ctx.db.api, name, job_id).await
}

pub async fn remove_job_in(
    executor: impl sqlx::PgExecutor<'_>,
    name: JobName,
    job_id: &str,
) -> ApiResult<()> {
    match job_repo::remove_job(executor, queue_for(name).as_str(), job_id).await? {
        RemoveOutcome::Removed | RemoveOutcome::NotFound => Ok(()),
        RemoveOutcome::Locked => Err(ApiError::internal(anyhow::anyhow!(
            "Job {job_id} could not be removed because it is locked by another worker"
        ))),
    }
}

pub async fn is_paused(ctx: &Ctx, queue: QueueName) -> ApiResult<bool> {
    Ok(job_repo::is_paused(&ctx.db.api, queue.as_str()).await?)
}
