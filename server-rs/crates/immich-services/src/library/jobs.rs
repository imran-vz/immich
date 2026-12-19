use std::time::SystemTime;

use chrono::{DateTime, SubsecRound, Utc};
use futures::StreamExt;
use futures::future::BoxFuture;
use immich_core::crypto::hash_sha1;
use immich_core::error::{ApiError, ApiResult};
use immich_core::mime_types;
use immich_db::repos::library::{
    self as repo, LIBRARY_PAGINATION_SIZE, LibraryAssetInsert, LibraryScanAsset, LibraryUpdate,
};
use sqlx::PgPool;
use uuid::Uuid;

use super::LOG_TARGET;
use super::diff::{
    AssetSource, DiffBatch, DiffSink, FileSource, LibraryChange, WalkedFiles, diff_library,
};
use super::service::validate_import_path;
use super::walk::{WalkOptions, WalkOrdered, epoch_millis, walk_ordered};
use crate::ctx::Ctx;
use crate::jobs::{
    self, AssetDeleteJob, BaseJob, EntityJob, JobItem, JobSource, JobStatus, LibraryFileJob,
};
use crate::storage::node_path;

pub async fn handle_queue_cleanup(ctx: &Ctx) -> ApiResult<JobStatus> {
    tracing::info!(target: LOG_TARGET, "Checking for any libraries pending deletion...");
    let pending = repo::get_all_deleted(&ctx.db.jobs).await?;
    if !pending.is_empty() {
        let noun = if pending.len() == 1 {
            "library"
        } else {
            "libraries"
        };
        tracing::info!(target: LOG_TARGET, "Found {} {noun} pending deletion, cleaning up...", pending.len());
        jobs::queue_all(
            ctx,
            pending
                .iter()
                .map(|library| JobItem::LibraryDelete(EntityJob::new(library.id))),
        )
        .await?;
    }
    Ok(JobStatus::Success)
}

fn millis_to_date(millis: i64) -> DateTime<Utc> {
    DateTime::from_timestamp_millis(millis).unwrap_or_default()
}

fn process_entity(path: &str) -> Result<LibraryAssetInsert, String> {
    let asset_path = node_path::normalize(path);
    let metadata = std::fs::metadata(&asset_path).map_err(|error| error.to_string())?;
    let modified = metadata
        .modified()
        .map(epoch_millis)
        .unwrap_or_else(|_| epoch_millis(SystemTime::UNIX_EPOCH));
    Ok(LibraryAssetInsert {
        checksum: hash_sha1(format!("path:{asset_path}")).to_vec(),
        asset_type: if mime_types::is_video(&asset_path) {
            "VIDEO"
        } else {
            "IMAGE"
        }
        .to_owned(),
        original_file_name: node_path::basename(&asset_path).to_owned(),
        modified_at: millis_to_date(modified),
        original_path: asset_path,
    })
}

pub async fn handle_sync_files(ctx: &Ctx, job: &LibraryFileJob) -> ApiResult<JobStatus> {
    let Some(library) = repo::get(&ctx.db.jobs, job.library_id, false).await? else {
        tracing::debug!(target: LOG_TARGET, "Library {} not found, skipping file import", job.library_id);
        return Ok(JobStatus::Failed);
    };
    if library.deleted_at.is_some() {
        tracing::debug!(target: LOG_TARGET, "Library {} is deleted, won't import assets into it", job.library_id);
        return Ok(JobStatus::Failed);
    }

    let paths = job.paths.clone();
    let library_id = job.library_id;
    let imports = tokio::task::spawn_blocking(move || {
        paths
            .iter()
            .filter_map(|path| match process_entity(path) {
                Ok(asset) => Some(asset),
                Err(error) => {
                    tracing::error!(target: LOG_TARGET, "Error processing {path} for library {library_id}: {error}");
                    None
                }
            })
            .collect::<Vec<_>>()
    })
    .await
    .map_err(ApiError::internal)?;

    let asset_ids = repo::create_all(&ctx.db.jobs, library.owner_id, library.id, &imports).await?;
    tracing::info!(target: LOG_TARGET, "Imported {} file(s) into library {}", asset_ids.len(), job.library_id);
    for asset_id in &asset_ids { ctx.events.emit(immich_core::events::Event::asset_create(*asset_id, library.owner_id)).await.map_err(immich_core::ApiError::internal)?; }

    queue_post_sync_jobs(ctx, &asset_ids).await?;
    Ok(JobStatus::Success)
}

