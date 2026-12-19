use std::sync::{Arc, Mutex};

use futures::TryStreamExt;
use immich_core::enums::DatabaseLock;
use immich_core::error::{ApiError, ApiResult};
use immich_db::repos::storage::StorageTemplateAssetRow;
use immich_db::repos::{album as album_repo, move_history, storage as storage_repo};
use immich_openapi::{
    StorageTemplateOptionsResponseDto, StorageTemplatePresetDto, StorageTemplatePreviewDto,
    StorageTemplatePreviewResponseDto,
};
use uuid::Uuid;

use super::luxon;
use super::moves::{AssetInfo, MoveRequest, move_file};
use super::template::{
    AlbumInfo, STORAGE_PRESETS, StorageTemplate, TemplateAsset, TemplateInput, TemplateTarget,
    date_only_to_utc, get_live_photo_motion_filename, plan_template_path, render_example,
    resolve_destination,
};
use super::{AssetFileType, PathType, StorageCore, StorageFolder};
use crate::ctx::Ctx;
use crate::jobs::{self, EntityJob, JobItem, JobSource, JobStatus};
use crate::system_config::{self, ConfigValidator};

const LOG_TARGET: &str = "StorageTemplateService";
const INVALID_TEMPLATE: &str = "Invalid storage template";

static COMPILED: Mutex<Option<Arc<StorageTemplate>>> = Mutex::new(None);

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

pub fn get_admin_storage_template_options() -> ApiResult<StorageTemplateOptionsResponseDto> {
    let presets = STORAGE_PRESETS
        .iter()
        .map(|template| {
            render_example(template)
                .map(|preview| StorageTemplatePresetDto {
                    template: (*template).to_owned(),
                    preview,
                })
                .map_err(|error| ApiError::internal(anyhow::anyhow!(error)))
        })
        .collect::<ApiResult<Vec<_>>>()?;
    Ok(StorageTemplateOptionsResponseDto {
        second_options: strings(luxon::SECOND_OPTIONS),
        minute_options: strings(luxon::MINUTE_OPTIONS),
        day_options: strings(luxon::DAY_OPTIONS),
        week_options: strings(luxon::WEEK_OPTIONS),
        hour_options: strings(luxon::HOUR_OPTIONS),
        year_options: strings(luxon::YEAR_OPTIONS),
        month_options: strings(luxon::MONTH_OPTIONS),
        presets,
    })
}

pub fn preview_storage_template(
    dto: &StorageTemplatePreviewDto,
) -> ApiResult<StorageTemplatePreviewResponseDto> {
    render_example(&dto.template)
        .map(|preview| StorageTemplatePreviewResponseDto { preview })
        .map_err(|_| ApiError::bad_request(INVALID_TEMPLATE))
}

pub fn config_validator() -> ConfigValidator {
    Arc::new(|args| {
        render_example(&args.new_config.storage_template.template)
            .map(|_| ())
            .map_err(|error| {
                tracing::warn!(target: LOG_TARGET, "Storage template validation failed: {error}");
                INVALID_TEMPLATE.to_owned()
            })
    })
}

pub fn register_config_validator(ctx: &Ctx) {
    ctx.config.add_validator(
        "StorageTemplateService.onConfigValidate",
        config_validator(),
    );
}

fn compiled_template(raw: &str) -> Arc<StorageTemplate> {
    let Ok(mut guard) = COMPILED.lock() else {
        return Arc::new(StorageTemplate::compile(raw));
    };
    if let Some(current) = guard.as_ref()
        && current.raw() == raw
    {
        return current.clone();
    }
    tracing::debug!(target: LOG_TARGET, "Compiling new storage template: {raw}");
    let compiled = Arc::new(StorageTemplate::compile(raw));
    *guard = Some(compiled.clone());
    compiled
}

pub async fn on_asset_metadata_extracted(
    ctx: &Ctx,
    source: Option<JobSource>,
    asset_id: Uuid,
) -> ApiResult<()> {
    jobs::queue(
        ctx,
        JobItem::StorageTemplateMigrationSingle(EntityJob {
            source,
            ..EntityJob::new(asset_id)
        }),
    )
    .await
}

pub async fn handle_move_history_cleanup(ctx: &Ctx, asset_id: Uuid) -> ApiResult<()> {
    tracing::debug!(target: LOG_TARGET, "Cleaning up move history for asset {asset_id}");
    move_history::clean_move_history_single(&ctx.db.api, asset_id).await?;
    Ok(())
}

pub struct MoveAssetMetadata<'a> {
    pub storage_label: Option<&'a str>,
    pub filename: &'a str,
}

