use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use immich_core::error::{ApiError, ApiResult};
use immich_db::repos::asset::{self as asset_repo, AssetRow, ExifJson, GetByIdsRelations};
use immich_db::repos::job_follow_up::{self, AssetEditSyncRow};
use immich_openapi::js::JsDate;
use immich_openapi::{
    AssetEditAction, AssetTypeEnum, AssetVisibility, SyncAssetEditV1, SyncAssetExifV1, SyncAssetV2,
};
use serde_json::Value;

use super::item::JobItem;
use super::payload::{EntityJob, JobSource};
use crate::asset::mapper::{MapAssetOptions, map_asset};
use crate::ctx::Ctx;
use crate::websocket::{AssetEditReady, AssetUploadReady, ClientEvent};

const LOG_TARGET: &str = "JobService";

pub async fn on_done(ctx: &Ctx, item: &JobItem) -> ApiResult<()> {
    match item {
        JobItem::SidecarCheck(data) => {
            enqueue(ctx, [JobItem::AssetExtractMetadata(data.clone())]).await?;
        }
        JobItem::SidecarWrite(data) => {
            enqueue(
                ctx,
                [JobItem::AssetExtractMetadata(EntityJob {
                    id: data.id,
                    source: Some(JobSource::SidecarWrite),
                    notify: None,
                    force: None,
                })],
            )
            .await?;
        }
        JobItem::StorageTemplateMigrationSingle(data)
            if matches!(data.source, Some(JobSource::Upload | JobSource::Copy)) =>
        {
            enqueue(ctx, [JobItem::AssetGenerateThumbnails(data.clone())]).await?;
        }
        JobItem::PersonGenerateThumbnail(data) => {
            ctx.ws.client_send(
                [data.owner_id.to_string()],
                ClientEvent::OnPersonThumbnail(data.person_group_id),
            );
        }
        JobItem::AssetEditThumbnailGeneration(data) => {
            on_edit_thumbnail_done(ctx, data).await?;
        }
        JobItem::AssetGenerateThumbnails(data) => {
            on_thumbnails_done(ctx, data).await?;
        }
        JobItem::SmartSearch(data) if data.source == Some(JobSource::Upload) => {
            enqueue(ctx, [JobItem::AssetDetectDuplicates(data.clone())]).await?;
        }
        _ => {}
    }
    Ok(())
}

async fn on_edit_thumbnail_done(ctx: &Ctx, data: &EntityJob) -> ApiResult<()> {
    let asset = asset_repo::get_by_id(&ctx.db.jobs, data.id, &GetByIdsRelations::default()).await?;
    let edits = job_follow_up::get_asset_edits_with_sync_info(&ctx.db.jobs, data.id).await?;
    if let Some(asset) = asset {
        let edit = edits
            .iter()
            .map(map_sync_asset_edit)
            .collect::<ApiResult<Vec<_>>>()?;
        ctx.ws.client_send(
            [asset.asset.owner_id.to_string()],
            ClientEvent::AssetEditReadyV2(Box::new(AssetEditReady {
                asset: map_sync_asset(&asset.asset),
                edit,
            })),
        );
    }
    Ok(())
}

async fn on_thumbnails_done(ctx: &Ctx, data: &EntityJob) -> ApiResult<()> {
    if data.notify != Some(true) && data.source != Some(JobSource::Upload) {
        return Ok(());
    }
    let assets =
        asset_repo::get_by_ids_with_all_relations_but_stacks(&ctx.db.jobs, &[data.id], None)
            .await?;
    let Some(asset) = assets.into_iter().next() else {
        tracing::warn!(target: LOG_TARGET, "Could not find asset {} after generating thumbnails", data.id);
        return Ok(());
    };

    let mut jobs = vec![
        JobItem::SmartSearch(data.clone()),
        JobItem::AssetDetectFaces(data.clone()),
        JobItem::Ocr(data.clone()),
    ];
    if asset.asset.asset_type.as_str() == AssetTypeEnum::Video.as_str() {
        jobs.push(JobItem::AssetEncodeVideo(data.clone()));
    }
    enqueue(ctx, jobs).await?;

    let visibility = asset.asset.visibility.as_str();
    if visibility == AssetVisibility::Timeline.as_str()
        || visibility == AssetVisibility::Archive.as_str()
    {
        let owner = [asset.asset.owner_id.to_string()];
        if let Some(dto) = map_asset(&asset, &MapAssetOptions::default()).to_openapi() {
            ctx.ws
                .client_send(owner.clone(), ClientEvent::OnUploadSuccess(Box::new(dto)));
        }
        if let Some(exif) = asset.exif() {
            ctx.ws.client_send(
                owner,
                ClientEvent::AssetUploadReadyV2(Box::new(AssetUploadReady {
                    asset: map_sync_asset(&asset.asset),
                    exif: map_sync_exif(asset.asset.id, exif),
                })),
            );
        }
    }
    Ok(())
}