async fn queue_post_sync_jobs(ctx: &Ctx, asset_ids: &[Uuid]) -> ApiResult<()> {
    tracing::debug!(target: LOG_TARGET, "Queuing sidecar discovery for {} asset(s)", asset_ids.len());
    jobs::queue_all(
        ctx,
        asset_ids.iter().map(|id| {
            JobItem::SidecarCheck(EntityJob {
                source: Some(JobSource::Upload),
                ..EntityJob::new(*id)
            })
        }),
    )
    .await
}

pub async fn handle_delete_library(ctx: &Ctx, job: &EntityJob) -> ApiResult<JobStatus> {
    let library_id = job.id;
    repo::set_assets_deleted_at(&ctx.db.jobs, library_id, Utc::now().trunc_subsecs(3)).await?;

    tracing::debug!(target: LOG_TARGET, "Will delete all assets in library {library_id}");
    let mut has_assets = false;
    let mut batches = repo::stream_asset_ids(&ctx.db.jobs, library_id)
        .chunks(usize::try_from(LIBRARY_PAGINATION_SIZE).unwrap_or(10_000));
    while let Some(batch) = batches.next().await {
        let ids = batch.into_iter().collect::<Result<Vec<_>, _>>()?;
        tracing::debug!(target: LOG_TARGET, "Queueing deletion of {} asset(s) in library {library_id}", ids.len());
        jobs::queue_all(
            ctx,
            ids.into_iter().map(|id| {
                JobItem::AssetDelete(AssetDeleteJob {
                    id,
                    delete_on_disk: false,
                    ..AssetDeleteJob::default()
                })
            }),
        )
        .await?;
        has_assets = true;
    }

    if !has_assets {
        tracing::info!(target: LOG_TARGET, "Deleting library {library_id}");
        repo::delete(&ctx.db.jobs, library_id).await?;
    }
    Ok(JobStatus::Success)
}

pub async fn handle_queue_scan_all(ctx: &Ctx) -> ApiResult<JobStatus> {
    tracing::info!(target: LOG_TARGET, "Initiating scan of all external libraries...");
    jobs::queue(ctx, JobItem::LibraryDeleteCheck(BaseJob::default())).await?;
    let libraries = repo::get_all(&ctx.db.jobs, true).await?;
    jobs::queue_all(
        ctx,
        libraries
            .iter()
            .map(|library| JobItem::LibrarySyncFilesQueueAll(EntityJob::new(library.id))),
    )
    .await?;
    Ok(JobStatus::Success)
}

struct DiskFiles {
    walk: WalkOrdered,
}

impl FileSource for DiskFiles {
    fn next_files(&mut self) -> BoxFuture<'_, ApiResult<Option<WalkedFiles>>> {
        Box::pin(async move {
            while let Some(batch) = self.walk.next().await {
                for error in &batch.errors {
                    match &error.path {
                        Some(path) => {
                            tracing::warn!(target: "StorageRepository", "Unable to walk {path}: {}", error.message)
                        }
                        None => {
                            tracing::warn!(target: "StorageRepository", "Unable to walk: {}", error.message)
                        }
                    }
                }
                if !batch.files.is_empty() {
                    return Ok(Some(WalkedFiles::from(batch)));
                }
            }
            Ok(None)
        })
    }
}

struct LibraryAssets {
    pool: PgPool,
    library_id: Uuid,
    after: String,
    done: bool,
}

impl AssetSource for LibraryAssets {
    fn next_assets(&mut self) -> BoxFuture<'_, ApiResult<Vec<LibraryScanAsset>>> {
        Box::pin(async move {
            if self.done {
                return Ok(Vec::new());
            }
            let page =
                repo::get_library_scan_page(&self.pool, self.library_id, &self.after).await?;
            match page.last() {
                Some(last) => self.after = last.original_path.clone(),
                None => self.done = true,
            }
            Ok(page)
        })
    }
}

struct ScanSink<'a> {
    ctx: &'a Ctx,
    library_id: Uuid,
    started_at: DateTime<Utc>,
    counts: [usize; 4],
}

