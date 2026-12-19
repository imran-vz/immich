use std::collections::HashMap;
use std::sync::Arc;
use std::time::UNIX_EPOCH;

use chrono::Utc;
use futures::StreamExt;
use futures::future::BoxFuture;
use immich_core::error::{ApiError, ApiResult};
use immich_core::mime_types;
use immich_db::repos::asset as asset_repo;
use immich_db::repos::metadata::{
    self as repo, AudioInsert, ExifFaceInsert, ExifInsert, KeyframeInsert, MetadataAssetRow,
    MotionAssetInsert, VideoInsert,
};
use immich_db::repos::tag as tag_repo;
use immich_openapi::WorkflowTrigger;
use serde::Deserialize;
use uuid::Uuid;

use super::exiftool::{self, ExifTool};
use super::extract::{self, ExtractInput, Extracted, FileStats, Geo, MotionSource, VideoTags};
use super::geo_tz;
use super::probe;
use super::vendored::read_task::{GeoTz, Tags};
use crate::asset::mapper::{MapAssetOptions, map_asset};
use crate::ctx::Ctx;
use crate::jobs::{
    self, BaseJob, EntityJob, JobItem, JobSource, JobStatus, PersonJob, WorkflowAssetTriggerJob,
};
use crate::storage::StorageCore;
use crate::system_config::{self, SystemConfig};
use crate::websocket::ClientEvent;

const LOG_TARGET: &str = "MetadataService";
const REPOSITORY_LOG_TARGET: &str = "MetadataRepository";
const PAGINATION_SIZE: usize = 1000;
const ASSET_CHECKSUM_CONSTRAINT: &str = "UQ_assets_owner_checksum";

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetFileJson {
    pub path: String,
    #[serde(rename = "type")]
    pub file_type: String,
    #[serde(default)]
    pub is_edited: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FaceJson {
    id: Uuid,
    source_type: String,
}

pub fn sidecar_file(files: &serde_json::Value) -> Option<AssetFileJson> {
    let files: Vec<AssetFileJson> = serde_json::from_value(files.clone()).unwrap_or_default();
    files
        .into_iter()
        .find(|file| file.file_type == "sidecar" && !file.is_edited)
}

pub fn exiftool() -> &'static ExifTool {
    exiftool::instance()
}

pub fn configure(config: &SystemConfig) {
    exiftool().set_max_procs(config.i64("job.metadataExtraction.concurrency"));
}

struct GeoTzLookup(Option<Arc<geo_tz::GeoTzData>>);

impl GeoTz for GeoTzLookup {
    fn find(&self, latitude: f64, longitude: f64) -> Result<Option<String>, String> {
        match &self.0 {
            Some(data) => Ok(data.find(latitude, longitude)?.into_iter().next()),
            None => Ok(None),
        }
    }
}

fn geo_tz_lookup(ctx: &Ctx) -> GeoTzLookup {
    let folder = geo_tz::data_folder(&ctx.env.resource_paths.geodata.cities500);
    GeoTzLookup(geo_tz::init(&folder))
}

pub async fn read_tags(ctx: &Ctx, path: &str) -> Tags {
    let geo = geo_tz_lookup(ctx);
    match exiftool()
        .read_tags(path, mime_types::is_video(path), &geo)
        .await
    {
        Ok(tags) => tags,
        Err(error) => {
            tracing::warn!(target: REPOSITORY_LOG_TARGET, "Error reading exif data ({path}): {error}");
            Tags::new()
        }
    }
}

pub async fn extract_binary_tag(path: &str, tag_name: &str) -> ApiResult<Vec<u8>> {
    exiftool()
        .extract_binary_tag(path, tag_name)
        .await
        .map_err(|error| ApiError::internal(anyhow::anyhow!(error)))
}

