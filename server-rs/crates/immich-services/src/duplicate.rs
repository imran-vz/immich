use std::collections::HashSet;

use chrono::{SubsecRound, Utc};
use immich_core::enums::DatabaseLock;
use immich_core::error::{ApiError, ApiResult};
use immich_db::repos::album::{self as album_repo, AlbumAssetValue};
use immich_db::repos::asset::{self as asset_repo, AssetUpdate, ExifUpdate};
use immich_db::repos::duplicate::{self as repo, DuplicateSearch, DuplicateSearchRow};
use immich_db::repos::stack::AssetJson;
use immich_db::repos::tag as tag_repo;
use immich_openapi::{
    BulkIdErrorReason, BulkIdResponseDto, BulkIdsDto, DuplicateResolveDto,
    DuplicateResolveGroupDto, Permission,
};
use serde::Serialize;
use uuid::Uuid;

use crate::access::{check_access, require_access};
use crate::asset::mapper::{AssetResponseDto, DateValue, ExifResponseDto, MapAssetOptions};
use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::jobs::{EntityJob, JobItem, JobResult, JobStatus};
use crate::resource::{self, ResourceEvent, paths};
use crate::server_info::is_duplicate_detection_enabled;
use crate::smart_info::JOBS_ASSET_PAGINATION_SIZE;
use crate::stack::map_asset_json;
use crate::system_config::get_config;
use crate::websocket::ClientEvent;

const LOG_TARGET: &str = "DuplicateService";

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DuplicateResponseDto {
    #[serde(rename = "duplicateId")]
    pub duplicate_id: Uuid,
    pub assets: Vec<AssetResponseDto>,
    #[serde(rename = "suggestedKeepAssetIds")]
    pub suggested_keep_asset_ids: Vec<Uuid>,
}

fn truthy_str(value: Option<&String>) -> bool {
    value.is_some_and(|value| !value.is_empty())
}

fn truthy_number(value: Option<f64>) -> bool {
    value.is_some_and(|value| value != 0.0 && !value.is_nan())
}

fn truthy_int(value: Option<i64>) -> bool {
    value.is_some_and(|value| value != 0)
}

fn truthy_date(value: Option<&DateValue>) -> bool {
    match value {
        Some(DateValue::Raw(text)) => !text.is_empty(),
        Some(DateValue::Date(_)) => true,
        None => false,
    }
}

pub fn get_exif_count(exif: Option<&ExifResponseDto>) -> usize {
    let Some(exif) = exif else {
        return 0;
    };
    [
        truthy_str(exif.make.as_ref()),
        truthy_str(exif.model.as_ref()),
        truthy_int(exif.exif_image_width),
        truthy_int(exif.exif_image_height),
        truthy_int(exif.file_size_in_byte),
        truthy_str(exif.orientation.as_ref()),
        truthy_date(exif.date_time_original.as_ref()),
        truthy_date(exif.modify_date.as_ref()),
        truthy_str(exif.time_zone.as_ref()),
        truthy_str(exif.lens_model.as_ref()),
        truthy_number(exif.f_number),
        truthy_number(exif.focal_length),
        truthy_int(exif.iso),
        truthy_str(exif.exposure_time.as_ref()),
        truthy_number(exif.latitude),
        truthy_number(exif.longitude),
        truthy_str(exif.city.as_ref()),
        truthy_str(exif.state.as_ref()),
        truthy_str(exif.country.as_ref()),
        truthy_str(exif.description.as_ref()),
        truthy_str(exif.projection_type.as_ref()),
        truthy_int(exif.rating),
    ]
    .iter()
    .filter(|value| **value)
    .count()
}

fn exif_of(asset: &AssetResponseDto) -> Option<&ExifResponseDto> {
    asset.as_full().and_then(|full| full.exif_info.as_ref())
}

fn file_size(asset: &AssetResponseDto) -> i64 {
    exif_of(asset)
        .and_then(|exif| exif.file_size_in_byte)
        .unwrap_or(0)
}

