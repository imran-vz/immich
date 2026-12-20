use futures::StreamExt;
use immich_core::error::ApiResult;
use immich_db::repos::asset as asset_repo;
use immich_db::repos::metadata as repo;

use super::exiftool::WriteValue;
use super::extract;
use super::service::{exiftool, sidecar_file};
use super::vendored::luxon::{self, DateTime, Zone};
use crate::ctx::Ctx;
use crate::jobs::{self, BaseJob, EntityJob, JobItem, JobStatus};
use crate::storage::StorageCore;

const LOG_TARGET: &str = "MetadataService";
const REPOSITORY_LOG_TARGET: &str = "MetadataRepository";
const PAGINATION_SIZE: usize = 1000;

pub async fn handle_queue_sidecar(ctx: &Ctx, job: &BaseJob) -> ApiResult<JobStatus> {
    let force = job.force.unwrap_or(false);
    let mut stream = repo::stream_for_sidecar(&ctx.db.jobs, force);
    let mut batch = Vec::with_capacity(PAGINATION_SIZE);
    while let Some(id) = stream.next().await {
        batch.push(JobItem::SidecarCheck(EntityJob::new(id?)));
        if batch.len() >= PAGINATION_SIZE {
            jobs::queue_all(ctx, std::mem::take(&mut batch)).await?;
        }
    }
    if !batch.is_empty() {
        jobs::queue_all(ctx, batch).await?;
    }
    Ok(JobStatus::Success)
}

fn is_readable(path: &str) -> bool {
    rustix::fs::access(path, rustix::fs::Access::READ_OK).is_ok()
}

pub async fn handle_sidecar_check(ctx: &Ctx, data: &EntityJob) -> ApiResult<JobStatus> {
    let Some(asset) = repo::get_for_sidecar_check(&ctx.db.jobs, data.id).await? else {
        return Ok(JobStatus::Failed);
    };
    let existing = sidecar_file(&asset.files.0);
    let existing_path = existing
        .as_ref()
        .map(|file| file.path.clone())
        .filter(|path| !path.is_empty());

    let mut sidecar_path: Option<String> = None;
    for candidate in extract::sidecar_candidates(existing_path.as_deref(), &asset.original_path) {
        let readable = {
            let candidate = candidate.clone();
            tokio::task::spawn_blocking(move || is_readable(&candidate))
                .await
                .unwrap_or(false)
        };
        if readable {
            sidecar_path = Some(candidate);
            break;
        }
    }

    let is_changed = sidecar_path != existing_path;
    if existing_path.is_some() || sidecar_path.is_some() {
        tracing::debug!(
            target: LOG_TARGET,
            "Sidecar check found old={}, new={} will {} asset {}: {}",
            existing_path.as_deref().unwrap_or("undefined"),
            sidecar_path.as_deref().unwrap_or("null"),
            if is_changed { "update" } else { "do nothing for" },
            asset.id,
            asset.original_path
        );
    } else {
        tracing::trace!(target: LOG_TARGET, "No sidecars found for asset {}: {}", asset.id, asset.original_path);
    }

    if !is_changed {
        return Ok(JobStatus::Skipped);
    }

    match sidecar_path {
        None => asset_repo::delete_file(&ctx.db.jobs, asset.id, "sidecar", None).await?,
        Some(path) => {
            asset_repo::upsert_file(&ctx.db.jobs, asset.id, "sidecar", &path, false).await?
        }
    }
    Ok(JobStatus::Success)
}

pub fn merge_time_zone(
    date_time_original: chrono::DateTime<chrono::Utc>,
    time_zone: Option<&str>,
) -> Option<String> {
    let zone = match time_zone {
        Some(zone) => luxon::normalize_zone_str(zone)?,
        None => Zone::system(),
    };
    Some(DateTime::from_ts(date_time_original.timestamp_millis(), zone).to_iso())
}

pub fn sidecar_write_tags(
    row: &repo::SidecarWriteRow,
    locked: &[String],
) -> Vec<(String, WriteValue)> {
    let has = |name: &str| locked.iter().any(|property| property == name);
    let mut tags: Vec<(String, WriteValue)> = Vec::new();
    if has("description") {
        tags.push((
            "Description^".to_owned(),
            WriteValue::String(row.description.clone()),
        ));
        tags.push((
            "ImageDescription^".to_owned(),
            WriteValue::String(row.description.clone()),
        ));
    }
    if has("dateTimeOriginal") {
        let time_zone = if has("timeZone") {
            row.time_zone.as_deref()
        } else {
            None
        };
        let value = row
            .date_time_original
            .and_then(|date| merge_time_zone(date, time_zone))
            .map_or(WriteValue::Null, WriteValue::String);
        let undefined = row.date_time_original.is_none();
        if !undefined {
            tags.push(("DateTimeOriginal^".to_owned(), value));
        }
    }
    if has("latitude") {
        tags.push((
            "GPSLatitude^".to_owned(),
            row.latitude.map_or(WriteValue::Null, WriteValue::Number),
        ));
    }
    if has("longitude") {
        tags.push((
            "GPSLongitude^".to_owned(),
            row.longitude.map_or(WriteValue::Null, WriteValue::Number),
        ));
    }
    if has("rating") {
        tags.push((
            "Rating^".to_owned(),
            WriteValue::Number(f64::from(row.rating.unwrap_or(0))),
        ));
    }
    if has("tags") {
        tags.push((
            "TagsList^".to_owned(),
            row.tags.clone().map_or(WriteValue::Null, WriteValue::List),
        ));
    }
    tags
}

pub async fn handle_sidecar_write(ctx: &Ctx, data: &EntityJob) -> ApiResult<JobStatus> {
    let Some(asset) = repo::get_for_sidecar_write(&ctx.db.jobs, data.id).await? else {
        return Ok(JobStatus::Failed);
    };
    let locked = repo::get_locked_properties(&ctx.db.jobs, data.id).await?;
    let existing = sidecar_file(&asset.files.0);
    let sidecar_path = existing
        .as_ref()
        .map(|file| file.path.clone())
        .filter(|path| !path.is_empty())
        .unwrap_or_else(|| format!("{}.xmp", asset.original_path));

    let tags = sidecar_write_tags(&asset, &locked);
    if tags.is_empty() {
        return Ok(JobStatus::Skipped);
    }

    StorageCore::from_ctx(ctx).guard_write()?;
    if let Err(error) = exiftool().write_tags(&sidecar_path, &tags).await {
        tracing::warn!(target: REPOSITORY_LOG_TARGET, "Error writing exif data ({sidecar_path}): {error}");
    }

    let has_files = asset
        .files
        .0
        .as_array()
        .is_some_and(|files| !files.is_empty());
    if !has_files {
        asset_repo::upsert_file(&ctx.db.jobs, asset.id, "sidecar", &sidecar_path, false).await?;
    }

    asset_repo::unlock_properties(&ctx.db.jobs, asset.id, &locked).await?;
    Ok(JobStatus::Success)
}
