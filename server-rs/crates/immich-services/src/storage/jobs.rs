use crate::ctx::Ctx;
use crate::jobs::{JobItem, JobResult, JobStatus};

use super::{file_migration, template_service};

pub async fn storage_template_migration(ctx: Ctx, _item: JobItem) -> JobResult {
    template_service::handle_migration(&ctx).await
}

pub async fn storage_template_migration_single(ctx: Ctx, item: JobItem) -> JobResult {
    match item {
        JobItem::StorageTemplateMigrationSingle(job) => {
            template_service::handle_migration_single(&ctx, job.id).await
        }
        _ => Ok(JobStatus::Failed),
    }
}

pub async fn file_migration_queue_all(ctx: Ctx, _item: JobItem) -> JobResult {
    file_migration::handle_queue_migration(&ctx).await
}

pub async fn asset_file_migration(ctx: Ctx, item: JobItem) -> JobResult {
    match item {
        JobItem::AssetFileMigration(job) => {
            file_migration::handle_asset_migration(&ctx, job.id).await
        }
        _ => Ok(JobStatus::Failed),
    }
}

pub async fn person_file_migration(ctx: Ctx, item: JobItem) -> JobResult {
    match item {
        JobItem::PersonFileMigration(job) => {
            file_migration::handle_person_migration(&ctx, job.owner_id, job.person_group_id).await
        }
        _ => Ok(JobStatus::Failed),
    }
}