pub async fn handle_migration_single(ctx: &Ctx, id: Uuid) -> ApiResult<JobStatus> {
    let config = system_config::get_config(ctx, true).await?;
    if !config.dto.storage_template.enabled {
        return Ok(JobStatus::Skipped);
    }
    let template = compiled_template(&config.dto.storage_template.template);
    let db = &ctx.db.jobs;
    let Some(asset) = storage_repo::get_for_storage_template_job(db, id, false).await? else {
        return Ok(JobStatus::Failed);
    };
    let storage_label = storage_repo::get_user_storage_label(db, asset.owner_id)
        .await?
        .and_then(|user| user.storage_label)
        .filter(|label| !label.is_empty());
    let filename = asset_filename(&asset);
    let core = StorageCore::from_ctx(ctx);
    move_asset(
        ctx,
        &core,
        &template,
        &asset,
        &MoveAssetMetadata {
            storage_label: storage_label.as_deref(),
            filename: &filename,
        },
        None,
    )
    .await?;

    if let Some(video_id) = asset.live_photo_video_id {
        let Some(video) = storage_repo::get_for_storage_template_job(db, video_id, true).await?
        else {
            return Ok(JobStatus::Failed);
        };
        let motion_filename = get_live_photo_motion_filename(&filename, &video.original_path);
        move_asset(
            ctx,
            &core,
            &template,
            &video,
            &MoveAssetMetadata {
                storage_label: storage_label.as_deref(),
                filename: &motion_filename,
            },
            Some(&asset),
        )
        .await?;
    }
    Ok(JobStatus::Success)
}

fn asset_filename(asset: &StorageTemplateAssetRow) -> String {
    if asset.original_file_name.is_empty() {
        asset.id.to_string()
    } else {
        asset.original_file_name.clone()
    }
}

pub async fn handle_migration(ctx: &Ctx) -> ApiResult<JobStatus> {
    tracing::info!(target: LOG_TARGET, "Starting storage template migration");
    let config = system_config::get_config(ctx, true).await?;
    if !config.dto.storage_template.enabled {
        tracing::info!(target: LOG_TARGET, "Storage template migration disabled, skipping");
        return Ok(JobStatus::Skipped);
    }
    let template = compiled_template(&config.dto.storage_template.template);
    let db = &ctx.db.jobs;
    move_history::clean_move_history(db).await?;

    let users = storage_repo::get_user_storage_labels(db).await?;
    let core = StorageCore::from_ctx(ctx);
    let mut assets = storage_repo::stream_for_storage_template_job(db);
    while let Some(asset) = assets.try_next().await? {
        let storage_label = users
            .iter()
            .find(|user| user.id == asset.owner_id)
            .and_then(|user| user.storage_label.as_deref())
            .filter(|label| !label.is_empty());
        let filename = asset_filename(&asset);
        let metadata = MoveAssetMetadata {
            storage_label,
            filename: &filename,
        };
        move_asset(ctx, &core, &template, &asset, &metadata, None).await?;

        let Some(video_id) = asset.live_photo_video_id else {
            continue;
        };
        let Some(video) = storage_repo::get_for_storage_template_job(db, video_id, true).await?
        else {
            continue;
        };
        let motion_filename = get_live_photo_motion_filename(&filename, &video.original_path);
        move_asset(
            ctx,
            &core,
            &template,
            &video,
            &MoveAssetMetadata {
                storage_label,
                filename: &motion_filename,
            },
            Some(&asset),
        )
        .await?;
    }
    drop(assets);

    tracing::debug!(target: LOG_TARGET, "Cleaning up empty directories...");
    let library_folder = core.get_base_folder(StorageFolder::Library);
    core.remove_empty_dirs_in(&library_folder, false)
        .await
        .map_err(ApiError::internal)?;
    tracing::info!(target: LOG_TARGET, "Finished storage template migration");
    Ok(JobStatus::Success)
}

fn as_template_asset(row: &StorageTemplateAssetRow) -> (String, String) {
    (row.id.to_string(), row.owner_id.to_string())
}