async fn enqueue(ctx: &Ctx, items: impl IntoIterator<Item = JobItem>) -> ApiResult<()> {
    super::queue_in(&ctx.db.jobs, items).await?;
    Ok(())
}

fn base64(bytes: &[u8]) -> String {
    STANDARD.encode(bytes)
}

pub fn map_sync_asset(asset: &AssetRow) -> SyncAssetV2 {
    SyncAssetV2 {
        id: asset.id,
        owner_id: asset.owner_id,
        original_file_name: asset.original_file_name.clone(),
        thumbhash: asset.thumbhash.as_deref().map(base64),
        checksum: base64(&asset.checksum),
        file_created_at: Some(JsDate::from_utc(asset.file_created_at)),
        file_modified_at: Some(JsDate::from_utc(asset.file_modified_at)),
        created_at: Some(JsDate::from_utc(asset.created_at)),
        local_date_time: Some(JsDate::from_utc(asset.local_date_time)),
        duration: asset.duration.map(i64::from),
        r#type: asset
            .asset_type
            .as_str()
            .parse()
            .unwrap_or(AssetTypeEnum::Other),
        deleted_at: asset.deleted_at.map(JsDate::from_utc),
        is_favorite: asset.is_favorite,
        visibility: asset
            .visibility
            .as_str()
            .parse()
            .unwrap_or(AssetVisibility::Timeline),
        live_photo_video_id: asset.live_photo_video_id.map(|id| id.to_string()),
        stack_id: asset.stack_id.map(|id| id.to_string()),
        library_id: asset.library_id.map(|id| id.to_string()),
        width: asset.width.map(i64::from),
        height: asset.height.map(i64::from),
        is_edited: asset.is_edited,
    }
}

fn js_date(value: Option<&str>) -> Option<JsDate> {
    value.and_then(JsDate::parse)
}

pub fn map_sync_exif(asset_id: uuid::Uuid, exif: &ExifJson) -> SyncAssetExifV1 {
    SyncAssetExifV1 {
        asset_id: exif.asset_id.unwrap_or(asset_id),
        description: exif.description.clone(),
        exif_image_width: exif.exif_image_width,
        exif_image_height: exif.exif_image_height,
        file_size_in_byte: exif.file_size_in_byte,
        orientation: exif.orientation.clone(),
        date_time_original: js_date(exif.date_time_original.as_deref()),
        modify_date: js_date(exif.modify_date.as_deref()),
        time_zone: exif.time_zone.clone(),
        latitude: exif.latitude,
        longitude: exif.longitude,
        projection_type: exif.projection_type.clone(),
        city: exif.city.clone(),
        state: exif.state.clone(),
        country: exif.country.clone(),
        make: exif.make.clone(),
        model: exif.model.clone(),
        lens_model: exif.lens_model.clone(),
        f_number: exif.f_number,
        focal_length: exif.focal_length,
        iso: exif.iso,
        exposure_time: exif.exposure_time.clone(),
        profile_description: exif.profile_description.clone(),
        rating: exif.rating,
        fps: exif.fps,
    }
}

pub fn map_sync_asset_edit(row: &AssetEditSyncRow) -> ApiResult<SyncAssetEditV1> {
    let action: AssetEditAction = row
        .action
        .parse()
        .map_err(|error| ApiError::internal(anyhow::anyhow!("{error}")))?;
    let parameters = match &row.parameters.0 {
        Value::Object(map) => map.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
        _ => indexmap::IndexMap::new(),
    };
    Ok(SyncAssetEditV1 {
        id: row.id,
        asset_id: row.asset_id,
        sequence: i64::from(row.sequence),
        action,
        parameters,
    })
}
