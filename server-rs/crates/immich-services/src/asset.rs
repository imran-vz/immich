pub mod mapper;
pub mod transform;

use std::collections::HashSet;

use chrono::{SubsecRound, Utc};
use immich_core::{ApiError, ApiResult};
use immich_db::repos::asset::{
    self as repo, AssetOcrRow, AssetRow, AssetStatsOptions, AssetUpdate, AssetWithRelations,
    ExifUpdate, GetByIdsRelations,
};
use immich_db::repos::asset_edit;
use immich_db::repos::fragments::{
    FILE_TYPE_SIDECAR, STATUS_DELETED, STATUS_TRASHED, VISIBILITY_HIDDEN, VISIBILITY_TIMELINE,
};
use immich_openapi::{
    AssetBulkDeleteDto, AssetBulkUpdateDto, AssetCopyDto, AssetEditsCreateDto, AssetJobName,
    AssetJobsDto, AssetMetadataBulkDeleteDto, AssetMetadataBulkResponseDto,
    AssetMetadataBulkUpsertDto, AssetMetadataResponseDto, AssetMetadataUpsertDto,
    AssetStatsResponseDto, AssetVisibility, GetAssetStatisticsParams, JsDate, Permission,
    UpdateAssetDto,
};
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use crate::access::{require_access, require_elevated_permission};
use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::jobs::{self, BaseJob, EntityJob, JobItem};
use crate::resource::{self, ResourceEvent, paths};
use crate::websocket::ClientEvent;

pub use mapper::{AssetResponseDto, MapAssetOptions, map_asset};
use transform::{Dimensions, EditAction, Quad};

pub fn asset_visibility_dependent_paths() -> Vec<String> {
    vec![
        paths::albums(),
        paths::duplicates(),
        paths::map_markers(),
        paths::memories(),
        paths::people(),
        paths::search(),
        paths::view(),
    ]
}

fn not_found() -> ApiError {
    ApiError::bad_request("Asset not found")
}

pub fn extract_time_zone(date_time_original: Option<&str>) -> Option<String> {
    let text = date_time_original?;
    let pattern = regex::Regex::new(
        r"^[+-]?\d{4,6}-\d{2}-\d{2}T\d{2}(?::?\d{2}(?::?\d{2}(?:[.,]\d+)?)?)?(Z|z|[+-]\d{2}(?::?\d{2})?)$",
    )
    .ok()?;
    let offset = pattern.captures(text)?.get(1)?.as_str();
    if offset.eq_ignore_ascii_case("z") {
        return Some("UTC".to_owned());
    }
    let sign = if offset.starts_with('-') { -1 } else { 1 };
    let digits: String = offset[1..].chars().filter(char::is_ascii_digit).collect();
    let hours: i32 = digits.get(..2)?.parse().ok()?;
    let minutes: i32 = digits
        .get(2..)
        .filter(|m| !m.is_empty())
        .map_or(Some(0), |m| m.parse().ok())?;
    let total = sign * (hours * 60 + minutes);
    if total == 0 {
        return Some("UTC".to_owned());
    }
    let abs = total.abs();
    let sign = if total < 0 { '-' } else { '+' };
    let (h, m) = (abs / 60, abs % 60);
    Some(if m > 0 {
        format!("UTC{sign}{h}:{m:02}")
    } else {
        format!("UTC{sign}{h}")
    })
}

fn send(ctx: &Ctx, auth: &Auth, changed: Vec<String>) {
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user.id],
            changed,
            deleted: Vec::new(),
        },
    );
}

fn send_asset_update(ctx: &Ctx, user_id: Uuid, response: &AssetResponseDto) {
    if let Some(dto) = response.to_openapi() {
        ctx.ws.client_send(
            [user_id.to_string()],
            ClientEvent::OnAssetUpdate(Box::new(dto)),
        );
    }
}

pub async fn get_statistics(
    ctx: &Ctx,
    auth: &Auth,
    params: &GetAssetStatisticsParams,
) -> ApiResult<AssetStatsResponseDto> {
    if params.visibility == Some(AssetVisibility::Locked) {
        require_elevated_permission(auth)?;
    }
    let stats = repo::get_statistics(
        &ctx.db.api,
        auth.user.id,
        &AssetStatsOptions {
            is_favorite: params.is_favorite,
            is_trashed: params.is_trashed,
            visibility: params.visibility.map(|v| v.as_str().to_owned()),
        },
    )
    .await?;
    Ok(AssetStatsResponseDto {
        images: stats.image,
        videos: stats.video,
        total: stats.audio + stats.image + stats.video + stats.other,
    })
}