pub async fn move_asset(
    ctx: &Ctx,
    core: &StorageCore,
    template: &StorageTemplate,
    asset: &StorageTemplateAssetRow,
    metadata: &MoveAssetMetadata<'_>,
    still_photo: Option<&StorageTemplateAssetRow>,
) -> ApiResult<()> {
    if asset.is_external || core.is_android_motion_path(&asset.original_path) {
        return Ok(());
    }
    ctx.db
        .with_lock(DatabaseLock::StorageTemplateMigration, || async {
            let old_path = asset.original_path.as_str();
            let new_path = get_template_path(ctx, core, template, asset, metadata, still_photo).await;
            let Some(size) = asset.file_size_in_byte.filter(|size| *size != 0) else {
                tracing::error!(
                    target: LOG_TARGET,
                    "Asset {} missing exif info, skipping storage template migration",
                    asset.id
                );
                return Ok::<(), ApiError>(());
            };
            let result = async {
                move_file(
                    ctx,
                    core,
                    MoveRequest {
                        entity_id: asset.id,
                        owner_id: None,
                        path_type: PathType::Original,
                        old_path: Some(old_path),
                        new_path: &new_path,
                        asset_info: Some(AssetInfo {
                            size_in_bytes: size,
                            checksum: asset.checksum.clone(),
                        }),
                    },
                )
                .await?;
                if let Some(sidecar_path) = asset.sidecar_path.as_deref() {
                    let sidecar_new_path = format!("{new_path}.xmp");
                    move_file(
                        ctx,
                        core,
                        MoveRequest {
                            entity_id: asset.id,
                            owner_id: None,
                            path_type: PathType::File(AssetFileType::Sidecar),
                            old_path: Some(sidecar_path),
                            new_path: &sidecar_new_path,
                            asset_info: None,
                        },
                    )
                    .await?;
                }
                Ok::<(), ApiError>(())
            }
            .await;
            if let Err(error) = result {
                tracing::error!(
                    target: LOG_TARGET,
                    "Problem applying storage template: {error} (id={}, oldPath={old_path}, newPath={new_path})",
                    asset.id
                );
            }
            Ok(())
        })
        .await
}

async fn load_album(
    ctx: &Ctx,
    template: &StorageTemplate,
    owner_id: Uuid,
    asset_id: Uuid,
) -> ApiResult<AlbumInfo> {
    let mut info = AlbumInfo::default();
    if !template.needs_album {
        return Ok(info);
    }
    let db = &ctx.db.jobs;
    let Some(album) = storage_repo::get_first_album_for_asset(db, owner_id, asset_id).await? else {
        return Ok(info);
    };
    info.name = Some(album.album_name).filter(|name| !name.is_empty());
    if template.needs_album_metadata {
        let metadata = album_repo::get_metadata_for_ids(db, &[album.id]).await?;
        if let Some(first) = metadata.first() {
            info.start_date = first.start_date.and_then(date_only_to_utc);
            info.end_date = first.end_date.and_then(date_only_to_utc);
        }
    }
    Ok(info)
}

pub async fn get_template_path(
    ctx: &Ctx,
    core: &StorageCore,
    template: &StorageTemplate,
    asset: &StorageTemplateAssetRow,
    metadata: &MoveAssetMetadata<'_>,
    still_photo: Option<&StorageTemplateAssetRow>,
) -> String {
    let still = still_photo.unwrap_or(asset);
    match compute_template_path(ctx, core, template, asset, still, metadata).await {
        Ok(path) => path,
        Err(error) => {
            tracing::error!(
                target: LOG_TARGET,
                "Unable to get template path for {}: {error}",
                metadata.filename
            );
            asset.original_path.clone()
        }
    }
}

async fn compute_template_path(
    ctx: &Ctx,
    core: &StorageCore,
    template: &StorageTemplate,
    asset: &StorageTemplateAssetRow,
    still: &StorageTemplateAssetRow,
    metadata: &MoveAssetMetadata<'_>,
) -> Result<String, String> {
    let album = load_album(ctx, template, still.owner_id, still.id)
        .await
        .map_err(|error| error.to_string())?;
    let (asset_id, asset_owner) = as_template_asset(asset);
    let (still_id, still_owner) = as_template_asset(still);
    let template_asset = to_template_asset(asset, &asset_id, &asset_owner);
    let still_asset = to_template_asset(still, &still_id, &still_owner);
    let input = TemplateInput {
        asset: &template_asset,
        still_photo: &still_asset,
        storage_label: metadata.storage_label,
        filename: metadata.filename,
        album: &album,
    };
    match plan_template_path(core, template, &input, &chrono::Local)? {
        TemplateTarget::Keep => Ok(asset.original_path.clone()),
        TemplateTarget::Candidate {
            full_path,
            extension,
        } => Ok(
            resolve_destination(&full_path, &extension, |path| async move {
                core.check_file_exists(&path).await
            })
            .await,
        ),
    }
}

fn to_template_asset<'a>(
    row: &'a StorageTemplateAssetRow,
    id: &'a str,
    owner_id: &'a str,
) -> TemplateAsset<'a> {
    TemplateAsset {
        id,
        owner_id,
        asset_type: &row.asset_type,
        original_path: &row.original_path,
        file_created_at: row.file_created_at,
        make: row.make.as_deref(),
        model: row.model.as_deref(),
        lens_model: row.lens_model.as_deref(),
    }
}