async fn file_stats(path: &str) -> ApiResult<FileStats> {
    let metadata = tokio::fs::metadata(path).await?;
    let to_ms = |time: std::io::Result<std::time::SystemTime>| {
        time.ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map_or(0.0, |duration| duration.as_secs_f64() * 1000.0)
    };
    Ok(FileStats {
        size: metadata.len() as f64,
        mtime_ms: to_ms(metadata.modified()),
        birthtime_ms: to_ms(metadata.created()),
    })
}

async fn image_dimensions(path: &str) -> Option<(f64, f64)> {
    let path = path.to_owned();
    tokio::task::spawn_blocking(move || native_core::io::Source::File(&path).dimensions().ok())
        .await
        .ok()
        .flatten()
        .map(|dimensions| (f64::from(dimensions.width), f64::from(dimensions.height)))
}

struct ExifResult {
    tags: Tags,
    video: Option<VideoTags>,
}

async fn video_tags(path: &str) -> ApiResult<VideoTags> {
    let info = probe::probe(path)
        .await
        .map_err(|error| ApiError::internal(anyhow::anyhow!(error)))?;
    let packets = match info.video_streams.first() {
        Some(video)
            if video
                .time_base
                .is_some_and(|time_base| time_base != 0.0 && !time_base.is_nan()) =>
        {
            probe::probe_packets(path, video.index)
                .await
                .map_err(|error| ApiError::internal(anyhow::anyhow!(error)))?
        }
        _ => None,
    };
    Ok(extract::video_tags(info, packets))
}

async fn get_exif_tags(ctx: &Ctx, asset: &MetadataAssetRow) -> ApiResult<ExifResult> {
    let sidecar = sidecar_file(&asset.files.0);
    let should_probe = extract::should_probe(asset.asset_type == "VIDEO", &asset.original_path);
    let media = read_tags(ctx, &asset.original_path);
    let sidecar_tags = async {
        match &sidecar {
            Some(file) => Some(read_tags(ctx, &file.path).await),
            None => None,
        }
    };
    let video = async {
        if should_probe {
            video_tags(&asset.original_path).await.map(Some)
        } else {
            Ok(None)
        }
    };
    let (media, sidecar_tags, video) = tokio::join!(media, sidecar_tags, video);
    let video = video?;
    let tags = extract::merge_tags(
        &asset.original_path,
        media,
        sidecar_tags,
        video.as_ref().map(|video| &video.tags),
    );
    Ok(ExifResult { tags, video })
}

fn audio_insert(video: &VideoTags) -> Option<AudioInsert> {
    let audio = video.audio.as_ref()?;
    let codec_name = audio.codec_name.clone().filter(|name| !name.is_empty())?;
    Some(AudioInsert {
        bitrate: audio.bitrate,
        index: audio.index,
        profile: audio.profile,
        codec_name,
    })
}

fn video_insert(video: &VideoTags) -> Option<VideoInsert> {
    let format = &video.format;
    let stream = video.video.as_ref()?;
    let format_name = format.format_name.clone().filter(|name| !name.is_empty())?;
    let format_long_name = format
        .format_long_name
        .clone()
        .filter(|name| !name.is_empty())?;
    let codec_name = stream.codec_name.clone().filter(|name| !name.is_empty())?;
    let time_base = stream
        .time_base
        .filter(|value| *value != 0.0 && !value.is_nan())?;
    let time_base_num = stream
        .time_base_num
        .filter(|value| *value != 0.0 && !value.is_nan())?;
    Some(VideoInsert {
        bitrate: stream.bitrate,
        frame_count: stream.frame_count,
        time_base,
        time_base_num,
        index: stream.index,
        profile: stream.profile,
        level: stream.level,
        color_primaries: stream.color_primaries,
        color_transfer: stream.color_transfer,
        color_matrix: stream.color_matrix,
        dv_profile: stream.dv_profile,
        dv_level: stream.dv_level,
        dv_bl_signal_compatibility_id: stream.dv_bl_signal_compatibility_id,
        codec_name,
        format_name,
        format_long_name,
        is_fragmented: format.is_fragmented,
        pixel_format: stream.pixel_format.clone(),
    })
}