pub async fn get_with_relations(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<AssetWithRelations> {
    repo::get_by_id(
        &ctx.db.api,
        id,
        &GetByIdsRelations::for_asset_response(auth.user.id),
    )
    .await?
    .ok_or_else(not_found)
}

pub async fn get(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<AssetResponseDto> {
    require_access(ctx, auth, Permission::AssetRead, &[id]).await?;
    let asset = get_with_relations(ctx, auth, id).await?;
    Ok(map_asset(
        &asset,
        &MapAssetOptions::for_auth(auth).with_stack(true),
    ))
}

async fn find_or_fail(ctx: &Ctx, id: Uuid) -> ApiResult<AssetWithRelations> {
    repo::get_by_id(&ctx.db.api, id, &GetByIdsRelations::default())
        .await?
        .ok_or_else(not_found)
}

pub fn is_android_motion_path(ctx: &Ctx, original_path: &str) -> bool {
    let base =
        std::path::Path::new(&crate::user::storage::media_location(ctx)).join("encoded-video");
    original_path.starts_with(base.to_string_lossy().as_ref())
}

pub async fn on_before_link(ctx: &Ctx, user_id: Uuid, live_photo_video_id: Uuid) -> ApiResult<()> {
    let motion = repo::get_by_id(
        &ctx.db.api,
        live_photo_video_id,
        &GetByIdsRelations::default(),
    )
    .await?
    .ok_or_else(|| ApiError::bad_request("Live photo video not found"))?;
    if motion.asset.asset_type.as_str() != "VIDEO" {
        return Err(ApiError::bad_request("Live photo video must be a video"));
    }
    if motion.asset.visibility.as_str() != VISIBILITY_TIMELINE {
        return Ok(());
    }
    repo::update(
        &ctx.db.api,
        live_photo_video_id,
        &AssetUpdate {
            visibility: Some(VISIBILITY_HIDDEN.to_owned()),
            ..AssetUpdate::default()
        },
    )
    .await?;
    ctx.ws.client_send(
        [user_id.to_string()],
        ClientEvent::OnAssetHidden(motion.asset.id),
    );
    Ok(())
}

pub async fn on_before_unlink(ctx: &Ctx, live_photo_video_id: Uuid) -> ApiResult<Option<AssetRow>> {
    let Some(motion) = repo::get_by_id(
        &ctx.db.api,
        live_photo_video_id,
        &GetByIdsRelations::default(),
    )
    .await?
    else {
        return Ok(None);
    };
    if is_android_motion_path(ctx, &motion.asset.original_path) {
        return Err(ApiError::bad_request("Cannot unlink Android motion photos"));
    }
    Ok(Some(motion.asset))
}

pub async fn on_after_unlink(
    ctx: &Ctx,
    live_photo_video_id: Uuid,
    visibility: &str,
) -> ApiResult<()> {
    repo::update(
        &ctx.db.api,
        live_photo_video_id,
        &AssetUpdate {
            visibility: Some(visibility.to_owned()),
            ..AssetUpdate::default()
        },
    )
    .await?;
    jobs::queue(
        ctx,
        JobItem::AssetGenerateThumbnails(EntityJob {
            notify: Some(true),
            ..EntityJob::new(live_photo_video_id)
        }),
    )
    .await
}

fn description_value(description: &Option<Option<String>>) -> Option<String> {
    description
        .as_ref()
        .map(|value| value.clone().unwrap_or_default())
}

async fn update_exif(ctx: &Ctx, id: Uuid, dto: &UpdateAssetDto) -> ApiResult<bool> {
    let update = ExifUpdate {
        description: description_value(&dto.description),
        date_time_original: dto.date_time_original.clone(),
        time_zone: extract_time_zone(dto.date_time_original.as_deref()),
        latitude: dto.latitude,
        longitude: dto.longitude,
        rating: dto.rating,
    };
    if update.is_empty() {
        return Ok(false);
    }
    repo::upsert_exif_append_locked(&ctx.db.api, id, &update).await?;
    jobs::queue(ctx, JobItem::SidecarWrite(EntityJob::new(id))).await?;
    Ok(true)
}

fn any_defined(dto: &UpdateAssetDto) -> bool {
    dto.is_favorite.is_some()
        || dto.visibility.is_some()
        || dto.date_time_original.is_some()
        || dto.latitude.is_some()
        || dto.longitude.is_some()
        || dto.rating.is_some()
        || dto.description.is_some()
        || dto.live_photo_video_id.is_some()
}

pub async fn update(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    dto: &UpdateAssetDto,
) -> ApiResult<AssetResponseDto> {
    require_access(ctx, auth, Permission::AssetUpdate, &[id]).await?;

    let mut previous_motion = None;
    match dto.live_photo_video_id {
        Some(Some(video_id)) => {
            require_access(ctx, auth, Permission::AssetUpdate, &[video_id]).await?;
            on_before_link(ctx, auth.user.id, video_id).await?;
        }
        Some(None) => {
            let asset = find_or_fail(ctx, id).await?;
            if let Some(motion_id) = asset.asset.live_photo_video_id {
                previous_motion = on_before_unlink(ctx, motion_id).await?;
            }
        }
        None => {}
    }

    let wrote_metadata = update_exif(ctx, id, dto).await?;

    let asset = repo::update(
        &ctx.db.api,
        id,
        &AssetUpdate {
            is_favorite: dto.is_favorite,
            visibility: dto.visibility.map(|v| v.as_str().to_owned()),
            live_photo_video_id: dto.live_photo_video_id,
            ..AssetUpdate::default()
        },
    )
    .await?;

    if let (Some(motion), Some(asset)) = (&previous_motion, &asset) {
        on_after_unlink(ctx, motion.id, asset.asset.visibility.as_str()).await?;
    }

    let asset = asset.ok_or_else(not_found)?;

    if any_defined(dto) {
        let changes_visibility = dto.visibility.is_some() || dto.live_photo_video_id.is_some();
        let mut changed = vec![paths::asset(id)];
        if dto.is_favorite.is_some() || changes_visibility {
            changed.push(paths::asset_statistics());
        }
        if changes_visibility {
            changed.extend(asset_visibility_dependent_paths());
        }
        if dto.is_favorite.is_some() || dto.latitude.is_some() || dto.longitude.is_some() {
            changed.push(paths::map_markers());
        }
        send(ctx, auth, changed);
    }

    if !wrote_metadata {
        let response = map_asset(&asset, &MapAssetOptions::for_auth(auth));
        send_asset_update(ctx, auth.user.id, &response);
    }

    get(ctx, auth, id).await
}

pub async fn update_all(ctx: &Ctx, auth: &Auth, dto: &AssetBulkUpdateDto) -> ApiResult<()> {
    let ids = &dto.ids;
    require_access(ctx, auth, Permission::AssetUpdate, ids).await?;

    let asset_update = AssetUpdate {
        is_favorite: dto.is_favorite,
        visibility: dto.visibility.map(|v| v.as_str().to_owned()),
        duplicate_id: dto.duplicate_id.clone(),
        ..AssetUpdate::default()
    };

    let exif_update = ExifUpdate {
        latitude: dto.latitude,
        longitude: dto.longitude,
        rating: dto.rating,
        description: description_value(&dto.description),
        date_time_original: dto.date_time_original.clone(),
        time_zone: None,
    };
    let mut locked = Vec::new();
    if dto.latitude.is_some() {
        locked.push("latitude".to_owned());
    }
    if dto.longitude.is_some() {
        locked.push("longitude".to_owned());
    }
    if dto.rating.is_some() {
        locked.push("rating".to_owned());
    }
    if dto.description.is_some() {
        locked.push("description".to_owned());
    }
    if dto.date_time_original.is_some() {
        locked.push("dateTimeOriginal".to_owned());
    }

    let mut should_write_sidecar = false;
    if !exif_update.is_empty() {
        repo::update_all_exif(&ctx.db.api, ids, &exif_update, &locked).await?;
        should_write_sidecar = true;
    }

    let extracted = extract_time_zone(dto.date_time_original.as_deref());
    if dto.date_time_relative.is_some_and(|delta| delta != 0)
        || dto.time_zone.is_some()
        || extracted.is_some()
    {
        let time_zone = dto.time_zone.clone().or(extracted);
        repo::update_date_time_original(
            &ctx.db.api,
            ids,
            dto.date_time_relative,
            time_zone.as_deref(),
        )
        .await?;
        should_write_sidecar = true;
    }

    if !asset_update.is_empty() {
        repo::update_all(&ctx.db.api, ids, &asset_update).await?;
    }

    if dto.visibility == Some(AssetVisibility::Locked) {
        repo::remove_assets_from_all_albums(&ctx.db.api, ids).await?;
    }

    if should_write_sidecar || !asset_update.is_empty() {
        let mut changed = vec![paths::assets()];
        if dto.visibility.is_some() {
            changed.extend(asset_visibility_dependent_paths());
        }
        if dto.is_favorite.is_some() || dto.latitude.is_some() || dto.longitude.is_some() {
            changed.push(paths::map_markers());
        }
        if dto.duplicate_id.is_some() {
            changed.push(paths::duplicates());
        }
        send(ctx, auth, changed);
    }

    if should_write_sidecar {
        jobs::queue_all(
            ctx,
            ids.iter()
                .map(|id| JobItem::SidecarWrite(EntityJob::new(*id))),
        )
        .await?;
    } else {
        let options = MapAssetOptions::for_auth(auth);
        for asset in repo::get_by_ids(&ctx.db.api, ids).await? {
            let response = mapper::map_asset_row(&asset, &options);
            send_asset_update(ctx, auth.user.id, &response);
        }
    }
    Ok(())
}

pub async fn copy(ctx: &Ctx, auth: &Auth, dto: &AssetCopyDto) -> ApiResult<()> {
    let source_id = dto.source_id;
    let target_id = dto.target_id;
    let albums = dto.albums.unwrap_or(true);
    let sidecar = dto.sidecar.unwrap_or(true);
    let shared_links = dto.shared_links.unwrap_or(true);
    let stack = dto.stack.unwrap_or(true);
    let favorite = dto.favorite.unwrap_or(true);

    require_access(ctx, auth, Permission::AssetCopy, &[source_id, target_id]).await?;
    let source = repo::get_for_copy(&ctx.db.api, source_id).await?;
    let target = repo::get_for_copy(&ctx.db.api, target_id).await?;
    let (Some(source), Some(target)) = (source, target) else {
        return Err(ApiError::bad_request("Both assets must exist"));
    };
    if source_id == target_id {
        return Err(ApiError::bad_request(
            "Source and target id must be distinct",
        ));
    }

    if albums {
        repo::copy_albums(&ctx.db.api, source_id, target_id).await?;
    }
    if shared_links {
        repo::copy_shared_links(&ctx.db.api, source_id, target_id).await?;
    }
    if stack && let Some(source_stack) = source.stack_id {
        match target.stack_id {
            Some(target_stack) => {
                repo::merge_stacks(&ctx.db.api, source_stack, target_stack).await?;
                repo::delete_stack(&ctx.db.api, source_stack).await?;
            }
            None => {
                repo::update(
                    &ctx.db.api,
                    target_id,
                    &AssetUpdate {
                        stack_id: Some(Some(source_stack)),
                        ..AssetUpdate::default()
                    },
                )
                .await?;
            }
        }
    }
    if favorite {
        repo::update(
            &ctx.db.api,
            target_id,
            &AssetUpdate {
                is_favorite: Some(source.is_favorite),
                ..AssetUpdate::default()
            },
        )
        .await?;
    }
    if sidecar {
        copy_sidecar(ctx, &source, &target).await?;
    }

    let mut changed = vec![paths::asset(target_id)];
    if albums {
        changed.push(paths::albums());
    }
    if shared_links {
        changed.push(paths::shared_links());
    }
    if stack && source.stack_id.is_some() {
        changed.push(paths::stacks());
    }
    if favorite {
        changed.push(paths::asset_statistics());
    }
    send(ctx, auth, changed);
    Ok(())
}

fn sidecar_path(row: &repo::AssetForCopyRow) -> Option<&str> {
    row.files
        .0
        .iter()
        .find(|file| file.file_type == FILE_TYPE_SIDECAR && !file.is_edited)
        .map(|file| file.path.as_str())
        .filter(|path| !path.is_empty())
}

async fn copy_sidecar(
    ctx: &Ctx,
    source: &repo::AssetForCopyRow,
    target: &repo::AssetForCopyRow,
) -> ApiResult<()> {
    let Some(source_path) = sidecar_path(source) else {
        return Ok(());
    };
    if let Some(target_path) = sidecar_path(target) {
        match tokio::fs::remove_file(target_path).await {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                tracing::warn!("Unable to unlink missing file {target_path}");
            }
            Err(error) => return Err(error.into()),
        }
    }
    let destination = format!("{}.xmp", target.original_path);
    tokio::fs::copy(source_path, &destination).await?;
    repo::upsert_file(
        &ctx.db.api,
        target.id,
        FILE_TYPE_SIDECAR,
        &destination,
        false,
    )
    .await?;
    jobs::queue(
        ctx,
        JobItem::AssetExtractMetadata(EntityJob::new(target.id)),
    )
    .await
}

pub async fn delete_all(ctx: &Ctx, auth: &Auth, dto: &AssetBulkDeleteDto) -> ApiResult<()> {
    let force = dto.force.unwrap_or(false);
    require_access(ctx, auth, Permission::AssetDelete, &dto.ids).await?;
    repo::update_all(
        &ctx.db.api,
        &dto.ids,
        &AssetUpdate {
            deleted_at: Some(Some(Utc::now().trunc_subsecs(3))),
            status: Some(
                if force {
                    STATUS_DELETED
                } else {
                    STATUS_TRASHED
                }
                .to_owned(),
            ),
            ..AssetUpdate::default()
        },
    )
    .await?;
    let mut changed = vec![paths::assets()];
    changed.extend(asset_visibility_dependent_paths());
    send(ctx, auth, changed);
    if force {
        jobs::queue(ctx, JobItem::AssetEmptyTrash(BaseJob::default())).await?;
    } else {
        ctx.ws.client_send(
            [auth.user.id.to_string()],
            ClientEvent::OnAssetTrash(dto.ids.clone()),
        );
    }
    Ok(())
}

pub fn normalize_js_value(value: Value) -> Value {
    match value {
        Value::Number(number) => {
            if number.is_i64() || number.is_u64() {
                Value::Number(number)
            } else {
                number
                    .as_f64()
                    .map_or(Value::Null, immich_openapi::js::number_value)
            }
        }
        Value::Array(items) => Value::Array(items.into_iter().map(normalize_js_value).collect()),
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(key, value)| (key, normalize_js_value(value)))
                .collect(),
        ),
        other => other,
    }
}