pub fn suggest_duplicate(assets: &[AssetResponseDto]) -> Option<&AssetResponseDto> {
    let mut sorted: Vec<&AssetResponseDto> = assets.iter().collect();
    sorted.sort_by_key(|asset| file_size(asset));
    let largest = sorted.last().map_or(0, |asset| file_size(asset));
    sorted.retain(|asset| file_size(asset) == largest);
    if sorted.len() >= 2 {
        sorted.sort_by_key(|asset| get_exif_count(exif_of(asset)));
    }
    sorted.last().copied()
}

pub fn suggest_duplicate_keep_asset_ids(assets: &[AssetResponseDto]) -> Vec<Uuid> {
    suggest_duplicate(assets)
        .map(|asset| vec![asset.id()])
        .unwrap_or_default()
}

fn send_duplicates(ctx: &Ctx, user_id: Uuid) {
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![user_id],
            changed: vec![paths::duplicates()],
            deleted: Vec::new(),
        },
    );
}

pub async fn get_duplicates(ctx: &Ctx, auth: &Auth) -> ApiResult<Vec<DuplicateResponseDto>> {
    let user_id = auth.user.id;
    repo::cleanup_singleton_groups(&ctx.db.api, user_id).await?;
    let options = MapAssetOptions::for_auth(auth);
    Ok(repo::get_all(&ctx.db.api, user_id)
        .await?
        .into_iter()
        .map(|group| {
            let assets: Vec<AssetResponseDto> = group
                .assets
                .0
                .iter()
                .map(|asset| map_asset_json(asset, &options))
                .collect();
            DuplicateResponseDto {
                duplicate_id: group.duplicate_id,
                suggested_keep_asset_ids: suggest_duplicate_keep_asset_ids(&assets),
                assets,
            }
        })
        .collect())
}

