use immich_core::ApiError;

use crate::ctx::Ctx;
use crate::jobs::{JobItem, JobResult};

fn unexpected(item: &JobItem) -> JobResult {
    Err(ApiError::internal(anyhow::anyhow!(
        "Unexpected job payload for {}",
        item.name().as_str()
    )))
}

pub async fn asset_delete(ctx: Ctx, item: JobItem) -> JobResult {
    match &item {
        JobItem::AssetDelete(job) => super::handle_asset_deletion(&ctx, job).await,
        _ => unexpected(&item),
    }
}

pub async fn asset_delete_check(ctx: Ctx, _: JobItem) -> JobResult {
    super::handle_asset_deletion_check(&ctx).await
}

pub async fn file_delete(ctx: Ctx, item: JobItem) -> JobResult {
    match &item {
        JobItem::FileDelete(job) => super::handle_delete_files(&ctx, job).await,
        _ => unexpected(&item),
    }
}

pub async fn user_delete(ctx: Ctx, item: JobItem) -> JobResult {
    match &item {
        JobItem::UserDelete(job) => super::handle_user_delete(&ctx, job).await,
        _ => unexpected(&item),
    }
}

pub async fn user_delete_check(ctx: Ctx, _: JobItem) -> JobResult {
    super::handle_user_delete_check(&ctx).await
}

pub async fn user_sync_usage(ctx: Ctx, _: JobItem) -> JobResult {
    super::handle_user_sync_usage(&ctx).await
}

pub async fn person_cleanup(ctx: Ctx, _: JobItem) -> JobResult {
    super::handle_person_cleanup(&ctx).await
}

pub async fn audit_table_cleanup(ctx: Ctx, _: JobItem) -> JobResult {
    super::handle_audit_table_cleanup(&ctx).await
}

pub async fn auth_challenge_cleanup(ctx: Ctx, _: JobItem) -> JobResult {
    super::handle_auth_challenge_cleanup(&ctx).await
}

pub async fn notifications_cleanup(ctx: Ctx, _: JobItem) -> JobResult {
    super::handle_notifications_cleanup(&ctx).await
}

pub async fn hls_session_cleanup(ctx: Ctx, _: JobItem) -> JobResult {
    super::handle_hls_session_cleanup(&ctx).await
}

pub async fn asset_upload_cleanup_queue_all(ctx: Ctx, _: JobItem) -> JobResult {
    super::handle_asset_upload_cleanup_queue_all(&ctx).await
}

pub async fn asset_upload_cleanup(ctx: Ctx, item: JobItem) -> JobResult {
    match &item {
        JobItem::AssetUploadCleanup(job) => super::handle_asset_upload_cleanup(&ctx, job).await,
        _ => unexpected(&item),
    }
}
