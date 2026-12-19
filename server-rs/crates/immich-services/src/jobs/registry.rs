use std::collections::BTreeMap;
use std::fmt;
use std::future::Future;
use std::sync::Arc;

use futures::future::BoxFuture;
use immich_core::error::ApiResult;
use immich_openapi::{JobName, QueueName};

use super::item::{JobItem, queue_for};
use crate::ctx::Ctx;

const LOG_TARGET: &str = "JobRepository";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JobStatus {
    Success,
    Failed,
    Skipped,
}

impl JobStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            JobStatus::Success => "success",
            JobStatus::Failed => "failed",
            JobStatus::Skipped => "skipped",
        }
    }

    pub const fn chains(self) -> bool {
        matches!(self, JobStatus::Success | JobStatus::Skipped)
    }
}

pub type JobResult = ApiResult<JobStatus>;
pub type JobHandlerFn = Arc<dyn Fn(Ctx, JobItem) -> BoxFuture<'static, JobResult> + Send + Sync>;
pub type JobErrorHookFn =
    Arc<dyn Fn(Ctx, JobItem, Arc<str>) -> BoxFuture<'static, ()> + Send + Sync>;

#[derive(Clone)]
pub struct RegisteredHandler {
    pub name: JobName,
    pub queue: QueueName,
    pub label: &'static str,
    handler: JobHandlerFn,
}

impl fmt::Debug for RegisteredHandler {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RegisteredHandler")
            .field("name", &self.name)
            .field("queue", &self.queue)
            .field("label", &self.label)
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("Failed to add job handler for {label}. JobName.{name} is already handled by {existing}.")]
pub struct DuplicateHandler {
    pub name: &'static str,
    pub label: &'static str,
    pub existing: &'static str,
}

#[derive(Clone, Default)]
pub struct JobRegistry {
    handlers: BTreeMap<JobName, RegisteredHandler>,
    error_hooks: Vec<JobErrorHookFn>,
}

impl fmt::Debug for JobRegistry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("JobRegistry")
            .field("handlers", &self.handlers.values().collect::<Vec<_>>())
            .field("error_hooks", &self.error_hooks.len())
            .finish()
    }
}

impl JobRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register<F, Fut>(
        &mut self,
        name: JobName,
        label: &'static str,
        handler: F,
    ) -> Result<&mut Self, DuplicateHandler>
    where
        F: Fn(Ctx, JobItem) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = JobResult> + Send + 'static,
    {
        if let Some(existing) = self.handlers.get(&name) {
            return Err(DuplicateHandler {
                name: name.as_str(),
                label,
                existing: existing.label,
            });
        }
        let handler: JobHandlerFn = Arc::new(move |ctx, item| Box::pin(handler(ctx, item)));
        tracing::trace!(target: LOG_TARGET, "Added job handler: {} => {label}", name.as_str());
        self.handlers.insert(
            name,
            RegisteredHandler {
                name,
                queue: queue_for(name),
                label,
                handler,
            },
        );
        Ok(self)
    }

    pub fn on_error<F, Fut>(&mut self, hook: F) -> &mut Self
    where
        F: Fn(Ctx, JobItem, Arc<str>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        self.error_hooks.push(Arc::new(move |ctx, item, error| {
            Box::pin(hook(ctx, item, error))
        }));
        self
    }

    pub fn get(&self, name: JobName) -> Option<&RegisteredHandler> {
        self.handlers.get(&name)
    }

    pub fn is_registered(&self, name: JobName) -> bool {
        self.handlers.contains_key(&name)
    }

    pub fn registered(&self) -> Vec<JobName> {
        self.handlers.keys().copied().collect()
    }

    pub fn unregistered(&self) -> Vec<JobName> {
        JobName::ALL
            .iter()
            .copied()
            .filter(|name| !self.handlers.contains_key(name))
            .collect()
    }

    pub fn warn_unregistered(&self) -> Vec<JobName> {
        let missing = self.unregistered();
        if !missing.is_empty() {
            let names: Vec<&str> = missing.iter().map(|name| name.as_str()).collect();
            tracing::warn!(
                target: LOG_TARGET,
                "No job handler registered for {} job names; they will be skipped: {}",
                missing.len(),
                names.join(", ")
            );
        }
        missing
    }

    pub async fn run(&self, ctx: Ctx, item: JobItem) -> JobResult {
        match self.handlers.get(&item.name()) {
            Some(registered) => (registered.handler)(ctx, item).await,
            None => {
                tracing::warn!(target: LOG_TARGET, "Skipping unknown job: \"{}\"", item.name().as_str());
                Ok(JobStatus::Skipped)
            }
        }
    }

    pub async fn emit_error(&self, ctx: &Ctx, item: &JobItem, error: Arc<str>) {
        for hook in &self.error_hooks {
            hook(ctx.clone(), item.clone(), error.clone()).await;
        }
    }
}
