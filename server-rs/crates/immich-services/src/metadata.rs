pub mod exiftool;
pub mod extract;
pub mod geo_tz;
pub mod geodata;
pub mod probe;
pub mod service;
pub mod sidecar;
pub mod vendored;

#[cfg(test)]
mod extract_tests;
#[cfg(test)]
mod fixture_tests;

use immich_core::error::ApiError;

use crate::ctx::Ctx;
use crate::jobs::{JobItem, JobResult, JobStatus};

const LOG_TARGET: &str = "MetadataService";

fn unexpected(item: &JobItem) -> ApiError {
    ApiError::internal(anyhow::anyhow!(
        "Unexpected job payload for {}",
        item.name().as_str()
    ))
}

pub async fn on_bootstrap(ctx: &Ctx) -> Result<(), ApiError> {
    tracing::info!(target: LOG_TARGET, "Bootstrapping metadata service");
    let config = crate::system_config::get_config(ctx, true).await?;
    service::configure(&config);
    geodata::init(ctx).await
}

pub async fn handle_queue_metadata_extraction(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::AssetExtractMetadataQueueAll(job) = &item else {
        return Err(unexpected(&item));
    };
    service::handle_queue_metadata_extraction(&ctx, job).await
}

pub async fn handle_metadata_extraction(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::AssetExtractMetadata(job) = &item else {
        return Err(unexpected(&item));
    };
    service::handle_metadata_extraction(&ctx, job).await?;
    Ok(JobStatus::Success)
}

pub async fn handle_queue_sidecar(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::SidecarQueueAll(job) = &item else {
        return Err(unexpected(&item));
    };
    sidecar::handle_queue_sidecar(&ctx, job).await
}

pub async fn handle_sidecar_check(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::SidecarCheck(job) = &item else {
        return Err(unexpected(&item));
    };
    sidecar::handle_sidecar_check(&ctx, job).await
}

pub async fn handle_sidecar_write(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::SidecarWrite(job) = &item else {
        return Err(unexpected(&item));
    };
    sidecar::handle_sidecar_write(&ctx, job).await
}
