mod concurrency;
mod listener;
mod recovery;
mod worker;

#[cfg(test)]
pub(crate) mod tests;

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use immich_openapi::QueueName;
use tokio::runtime::{Handle, Runtime};
use tokio::sync::{Notify, watch};
use tokio::task::JoinHandle;

use super::registry::JobRegistry;
use crate::ctx::Ctx;

pub use concurrency::{concurrency_for, is_concurrent_queue};
pub use recovery::RECOVERY_LOCK;

const LOG_TARGET: &str = "JobRepository";

#[derive(Debug, Clone)]
pub struct RuntimeOptions {
    pub poll_interval: Duration,
    pub shutdown_grace: Duration,
    pub ml_retry_delay: Duration,
    pub worker_threads: usize,
    pub queues: Vec<QueueName>,
}

impl Default for RuntimeOptions {
    fn default() -> Self {
        Self {
            poll_interval: Duration::from_secs(30),
            shutdown_grace: Duration::from_secs(10),
            ml_retry_delay: Duration::from_secs(30),
            worker_threads: std::thread::available_parallelism()
                .map(usize::from)
                .unwrap_or(2)
                .clamp(2, 8),
            queues: QueueName::ALL.to_vec(),
        }
    }
}

pub(crate) struct Shared {
    pub ctx: Ctx,
    pub registry: JobRegistry,
    pub options: RuntimeOptions,
    pub wakers: HashMap<QueueName, Arc<Notify>>,
}

impl Shared {
    pub fn wake(&self, queue: &str) {
        if let Some(waker) = queue
            .parse::<QueueName>()
            .ok()
            .and_then(|queue| self.wakers.get(&queue))
        {
            waker.notify_one();
        }
    }

    pub fn wake_all(&self) {
        for waker in self.wakers.values() {
            waker.notify_one();
        }
    }
}

#[derive(Debug)]
pub struct JobRuntime {
    shutdown: watch::Sender<bool>,
    task: Option<JoinHandle<()>>,
    runtime: Option<Runtime>,
}

impl JobRuntime {
    pub fn start_dedicated(
        ctx: Ctx,
        registry: JobRegistry,
        options: RuntimeOptions,
    ) -> std::io::Result<Self> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(options.worker_threads.max(1))
            .thread_name("immich-jobs")
            .enable_all()
            .build()?;
        let mut started = Self::start_on(runtime.handle(), ctx, registry, options);
        started.runtime = Some(runtime);
        Ok(started)
    }

    pub fn start_on(
        handle: &Handle,
        ctx: Ctx,
        registry: JobRegistry,
        options: RuntimeOptions,
    ) -> Self {
        let (shutdown, receiver) = watch::channel(false);
        let task = handle.spawn(supervise(ctx, registry, options, receiver));
        Self {
            shutdown,
            task: Some(task),
            runtime: None,
        }
    }

    pub async fn shutdown(mut self) {
        let _ = self.shutdown.send(true);
        if let Some(task) = self.task.take()
            && let Err(error) = task.await
        {
            tracing::error!(target: LOG_TARGET, "Job runtime stopped unexpectedly: {error}");
        }
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_background();
        }
    }
}

impl Drop for JobRuntime {
    fn drop(&mut self) {
        let _ = self.shutdown.send(true);
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_background();
        }
    }
}

async fn supervise(
    ctx: Ctx,
    registry: JobRegistry,
    options: RuntimeOptions,
    mut shutdown: watch::Receiver<bool>,
) {
    registry.warn_unregistered();
    let config_events = ctx.config.subscribe();

    let guard = recovery::recover(&ctx).await;

    let wakers: HashMap<QueueName, Arc<Notify>> = options
        .queues
        .iter()
        .map(|queue| (*queue, Arc::new(Notify::new())))
        .collect();
    let shared = Arc::new(Shared {
        ctx: ctx.clone(),
        registry,
        options,
        wakers,
    });

    let config = ctx.config.config().await;
    let limits = concurrency::Limits::new(&shared.options.queues, &config);
    let mut tasks = Vec::new();
    tasks.push(tokio::spawn(concurrency::watch_config(
        ctx.clone(),
        limits.clone(),
        config_events,
        shutdown.clone(),
    )));
    tasks.push(tokio::spawn(listener::listen(
        shared.clone(),
        shutdown.clone(),
    )));
    for queue in &shared.options.queues {
        tracing::debug!(target: LOG_TARGET, "Starting worker for queue: {}", queue.as_str());
        let Some(limit) = limits.receiver(*queue) else {
            continue;
        };
        tasks.push(tokio::spawn(worker::queue_loop(
            shared.clone(),
            *queue,
            limit,
            shutdown.clone(),
        )));
    }

    while !*shutdown.borrow() {
        if shutdown.changed().await.is_err() {
            break;
        }
    }
    for task in tasks {
        if let Err(error) = task.await {
            tracing::error!(target: LOG_TARGET, "Job worker stopped unexpectedly: {error}");
        }
    }
    if let Some(guard) = guard {
        guard.release().await;
    }
}
