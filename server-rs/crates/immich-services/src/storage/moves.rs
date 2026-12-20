use std::io;

use base64::Engine;
use immich_core::error::{ApiError, ApiResult};
use immich_db::repos::{asset as asset_repo, move_history, storage as storage_repo};
use uuid::Uuid;

use super::{AssetFileType, ImagePathOptions, PathType, StorageCore, node_path};
use crate::ctx::Ctx;
use crate::system_config;

const LOG_TARGET: &str = "StorageCore";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetInfo {
    pub size_in_bytes: i64,
    pub checksum: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveRequest<'a> {
    pub entity_id: Uuid,
    pub owner_id: Option<Uuid>,
    pub path_type: PathType,
    pub old_path: Option<&'a str>,
    pub new_path: &'a str,
    pub asset_info: Option<AssetInfo>,
}

fn io_error(error: io::Error) -> ApiError {
    ApiError::internal(error)
}

fn error_code(error: &io::Error) -> String {
    error
        .raw_os_error()
        .map(|code| format!("{:?}", rustix::io::Errno::from_raw_os_error(code)))
        .unwrap_or_else(|| format!("{:?}", error.kind()))
}

fn is_cross_device(error: &io::Error) -> bool {
    error.raw_os_error() == Some(rustix::io::Errno::XDEV.raw_os_error())
}

pub async fn move_file(ctx: &Ctx, core: &StorageCore, request: MoveRequest<'_>) -> ApiResult<()> {
    let MoveRequest {
        entity_id,
        owner_id,
        path_type,
        old_path,
        new_path,
        asset_info,
    } = request;
    let Some(old_path) = old_path.filter(|path| !path.is_empty()) else {
        return Ok(());
    };
    if old_path == new_path {
        return Ok(());
    }

    core.ensure_folders(new_path).map_err(io_error)?;

    let db = &ctx.db.jobs;
    let existing = move_history::get_by_entity(db, entity_id, path_type.as_str()).await?;
    let record = match existing {
        Some(record) => {
            tracing::info!(
                target: LOG_TARGET,
                "Attempting to finish incomplete move: {} => {}",
                record.old_path,
                record.new_path
            );
            let old_exists = core.check_file_exists(&record.old_path).await;
            let new_exists = core.check_file_exists(&record.new_path).await;
            let actual_path = if old_exists {
                record.old_path.clone()
            } else if new_exists {
                record.new_path.clone()
            } else {
                tracing::warn!(
                    target: LOG_TARGET,
                    "Unable to complete move. File does not exist at either location."
                );
                return Ok(());
            };
            let at_new_location = actual_path == record.new_path;
            tracing::info!(
                target: LOG_TARGET,
                "Found file at {} location",
                if at_new_location { "new" } else { "old" }
            );
            if at_new_location
                && !verify_new_path(
                    ctx,
                    core,
                    &record.old_path,
                    &record.new_path,
                    asset_info.as_ref(),
                )
                .await?
            {
                tracing::error!(
                    target: LOG_TARGET,
                    "Skipping move as file verification failed, old file is missing and new file is different to what was expected"
                );
                return Ok(());
            }
            move_history::update(db, record.id, &actual_path, new_path).await?
        }
        None => move_history::create(db, entity_id, path_type.as_str(), old_path, new_path).await?,
    };

    if path_type == PathType::Original && asset_info.is_none() {
        tracing::warn!(
            target: LOG_TARGET,
            "Unable to complete move. Missing asset info for {entity_id}"
        );
        return Ok(());
    }

    if record.old_path != new_path {
        tracing::debug!(
            target: LOG_TARGET,
            "Attempting to rename file: {} => {new_path}",
            record.old_path
        );
        if let Err(error) = core.rename(&record.old_path, new_path).await {
            if !is_cross_device(&error) {
                tracing::warn!(
                    target: LOG_TARGET,
                    "Unable to complete move. Error renaming file with code {} and message: {error}",
                    error_code(&error)
                );
                return Ok(());
            }
            tracing::debug!(
                target: LOG_TARGET,
                "Unable to rename file. Falling back to copy, verify and delete"
            );
            core.copy_file(&record.old_path, new_path)
                .await
                .map_err(io_error)?;
            if !verify_new_path(ctx, core, &record.old_path, new_path, asset_info.as_ref()).await? {
                tracing::warn!(target: LOG_TARGET, "Skipping move due to file size mismatch");
                core.unlink(new_path).await.map_err(io_error)?;
                return Ok(());
            }
            let stat = core.stat(&record.old_path).await.map_err(io_error)?;
            let atime = stat.accessed().map_err(io_error)?;
            let mtime = stat.modified().map_err(io_error)?;
            core.utimes(new_path, atime, mtime)
                .await
                .map_err(io_error)?;
            if let Err(error) = core.unlink(&record.old_path).await {
                tracing::warn!(
                    target: LOG_TARGET,
                    "Unable to delete old file, it will now no longer be tracked by Immich: {error}"
                );
            }
        }
    }

    save_path(ctx, path_type, entity_id, new_path, owner_id).await?;
    move_history::delete(db, record.id).await?;
    Ok(())
}

