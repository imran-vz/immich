use chrono::{DateTime, Duration, Utc};
use immich_core::ApiResult;
use immich_db::repos::album as album_repo;
use immich_db::repos::cleanup as repo;
use immich_db::repos::user::{self as user_repo, UserFindOptions};
use uuid::Uuid;

use crate::ctx::Ctx;
use crate::jobs::{self, EntityJob, JobItem, JobStatus};
use crate::storage::{StorageCore, StorageFolder};
use crate::websocket::ClientEvent;

const LOG_TARGET: &str = "UserService";

pub async fn handle_user_sync_usage(ctx: &Ctx) -> ApiResult<JobStatus> {
    user_repo::sync_usage(&ctx.db.jobs, None).await?;
    Ok(JobStatus::Success)
}

pub async fn handle_user_delete_check(ctx: &Ctx) -> ApiResult<JobStatus> {
    let config = ctx.config.config_uncached().await?;
    let target = Utc::now() - Duration::days(config.i64("user.deleteDelay"));
    let ids = repo::get_deleted_after(&ctx.db.jobs, target).await?;
    jobs::queue_in(
        &ctx.db.jobs,
        ids.into_iter()
            .map(|id| JobItem::UserDelete(EntityJob::new(id))),
    )
    .await?;
    Ok(JobStatus::Success)
}

pub fn is_ready_for_deletion(
    deleted_at: Option<DateTime<Utc>>,
    delay_days: i64,
    now: DateTime<Utc>,
) -> bool {
    deleted_at.is_some_and(|deleted_at| now - Duration::days(delay_days) > deleted_at)
}

pub fn user_folders(
    storage: &StorageCore,
    user_id: Uuid,
    storage_label: Option<&str>,
) -> Vec<String> {
    vec![
        storage.get_library_folder(storage_label, user_id),
        storage.get_folder_location(StorageFolder::Upload, user_id),
        storage.get_folder_location(StorageFolder::Profile, user_id),
        storage.get_folder_location(StorageFolder::Thumbs, user_id),
        storage.get_folder_location(StorageFolder::EncodedVideo, user_id),
    ]
}

pub async fn handle_user_delete(ctx: &Ctx, job: &EntityJob) -> ApiResult<JobStatus> {
    let id = job.id;
    let config = ctx.config.config_uncached().await?;
    let Some(user) =
        user_repo::get(&ctx.db.jobs, id, UserFindOptions { with_deleted: true }).await?
    else {
        return Ok(JobStatus::Skipped);
    };

    if job.force != Some(true)
        && !is_ready_for_deletion(user.deleted_at, config.i64("user.deleteDelay"), Utc::now())
    {
        tracing::warn!(target: LOG_TARGET, "Skipped user that was not ready for deletion: id={id}");
        return Ok(JobStatus::Skipped);
    }

    tracing::info!(target: LOG_TARGET, "Deleting user: {}", user.id);

    let storage = StorageCore::from_ctx(ctx);
    for folder in user_folders(&storage, user.id, user.storage_label.as_deref()) {
        tracing::warn!(target: LOG_TARGET, "Removing user from filesystem: {folder}");
        storage.unlink_dir(&folder, true, true).await?;
    }

    tracing::warn!(target: LOG_TARGET, "Removing user from database: {}", user.id);
    album_repo::delete_all(&ctx.db.jobs, user.id).await?;
    repo::hard_delete_user(&ctx.db.jobs, user.id).await?;

    ctx.ws.client_broadcast(ClientEvent::OnUserDelete(user.id));

    Ok(JobStatus::Success)
}