fn keyframe_insert(video: &VideoTags) -> Option<KeyframeInsert> {
    let packets = video.packets.as_ref()?;
    if packets.keyframe_pts.is_empty() {
        return None;
    }
    let ints = |values: &[f64]| values.iter().map(|value| *value as i64).collect::<Vec<_>>();
    Some(KeyframeInsert {
        total_duration: packets.total_duration,
        packet_count: i64::try_from(packets.packet_count).unwrap_or(i64::MAX),
        output_frames: packets.output_frames,
        pts: ints(&packets.keyframe_pts),
        acc_duration: ints(&packets.keyframe_acc_duration),
        own_duration: ints(&packets.keyframe_own_duration),
    })
}

fn exif_insert(asset_id: Uuid, extracted: &Extracted) -> ExifInsert {
    let exif = extracted.exif.clone();
    ExifInsert {
        asset_id,
        date_time_original: exif.date_time_original,
        modify_date: exif.modify_date,
        time_zone: exif.time_zone,
        latitude: exif.latitude,
        longitude: exif.longitude,
        country: exif.country,
        state: exif.state,
        city: exif.city,
        file_size_in_byte: exif.file_size_in_byte,
        exif_image_height: exif.exif_image_height,
        exif_image_width: exif.exif_image_width,
        orientation: exif.orientation,
        projection_type: exif.projection_type,
        bits_per_sample: exif.bits_per_sample,
        colorspace: exif.colorspace,
        make: exif.make,
        model: exif.model,
        fps: exif.fps,
        iso: exif.iso,
        exposure_time: exif.exposure_time,
        lens_model: exif.lens_model,
        f_number: exif.f_number,
        focal_length: exif.focal_length,
        description: exif.description,
        profile_description: exif.profile_description,
        rating: exif.rating,
        live_photo_cid: exif.live_photo_cid,
        auto_stack_id: exif.auto_stack_id,
        tags: exif.tags,
    }
}

async fn apply_tag_list(ctx: &Ctx, asset_id: Uuid, owner_id: Uuid) -> ApiResult<()> {
    let tags = repo::get_exif_tags(&ctx.db.jobs, asset_id).await?;
    let results = crate::tag::upsert_tags(&ctx.db.jobs, owner_id, &tags).await?;
    let ids: Vec<Uuid> = results.iter().map(|tag| tag.id).collect();
    tag_repo::replace_asset_tags(&ctx.db.jobs, asset_id, &ids).await?;
    Ok(())
}

pub fn handle_metadata_extraction_boxed(
    ctx: Ctx,
    data: EntityJob,
) -> BoxFuture<'static, ApiResult<()>> {
    Box::pin(async move { handle_metadata_extraction(&ctx, &data).await })
}

