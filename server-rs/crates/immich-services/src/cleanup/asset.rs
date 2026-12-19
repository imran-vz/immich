use chrono::{Duration, Utc};
use futures::TryStreamExt;
use immich_core::ApiResult;
use immich_db::repos::asset as asset_repo;
use immich_db::repos::cleanup::{self as repo, AssetDeletionFile, AssetDeletionRow};
use immich_db::repos::stack as stack_repo;
use immich_openapi::AssetFileType;
use uuid::Uuid;

use crate::ctx::Ctx;
use crate::jobs::{self, AssetDeleteJob, DeleteFilesJob, JobItem, JobStatus};
use crate::trash::JOBS_ASSET_PAGINATION_SIZE;
use crate::websocket::ClientEvent;

const LOG_TARGET: &str = "AssetService";

fn delete_job(id: Uuid, delete_on_disk: bool) -> JobItem {
    JobItem::AssetDelete(AssetDeleteJob {
        id,
        delete_on_disk,
        ..AssetDeleteJob::default()
    })
}

pub async fn handle_asset_deletion_check(ctx: &Ctx) -> ApiResult<JobStatus> {
    let config = ctx.config.config_uncached().await?;
    let trashed_days = if config.bool("trash.enabled") {
        config.i64("trash.days")
    } else {
        0
    };
    let trashed_before = Utc::now() - Duration::days(trashed_days);

    let mut stream = repo::stream_for_deleted_job(&ctx.db.jobs, trashed_before)
        .try_chunks(JOBS_ASSET_PAGINATION_SIZE);
    let mut count = 0;
    while let Some(ids) = stream.try_next().await.map_err(|error| error.1)? {
        count += ids.len();
        jobs::queue_in(&ctx.db.jobs, ids.into_iter().map(|id| delete_job(id, true))).await?;
    }
    if count > 0 {
        tracing::info!(target: LOG_TARGET, "Automatically queued {count} expired trash asset(s) for deletion");
    }

    Ok(JobStatus::Success)
}

fn find_file(
    files: &[AssetDeletionFile],
    file_type: AssetFileType,
    is_edited: bool,
) -> Option<&str> {
    files
        .iter()
        .find(|file| file.file_type == file_type.as_str() && file.is_edited == is_edited)
        .map(|file| file.path.as_str())
}

pub fn deletion_files(
    files: &[AssetDeletionFile],
    original_path: &str,
    delete_on_disk: bool,
) -> Vec<String> {
    let mut paths = vec![
        find_file(files, AssetFileType::Thumbnail, false),
        find_file(files, AssetFileType::Preview, false),
        find_file(files, AssetFileType::Fullsize, false),
        find_file(files, AssetFileType::Fullsize, true),
        find_file(files, AssetFileType::Preview, true),
        find_file(files, AssetFileType::Thumbnail, true),
        find_file(files, AssetFileType::EncodedVideo, false),
    ];
    if delete_on_disk {
        paths.push(find_file(files, AssetFileType::Sidecar, false));
        paths.push(Some(original_path));
    }
    paths
        .into_iter()
        .flatten()
        .filter(|path| !path.is_empty())
        .map(str::to_owned)
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum StackAction {
    Keep,
    Dissolve(Uuid),
    Promote(Uuid, Uuid),
}

pub(super) fn stack_action(asset: &AssetDeletionRow) -> StackAction {
    let Some(stack_id) = asset.stack_id else {
        return StackAction::Keep;
    };
    let remaining: Vec<Uuid> = asset
        .stack_asset_ids
        .iter()
        .flatten()
        .copied()
        .filter(|id| *id != asset.id)
        .collect();
    let is_primary = asset.stack_primary_asset_id == Some(asset.id);
    let remaining_count = remaining.len() + usize::from(!is_primary);
    if remaining_count < 2 {
        StackAction::Dissolve(stack_id)
    } else if is_primary {
        remaining.first().map_or(StackAction::Keep, |primary| {
            StackAction::Promote(stack_id, *primary)
        })
    } else {
        StackAction::Keep
    }
}

async fn on_asset_delete(ctx: &Ctx, asset_id: Uuid, user_id: Uuid) -> ApiResult<()> {
    ctx.ws
        .client_send([user_id.to_string()], ClientEvent::OnAssetDelete(asset_id));
    tracing::debug!(target: "StorageTemplateService", "Cleaning up move history for asset {asset_id}");
    repo::clean_move_history_single(&ctx.db.jobs, asset_id).await?;
    Ok(())
}

pub async fn handle_asset_deletion(ctx: &Ctx, job: &AssetDeleteJob) -> ApiResult<JobStatus> {
    let id = job.id;
    let Some(asset) = repo::get_for_asset_deletion(&ctx.db.jobs, id).await? else {
        return Ok(JobStatus::Failed);
    };

    let delete_on_disk = job.delete_on_disk && !asset.is_offline;

    match stack_action(&asset) {
        StackAction::Keep => {}
        StackAction::Dissolve(stack_id) => stack_repo::delete(&ctx.db.jobs, stack_id).await?,
        StackAction::Promote(stack_id, primary_asset_id) => {
            stack_repo::update(&ctx.db.jobs, stack_id, Some(primary_asset_id)).await?;
        }
    }

    asset_repo::remove(&ctx.db.jobs, id).await?;
    if asset.library_id.is_none() {
        let size = asset.file_size_in_byte.unwrap_or(0);
        repo::update_usage(&ctx.db.jobs, asset.owner_id, -size).await?;
    }

    on_asset_delete(ctx, id, asset.owner_id).await?;

    if let Some(motion_id) = asset.live_photo_video_id {
        let count = asset_repo::get_live_photo_count(&ctx.db.jobs, motion_id).await?;
        if count == 0 {
            jobs::queue_in(&ctx.db.jobs, [delete_job(motion_id, delete_on_disk)]).await?;
        }
    }

    let files = deletion_files(&asset.files.0, &asset.original_path, delete_on_disk);
    jobs::queue_in(
        &ctx.db.jobs,
        [JobItem::FileDelete(DeleteFilesJob::new(files))],
    )
    .await?;

    Ok(JobStatus::Success)
}
