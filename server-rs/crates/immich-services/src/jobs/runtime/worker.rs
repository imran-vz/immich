use std::any::Any;
use std::collections::HashMap;
use std::panic::AssertUnwindSafe;
use std::sync::Arc;
use std::time::Duration;

use futures::FutureExt;
use immich_core::error::{ApiError, ApiResult};
use immich_db::repos::job::{self as job_repo, JobRow};
use immich_openapi::QueueName;
use tokio::sync::watch;
use tokio::task::{Id, JoinSet};

use super::{LOG_TARGET, Shared};
use crate::jobs::item::JobItem;
use crate::jobs::on_done::on_done;
use crate::jobs::registry::JobStatus;
use crate::ml_client::MlError;

const MAX_BACKOFF: Duration = Duration::from_secs(30);
const MAX_ML_RETRIES: i32 = 1;

enum Outcome {
    Done(JobStatus),
    Retry(String),
    Failed(String),
}

struct Slots {
    tasks: JoinSet<()>,
    running: HashMap<Id, i64>,
}

impl Slots {
    fn new() -> Self {
        Self {
            tasks: JoinSet::new(),
            running: HashMap::new(),
        }
    }

    fn spawn(&mut self, shared: &Arc<Shared>, row: JobRow) {
        let id = row.id;
        let handle = self.tasks.spawn(execute(shared.clone(), row));
        self.running.insert(handle.id(), id);
    }

    fn finished(&mut self, id: Id) {
        self.running.remove(&id);
    }
}

fn backoff(failures: u32) -> Duration {
    Duration::from_millis(250u64.saturating_mul(1u64 << failures.min(7))).min(MAX_BACKOFF)
}

async fn fill(
    shared: &Arc<Shared>,
    queue: QueueName,
    limit: usize,
    slots: &mut Slots,
) -> Result<Option<Duration>, sqlx::Error> {
    let pool = &shared.ctx.db.jobs;
    let next_due = job_repo::promote_delayed(pool, queue.as_str()).await?;
    let free = limit.saturating_sub(slots.tasks.len());
    if free > 0 {
        let rows = job_repo::fetch_next(
            pool,
            queue.as_str(),
            i64::try_from(free).unwrap_or(i64::MAX),
        )
        .await?;
        for row in rows {
            slots.spawn(shared, row);
        }
    }
    Ok(next_due
        .and_then(|ms| u64::try_from(ms).ok())
        .map(Duration::from_millis))
}

pub(crate) async fn queue_loop(
    shared: Arc<Shared>,
    queue: QueueName,
    mut limit: watch::Receiver<usize>,
    mut shutdown: watch::Receiver<bool>,
) {
    let Some(waker) = shared.wakers.get(&queue).cloned() else {
        return;
    };
    let mut slots = Slots::new();
    let mut failures = 0u32;
    loop {
        if *shutdown.borrow() {
            break;
        }
        let current = *limit.borrow_and_update();
        let mut wait = shared.options.poll_interval;
        match fill(&shared, queue, current, &mut slots).await {
            Ok(next_due) => {
                failures = 0;
                if let Some(next_due) = next_due {
                    wait = wait.min(next_due);
                }
            }
            Err(error) => {
                failures = failures.saturating_add(1);
                wait = backoff(failures);
                tracing::warn!(target: LOG_TARGET, "Unable to fetch jobs for {}: {error}", queue.as_str());
            }
        }
        tokio::select! {
            changed = shutdown.changed() => {
                if changed.is_err() {
                    break;
                }
            }
            Some(joined) = slots.tasks.join_next_with_id(), if !slots.tasks.is_empty() => {
                match joined {
                    Ok((id, ())) => slots.finished(id),
                    Err(error) => {
                        tracing::error!(target: LOG_TARGET, "Job task for {} stopped: {error}", queue.as_str());
                        slots.finished(error.id());
                    }
                }
            }
            () = waker.notified() => {}
            changed = limit.changed() => {
                if changed.is_err() {
                    break;
                }
            }
            () = tokio::time::sleep(wait) => {}
        }
    }
    stop(&shared, queue, slots).await;
}