pub async fn handle_metadata_extraction(ctx: &Ctx, data: &EntityJob) -> ApiResult<()> {
    let config = system_config::get_config(ctx, true).await?;
    configure(&config);
    let Some(asset) = repo::get_for_metadata_extraction(&ctx.db.jobs, data.id).await? else {
        return Ok(());
    };

    let is_raw = asset.asset_type == "IMAGE" && mime_types::is_raw(&asset.original_path);
    let dimensions = async {
        if is_raw {
            image_dimensions(&asset.original_path).await
        } else {
            None
        }
    };
    let (exif_result, stats, dimensions) = tokio::join!(
        get_exif_tags(ctx, &asset),
        file_stats(&asset.original_path),
        dimensions
    );
    let exif_result = exif_result?;
    let stats = stats?;
    let tags = exif_result.tags;

    let geo = match extract::has_geo(&tags) {
        Some((latitude, longitude)) if config.bool("reverseGeocoding.enabled") => {
            let result = crate::map::reverse_geocode_point(ctx, latitude, longitude).await?;
            Some(Geo {
                country: result.country,
                state: result.state,
                city: result.city,
            })
        }
        _ => None,
    };

    let input = ExtractInput {
        file_created_at: asset.file_created_at,
        is_edited: asset.is_edited,
        width: asset.width,
        height: asset.height,
        stats,
        dimensions,
        video: exif_result
            .video
            .as_ref()
            .and_then(|video| video.video.as_ref()),
    };
    let extracted = extract::build(&input, &tags, geo)
        .map_err(|error| ApiError::internal(anyhow::anyhow!(error)))?;
    let exif = exif_insert(asset.id, &extracted);
    let audio = exif_result.video.as_ref().and_then(audio_insert);
    let video = exif_result.video.as_ref().and_then(video_insert);
    let keyframes = exif_result.video.as_ref().and_then(keyframe_insert);

    let update = repo::AssetMetadataUpdate {
        duration: extracted.asset.duration,
        local_date_time: extracted.asset.local_date_time,
        file_created_at: extracted.asset.file_created_at,
        file_modified_at: extracted.asset.file_modified_at,
        width: extracted.asset.width,
        height: extracted.asset.height,
    };
    let update_task = async {
        repo::update_asset_metadata(&ctx.db.jobs, asset.id, &update).await?;
        Ok::<(), ApiError>(())
    };
    let exif_task = async {
        repo::upsert_exif(
            &ctx.db.jobs,
            &exif,
            audio.as_ref(),
            video.as_ref(),
            keyframes.as_ref(),
        )
        .await?;
        apply_tag_list(ctx, asset.id, asset.owner_id).await
    };
    let motion_task = async {
        if extract::is_motion_photo(asset.asset_type == "IMAGE", &tags) {
            apply_motion_photos(ctx, &asset, &tags, &extracted, &stats).await;
        }
        Ok::<(), ApiError>(())
    };
    let faces_task = async {
        if config.bool("metadata.faces.import")
            && let Some(region_info) = extract::tagged_faces(&tags)
        {
            apply_tagged_faces(ctx, &asset, region_info, &tags).await?;
        }
        Ok::<(), ApiError>(())
    };
    let (update_result, exif_result, motion_result, faces_result) =
        tokio::join!(update_task, exif_task, motion_task, faces_task);
    update_result?;
    exif_result?;
    motion_result?;
    faces_result?;

    if let Some(live_photo_cid) = &extracted.exif.live_photo_cid
        && !live_photo_cid.is_empty()
    {
        link_live_photos(ctx, &asset, live_photo_cid).await?;
    }

    repo::upsert_metadata_extracted_at(&ctx.db.jobs, asset.id, Utc::now()).await?;
    on_metadata_extracted(ctx, asset.id, asset.owner_id, data.source).await
}

async fn on_metadata_extracted(
    ctx: &Ctx,
    asset_id: Uuid,
    owner_id: Uuid,
    source: Option<JobSource>,
) -> ApiResult<()> {
    jobs::queue(
        ctx,
        JobItem::StorageTemplateMigrationSingle(EntityJob {
            id: asset_id,
            source,
            notify: None,
            force: None,
        }),
    )
    .await?;

    if source == Some(JobSource::SidecarWrite) {
        let assets = asset_repo::get_by_ids_with_all_relations_but_stacks(
            &ctx.db.jobs,
            &[asset_id],
            Some(owner_id),
        )
        .await?;
        if let Some(asset) = assets.first() {
            let options = MapAssetOptions {
                viewer_id: Some(owner_id),
                ..MapAssetOptions::default()
            };
            if let Some(dto) = map_asset(asset, &options).to_openapi() {
                ctx.ws.client_send(
                    [owner_id.to_string()],
                    ClientEvent::OnAssetUpdate(Box::new(dto)),
                );
            }
        }
        return Ok(());
    }

    let trigger = WorkflowTrigger::AssetMetadataExtraction;
    let workflows = repo::search_workflow_ids(&ctx.db.jobs, owner_id, trigger.as_str()).await?;
    jobs::queue_all(
        ctx,
        workflows.into_iter().map(|workflow_id| {
            JobItem::WorkflowAssetTrigger(WorkflowAssetTriggerJob {
                workflow_id,
                asset_id,
                trigger,
            })
        }),
    )
    .await
}

