use std::collections::HashMap;
use std::sync::Arc;

use immich_openapi::QueueName;
use serde_json::Value;
use tokio::sync::{broadcast, watch};

use super::LOG_TARGET;
use crate::ctx::Ctx;
use crate::system_config::{ConfigEvent, SystemConfig};

pub fn is_concurrent_queue(queue: QueueName) -> bool {
    !matches!(
        queue,
        QueueName::FacialRecognition
            | QueueName::StorageTemplateMigration
            | QueueName::DuplicateDetection
            | QueueName::BackupDatabase
    )
}

pub fn concurrency_for(config: &SystemConfig, queue: QueueName) -> usize {
    if !is_concurrent_queue(queue) {
        return 1;
    }
    config
        .get(&format!("job.{}.concurrency", queue.as_str()))
        .and_then(Value::as_u64)
        .and_then(|value| usize::try_from(value).ok())
        .unwrap_or(1)
        .max(1)
}

#[derive(Debug, Clone)]
pub(crate) struct Limits {
    senders: Arc<HashMap<QueueName, watch::Sender<usize>>>,
}

impl Limits {
    pub fn new(queues: &[QueueName], config: &SystemConfig) -> Self {
        let senders = queues
            .iter()
            .map(|queue| (*queue, watch::channel(concurrency_for(config, *queue)).0))
            .collect();
        Self {
            senders: Arc::new(senders),
        }
    }

    pub fn receiver(&self, queue: QueueName) -> Option<watch::Receiver<usize>> {
        self.senders.get(&queue).map(watch::Sender::subscribe)
    }

    pub fn apply(&self, config: &SystemConfig) {
        tracing::debug!(target: "QueueService", "Updating queue concurrency settings");
        for (queue, sender) in self.senders.iter() {
            let concurrency = concurrency_for(config, *queue);
            tracing::debug!(target: "QueueService", "Setting {} concurrency to {concurrency}", queue.as_str());
            sender.send_if_modified(|current| {
                if *current == concurrency {
                    false
                } else {
                    *current = concurrency;
                    true
                }
            });
        }
    }
}

pub(crate) async fn watch_config(
    ctx: Ctx,
    limits: Limits,
    mut events: broadcast::Receiver<ConfigEvent>,
    mut shutdown: watch::Receiver<bool>,
) {
    loop {
        tokio::select! {
            changed = shutdown.changed() => {
                if changed.is_err() || *shutdown.borrow() {
                    return;
                }
            }
            event = events.recv() => match event {
                Ok(event) => limits.apply(&event.new_config),
                Err(broadcast::error::RecvError::Lagged(_)) => {
                    limits.apply(ctx.config.config().await.as_ref());
                }
                Err(broadcast::error::RecvError::Closed) => {
                    tracing::debug!(target: LOG_TARGET, "Config events closed; queue concurrency is fixed");
                    let _ = shutdown.wait_for(|stopped| *stopped).await;
                    return;
                }
            },
        }
    }
}
