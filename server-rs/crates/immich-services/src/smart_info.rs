use std::sync::Arc;

use immich_core::enums::{DatabaseLock, ImmichWorker};
use immich_core::error::{ApiError, ApiResult};
use immich_db::boot::detect_vector_extension;
use immich_db::repos::smart_search as repo;
use tokio::sync::broadcast::error::RecvError;

use crate::ctx::Ctx;
use crate::jobs::{EntityJob, JobItem, JobResult, JobStatus};
use crate::ml_client::MlClient;
use crate::server_info::is_smart_search_enabled;
use crate::system_config::{ConfigEventKind, ConfigValidator, SystemConfig, get_config};

const LOG_TARGET: &str = "SmartInfoService";
pub const JOBS_ASSET_PAGINATION_SIZE: usize = 1000;

const CLIP_MODEL_INFO: &[(&str, i32)] = &[
    ("RN101__openai", 512),
    ("RN101__yfcc15m", 512),
    ("ViT-B-16__laion400m_e31", 512),
    ("ViT-B-16__laion400m_e32", 512),
    ("ViT-B-16__openai", 512),
    ("ViT-B-32__laion2b-s34b-b79k", 512),
    ("ViT-B-32__laion2b_e16", 512),
    ("ViT-B-32__laion400m_e31", 512),
    ("ViT-B-32__laion400m_e32", 512),
    ("ViT-B-32__openai", 512),
    ("XLM-Roberta-Base-ViT-B-32__laion5b_s13b_b90k", 512),
    ("XLM-Roberta-Large-Vit-B-32", 512),
    ("RN50x4__openai", 640),
    ("ViT-B-16-plus-240__laion400m_e31", 640),
    ("ViT-B-16-plus-240__laion400m_e32", 640),
    ("XLM-Roberta-Large-Vit-B-16Plus", 640),
    ("LABSE-Vit-L-14", 768),
    ("RN50x16__openai", 768),
    ("ViT-B-16-SigLIP-256__webli", 768),
    ("ViT-B-16-SigLIP-384__webli", 768),
    ("ViT-B-16-SigLIP-512__webli", 768),
    ("ViT-B-16-SigLIP-i18n-256__webli", 768),
    ("ViT-B-16-SigLIP__webli", 768),
    ("ViT-L-14-336__openai", 768),
    ("ViT-L-14-quickgelu__dfn2b", 768),
    ("ViT-L-14__laion2b-s32b-b82k", 768),
    ("ViT-L-14__laion400m_e31", 768),
    ("ViT-L-14__laion400m_e32", 768),
    ("ViT-L-14__openai", 768),
    ("XLM-Roberta-Large-Vit-L-14", 768),
    ("nllb-clip-base-siglip__mrl", 768),
    ("nllb-clip-base-siglip__v1", 768),
    ("RN50__cc12m", 1024),
    ("RN50__openai", 1024),
    ("RN50__yfcc15m", 1024),
    ("RN50x64__openai", 1024),
    ("ViT-H-14-378-quickgelu__dfn5b", 1024),
    ("ViT-H-14-quickgelu__dfn5b", 1024),
    ("ViT-H-14__laion2b-s32b-b79k", 1024),
    ("ViT-L-16-SigLIP-256__webli", 1024),
    ("ViT-L-16-SigLIP-384__webli", 1024),
    ("ViT-g-14__laion2b-s12b-b42k", 1024),
    ("XLM-Roberta-Large-ViT-H-14__frozen_laion5b_s13b_b90k", 1024),
    ("ViT-SO400M-14-SigLIP-384__webli", 1152),
    ("nllb-clip-large-siglip__mrl", 1152),
    ("nllb-clip-large-siglip__v1", 1152),
    ("ViT-B-16-SigLIP2__webli", 768),
    ("ViT-B-32-SigLIP2-256__webli", 768),
    ("ViT-L-16-SigLIP2-256__webli", 1024),
    ("ViT-L-16-SigLIP2-384__webli", 1024),
    ("ViT-L-16-SigLIP2-512__webli", 1024),
    ("ViT-SO400M-14-SigLIP2__webli", 1152),
    ("ViT-SO400M-14-SigLIP2-378__webli", 1152),
    ("ViT-SO400M-16-SigLIP2-256__webli", 1152),
    ("ViT-SO400M-16-SigLIP2-384__webli", 1152),
    ("ViT-SO400M-16-SigLIP2-512__webli", 1152),
    ("ViT-gopt-16-SigLIP2-256__webli", 1536),
    ("ViT-gopt-16-SigLIP2-384__webli", 1536),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClipModelInfo {
    pub dim_size: i32,
}

fn clean_model_name(model_name: &str) -> Result<String, String> {
    match model_name.rsplit('/').next() {
        Some(token) if !token.is_empty() => Ok(token.replace(':', "_")),
        _ => Err(format!("Invalid model name: {model_name}")),
    }
}

pub fn get_clip_model_info(model_name: &str) -> Result<ClipModelInfo, String> {
    let name = clean_model_name(model_name)?;
    CLIP_MODEL_INFO
        .iter()
        .find(|(candidate, _)| *candidate == name)
        .map(|(_, dim_size)| ClipModelInfo {
            dim_size: *dim_size,
        })
        .ok_or_else(|| format!("Unknown CLIP model: {model_name}"))
}

fn clip_model_name(config: &SystemConfig) -> &str {
    config.str("machineLearning.clip.modelName")
}

pub fn config_validator() -> ConfigValidator {
    Arc::new(|args| {
        let model_name = &args.new_config.machine_learning.clip.model_name;
        get_clip_model_info(model_name).map(|_| ()).map_err(|_| {
            format!(
                "Unknown CLIP model: {model_name}. Please check the model name for typos and confirm this is a supported model."
            )
        })
    })
}

pub fn register_config_validator(ctx: &Ctx) {
    ctx.config
        .add_validator("SmartInfoService.onConfigValidate", config_validator());
}

async fn vector_extension(ctx: &Ctx) -> ApiResult<immich_core::enums::DatabaseExtension> {
    Ok(detect_vector_extension(&ctx.db.jobs, ctx.env.database.vector_extension).await?)
}

pub async fn init(
    ctx: &Ctx,
    new_config: &SystemConfig,
    old_config: Option<&SystemConfig>,
) -> ApiResult<()> {
    if !is_smart_search_enabled(new_config) {
        return Ok(());
    }
    ctx.db
        .with_lock(DatabaseLock::CLIPDimSize, || async {
            let model_name = clip_model_name(new_config);
            let dim_size = get_clip_model_info(model_name)
                .map_err(|error| ApiError::internal(anyhow::anyhow!(error)))?
                .dim_size;
            let db_dim_size =
                repo::get_dimension_size(&ctx.db.jobs, "smart_search", "embedding").await?;
            tracing::trace!(target: LOG_TARGET, "Current database CLIP dimension size is {db_dim_size}");

            let model_change =
                old_config.is_some_and(|old| clip_model_name(old) != model_name);
            let is_dim_size_change = db_dim_size != dim_size;
            if !model_change && !is_dim_size_change {
                return Ok(());
            }

            if is_dim_size_change {
                tracing::info!(target: LOG_TARGET, "Dimension size of model {model_name} is {dim_size}, but database expects {db_dim_size}.");
                tracing::info!(target: LOG_TARGET, "Updating database CLIP dimension size to {dim_size}.");
                let extension = vector_extension(ctx).await?;
                repo::set_dimension_size(&ctx.db.jobs, extension, dim_size).await?;
                tracing::info!(target: LOG_TARGET, "Successfully updated database CLIP dimension size from {db_dim_size} to {dim_size}.");
            } else {
                repo::delete_all_search_embeddings(&ctx.db.jobs).await?;
            }
            Ok::<(), ApiError>(())
        })
        .await
}

pub async fn on_bootstrap(ctx: &Ctx) -> ApiResult<()> {
    register_config_validator(ctx);
    let mut events = ctx.config.subscribe();
    let config = get_config(ctx, false).await?;
    MlClient::configured(&config);
    if ctx.workers().contains(&ImmichWorker::Microservices)
        && let Err(error) = init(ctx, &config, None).await
    {
        tracing::error!(target: LOG_TARGET, "Unable to initialize CLIP dimension size: {error}");
    }

    let ctx = ctx.clone();
    tokio::spawn(async move {
        loop {
            let event = match events.recv().await {
                Ok(event) => event,
                Err(RecvError::Lagged(_)) => continue,
                Err(RecvError::Closed) => break,
            };
            MlClient::configured(&event.new_config);
            if event.kind != ConfigEventKind::Update
                || !ctx.workers().contains(&ImmichWorker::Microservices)
            {
                continue;
            }
            if let Err(error) = init(&ctx, &event.new_config, event.old_config.as_deref()).await {
                tracing::error!(target: LOG_TARGET, "Unable to update CLIP dimension size: {error}");
            }
        }
    });
    Ok(())
}

pub async fn handle_queue_encode_clip(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::SmartSearchQueueAll(job) = item else {
        return Ok(JobStatus::Skipped);
    };
    let config = get_config(&ctx, false).await?;
    if !is_smart_search_enabled(&config) {
        return Ok(JobStatus::Skipped);
    }

    let force = job.force.unwrap_or(false);
    if force {
        let dim_size = get_clip_model_info(clip_model_name(&config))
            .map_err(|error| ApiError::internal(anyhow::anyhow!(error)))?
            .dim_size;
        let extension = vector_extension(&ctx).await?;
        repo::set_dimension_size(&ctx.db.jobs, extension, dim_size).await?;
    }

    let ids = repo::stream_for_encode_clip(&ctx.db.jobs, force).await?;
    for batch in ids.chunks(JOBS_ASSET_PAGINATION_SIZE) {
        crate::jobs::queue_in(
            &ctx.db.jobs,
            batch
                .iter()
                .map(|id| JobItem::SmartSearch(EntityJob::new(*id))),
        )
        .await?;
    }
    Ok(JobStatus::Success)
}

pub async fn handle_encode_clip(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::SmartSearch(job) = item else {
        return Ok(JobStatus::Skipped);
    };
    let config = get_config(&ctx, true).await?;
    if !is_smart_search_enabled(&config) {
        return Ok(JobStatus::Skipped);
    }

    let asset = repo::get_for_clip_encoding(&ctx.db.jobs, job.id).await?;
    let Some((asset, preview_path)) =
        asset.and_then(|asset| asset.preview_path.clone().map(|path| (asset, path)))
    else {
        return Ok(JobStatus::Failed);
    };
    if asset.visibility == "hidden" {
        return Ok(JobStatus::Skipped);
    }

    let model_name = clip_model_name(&config);
    let embedding = MlClient::configured(&config)
        .encode_image(&preview_path, model_name)
        .await?;

    if ctx.db.is_busy(DatabaseLock::CLIPDimSize) {
        tracing::trace!(target: LOG_TARGET, "Waiting for CLIP dimension size to be updated");
        ctx.db.wait(DatabaseLock::CLIPDimSize).await;
    }

    let new_config = get_config(&ctx, true).await?;
    if clip_model_name(&new_config) != model_name {
        return Ok(JobStatus::Skipped);
    }

    repo::upsert(&ctx.db.jobs, asset.id, &embedding).await?;
    Ok(JobStatus::Success)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_info_matches_node() {
        assert_eq!(
            get_clip_model_info("ViT-B-32__openai").map(|info| info.dim_size),
            Ok(512)
        );
        assert_eq!(
            get_clip_model_info("immich-app/ViT-B-16-SigLIP2__webli").map(|info| info.dim_size),
            Ok(768)
        );
        assert_eq!(
            get_clip_model_info("immich-app/ViT-H-14_:laion2b-s32b-b79k").map(|info| info.dim_size),
            Ok(1024)
        );
        assert_eq!(
            get_clip_model_info("nope"),
            Err("Unknown CLIP model: nope".to_owned())
        );
        assert_eq!(
            get_clip_model_info("a/"),
            Err("Invalid model name: a/".to_owned())
        );
        assert_eq!(CLIP_MODEL_INFO.len(), 58);
    }
}