fn to_index_map(value: Value) -> indexmap::IndexMap<String, Value> {
    match normalize_js_value(value) {
        Value::Object(map) => map.into_iter().collect(),
        _ => indexmap::IndexMap::new(),
    }
}

fn map_metadata(row: repo::AssetMetadataRow) -> AssetMetadataResponseDto {
    AssetMetadataResponseDto {
        key: row.key,
        value: to_index_map(row.value.0),
        updated_at: JsDate::from_utc(row.updated_at),
    }
}

pub async fn get_metadata(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
) -> ApiResult<Vec<AssetMetadataResponseDto>> {
    require_access(ctx, auth, Permission::AssetRead, &[id]).await?;
    Ok(repo::get_metadata(&ctx.db.api, id)
        .await?
        .into_iter()
        .map(map_metadata)
        .collect())
}

pub async fn upsert_metadata(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    dto: &AssetMetadataUpsertDto,
) -> ApiResult<Vec<AssetMetadataResponseDto>> {
    require_access(ctx, auth, Permission::AssetUpdate, &[id]).await?;
    let mut keys = HashSet::new();
    for item in &dto.items {
        if !keys.insert(item.key.as_str()) {
            return Err(ApiError::bad_request(format!(
                "Duplicate items are not allowed: \"{}\"",
                item.key
            )));
        }
    }
    let items: Vec<(String, Value)> = dto
        .items
        .iter()
        .map(|item| {
            (
                item.key.clone(),
                Value::Object(item.value.clone().into_iter().collect()),
            )
        })
        .collect();
    Ok(repo::upsert_metadata(&ctx.db.api, id, &items)
        .await?
        .into_iter()
        .map(map_metadata)
        .collect())
}