async fn link_live_photos(
    ctx: &Ctx,
    asset: &MetadataAssetRow,
    live_photo_cid: &str,
) -> ApiResult<()> {
    let other_type = if asset.asset_type == "VIDEO" {
        "IMAGE"
    } else {
        "VIDEO"
    };
    let Some(matched) = repo::find_live_photo_match(
        &ctx.db.jobs,
        live_photo_cid,
        asset.owner_id,
        asset.library_id,
        asset.id,
        other_type,
    )
    .await?
    else {
        return Ok(());
    };
    let (photo_id, motion_id, motion_owner) = if asset.asset_type == "IMAGE" {
        (asset.id, matched.id, matched.owner_id)
    } else {
        (matched.id, asset.id, asset.owner_id)
    };
    let motion_ids = [motion_id];
    let (link, hide, albums) = tokio::join!(
        repo::set_live_photo_video_id(&ctx.db.jobs, photo_id, motion_id),
        repo::hide_asset(&ctx.db.jobs, motion_id),
        asset_repo::remove_assets_from_all_albums(&ctx.db.jobs, &motion_ids),
    );
    link?;
    hide?;
    albums?;
    ctx.ws.client_send(
        [motion_owner.to_string()],
        ClientEvent::OnAssetHidden(motion_id),
    );
    Ok(())
}

fn sha1(data: &[u8]) -> Vec<u8> {
    ring::digest::digest(&ring::digest::SHA1_FOR_LEGACY_USE_ONLY, data)
        .as_ref()
        .to_vec()
}

async fn read_range(path: &str, position: f64, length: f64) -> std::io::Result<Vec<u8>> {
    use tokio::io::{AsyncReadExt, AsyncSeekExt};
    let mut file = tokio::fs::File::open(path).await?;
    file.seek(std::io::SeekFrom::Start(position as u64)).await?;
    let length = length as usize;
    let mut buffer = vec![0u8; length];
    let mut read = 0;
    while read < length {
        let count = file.read(&mut buffer[read..]).await?;
        if count == 0 {
            break;
        }
        read += count;
    }
    Ok(buffer)
}

fn is_checksum_constraint(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .and_then(|error| error.constraint())
        .is_some_and(|constraint| constraint == ASSET_CHECKSUM_CONSTRAINT)
}

async fn apply_motion_photos(
    ctx: &Ctx,
    asset: &MetadataAssetRow,
    tags: &Tags,
    extracted: &Extracted,
    stats: &FileStats,
) {
    let Some(source) = extract::motion_source(tags, stats.size) else {
        return;
    };
    tracing::debug!(
        target: LOG_TARGET,
        "Starting motion photo video extraction for asset {}: {}",
        asset.id,
        asset.original_path
    );
    if let Err(error) = extract_motion_photo(ctx, asset, source, extracted).await {
        tracing::error!(
            target: LOG_TARGET,
            "Failed to extract motion video for {}: {}: {error}",
            asset.id,
            asset.original_path
        );
    }
}

