pub mod diff;
pub mod events;
pub mod file_watch;
pub mod jobs;
pub mod matcher;
pub mod pattern;
pub mod service;
pub mod walk;
pub mod watch;

#[cfg(test)]
mod tests;

use immich_core::error::ApiError;

use crate::ctx::Ctx;
use crate::jobs::{JobItem, JobResult};

pub use service::{
    create, delete, get, get_all, get_statistics, map_library, queue_scan, update, validate,
};
pub use watch::{LibraryWatchService, start_watching};

pub(crate) const LOG_TARGET: &str = "LibraryService";

fn unexpected(item: &JobItem) -> ApiError {
    ApiError::internal(anyhow::anyhow!(
        "Unexpected job payload for {}",
        item.name().as_str()
    ))
}

pub async fn handle_queue_cleanup(ctx: Ctx, _item: JobItem) -> JobResult {
    jobs::handle_queue_cleanup(&ctx).await
}

pub async fn handle_sync_files(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::LibrarySyncFiles(job) = &item else {
        return Err(unexpected(&item));
    };
    jobs::handle_sync_files(&ctx, job).await
}

pub async fn handle_delete_library(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::LibraryDelete(job) = &item else {
        return Err(unexpected(&item));
    };
    jobs::handle_delete_library(&ctx, job).await
}

pub async fn handle_queue_scan_all(ctx: Ctx, _item: JobItem) -> JobResult {
    jobs::handle_queue_scan_all(&ctx).await
}

pub async fn handle_queue_sync_files(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::LibrarySyncFilesQueueAll(job) = &item else {
        return Err(unexpected(&item));
    };
    jobs::handle_queue_sync_files(&ctx, job).await
}

pub async fn handle_offline_assets(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::LibraryOfflineAssets(job) = &item else {
        return Err(unexpected(&item));
    };
    jobs::handle_offline_assets(&ctx, job).await
}