pub async fn upsert_bulk_metadata(
    ctx: &Ctx,
    auth: &Auth,
    dto: &AssetMetadataBulkUpsertDto,
) -> ApiResult<Vec<AssetMetadataBulkResponseDto>> {
    let ids: Vec<Uuid> = dto.items.iter().map(|item| item.asset_id).collect();
    require_access(ctx, auth, Permission::AssetUpdate, &ids).await?;
    let mut keys = HashSet::new();
    for item in &dto.items {
        let key = format!("({}, {})", item.asset_id, item.key);
        if !keys.insert(key.clone()) {
            return Err(ApiError::bad_request(format!(
                "Duplicate items are not allowed: \"{key}\""
            )));
        }
    }
    let items: Vec<(Uuid, String, Value)> = dto
        .items
        .iter()
        .map(|item| {
            (
                item.asset_id,
                item.key.clone(),
                Value::Object(item.value.clone().into_iter().collect()),
            )
        })
        .collect();
    Ok(repo::upsert_bulk_metadata(&ctx.db.api, &items)
        .await?
        .into_iter()
        .map(|row| AssetMetadataBulkResponseDto {
            asset_id: row.asset_id,
            key: row.key,
            value: to_index_map(row.value.0),
            updated_at: JsDate::from_utc(row.updated_at),
        })
        .collect())
}