async fn extract_motion_photo(
    ctx: &Ctx,
    asset: &MetadataAssetRow,
    source: MotionSource,
    extracted: &Extracted,
) -> ApiResult<()> {
    let video = match source {
        MotionSource::BinaryTag(tag_name) => {
            extract_binary_tag(&asset.original_path, tag_name).await?
        }
        MotionSource::Range { position, length } => {
            read_range(&asset.original_path, position, length).await?
        }
        MotionSource::OutsideFile => {
            tracing::warn!(
                target: LOG_TARGET,
                "Skipping motion photo video extraction for asset {}: video range is outside the file",
                asset.id
            );
            return Ok(());
        }
    };
    let checksum = sha1(&video);
    let storage = StorageCore::from_ctx(ctx);

    let mut motion =
        repo::get_by_checksum(&ctx.db.jobs, asset.owner_id, asset.library_id, &checksum).await?;
    let mut is_new = false;
    if motion.is_none() {
        let motion_id = Uuid::new_v4();
        let insert = MotionAssetInsert {
            id: motion_id,
            library_id: asset.library_id,
            file_created_at: extracted.dates.date_time_original,
            file_modified_at: extracted.asset.file_modified_at,
            local_date_time: extracted.dates.local_date_time,
            checksum: checksum.clone(),
            owner_id: asset.owner_id,
            original_path: storage.get_android_motion_path(asset.owner_id, motion_id),
            original_file_name: format!("{}.mp4", extract::file_stem(&asset.original_file_name)),
        };
        match repo::create_motion_asset(&ctx.db.jobs, &insert).await {
            Ok(created) => {
                is_new = true;
                if !asset.is_external {
                    repo::update_usage(
                        &ctx.db.jobs,
                        asset.owner_id,
                        i64::try_from(video.len()).unwrap_or(i64::MAX),
                    )
                    .await?;
                }
                motion = Some(created);
            }
            Err(error) if is_checksum_constraint(&error) => {
                motion = repo::get_by_checksum(
                    &ctx.db.jobs,
                    asset.owner_id,
                    asset.library_id,
                    &checksum,
                )
                .await?;
                if motion.is_none() {
                    tracing::warn!(
                        target: LOG_TARGET,
                        "Unable to find existing motion video asset for {}: {}",
                        asset.id,
                        asset.original_path
                    );
                    return Ok(());
                }
            }
            Err(error) => return Err(error.into()),
        }
    }
    let Some(motion) = motion else {
        return Ok(());
    };
    if !is_new {
        tracing::debug!(
            target: LOG_TARGET,
            "Motion asset with checksum {} already exists for asset {}: {}",
            base64::Engine::encode(&base64::engine::general_purpose::STANDARD, &checksum),
            asset.id,
            asset.original_path
        );
    }

    if motion.visibility == "timeline" {
        repo::hide_asset(&ctx.db.jobs, motion.id).await?;
        tracing::info!(target: LOG_TARGET, "Hid unlinked motion photo video asset ({})", motion.id);
    }

    if asset.live_photo_video_id != Some(motion.id) {
        repo::set_live_photo_video_id(&ctx.db.jobs, asset.id, motion.id).await?;
        if let Some(old_id) = asset.live_photo_video_id {
            let old_path = repo::get_original_path(&ctx.db.jobs, old_id).await?;
            let delete_on_disk = old_path.is_some_and(|path| storage.is_android_motion_path(&path));
            jobs::queue(
                ctx,
                JobItem::AssetDelete(jobs::AssetDeleteJob {
                    id: old_id,
                    delete_on_disk,
                    ..jobs::AssetDeleteJob::default()
                }),
            )
            .await?;
            tracing::info!(target: LOG_TARGET, "Removed old motion photo video asset ({old_id})");
        }
    }

    if !tokio::fs::try_exists(&motion.original_path)
        .await
        .unwrap_or(false)
    {
        storage.ensure_folders(&motion.original_path)?;
        tokio::fs::write(&motion.original_path, &video).await?;
        tracing::info!(target: LOG_TARGET, "Wrote motion photo video to {}", motion.original_path);
        handle_metadata_extraction_boxed(ctx.clone(), EntityJob::new(motion.id)).await?;
        jobs::queue(ctx, JobItem::AssetEncodeVideo(EntityJob::new(motion.id))).await?;
    }

    tracing::debug!(
        target: LOG_TARGET,
        "Finished motion photo video extraction for asset {}: {}",
        asset.id,
        asset.original_path
    );
    Ok(())
}