pub async fn delete(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<()> {
    require_access(ctx, auth, Permission::DuplicateDelete, &[id]).await?;
    repo::delete(&ctx.db.api, auth.user.id, id).await?;
    send_duplicates(ctx, auth.user.id);
    Ok(())
}

pub async fn delete_all(ctx: &Ctx, auth: &Auth, dto: &BulkIdsDto) -> ApiResult<()> {
    require_access(ctx, auth, Permission::DuplicateDelete, &dto.ids).await?;
    repo::delete_all(&ctx.db.api, auth.user.id, &dto.ids).await?;
    send_duplicates(ctx, auth.user.id);
    Ok(())
}

pub async fn resolve(
    ctx: &Ctx,
    auth: &Auth,
    dto: &DuplicateResolveDto,
) -> ApiResult<Vec<BulkIdResponseDto>> {
    let duplicate_ids: Vec<Uuid> = dto.groups.iter().map(|group| group.duplicate_id).collect();
    require_access(ctx, auth, Permission::DuplicateDelete, &duplicate_ids).await?;

    let mut results = Vec::with_capacity(dto.groups.len());
    for group in &dto.groups {
        match resolve_group(ctx, auth, group).await {
            Ok(result) => results.push(result),
            Err(error) => {
                tracing::error!(target: LOG_TARGET, "Error resolving duplicate group {}: {error}", group.duplicate_id);
                results.push(failure(
                    group.duplicate_id,
                    BulkIdErrorReason::Unknown,
                    None,
                ));
            }
        }
    }

    if results.iter().any(|result| result.success) {
        send_duplicates(ctx, auth.user.id);
    }
    Ok(results)
}

fn failure(id: Uuid, error: BulkIdErrorReason, message: Option<&str>) -> BulkIdResponseDto {
    BulkIdResponseDto {
        id,
        success: false,
        error: Some(error),
        error_message: message.map(str::to_owned),
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MergeResult {
    pub is_favorite: bool,
    pub visibility: Option<&'static str>,
    pub exif_update: ExifUpdate,
    pub locked_columns: Vec<String>,
    pub merged_album_ids: Vec<Uuid>,
    pub merged_tag_ids: Vec<Uuid>,
    pub merged_tag_values: Vec<String>,
}

fn unique_non_empty_lines<'a>(values: impl Iterator<Item = Option<&'a str>>) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut lines = Vec::new();
    for value in values.flatten() {
        if value.is_empty() {
            continue;
        }
        for line in value.split('\n') {
            let line = line.strip_suffix('\r').unwrap_or(line);
            let trimmed = immich_openapi::js::trim(line);
            if trimmed.is_empty() || !seen.insert(trimmed.to_owned()) {
                continue;
            }
            lines.push(trimmed.to_owned());
        }
    }
    lines
}

fn unique_coordinate(values: impl Iterator<Item = Option<f64>>) -> Option<f64> {
    let finite: Vec<f64> = values.flatten().filter(|value| value.is_finite()).collect();
    let first = *finite.first()?;
    finite.iter().all(|value| *value == first).then_some(first)
}

pub fn get_sync_merge_result(assets: &[AssetJson], album_ids: &[Vec<Uuid>]) -> MergeResult {
    let mut result = MergeResult {
        is_favorite: assets.iter().any(|asset| asset.is_favorite),
        ..MergeResult::default()
    };

    let has = |level: &str| assets.iter().any(|asset| asset.visibility == level);
    result.visibility = ["locked", "archive", "timeline"]
        .into_iter()
        .find(|level| has(level))
        .or_else(|| has("hidden").then_some("hidden"));

    let rating = assets
        .iter()
        .map(|asset| {
            asset
                .exif_info
                .as_ref()
                .and_then(|exif| exif.rating)
                .unwrap_or(0)
        })
        .fold(0, i64::max);
    if rating > 0 {
        result.exif_update.rating = Some(Some(rating));
        result.locked_columns.push("rating".to_owned());
    }

    let lines = unique_non_empty_lines(assets.iter().map(|asset| {
        asset
            .exif_info
            .as_ref()
            .and_then(|exif| exif.description.as_deref())
    }));
    if !lines.is_empty() {
        result.exif_update.description = Some(lines.join("\n"));
        result.locked_columns.push("description".to_owned());
    }

    let latitude = unique_coordinate(
        assets
            .iter()
            .map(|asset| asset.exif_info.as_ref().and_then(|exif| exif.latitude)),
    );
    let longitude = unique_coordinate(
        assets
            .iter()
            .map(|asset| asset.exif_info.as_ref().and_then(|exif| exif.longitude)),
    );
    if let (Some(latitude), Some(longitude)) = (latitude, longitude) {
        result.exif_update.latitude = Some(latitude);
        result.exif_update.longitude = Some(longitude);
        result.locked_columns.push("latitude".to_owned());
        result.locked_columns.push("longitude".to_owned());
    }

    let mut seen_albums = HashSet::new();
    result.merged_album_ids = album_ids
        .iter()
        .flatten()
        .copied()
        .filter(|id| seen_albums.insert(*id))
        .collect();

    let tags: Vec<_> = assets
        .iter()
        .flat_map(|asset| asset.tags.as_deref().unwrap_or_default())
        .collect();
    let mut seen_ids = HashSet::new();
    let tag_ids: Vec<Uuid> = tags
        .iter()
        .map(|tag| tag.id)
        .filter(|id| !id.is_nil() && seen_ids.insert(*id))
        .collect();
    let mut seen_values = HashSet::new();
    let tag_values: Vec<String> = tags
        .iter()
        .map(|tag| tag.value.clone())
        .filter(|value| !value.is_empty() && seen_values.insert(value.clone()))
        .collect();
    if !tag_ids.is_empty() {
        result.merged_tag_ids = tag_ids;
        result.merged_tag_values = tag_values;
    }
    result
}

async fn resolve_group(
    ctx: &Ctx,
    auth: &Auth,
    group: &DuplicateResolveGroupDto,
) -> ApiResult<BulkIdResponseDto> {
    let duplicate_id = group.duplicate_id;
    let user_id = auth.user.id;
    let Some(duplicate_group) = repo::get(&ctx.db.api, user_id, duplicate_id).await? else {
        return Ok(failure(duplicate_id, BulkIdErrorReason::NotFound, None));
    };
    let assets = &duplicate_group.assets.0;
    let mut group_asset_ids: Vec<Uuid> = Vec::new();
    for asset in assets {
        if !group_asset_ids.contains(&asset.id) {
            group_asset_ids.push(asset.id);
        }
    }

    let ids_to_keep: Vec<Uuid> = group
        .keep_asset_ids
        .iter()
        .copied()
        .filter(|id| group_asset_ids.contains(id))
        .collect();
    let ids_to_trash: Vec<Uuid> = group
        .trash_asset_ids
        .iter()
        .copied()
        .filter(|id| group_asset_ids.contains(id))
        .collect();

    for asset_id in &group_asset_ids {
        let keep = ids_to_keep.contains(asset_id);
        let trash = ids_to_trash.contains(asset_id);
        if keep && trash {
            return Ok(failure(
                duplicate_id,
                BulkIdErrorReason::Validation,
                Some("An asset cannot be in both keepAssetIds and trashAssetIds"),
            ));
        }
        if !keep && !trash {
            return Ok(failure(
                duplicate_id,
                BulkIdErrorReason::Validation,
                Some("Every asset must be in either keepAssetIds or trashAssetIds"),
            ));
        }
    }

    if !ids_to_trash.is_empty() {
        let allowed = check_access(ctx, auth, Permission::AssetDelete, &ids_to_trash).await?;
        if allowed.len() != ids_to_trash.len() {
            return Ok(failure(
                duplicate_id,
                BulkIdErrorReason::NoPermission,
                Some("No permission to delete assets"),
            ));
        }
    }

    if ids_to_keep.len() == 1 && !ids_to_trash.is_empty() {
        let album_map =
            album_repo::get_by_asset_ids(&ctx.db.api, user_id, &group_asset_ids).await?;
        let album_ids: Vec<Vec<Uuid>> = group_asset_ids
            .iter()
            .filter_map(|id| album_map.get(id).cloned())
            .collect();
        let merge = get_sync_merge_result(assets, &album_ids);

        if !merge.merged_album_ids.is_empty() {
            let allowed_albums = check_access(
                ctx,
                auth,
                Permission::AlbumAssetCreate,
                &merge.merged_album_ids,
            )
            .await?;
            let allowed_shares =
                check_access(ctx, auth, Permission::AssetShare, &ids_to_keep).await?;
            if !allowed_albums.is_empty() && !allowed_shares.is_empty() {
                let albums: Vec<Uuid> = merge
                    .merged_album_ids
                    .iter()
                    .copied()
                    .filter(|id| allowed_albums.contains(id))
                    .collect();
                let shares: Vec<Uuid> = ids_to_keep
                    .iter()
                    .copied()
                    .filter(|id| allowed_shares.contains(id))
                    .collect();
                let values: Vec<AlbumAssetValue> = albums
                    .iter()
                    .flat_map(|album_id| {
                        shares.iter().map(|asset_id| AlbumAssetValue {
                            album_id: *album_id,
                            asset_id: *asset_id,
                        })
                    })
                    .collect();
                album_repo::add_asset_ids_to_albums(&ctx.db.api, &values).await?;
                for album_id in albums {
                    let user_ids = album_repo::get_user_ids(&ctx.db.api, album_id).await?;
                    resource::send(
                        ctx,
                        ResourceEvent {
                            user_ids,
                            changed: vec![paths::album(album_id)],
                            deleted: Vec::new(),
                        },
                    );
                }
            }
        }

        if !merge.merged_tag_ids.is_empty() {
            let allowed_tags =
                check_access(ctx, auth, Permission::TagAsset, &merge.merged_tag_ids).await?;
            if !allowed_tags.is_empty() {
                let tag_ids: Vec<Uuid> = merge
                    .merged_tag_ids
                    .iter()
                    .copied()
                    .filter(|id| allowed_tags.contains(id))
                    .collect();
                for asset_id in &ids_to_keep {
                    tag_repo::replace_asset_tags(&ctx.db.api, *asset_id, &tag_ids).await?;
                }
                repo::update_all_exif_tags(&ctx.db.api, &ids_to_keep, &merge.merged_tag_values)
                    .await?;
                resource::send(
                    ctx,
                    ResourceEvent {
                        user_ids: vec![user_id],
                        changed: vec![paths::tags()],
                        deleted: Vec::new(),
                    },
                );
            }
        }

        let has_exif_update = !merge.exif_update.is_empty();
        let has_tag_update = !merge.merged_tag_ids.is_empty();
        if has_exif_update {
            asset_repo::update_all_exif(
                &ctx.db.api,
                &ids_to_keep,
                &merge.exif_update,
                &merge.locked_columns,
            )
            .await?;
        }
        if has_exif_update || has_tag_update {
            crate::jobs::queue_all(
                ctx,
                ids_to_keep
                    .iter()
                    .map(|id| JobItem::SidecarWrite(EntityJob::new(*id))),
            )
            .await?;
        }

        asset_repo::update_all(
            &ctx.db.api,
            &ids_to_keep,
            &AssetUpdate {
                duplicate_id: Some(None),
                is_favorite: Some(merge.is_favorite),
                visibility: merge.visibility.map(str::to_owned),
                ..AssetUpdate::default()
            },
        )
        .await?;
    } else if !ids_to_keep.is_empty() {
        asset_repo::update_all(
            &ctx.db.api,
            &ids_to_keep,
            &AssetUpdate {
                duplicate_id: Some(None),
                ..AssetUpdate::default()
            },
        )
        .await?;
    }

    if !ids_to_trash.is_empty() {
        let config = get_config(ctx, true).await?;
        let force = !config.bool("trash.enabled");
        asset_repo::update_all(
            &ctx.db.api,
            &ids_to_trash,
            &AssetUpdate {
                deleted_at: Some(Some(Utc::now().trunc_subsecs(3))),
                status: Some(if force { "deleted" } else { "trashed" }.to_owned()),
                duplicate_id: Some(None),
                ..AssetUpdate::default()
            },
        )
        .await?;
        if force {
            crate::trash::on_assets_delete(ctx).await?;
        } else {
            ctx.ws.client_send(
                [user_id.to_string()],
                ClientEvent::OnAssetTrash(ids_to_trash.clone()),
            );
        }
    }

    Ok(BulkIdResponseDto {
        id: duplicate_id,
        success: true,
        error: None,
        error_message: None,
    })
}

pub async fn handle_queue_search_duplicates(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::AssetDetectDuplicatesQueueAll(job) = item else {
        return Ok(JobStatus::Skipped);
    };
    let config = get_config(&ctx, false).await?;
    if !is_duplicate_detection_enabled(&config) {
        return Ok(JobStatus::Skipped);
    }
    let ids = repo::stream_for_search_duplicates(&ctx.db.jobs, job.force.unwrap_or(false)).await?;
    for batch in ids.chunks(JOBS_ASSET_PAGINATION_SIZE) {
        crate::jobs::queue_in(
            &ctx.db.jobs,
            batch
                .iter()
                .map(|id| JobItem::AssetDetectDuplicates(EntityJob::new(*id))),
        )
        .await?;
    }
    Ok(JobStatus::Success)
}

pub async fn handle_search_duplicates(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::AssetDetectDuplicates(job) = item else {
        return Ok(JobStatus::Skipped);
    };
    let id = job.id;
    ctx.db
        .with_lock(DatabaseLock::DuplicateDetection, || {
            search_duplicates(&ctx, id)
        })
        .await
}

async fn search_duplicates(ctx: &Ctx, id: Uuid) -> JobResult {
    let config = get_config(ctx, true).await?;
    if !is_duplicate_detection_enabled(&config) {
        return Ok(JobStatus::Skipped);
    }

    let Some(asset) = repo::get_for_search_duplicates_job(&ctx.db.jobs, id).await? else {
        tracing::error!(target: LOG_TARGET, "Asset {id} not found");
        return Ok(JobStatus::Failed);
    };
    if asset.stack_id.is_some() {
        tracing::debug!(target: LOG_TARGET, "Asset {id} is part of a stack, skipping");
        return Ok(JobStatus::Skipped);
    }
    if asset.visibility == "hidden" {
        tracing::debug!(target: LOG_TARGET, "Asset {id} is not visible, skipping");
        return Ok(JobStatus::Skipped);
    }
    if asset.visibility == "locked" {
        tracing::debug!(target: LOG_TARGET, "Asset {id} is locked, skipping");
        return Ok(JobStatus::Skipped);
    }
    let Some(embedding) = asset.embedding.as_deref() else {
        tracing::debug!(target: LOG_TARGET, "Asset {id} is missing embedding");
        return Ok(JobStatus::Failed);
    };

    let max_distance = config
        .get("machineLearning.duplicateDetection.maxDistance")
        .and_then(serde_json::Value::as_f64)
        .unwrap_or_default();
    let duplicates = repo::search(
        &ctx.db.jobs,
        &DuplicateSearch {
            asset_id: asset.id,
            embedding,
            max_distance,
            asset_type: &asset.asset_type,
            user_ids: &[asset.owner_id],
        },
    )
    .await?;

    let mut asset_ids = vec![asset.id];
    if !duplicates.is_empty() {
        let count = duplicates.len();
        tracing::debug!(target: LOG_TARGET, "Found {count} duplicate{} for asset {}", if count == 1 { "" } else { "s" }, asset.id);
        asset_ids = update_duplicates(ctx, asset.id, asset.duplicate_id, &duplicates).await?;
    } else if asset.duplicate_id.is_some() {
        tracing::debug!(target: LOG_TARGET, "No duplicates found for asset {}, removing duplicateId", asset.id);
        asset_repo::update_all(
            &ctx.db.jobs,
            &[asset.id],
            &AssetUpdate {
                duplicate_id: Some(None),
                ..AssetUpdate::default()
            },
        )
        .await?;
    }

    repo::upsert_duplicates_detected_at(&ctx.db.jobs, &asset_ids, Utc::now().trunc_subsecs(3))
        .await?;
    Ok(JobStatus::Success)
}

pub fn plan_merge(
    asset_id: Uuid,
    asset_duplicate_id: Option<Uuid>,
    duplicates: &[DuplicateSearchRow],
    new_id: impl FnOnce() -> Uuid,
) -> (Uuid, Vec<Uuid>, Vec<Uuid>) {
    let mut duplicate_ids: Vec<Uuid> = Vec::new();
    for id in duplicates.iter().filter_map(|row| row.duplicate_id) {
        if !duplicate_ids.contains(&id) {
            duplicate_ids.push(id);
        }
    }
    let target = asset_duplicate_id
        .or_else(|| duplicate_ids.first().copied())
        .unwrap_or_else(new_id);
    let mut asset_ids: Vec<Uuid> = duplicates
        .iter()
        .filter(|row| row.duplicate_id != Some(target))
        .map(|row| row.asset_id)
        .collect();
    asset_ids.push(asset_id);
    let source_ids = duplicate_ids
        .into_iter()
        .filter(|id| *id != target)
        .collect();
    (target, asset_ids, source_ids)
}

async fn update_duplicates(
    ctx: &Ctx,
    asset_id: Uuid,
    asset_duplicate_id: Option<Uuid>,
    duplicates: &[DuplicateSearchRow],
) -> ApiResult<Vec<Uuid>> {
    let (target, asset_ids, source_ids) =
        plan_merge(asset_id, asset_duplicate_id, duplicates, Uuid::new_v4);
    repo::merge(&ctx.db.jobs, Some(target), &asset_ids, &source_ids)
        .await
        .map_err(ApiError::from)?;
    Ok(asset_ids)
}

#[cfg(test)]
mod tests;
