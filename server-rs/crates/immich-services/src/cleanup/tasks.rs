use chrono::{Duration, Utc};
use futures::TryStreamExt;
use immich_core::enums::DatabaseLock;
use immich_core::{ApiError, ApiResult};
use immich_db::repos::cleanup::{self as repo, AUDIT_TABLES};
use immich_db::repos::person as person_repo;
use uuid::Uuid;

use crate::ctx::Ctx;
use crate::jobs::{self, EntityJob, JobItem, JobStatus};
use crate::storage::StorageCore;
use crate::trash::JOBS_ASSET_PAGINATION_SIZE;

pub const AUDIT_MAX_DAYS: u32 = 30;

pub async fn handle_person_cleanup(ctx: &Ctx) -> ApiResult<JobStatus> {
    let people = person_repo::get_all_without_faces(&ctx.db.jobs).await?;
    let group_ids: Vec<Uuid> = people.iter().map(|person| person.person_group_id).collect();
    crate::person::remove_all_person_groups(ctx, &group_ids, None).await?;

    let person_groups = person_repo::delete_empty_groups(&ctx.db.jobs).await?;
    let cluster_groups = person_repo::delete_orphaned_cluster_groups(&ctx.db.jobs).await?;

    tracing::debug!(
        target: "PersonService",
        "Deleted {person_groups} empty person groups and {cluster_groups} orphaned cluster groups"
    );

    Ok(JobStatus::Success)
}

pub async fn handle_audit_table_cleanup(ctx: &Ctx) -> ApiResult<JobStatus> {
    let prune_threshold = AUDIT_MAX_DAYS + 1;
    for table in AUDIT_TABLES {
        repo::cleanup_audit_table(&ctx.db.jobs, table, prune_threshold).await?;
    }
    Ok(JobStatus::Success)
}

pub async fn handle_auth_challenge_cleanup(ctx: &Ctx) -> ApiResult<JobStatus> {
    let count = repo::delete_expired_auth_challenges(&ctx.db.jobs, Utc::now()).await?;
    if count > 0 {
        tracing::info!(target: "PasskeyService", "Deleted {count} expired auth challenges");
    }
    Ok(JobStatus::Success)
}

pub async fn handle_notifications_cleanup(ctx: &Ctx) -> ApiResult<JobStatus> {
    repo::cleanup_notifications(&ctx.db.jobs, Utc::now()).await?;
    Ok(JobStatus::Success)
}

pub async fn handle_hls_session_cleanup(ctx: &Ctx) -> ApiResult<JobStatus> {
    ctx.db
        .with_lock(DatabaseLock::HlsSessionCleanup, || async {
            let storage = StorageCore::from_ctx(ctx);
            let sessions = repo::get_expired_hls_sessions(&ctx.db.jobs, Utc::now()).await?;
            for session in sessions {
                let folder = storage.get_hls_session_folder(session.owner_id, session.id);
                storage.unlink_dir(&folder, true, true).await?;
                repo::delete_hls_session(&ctx.db.jobs, session.id).await?;
            }
            Ok::<(), ApiError>(())
        })
        .await?;
    Ok(JobStatus::Success)
}

pub async fn handle_asset_upload_cleanup_queue_all(ctx: &Ctx) -> ApiResult<JobStatus> {
    let config = ctx.config.config_uncached().await?;
    let created_before = Utc::now() - Duration::seconds(config.i64("upload.maxAge"));
    let mut stream = repo::stream_for_asset_upload_cleanup(&ctx.db.jobs, created_before)
        .try_chunks(JOBS_ASSET_PAGINATION_SIZE);
    while let Some(ids) = stream.try_next().await.map_err(|error| error.1)? {
        jobs::queue_in(
            &ctx.db.jobs,
            ids.into_iter()
                .map(|id| JobItem::AssetUploadCleanup(EntityJob::new(id))),
        )
        .await?;
    }
    Ok(JobStatus::Success)
}

pub async fn handle_asset_upload_cleanup(ctx: &Ctx, job: &EntityJob) -> ApiResult<JobStatus> {
    let id = job.id;
    let _lock = crate::asset_upload::lock(id).await;
    let mut tx = ctx.db.jobs.begin().await?;
    let Some(upload) = repo::lock_for_asset_upload_cleanup(&mut tx, id).await? else {
        return Ok(JobStatus::Skipped);
    };

    tracing::info!(target: "AssetUploadService", "Cancelling upload for asset {id}");
    let storage = StorageCore::from_ctx(ctx);
    storage.unlink(&upload.path).await?;
    if let Some(sidecar_path) = upload.sidecar_path.filter(|path| !path.is_empty()) {
        storage.unlink(&sidecar_path).await?;
    }
    repo::delete_asset_upload(&mut *tx, id).await?;
    tx.commit().await?;

    Ok(JobStatus::Success)
}
