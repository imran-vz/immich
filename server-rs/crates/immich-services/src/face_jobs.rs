mod detect;
mod recognize;
#[cfg(test)]
mod tests;

use std::time::Duration;

use immich_core::{ApiError, ApiResult};
use immich_db::repos::face_jobs as repo;
use immich_db::repos::job as job_repo;
use immich_openapi::QueueName;
use serde_json::Value;

use crate::ctx::Ctx;
use crate::jobs::{JobItem, JobResult};
use crate::system_config::SystemConfig;

pub use detect::{handle_detect_faces, handle_queue_detect_faces, match_detected_faces};
pub use recognize::{handle_queue_recognize_faces, handle_recognize_faces, is_nightly_up_to_date};

const LOG_TARGET: &str = "PersonService";
const PAGINATION_SIZE: usize = 1000;

#[derive(Debug, Clone, PartialEq)]
pub struct FacialRecognitionConfig {
    pub model_name: String,
    pub min_score: f64,
    pub max_distance: f64,
    pub min_faces: i64,
}

impl FacialRecognitionConfig {
    pub fn from_system_config(config: &SystemConfig) -> Option<Self> {
        if !config.bool("machineLearning.enabled")
            || !config.bool("machineLearning.facialRecognition.enabled")
        {
            return None;
        }
        let number = |key: &str| {
            config
                .get(&format!("machineLearning.facialRecognition.{key}"))
                .and_then(Value::as_f64)
                .unwrap_or_default()
        };
        Some(Self {
            model_name: config
                .str("machineLearning.facialRecognition.modelName")
                .to_owned(),
            min_score: number("minScore"),
            max_distance: number("maxDistance"),
            min_faces: config.i64("machineLearning.facialRecognition.minFaces"),
        })
    }
}

fn unexpected(item: &JobItem) -> JobResult {
    Err(ApiError::internal(anyhow::anyhow!(
        "Unexpected job payload for {}",
        item.name().as_str()
    )))
}

async fn vacuum(ctx: &Ctx, tables: &[&str]) -> ApiResult<()> {
    for table in tables {
        match repo::vacuum_analyze(&ctx.db.jobs, table).await {
            Ok(()) => {
                tracing::info!(target: "DatabaseRepository", "Vacuumed {table} with analyze=true");
            }
            Err(error) => {
                tracing::warn!(target: "DatabaseRepository", "Failed to vacuum {table}: {error}");
                tracing::warn!(
                    target: "DatabaseRepository",
                    "If using Docker, consider increasing shm_size for the database."
                );
            }
        }
        repo::reindex_concurrently(&ctx.db.jobs, table).await?;
    }
    Ok(())
}

async fn wait_for_queue_completion(ctx: &Ctx, queues: &[QueueName]) -> ApiResult<()> {
    loop {
        let mut pending = None;
        for queue in queues {
            if job_repo::is_active(&ctx.db.jobs, queue.as_str()).await? {
                pending = Some(*queue);
                break;
            }
        }
        let Some(queue) = pending else {
            return Ok(());
        };
        tracing::trace!(target: "JobRepository", "Waiting for {} queue to stop...", queue.as_str());
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}
