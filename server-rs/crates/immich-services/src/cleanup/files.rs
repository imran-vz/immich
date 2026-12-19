use immich_core::ApiResult;

use crate::ctx::Ctx;
use crate::jobs::{DeleteFilesJob, JobStatus};
use crate::storage::StorageCore;

const LOG_TARGET: &str = "StorageService";

pub async fn handle_delete_files(ctx: &Ctx, job: &DeleteFilesJob) -> ApiResult<JobStatus> {
    let storage = StorageCore::from_ctx(ctx);
    for file in job.files.iter().flatten() {
        if file.is_empty() {
            continue;
        }
        if let Err(error) = storage.unlink(file).await {
            tracing::warn!(target: LOG_TARGET, "Unable to remove file from disk {error}");
        }
    }
    Ok(JobStatus::Success)
}