pub async fn get_metadata_by_key(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    key: &str,
) -> ApiResult<AssetMetadataResponseDto> {
    require_access(ctx, auth, Permission::AssetRead, &[id]).await?;
    repo::get_metadata_by_key(&ctx.db.api, id, key)
        .await?
        .map(map_metadata)
        .ok_or_else(|| {
            ApiError::bad_request(format!(
                "Metadata with key \"{key}\" not found for asset with id \"{id}\""
            ))
        })
}

pub async fn delete_metadata_by_key(ctx: &Ctx, auth: &Auth, id: Uuid, key: &str) -> ApiResult<()> {
    require_access(ctx, auth, Permission::AssetUpdate, &[id]).await?;
    repo::delete_metadata_by_key(&ctx.db.api, id, key).await?;
    send(ctx, auth, vec![paths::asset(id)]);
    Ok(())
}

pub async fn delete_bulk_metadata(
    ctx: &Ctx,
    auth: &Auth,
    dto: &AssetMetadataBulkDeleteDto,
) -> ApiResult<()> {
    let ids: Vec<Uuid> = dto.items.iter().map(|item| item.asset_id).collect();
    require_access(ctx, auth, Permission::AssetUpdate, &ids).await?;
    let items: Vec<(Uuid, String)> = dto
        .items
        .iter()
        .map(|item| (item.asset_id, item.key.clone()))
        .collect();
    repo::delete_bulk_metadata(&ctx.db.api, &items).await?;
    send(ctx, auth, vec![paths::assets()]);
    Ok(())
}