impl DiffSink for ScanSink<'_> {
    fn handle(&mut self, batch: DiffBatch) -> BoxFuture<'_, ApiResult<()>> {
        Box::pin(async move {
            let index = LibraryChange::ALL
                .iter()
                .position(|change| *change == batch.change())
                .unwrap_or_default();
            self.counts[index] += batch.len();
            match batch {
                DiffBatch::Import(paths) => {
                    jobs::queue(
                        self.ctx,
                        JobItem::LibrarySyncFiles(LibraryFileJob {
                            library_id: self.library_id,
                            paths,
                        }),
                    )
                    .await?;
                }
                DiffBatch::Offline(ids) => {
                    repo::set_offline(&self.ctx.db.jobs, &ids, self.started_at).await?;
                }
                DiffBatch::Online(ids) => {
                    repo::set_online(&self.ctx.db.jobs, &ids).await?;
                }
                DiffBatch::Refresh(ids) => {
                    queue_post_sync_jobs(self.ctx, &ids).await?;
                }
            }
            Ok(())
        })
    }
}

pub async fn handle_queue_sync_files(ctx: &Ctx, job: &EntityJob) -> ApiResult<JobStatus> {
    let Some(library) = repo::get(&ctx.db.jobs, job.id, false).await? else {
        tracing::debug!(target: LOG_TARGET, "Library {} not found, skipping refresh", job.id);
        return Ok(JobStatus::Skipped);
    };

    tracing::debug!(target: LOG_TARGET, "Validating import paths for library {}...", library.id);

    let mut valid_import_paths = Vec::new();
    for import_path in &library.import_paths {
        let validation = validate_import_path(ctx, import_path).await;
        if validation.is_valid {
            valid_import_paths.push(node_path::normalize(import_path));
        } else {
            tracing::warn!(
                target: LOG_TARGET,
                "Skipping invalid import path: {import_path}. Reason: {}",
                validation.message.unwrap_or_default()
            );
        }
    }

    if valid_import_paths.is_empty() {
        tracing::warn!(target: LOG_TARGET, "No valid import paths found for library {}", library.id);
    }

    let started_at = Utc::now().trunc_subsecs(3);
    let walk = walk_ordered(WalkOptions {
        paths: valid_import_paths.clone(),
        include_hidden: false,
        exclusion_patterns: library.exclusion_patterns.clone(),
        extensions: mime_types::get_supported_file_extensions(),
    })
    .map_err(|error| ApiError::internal(anyhow::anyhow!(error)))?;
    let mut files = DiskFiles { walk };
    let mut assets = LibraryAssets {
        pool: ctx.db.jobs.clone(),
        library_id: library.id,
        after: String::new(),
        done: false,
    };

    tracing::info!(
        target: LOG_TARGET,
        "Starting scan of {} import path(s) for library {}",
        valid_import_paths.len(),
        library.id
    );

    let mut sink = ScanSink {
        ctx,
        library_id: library.id,
        started_at,
        counts: [0; 4],
    };
    diff_library(
        &mut files,
        &mut assets,
        &mut sink,
        usize::try_from(LIBRARY_PAGINATION_SIZE).unwrap_or(10_000),
    )
    .await?;

    let [import, offline, online, refresh] = sink.counts;
    tracing::info!(
        target: LOG_TARGET,
        "Finished scan of library {}: queued {import} file(s) for import, offlined {offline}, onlined {online} and refreshed {refresh} asset(s)",
        library.id
    );

    repo::update(
        &ctx.db.jobs,
        job.id,
        &LibraryUpdate {
            refreshed_at: Some(Utc::now().trunc_subsecs(3)),
            ..LibraryUpdate::default()
        },
    )
    .await?;

    Ok(JobStatus::Success)
}

pub async fn handle_offline_assets(ctx: &Ctx, job: &LibraryFileJob) -> ApiResult<JobStatus> {
    tracing::trace!(target: LOG_TARGET, "Offlining asset(s) {} from library {}", job.paths.join(","), job.library_id);
    for asset_path in &job.paths {
        if let Some(id) =
            repo::get_asset_id_by_original_path(&ctx.db.jobs, job.library_id, asset_path).await?
        {
            repo::set_offline(&ctx.db.jobs, &[id], Utc::now().trunc_subsecs(3)).await?;
        }
    }
    Ok(JobStatus::Success)
}
