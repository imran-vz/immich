use futures::TryStreamExt;
use immich_core::error::{ApiError, ApiResult};
use immich_db::repos::{job as job_repo, storage as storage_repo};
use immich_openapi::QueueName;
use uuid::Uuid;

use super::moves::{MigrationFile, move_asset_image, move_asset_video, move_person_file};
use super::{AssetFileType, StorageCore, StorageFolder};
use crate::ctx::Ctx;
use crate::jobs::{self, EntityJob, JobItem, JobStatus, PersonJob};
use crate::system_config;
use crate::trash::JOBS_ASSET_PAGINATION_SIZE;

pub async fn handle_queue_migration(ctx: &Ctx) -> ApiResult<JobStatus> {
    let db = &ctx.db.jobs;
    let counts = job_repo::get_job_counts(db, &[QueueName::Migration.as_str()]).await?;
    let (active, waiting) = counts
        .first()
        .map_or((0, 0), |count| (count.active, count.waiting));
    let core = StorageCore::from_ctx(ctx);
    if active == 1 && waiting == 0 {
        core.remove_empty_dirs(StorageFolder::Thumbs)
            .await
            .map_err(ApiError::internal)?;
        core.remove_empty_dirs(StorageFolder::EncodedVideo)
            .await
            .map_err(ApiError::internal)?;
    }

    let mut assets =
        storage_repo::stream_for_migration_job(db).try_chunks(JOBS_ASSET_PAGINATION_SIZE);
    while let Some(ids) = assets.try_next().await.map_err(|error| error.1)? {
        jobs::queue_in(
            db,
            ids.into_iter()
                .map(|id| JobItem::AssetFileMigration(EntityJob::new(id))),
        )
        .await?;
    }
    drop(assets);

    let mut people = storage_repo::stream_people(db).try_chunks(JOBS_ASSET_PAGINATION_SIZE);
    while let Some(batch) = people.try_next().await.map_err(|error| error.1)? {
        jobs::queue_in(
            db,
            batch.into_iter().map(|person| {
                JobItem::PersonFileMigration(PersonJob {
                    owner_id: person.owner_id,
                    person_group_id: person.person_group_id,
                })
            }),
        )
        .await?;
    }
    Ok(JobStatus::Success)
}

pub async fn handle_asset_migration(ctx: &Ctx, id: Uuid) -> ApiResult<JobStatus> {
    let config = system_config::get_config(ctx, true).await?;
    let Some((asset, files)) = storage_repo::get_for_migration_job(&ctx.db.jobs, id).await? else {
        return Ok(JobStatus::Failed);
    };
    let files: Vec<MigrationFile<'_>> = files
        .iter()
        .map(|file| MigrationFile {
            file_type: &file.file_type,
            path: &file.path,
            is_edited: file.is_edited,
        })
        .collect();
    let core = StorageCore::from_ctx(ctx);
    let image = &config.dto.image;
    for (file_type, format) in [
        (AssetFileType::Fullsize, image.fullsize.format.as_str()),
        (AssetFileType::Preview, image.preview.format.as_str()),
        (AssetFileType::Thumbnail, image.thumbnail.format.as_str()),
    ] {
        move_asset_image(
            ctx,
            &core,
            asset.id,
            asset.owner_id,
            &files,
            file_type,
            format,
        )
        .await?;
    }
    move_asset_video(ctx, &core, asset.id, asset.owner_id, &files).await?;
    Ok(JobStatus::Success)
}

pub async fn handle_person_migration(
    ctx: &Ctx,
    owner_id: Uuid,
    person_group_id: Uuid,
) -> ApiResult<JobStatus> {
    let Some(person) =
        storage_repo::get_person_by_group_id(&ctx.db.jobs, owner_id, person_group_id).await?
    else {
        return Ok(JobStatus::Failed);
    };
    let core = StorageCore::from_ctx(ctx);
    move_person_file(
        ctx,
        &core,
        person.owner_id,
        person.person_group_id,
        &person.thumbnail_path,
    )
    .await?;
    Ok(JobStatus::Success)
}