pub async fn run(ctx: &Ctx, auth: &Auth, dto: &AssetJobsDto) -> ApiResult<()> {
    require_access(ctx, auth, Permission::AssetUpdate, &dto.asset_ids).await?;
    let items = dto.asset_ids.iter().map(|id| {
        let job = EntityJob::new(*id);
        match dto.name {
            AssetJobName::RefreshFaces => JobItem::AssetDetectFaces(job),
            AssetJobName::RefreshMetadata => JobItem::AssetExtractMetadata(job),
            AssetJobName::RegenerateThumbnail => JobItem::AssetGenerateThumbnails(job),
            AssetJobName::TranscodeVideo => JobItem::AssetEncodeVideo(job),
        }
    });
    jobs::queue_all(ctx, items).await
}

fn f32_to_js(value: f32) -> f64 {
    immich_db::float4::to_f64(value)
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AssetOcrResponseDto {
    pub id: Uuid,
    #[serde(rename = "assetId")]
    pub asset_id: Uuid,
    #[serde(serialize_with = "immich_openapi::js::number")]
    pub x1: f64,
    #[serde(serialize_with = "immich_openapi::js::number")]
    pub y1: f64,
    #[serde(serialize_with = "immich_openapi::js::number")]
    pub x2: f64,
    #[serde(serialize_with = "immich_openapi::js::number")]
    pub y2: f64,
    #[serde(serialize_with = "immich_openapi::js::number")]
    pub x3: f64,
    #[serde(serialize_with = "immich_openapi::js::number")]
    pub y3: f64,
    #[serde(serialize_with = "immich_openapi::js::number")]
    pub x4: f64,
    #[serde(serialize_with = "immich_openapi::js::number")]
    pub y4: f64,
    #[serde(rename = "boxScore", serialize_with = "immich_openapi::js::number")]
    pub box_score: f64,
    #[serde(rename = "textScore", serialize_with = "immich_openapi::js::number")]
    pub text_score: f64,
    pub text: String,
    #[serde(rename = "isVisible")]
    pub is_visible: bool,
    #[serde(rename = "updateId")]
    pub update_id: Uuid,
    #[serde(rename = "updatedAt")]
    pub updated_at: JsDate,
}

fn map_ocr(row: AssetOcrRow, edits: &[EditAction], dimensions: Dimensions) -> AssetOcrResponseDto {
    let quad = transform::transform_ocr_bounding_box(
        Quad {
            x1: f32_to_js(row.x1),
            y1: f32_to_js(row.y1),
            x2: f32_to_js(row.x2),
            y2: f32_to_js(row.y2),
            x3: f32_to_js(row.x3),
            y3: f32_to_js(row.y3),
            x4: f32_to_js(row.x4),
            y4: f32_to_js(row.y4),
        },
        edits,
        dimensions,
    );
    AssetOcrResponseDto {
        id: row.id,
        asset_id: row.asset_id,
        x1: quad.x1,
        y1: quad.y1,
        x2: quad.x2,
        y2: quad.y2,
        x3: quad.x3,
        y3: quad.y3,
        x4: quad.x4,
        y4: quad.y4,
        box_score: f32_to_js(row.box_score),
        text_score: f32_to_js(row.text_score),
        text: row.text,
        is_visible: row.is_visible,
        update_id: row.update_id,
        updated_at: JsDate::from_utc(row.updated_at),
    }
}

pub async fn get_ocr(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<Vec<AssetOcrResponseDto>> {
    require_access(ctx, auth, Permission::AssetRead, &[id]).await?;
    let ocr = repo::get_ocr_by_asset_id(&ctx.db.api, id, Some(true)).await?;
    let asset = repo::get_for_ocr(&ctx.db.api, id)
        .await?
        .ok_or_else(not_found)?;
    let dimensions = transform::get_dimensions(
        asset.exif_image_width,
        asset.exif_image_height,
        asset.orientation.as_deref(),
    );
    let edits: Vec<EditAction> = asset
        .edits
        .0
        .iter()
        .map(|edit| EditAction::parse(&edit.action, &edit.parameters))
        .collect();
    Ok(ocr
        .into_iter()
        .map(|row| map_ocr(row, &edits, dimensions))
        .collect())
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AssetEditActionItemResponseDto {
    pub id: Uuid,
    pub action: String,
    pub parameters: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AssetEditsResponseDto {
    #[serde(rename = "assetId")]
    pub asset_id: Uuid,
    pub edits: Vec<AssetEditActionItemResponseDto>,
}

fn map_edits(asset_id: Uuid, rows: Vec<asset_edit::AssetEditRow>) -> AssetEditsResponseDto {
    AssetEditsResponseDto {
        asset_id,
        edits: rows
            .into_iter()
            .map(|row| AssetEditActionItemResponseDto {
                id: row.id,
                action: row.action,
                parameters: normalize_js_value(row.parameters.0),
            })
            .collect(),
    }
}

pub async fn get_asset_edits(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<AssetEditsResponseDto> {
    require_access(ctx, auth, Permission::AssetRead, &[id]).await?;
    let rows = asset_edit::get_all(&ctx.db.api, id).await?;
    Ok(map_edits(id, rows))
}

pub fn is_panorama(projection_type: Option<&str>, original_file_name: &str) -> bool {
    projection_type == Some("EQUIRECTANGULAR")
        || original_file_name.to_lowercase().ends_with(".insp")
}

pub async fn edit_asset(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    dto: &AssetEditsCreateDto,
) -> ApiResult<AssetEditsResponseDto> {
    require_access(ctx, auth, Permission::AssetEditCreate, &[id]).await?;
    let edits: Vec<(String, Value)> = dto
        .edits
        .iter()
        .map(|edit| {
            (
                edit.action.as_str().to_owned(),
                serde_json::to_value(&edit.parameters).unwrap_or(Value::Null),
            )
        })
        .collect();
    let edits = edits.as_slice();
    let asset = repo::get_for_edit(&ctx.db.api, id)
        .await?
        .ok_or_else(not_found)?;
    if asset.asset_type.as_str() != "IMAGE" {
        return Err(ApiError::bad_request("Only images can be edited"));
    }
    if asset.live_photo_video_id.is_some() {
        return Err(ApiError::bad_request(
            "Editing live photos is not supported",
        ));
    }
    if is_panorama(asset.projection_type.as_deref(), &asset.original_file_name) {
        return Err(ApiError::bad_request(
            "Editing panorama images is not supported",
        ));
    }
    let lower_path = asset.original_path.to_lowercase();
    if lower_path.ends_with(".gif") {
        return Err(ApiError::bad_request("Editing GIF images is not supported"));
    }
    if lower_path.ends_with(".svg") {
        return Err(ApiError::bad_request("Editing SVG images is not supported"));
    }
    let dimensions = transform::get_dimensions(
        asset.exif_image_width,
        asset.exif_image_height,
        asset.orientation.as_deref(),
    );
    if dimensions.width == 0.0 || dimensions.height == 0.0 {
        return Err(ApiError::bad_request(
            "Asset dimensions are not available for editing",
        ));
    }
    let parsed: Vec<EditAction> = edits
        .iter()
        .map(|(action, parameters)| EditAction::parse(action, parameters))
        .collect();
    if let Some(EditAction::Crop {
        x,
        y,
        width,
        height,
    }) = parsed
        .iter()
        .find(|edit| matches!(edit, EditAction::Crop { .. }))
    {
        if !matches!(parsed.first(), Some(EditAction::Crop { .. })) {
            return Err(ApiError::bad_request(
                "Crop action must be the first edit action",
            ));
        }
        if x + width > dimensions.width || y + height > dimensions.height {
            return Err(ApiError::bad_request("Crop parameters are out of bounds"));
        }
    }

    let rows = asset_edit::replace_all(&ctx.db.api, id, edits).await?;
    send(ctx, auth, vec![paths::asset(id)]);
    jobs::queue(
        ctx,
        JobItem::AssetEditThumbnailGeneration(EntityJob::new(id)),
    )
    .await?;
    Ok(map_edits(id, rows))
}

pub async fn remove_asset_edits(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<()> {
    require_access(ctx, auth, Permission::AssetEditDelete, &[id]).await?;
    find_or_fail(ctx, id).await?;
    asset_edit::replace_all(&ctx.db.api, id, &[]).await?;
    send(ctx, auth, vec![paths::asset(id)]);
    jobs::queue(
        ctx,
        JobItem::AssetEditThumbnailGeneration(EntityJob::new(id)),
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_zone_from_offset() {
        assert_eq!(
            extract_time_zone(Some("2023-11-19T18:11:00.000-07:00")).as_deref(),
            Some("UTC-7")
        );
        assert_eq!(
            extract_time_zone(Some("2023-11-19T18:11:00+05:30")).as_deref(),
            Some("UTC+5:30")
        );
        assert_eq!(
            extract_time_zone(Some("2023-11-19T18:11:00Z")).as_deref(),
            Some("UTC")
        );
        assert_eq!(
            extract_time_zone(Some("2023-11-19T18:11:00+00:00")).as_deref(),
            Some("UTC")
        );
        assert_eq!(extract_time_zone(Some("2023-11-19T18:11:00")), None);
        assert_eq!(extract_time_zone(Some("2023-11-19")), None);
        assert_eq!(extract_time_zone(None), None);
    }

    #[test]
    fn normalizes_integral_floats() {
        let value: Value =
            serde_json::from_str(r#"{"a":1.0,"b":[2.5,3.0],"c":"x"}"#).expect("valid test fixture");
        assert_eq!(
            serde_json::to_string(&normalize_js_value(value)).expect("valid test fixture"),
            r#"{"a":1,"b":[2.5,3],"c":"x"}"#
        );
    }

    #[test]
    fn f32_shortest_repr() {
        assert_eq!(f32_to_js(0.1), 0.1);
    }

    #[test]
    fn panorama_detection() {
        assert!(is_panorama(Some("EQUIRECTANGULAR"), "a.jpg"));
        assert!(is_panorama(None, "A.INSP"));
        assert!(!is_panorama(None, "a.jpg"));
    }
}