async fn apply_tagged_faces(
    ctx: &Ctx,
    asset: &MetadataAssetRow,
    region_info: extract::RegionInfo,
    tags: &Tags,
) -> ApiResult<()> {
    let existing = repo::get_distinct_person_names(&ctx.db.jobs, asset.owner_id).await?;
    let existing: HashMap<String, Uuid> = existing
        .into_iter()
        .map(|row| (row.name.to_lowercase(), row.person_group_id))
        .collect();
    let adjusted = extract::orient_region_info(region_info, tags.get("Orientation"));

    let mut faces_to_add: Vec<ExifFaceInsert> = Vec::new();
    let mut missing_names: Vec<String> = Vec::new();
    let mut missing_groups: Vec<Uuid> = Vec::new();
    let mut missing_face_ids: Vec<Uuid> = Vec::new();
    for face in extract::face_boxes(&adjusted) {
        let lowered = face.name.to_lowercase();
        let known = existing.get(&lowered).copied();
        let person_group_id = known.unwrap_or_else(Uuid::new_v4);
        let insert = ExifFaceInsert {
            id: Uuid::new_v4(),
            person_group_id,
            image_width: face.image_width,
            image_height: face.image_height,
            x1: face.x1,
            y1: face.y1,
            x2: face.x2,
            y2: face.y2,
        };
        let face_id = insert.id;
        faces_to_add.push(insert);
        if known.is_some() {
            continue;
        }
        missing_names.push(face.name);
        missing_groups.push(person_group_id);
        missing_face_ids.push(face_id);
    }

    if !missing_names.is_empty() {
        tracing::debug!(
            target: LOG_TARGET,
            "Creating missing persons: {}",
            missing_names
                .iter()
                .zip(&missing_groups)
                .map(|(name, group)| format!("{name}/{group}"))
                .collect::<Vec<_>>()
                .join(",")
        );
        repo::create_person_groups(&ctx.db.jobs, &missing_groups, asset.cluster_group_id).await?;
        repo::create_persons(
            &ctx.db.jobs,
            asset.owner_id,
            &missing_names,
            &missing_groups,
        )
        .await?;
        jobs::queue_all(
            ctx,
            missing_groups.iter().map(|person_group_id| {
                JobItem::PersonGenerateThumbnail(PersonJob {
                    owner_id: asset.owner_id,
                    person_group_id: *person_group_id,
                })
            }),
        )
        .await?;
    }

    let faces: Vec<FaceJson> = serde_json::from_value(asset.faces.0.clone()).unwrap_or_default();
    let faces_to_remove: Vec<Uuid> = faces
        .into_iter()
        .filter(|face| face.source_type == "exif")
        .map(|face| face.id)
        .collect();
    if !faces_to_remove.is_empty() {
        tracing::debug!(
            target: LOG_TARGET,
            "Removing {} faces for asset {}: {}",
            faces_to_remove.len(),
            asset.id,
            asset.original_path
        );
    }
    if !faces_to_add.is_empty() {
        tracing::debug!(
            target: LOG_TARGET,
            "Creating {} faces from metadata for asset {}: {}",
            faces_to_add.len(),
            asset.id,
            asset.original_path
        );
    }
    if !faces_to_remove.is_empty() || !faces_to_add.is_empty() {
        repo::refresh_exif_faces(&ctx.db.jobs, asset.id, &faces_to_add, &faces_to_remove).await?;
    }
    if !missing_groups.is_empty() {
        repo::set_person_face_assets(
            &ctx.db.jobs,
            asset.owner_id,
            &missing_groups,
            &missing_face_ids,
        )
        .await?;
    }
    Ok(())
}

pub async fn handle_queue_metadata_extraction(ctx: &Ctx, job: &BaseJob) -> ApiResult<JobStatus> {
    let force = job.force.unwrap_or(false);
    let mut stream = repo::stream_for_metadata_extraction(&ctx.db.jobs, force);
    let mut batch = Vec::with_capacity(PAGINATION_SIZE);
    while let Some(id) = stream.next().await {
        batch.push(JobItem::AssetExtractMetadata(EntityJob::new(id?)));
        if batch.len() >= PAGINATION_SIZE {
            jobs::queue_all(ctx, std::mem::take(&mut batch)).await?;
        }
    }
    if !batch.is_empty() {
        jobs::queue_all(ctx, batch).await?;
    }
    Ok(JobStatus::Success)
}