async fn stop(shared: &Arc<Shared>, queue: QueueName, mut slots: Slots) {
    if slots.tasks.is_empty() {
        return;
    }
    tracing::debug!(
        target: LOG_TARGET,
        "Waiting for {} active {} jobs to finish",
        slots.tasks.len(),
        queue.as_str()
    );
    let deadline = tokio::time::Instant::now() + shared.options.shutdown_grace;
    while !slots.tasks.is_empty() {
        match tokio::time::timeout_at(deadline, slots.tasks.join_next_with_id()).await {
            Ok(Some(Ok((id, ())))) => slots.finished(id),
            Ok(Some(Err(error))) => slots.finished(error.id()),
            Ok(None) | Err(_) => break,
        }
    }
    slots.tasks.abort_all();
    while slots.tasks.join_next().await.is_some() {}
    let ids: Vec<i64> = slots.running.values().copied().collect();
    if ids.is_empty() {
        return;
    }
    match job_repo::requeue_active(&shared.ctx.db.jobs, &ids).await {
        Ok(_) => tracing::warn!(
            target: LOG_TARGET,
            "Interrupted {} {} jobs; they will run again",
            ids.len(),
            queue.as_str()
        ),
        Err(error) => tracing::error!(
            target: LOG_TARGET,
            "Unable to requeue interrupted {} jobs: {error}",
            queue.as_str()
        ),
    }
}

fn panic_message(panic: &(dyn Any + Send)) -> String {
    if let Some(message) = panic.downcast_ref::<&str>() {
        (*message).to_owned()
    } else if let Some(message) = panic.downcast_ref::<String>() {
        message.clone()
    } else {
        "job handler panicked".to_owned()
    }
}

async fn process(shared: &Shared, item: &JobItem) -> ApiResult<JobStatus> {
    let status = shared
        .registry
        .run(shared.ctx.clone(), item.clone())
        .await?;
    immich_core::telemetry::on_job_success(item.name().as_str(), status.as_str());
    if status.chains() {
        on_done(&shared.ctx, item).await?;
    }
    Ok(status)
}

fn is_ml_outage(error: &ApiError) -> bool {
    matches!(error, ApiError::Internal(error) if error.downcast_ref::<MlError>().is_some_and(MlError::is_outage))
}

async fn run(shared: &Shared, row: &JobRow) -> Outcome {
    let item = match JobItem::from_parts(&row.name, row.data.0.clone()) {
        Ok(item) => item,
        Err(error) => return Outcome::Failed(format!("Invalid job data: {error}")),
    };
    let outcome = AssertUnwindSafe(process(shared, &item))
        .catch_unwind()
        .await;
    let message = match outcome {
        Ok(Ok(status)) => return Outcome::Done(status),
        Ok(Err(error)) if row.retries < MAX_ML_RETRIES && is_ml_outage(&error) => {
            return Outcome::Retry(error.to_string());
        }
        Ok(Err(error)) => error.to_string(),
        Err(panic) => panic_message(panic.as_ref()),
    };
    immich_core::telemetry::on_job_error(item.name().as_str());
    shared
        .registry
        .emit_error(&shared.ctx, &item, Arc::from(message.as_str()))
        .await;
    Outcome::Failed(message)
}

async fn execute(shared: Arc<Shared>, row: JobRow) {
    let pool = &shared.ctx.db.jobs;
    immich_core::telemetry::on_job_start(&row.queue);
    let outcome = run(&shared, &row).await;
    immich_core::telemetry::on_job_complete(&row.queue);
    let retry_delay = shared.options.ml_retry_delay;
    match &outcome {
        Outcome::Done(status) => {
            tracing::trace!(target: LOG_TARGET, "Job {} ({}) finished: {}", row.name, row.id, status.as_str());
        }
        Outcome::Retry(message) => {
            tracing::warn!(target: "JobService", "Job {} ({}) will run again in {retry_delay:?}: {message}", row.name, row.id);
        }
        Outcome::Failed(message) => {
            tracing::error!(target: "JobService", "Unable to run job handler ({}): {message}", row.name);
        }
    }
    let mut failures = 0u32;
    loop {
        let recorded = match &outcome {
            Outcome::Done(_) => job_repo::complete(pool, row.id).await,
            Outcome::Retry(message) => {
                let delay = i64::try_from(retry_delay.as_millis()).unwrap_or(i64::MAX);
                job_repo::retry_later(pool, row.id, &message.replace('\0', ""), delay).await
            }
            Outcome::Failed(message) => {
                job_repo::fail(pool, row.id, &message.replace('\0', "")).await
            }
        };
        let Err(error) = recorded else {
            return;
        };
        failures = failures.saturating_add(1);
        tracing::error!(target: LOG_TARGET, "Unable to record result of job {} ({}), retrying: {error}", row.name, row.id);
        tokio::time::sleep(backoff(failures)).await;
    }
}