async fn verify_new_path(
    ctx: &Ctx,
    core: &StorageCore,
    old_path: &str,
    new_path: &str,
    asset_info: Option<&AssetInfo>,
) -> ApiResult<bool> {
    let old_size = match asset_info {
        Some(info) => info.size_in_bytes,
        None => {
            let old_stat = core.stat(old_path).await.map_err(io_error)?;
            i64::try_from(old_stat.len()).unwrap_or(i64::MAX)
        }
    };
    let new_stat = core.stat(new_path).await.map_err(io_error)?;
    let new_size = i64::try_from(new_stat.len()).unwrap_or(i64::MAX);
    tracing::debug!(target: LOG_TARGET, "File size check: {new_size} === {old_size}");
    if new_size != old_size {
        tracing::warn!(
            target: LOG_TARGET,
            "Unable to complete move. File size mismatch: {new_size} !== {old_size}"
        );
        return Ok(false);
    }
    let config = system_config::get_config(ctx, true).await?;
    if let Some(info) = asset_info
        && config.dto.storage_template.hash_verification_enabled
    {
        let checksum = immich_core::crypto::hash_file(new_path)
            .await
            .map_err(ApiError::internal)?;
        let engine = base64::engine::general_purpose::STANDARD;
        if checksum.as_slice() != info.checksum.as_slice() {
            tracing::warn!(
                target: LOG_TARGET,
                "Unable to complete move. File checksum mismatch: {} !== {}",
                engine.encode(checksum),
                engine.encode(&info.checksum)
            );
            return Ok(false);
        }
        tracing::debug!(
            target: LOG_TARGET,
            "File checksum check: {} === {}",
            engine.encode(checksum),
            engine.encode(&info.checksum)
        );
    }
    Ok(true)
}

async fn save_path(
    ctx: &Ctx,
    path_type: PathType,
    id: Uuid,
    new_path: &str,
    owner_id: Option<Uuid>,
) -> ApiResult<()> {
    let db = &ctx.db.jobs;
    match path_type {
        PathType::Original => storage_repo::update_original_path(db, id, new_path).await?,
        PathType::File(file_type) => {
            asset_repo::upsert_file(db, id, file_type.as_str(), new_path, false).await?;
        }
        PathType::EncodedVideo => {
            asset_repo::upsert_file(
                db,
                id,
                AssetFileType::EncodedVideo.as_str(),
                new_path,
                false,
            )
            .await?;
        }
        PathType::Face => match owner_id {
            Some(owner_id) => {
                storage_repo::update_person_thumbnail_path(db, owner_id, id, new_path).await?;
            }
            None => {
                tracing::warn!(target: LOG_TARGET, "Unable to save person path without an owner")
            }
        },
        PathType::Profile => {
            tracing::warn!(target: LOG_TARGET, "Unexpected path type: {}", path_type.as_str());
        }
    }
    Ok(())
}

pub struct MigrationFile<'a> {
    pub file_type: &'a str,
    pub path: &'a str,
    pub is_edited: bool,
}

fn find_file<'a>(files: &'a [MigrationFile<'a>], file_type: AssetFileType) -> Option<&'a str> {
    files
        .iter()
        .find(|file| file.file_type == file_type.as_str() && !file.is_edited)
        .map(|file| file.path)
}

pub async fn move_asset_image(
    ctx: &Ctx,
    core: &StorageCore,
    asset_id: Uuid,
    owner_id: Uuid,
    files: &[MigrationFile<'_>],
    file_type: AssetFileType,
    format: &str,
) -> ApiResult<()> {
    let new_path = core.get_image_path(
        owner_id,
        asset_id,
        ImagePathOptions {
            file_type,
            format,
            is_edited: false,
        },
    );
    move_file(
        ctx,
        core,
        MoveRequest {
            entity_id: asset_id,
            owner_id: None,
            path_type: PathType::File(file_type),
            old_path: find_file(files, file_type),
            new_path: &new_path,
            asset_info: None,
        },
    )
    .await
}

pub async fn move_asset_video(
    ctx: &Ctx,
    core: &StorageCore,
    asset_id: Uuid,
    owner_id: Uuid,
    files: &[MigrationFile<'_>],
) -> ApiResult<()> {
    let new_path = core.get_encoded_video_path(owner_id, asset_id);
    move_file(
        ctx,
        core,
        MoveRequest {
            entity_id: asset_id,
            owner_id: None,
            path_type: PathType::EncodedVideo,
            old_path: find_file(files, AssetFileType::EncodedVideo),
            new_path: &new_path,
            asset_info: None,
        },
    )
    .await
}

pub async fn move_person_file(
    ctx: &Ctx,
    core: &StorageCore,
    owner_id: Uuid,
    person_group_id: Uuid,
    thumbnail_path: &str,
) -> ApiResult<()> {
    let extension = node_path::extname(thumbnail_path);
    let format = extension.get(1..).unwrap_or_default();
    let new_path = core.get_person_thumbnail_path(owner_id, person_group_id, format);
    move_file(
        ctx,
        core,
        MoveRequest {
            entity_id: person_group_id,
            owner_id: Some(owner_id),
            path_type: PathType::Face,
            old_path: Some(thumbnail_path),
            new_path: &new_path,
            asset_info: None,
        },
    )
    .await
}
