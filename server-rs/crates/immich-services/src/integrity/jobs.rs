use std::collections::HashSet;
use std::time::Instant;

use chrono::{DateTime, SecondsFormat, Utc};
use futures::StreamExt;
use futures::stream::BoxStream;
use immich_core::crypto::{CryptoError, hash_file};
use immich_core::enums::SystemMetadataKey;
use immich_core::error::{ApiError, ApiResult};
use immich_core::mime_types;
use immich_db::repos::asset as asset_repo;
use immich_db::repos::integrity::{
    self as repo, IntegrityReportInsert, ReportProperty, ReportWithChecksumRow,
};
use immich_db::repos::system_metadata as metadata_repo;
use immich_openapi::{IntegrityReport, StorageFolder};
use serde_json::{Value, json};
use unicode_normalization::UnicodeNormalization;
use uuid::Uuid;

use super::{LOG_TARGET, trash_update, unlink};
use crate::ctx::Ctx;
use crate::jobs::{
    IntegrityDeleteReportTypeJob, IntegrityDeleteReportsJob, IntegrityFileType, IntegrityJob,
    IntegrityMissingFileItem, IntegrityMissingFilesJob, IntegrityPathWithChecksum,
    IntegrityPathWithChecksumJob, IntegrityPathWithReport, IntegrityPathWithReportJob,
    IntegrityReportRef, IntegrityUntrackedFilesJob, JobItem, JobResult, JobStatus,
};
use crate::library::walk::{WalkOptions, walk_ordered};
use crate::storage::StorageCore;
use crate::system_config::get_config;

pub const JOBS_LIBRARY_PAGINATION_SIZE: usize = 10_000;

fn unexpected(item: &JobItem) -> JobResult {
    Err(ApiError::internal(anyhow::anyhow!(
        "Unexpected job payload for {}",
        item.name().as_str()
    )))
}

pub async fn handle_untracked_files_queue_all(ctx: Ctx, item: JobItem) -> JobResult {
    match &item {
        JobItem::IntegrityUntrackedFilesQueueAll(job) => untracked_files_queue_all(&ctx, job).await,
        _ => unexpected(&item),
    }
}

pub async fn handle_untracked_files(ctx: Ctx, item: JobItem) -> JobResult {
    match &item {
        JobItem::IntegrityUntrackedFiles(job) => untracked_files(&ctx, job).await,
        _ => unexpected(&item),
    }
}

pub async fn handle_untracked_refresh(ctx: Ctx, item: JobItem) -> JobResult {
    match &item {
        JobItem::IntegrityUntrackedRefresh(job) => untracked_refresh(&ctx, job).await,
        _ => unexpected(&item),
    }
}

pub async fn handle_missing_files_queue_all(ctx: Ctx, item: JobItem) -> JobResult {
    match &item {
        JobItem::IntegrityMissingFilesQueueAll(job) => missing_files_queue_all(&ctx, job).await,
        _ => unexpected(&item),
    }
}

pub async fn handle_missing_files(ctx: Ctx, item: JobItem) -> JobResult {
    match &item {
        JobItem::IntegrityMissingFiles(job) => missing_files(&ctx, job).await,
        _ => unexpected(&item),
    }
}

pub async fn handle_missing_refresh(ctx: Ctx, item: JobItem) -> JobResult {
    match &item {
        JobItem::IntegrityMissingFilesRefresh(job) => missing_refresh(&ctx, job).await,
        _ => unexpected(&item),
    }
}

pub async fn handle_checksum_files(ctx: Ctx, item: JobItem) -> JobResult {
    match &item {
        JobItem::IntegrityChecksumFiles(job) => checksum_files(&ctx, job).await,
        _ => unexpected(&item),
    }
}

pub async fn handle_checksum_refresh(ctx: Ctx, item: JobItem) -> JobResult {
    match &item {
        JobItem::IntegrityChecksumFilesRefresh(job) => checksum_refresh(&ctx, job).await,
        _ => unexpected(&item),
    }
}

pub async fn handle_delete_report_type(ctx: Ctx, item: JobItem) -> JobResult {
    match &item {
        JobItem::IntegrityDeleteReportType(job) => delete_report_type(&ctx, job).await,
        _ => unexpected(&item),
    }
}

pub async fn handle_delete_reports(ctx: Ctx, item: JobItem) -> JobResult {
    match &item {
        JobItem::IntegrityDeleteReports(job) => delete_reports(&ctx, job).await,
        _ => unexpected(&item),
    }
}

async fn queue(ctx: &Ctx, item: JobItem) -> ApiResult<()> {
    crate::jobs::queue_in(&ctx.db.jobs, [item]).await?;
    Ok(())
}

async fn next_batch<T>(
    stream: &mut BoxStream<'_, Result<T, sqlx::Error>>,
    size: usize,
) -> ApiResult<Vec<T>> {
    let mut batch = Vec::new();
    while batch.len() < size {
        match stream.next().await {
            Some(row) => batch.push(row?),
            None => break,
        }
    }
    Ok(batch)
}

async fn queue_refresh_all<F>(ctx: &Ctx, report_type: IntegrityReport, to_item: F) -> ApiResult<()>
where
    F: Fn(Vec<ReportWithChecksumRow>) -> JobItem,
{
    let mut reports =
        repo::stream_integrity_reports_with_asset_checksum(&ctx.db.jobs, report_type.as_str());
    let mut total = 0;
    loop {
        let batch = next_batch(&mut reports, JOBS_LIBRARY_PAGINATION_SIZE).await?;
        if batch.is_empty() {
            break;
        }
        let count = batch.len();
        queue(ctx, to_item(batch)).await?;
        total += count;
        tracing::info!(
            target: LOG_TARGET,
            "Queued report check of {count} report(s) ({total} so far)"
        );
    }
    Ok(())
}

fn path_with_report(rows: Vec<ReportWithChecksumRow>) -> Vec<IntegrityPathWithReport> {
    rows.into_iter()
        .map(|row| IntegrityPathWithReport {
            path: row.path,
            report_id: Some(row.report_id),
        })
        .collect()
}

async fn untracked_files_queue_all(ctx: &Ctx, job: &IntegrityJob) -> JobResult {
    tracing::info!(target: LOG_TARGET, "Checking for out of date untracked file reports...");
    queue_refresh_all(ctx, IntegrityReport::UntrackedFile, |rows| {
        JobItem::IntegrityUntrackedRefresh(IntegrityPathWithReportJob {
            items: path_with_report(rows),
        })
    })
    .await?;

    if job.refresh_only.unwrap_or(false) {
        tracing::info!(target: LOG_TARGET, "Refresh complete.");
        return Ok(JobStatus::Success);
    }

    tracing::info!(target: LOG_TARGET, "Scanning for untracked files...");

    let storage = StorageCore::from_ctx(ctx);
    let walks = [
        (
            IntegrityFileType::Asset,
            vec![
                storage.get_base_folder(StorageFolder::EncodedVideo),
                storage.get_base_folder(StorageFolder::Library),
                storage.get_base_folder(StorageFolder::Upload),
            ],
        ),
        (
            IntegrityFileType::AssetFile,
            vec![storage.get_base_folder(StorageFolder::Thumbs)],
        ),
    ];

    let mut total = 0;
    for (kind, roots) in walks {
        let mut walk = walk_ordered(WalkOptions {
            paths: roots,
            include_hidden: false,
            exclusion_patterns: Vec::new(),
            extensions: mime_types::get_supported_file_extensions(),
        })
        .map_err(|error| ApiError::internal(anyhow::anyhow!(error)))?;

        let mut batch: Vec<String> = Vec::new();
        while let Some(walked) = walk.next().await {
            for error in walked.errors {
                tracing::warn!(target: LOG_TARGET, "Unable to walk: {}", error.message);
            }
            for file in walked.files {
                batch.push(file);
                if batch.len() == JOBS_LIBRARY_PAGINATION_SIZE {
                    total +=
                        queue_untracked_batch(ctx, kind, std::mem::take(&mut batch), total).await?;
                }
            }
        }
        if !batch.is_empty() {
            total += queue_untracked_batch(ctx, kind, batch, total).await?;
        }
    }

    Ok(JobStatus::Success)
}

async fn queue_untracked_batch(
    ctx: &Ctx,
    kind: IntegrityFileType,
    paths: Vec<String>,
    total: usize,
) -> ApiResult<usize> {
    let count = paths.len();
    queue(
        ctx,
        JobItem::IntegrityUntrackedFiles(IntegrityUntrackedFilesJob { kind, paths }),
    )
    .await?;
    tracing::info!(
        target: LOG_TARGET,
        "Queued untracked check of {count} file(s) ({} so far)",
        total + count
    );
    Ok(count)
}

fn nfc(path: &str) -> String {
    path.nfc().collect()
}

fn nfd(path: &str) -> String {
    path.nfd().collect()
}

fn unique(items: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut seen = HashSet::new();
    items
        .into_iter()
        .filter(|item| seen.insert(item.clone()))
        .collect()
}

pub fn lookup_paths(paths: &[String]) -> Vec<String> {
    unique(
        paths
            .iter()
            .flat_map(|path| [path.clone(), nfc(path), nfd(path)]),
    )
}

pub fn find_untracked(paths: &[String], tracked: &HashSet<String>) -> Vec<String> {
    unique(paths.iter().cloned())
        .into_iter()
        .filter(|path| !tracked.contains(&nfc(path)))
        .collect()
}

async fn untracked_files(ctx: &Ctx, job: &IntegrityUntrackedFilesJob) -> JobResult {
    let paths = &job.paths;
    tracing::info!(
        target: LOG_TARGET,
        "Processing batch of {} files to check if they are untracked.",
        paths.len()
    );

    let lookup = lookup_paths(paths);
    let mut tracked = HashSet::new();
    match job.kind {
        IntegrityFileType::Asset => {
            for row in repo::get_asset_paths_by_paths(&ctx.db.jobs, &lookup).await? {
                tracked.insert(nfc(&row.original_path));
                if let Some(encoded) = row.encoded_video_path {
                    tracked.insert(nfc(&encoded));
                }
            }
        }
        IntegrityFileType::AssetFile => {
            for path in repo::get_asset_file_paths_by_paths(&ctx.db.jobs, &lookup).await? {
                tracked.insert(nfc(&path));
            }
        }
    }
    for path in repo::get_person_thumbnail_paths_by_paths(&ctx.db.jobs, &lookup).await? {
        tracked.insert(nfc(&path));
    }

    let untracked = find_untracked(paths, &tracked);
    if !untracked.is_empty() {
        let reports: Vec<IntegrityReportInsert> = untracked
            .iter()
            .map(|path| IntegrityReportInsert {
                report_type: IntegrityReport::UntrackedFile.as_str().to_owned(),
                path: path.clone(),
                asset_id: None,
                file_asset_id: None,
            })
            .collect();
        repo::create(&ctx.db.jobs, &reports).await?;
    }

    tracing::info!(
        target: LOG_TARGET,
        "Processed {} and found {} untracked file(s).",
        paths.len(),
        untracked.len()
    );
    Ok(JobStatus::Success)
}

async fn exists(path: &str) -> bool {
    tokio::fs::metadata(path).await.is_ok()
}

async fn untracked_refresh(ctx: &Ctx, job: &IntegrityPathWithReportJob) -> JobResult {
    let items = &job.items;
    tracing::info!(
        target: LOG_TARGET,
        "Processing batch of {} reports to check if they are out of date.",
        items.len()
    );

    let paths: Vec<String> = items.iter().map(|item| item.path.clone()).collect();
    let tracked: HashSet<String> = repo::get_tracked_paths(&ctx.db.jobs, &paths)
        .await?
        .into_iter()
        .collect();

    let checks = items.iter().map(|item| {
        let tracked = tracked.contains(&item.path);
        async move {
            if tracked || !exists(&item.path).await {
                item.report_id
            } else {
                None
            }
        }
    });
    let report_ids: Vec<Uuid> = futures::future::join_all(checks)
        .await
        .into_iter()
        .flatten()
        .collect();

    repo::delete_by_ids(&ctx.db.jobs, &report_ids).await?;

    tracing::info!(
        target: LOG_TARGET,
        "Processed {} paths and found {} report(s) out of date.",
        items.len(),
        report_ids.len()
    );
    Ok(JobStatus::Success)
}

async fn missing_files_queue_all(ctx: &Ctx, job: &IntegrityJob) -> JobResult {
    if job.refresh_only.unwrap_or(false) {
        tracing::info!(target: LOG_TARGET, "Checking for out of date missing file reports...");
        queue_refresh_all(ctx, IntegrityReport::MissingFile, |rows| {
            JobItem::IntegrityMissingFilesRefresh(IntegrityPathWithReportJob {
                items: path_with_report(rows),
            })
        })
        .await?;
        tracing::info!(target: LOG_TARGET, "Refresh complete.");
        return Ok(JobStatus::Success);
    }

    tracing::info!(target: LOG_TARGET, "Scanning for missing files...");

    let mut rows = repo::stream_asset_paths_for_missing_files(&ctx.db.jobs);
    let mut total = 0;
    loop {
        let batch = next_batch(&mut rows, JOBS_LIBRARY_PAGINATION_SIZE).await?;
        if batch.is_empty() {
            break;
        }
        let count = batch.len();
        let items = batch
            .into_iter()
            .map(|row| IntegrityMissingFileItem {
                path: row.path,
                report_id: row.report_id,
                asset_id: row.asset_id,
                file_asset_id: row.file_asset_id,
            })
            .collect();
        queue(
            ctx,
            JobItem::IntegrityMissingFiles(IntegrityMissingFilesJob { items }),
        )
        .await?;
        total += count;
        tracing::info!(
            target: LOG_TARGET,
            "Queued missing check of {count} file(s) ({total} so far)"
        );
    }

    Ok(JobStatus::Success)
}

async fn missing_files(ctx: &Ctx, job: &IntegrityMissingFilesJob) -> JobResult {
    let items = &job.items;
    tracing::info!(
        target: LOG_TARGET,
        "Processing batch of {} files to check if they are missing.",
        items.len()
    );

    let results = futures::future::join_all(
        items
            .iter()
            .map(|item| async move { (item, exists(&item.path).await) }),
    )
    .await;

    let outdated: Vec<Uuid> = results
        .iter()
        .filter(|(_, exists)| *exists)
        .filter_map(|(item, _)| item.report_id)
        .collect();
    repo::delete_by_ids(&ctx.db.jobs, &outdated).await?;

    let missing: Vec<IntegrityReportInsert> = results
        .iter()
        .filter(|(_, exists)| !*exists)
        .map(|(item, _)| IntegrityReportInsert {
            report_type: IntegrityReport::MissingFile.as_str().to_owned(),
            path: item.path.clone(),
            asset_id: item.asset_id,
            file_asset_id: item.file_asset_id,
        })
        .collect();
    repo::create(&ctx.db.jobs, &missing).await?;

    tracing::info!(
        target: LOG_TARGET,
        "Processed {} and found {} missing file(s).",
        items.len(),
        missing.len()
    );
    Ok(JobStatus::Success)
}

async fn missing_refresh(ctx: &Ctx, job: &IntegrityPathWithReportJob) -> JobResult {
    let items = &job.items;
    tracing::info!(
        target: LOG_TARGET,
        "Processing batch of {} reports to check if they are out of date.",
        items.len()
    );

    let report_ids: Vec<Uuid> = futures::future::join_all(items.iter().map(|item| async move {
        if exists(&item.path).await {
            item.report_id
        } else {
            None
        }
    }))
    .await
    .into_iter()
    .flatten()
    .collect();

    repo::delete_by_ids(&ctx.db.jobs, &report_ids).await?;

    tracing::info!(
        target: LOG_TARGET,
        "Processed {} paths and found {} report(s) out of date.",
        items.len(),
        report_ids.len()
    );
    Ok(JobStatus::Success)
}

fn is_not_found(error: &CryptoError) -> bool {
    matches!(error, CryptoError::Io(error) if error.kind() == std::io::ErrorKind::NotFound)
}

async fn check_asset_checksum(
    ctx: &Ctx,
    original_path: &str,
    checksum: &[u8],
    asset_id: Uuid,
    report_id: Option<Uuid>,
) -> ApiResult<()> {
    let failure = match hash_file(original_path).await {
        Ok(digest) if digest.as_slice() == checksum => {
            if let Some(report_id) = report_id {
                repo::delete_by_id(&ctx.db.jobs, report_id).await?;
            }
            return Ok(());
        }
        Ok(_) => "Error: File failed checksum".to_owned(),
        Err(error) if is_not_found(&error) => {
            if let Some(report_id) = report_id {
                repo::delete_by_id(&ctx.db.jobs, report_id).await?;
            }
            return Ok(());
        }
        Err(error) => format!("Error: {error}"),
    };

    tracing::warn!(target: LOG_TARGET, "Failed to process a file: {failure}");
    repo::create(
        &ctx.db.jobs,
        &[IntegrityReportInsert {
            report_type: IntegrityReport::ChecksumMismatch.as_str().to_owned(),
            path: original_path.to_owned(),
            asset_id: Some(asset_id),
            file_asset_id: None,
        }],
    )
    .await?;
    Ok(())
}

fn to_iso_string(date: DateTime<Utc>) -> String {
    date.to_rfc3339_opts(SecondsFormat::Millis, true)
}

pub fn parse_checkpoint(value: Option<&Value>) -> Option<DateTime<Utc>> {
    value
        .and_then(|value| value.get("date"))
        .and_then(Value::as_str)
        .filter(|date| !date.is_empty())
        .and_then(|date| DateTime::parse_from_rfc3339(date).ok())
        .map(|date| date.with_timezone(&Utc))
}

pub fn checkpoint_value(last_created_at: Option<DateTime<Utc>>) -> Value {
    match last_created_at {
        Some(date) => json!({ "date": to_iso_string(date) }),
        None => json!({}),
    }
}

fn print_stats(processed: u64, count: i64, started_at: Instant) {
    let elapsed = started_at.elapsed().as_secs_f64() * 1000.0;
    let average = elapsed / processed as f64;
    let progress = processed as f64 / count as f64 * 100.0;
    tracing::info!(
        target: LOG_TARGET,
        "Processed {processed} files so far... (avg. {average:.2} ms/asset, {progress:.2}% of all assets)"
    );
}

async fn checksum_files(ctx: &Ctx, job: &IntegrityJob) -> JobResult {
    if job.refresh_only.unwrap_or(false) {
        tracing::info!(target: LOG_TARGET, "Checking for out of date checksum file reports...");
        queue_refresh_all(ctx, IntegrityReport::ChecksumMismatch, |rows| {
            JobItem::IntegrityChecksumFilesRefresh(IntegrityPathWithChecksumJob {
                items: rows
                    .into_iter()
                    .map(|row| IntegrityPathWithChecksum {
                        path: row.path,
                        report_id: Some(row.report_id),
                        checksum: row.checksum.map(hex::encode),
                    })
                    .collect(),
            })
        })
        .await?;
        tracing::info!(target: LOG_TARGET, "Refresh complete.");
        return Ok(JobStatus::Success);
    }

    let config = get_config(ctx, true).await?;
    let number = |key: &str| config.get(key).and_then(Value::as_f64).unwrap_or_default();
    let time_limit = number("integrityChecks.checksumFiles.timeLimit");
    let percentage_limit = number("integrityChecks.checksumFiles.percentageLimit");

    tracing::info!(
        target: LOG_TARGET,
        "Checking file checksums... (will run for up to {:.2} hours or until {:.2}% of assets are processed)",
        time_limit / (60.0 * 60.0 * 1000.0),
        percentage_limit * 100.0
    );

    let mut processed: u64 = 0;
    let started_at = Instant::now();
    let count = repo::get_asset_count(&ctx.db.jobs).await?;
    let checkpoint = metadata_repo::get(
        &ctx.db.jobs,
        SystemMetadataKey::IntegrityChecksumCheckpoint.as_str(),
    )
    .await?;
    let start_marker = parse_checkpoint(checkpoint.as_ref());

    tracing::info!(
        target: LOG_TARGET,
        "Processing assets from {}",
        start_marker.map_or_else(|| "beginning".to_owned(), to_iso_string)
    );

    let mut last_created_at = None;
    let mut assets = repo::stream_asset_checksums(&ctx.db.jobs, start_marker);
    while let Some(row) = assets.next().await {
        let row = row?;
        check_asset_checksum(
            ctx,
            &row.original_path,
            &row.checksum,
            row.asset_id,
            row.report_id,
        )
        .await?;

        processed += 1;
        if processed.is_multiple_of(100) {
            print_stats(processed, count, started_at);
        }

        let elapsed = started_at.elapsed().as_secs_f64() * 1000.0;
        if elapsed > time_limit || processed as f64 > count as f64 * percentage_limit {
            tracing::info!(target: LOG_TARGET, "Reached stop criteria.");
            last_created_at = Some(row.created_at);
            break;
        }
    }
    drop(assets);

    metadata_repo::set(
        &ctx.db.jobs,
        SystemMetadataKey::IntegrityChecksumCheckpoint.as_str(),
        &checkpoint_value(last_created_at),
    )
    .await?;

    print_stats(processed, count, started_at);

    match last_created_at {
        Some(date) => tracing::info!(
            target: LOG_TARGET,
            "Finished checksum job, will continue from {}.",
            to_iso_string(date)
        ),
        None => tracing::info!(target: LOG_TARGET, "Finished checksum job, covered all assets."),
    }

    Ok(JobStatus::Success)
}

async fn is_checksum_report_outdated(item: &IntegrityPathWithChecksum) -> bool {
    let Some(checksum) = item.checksum.as_deref() else {
        return true;
    };
    match hash_file(&item.path).await {
        Ok(digest) => hex::decode(checksum).is_ok_and(|expected| expected == digest),
        Err(error) => is_not_found(&error),
    }
}

async fn checksum_refresh(ctx: &Ctx, job: &IntegrityPathWithChecksumJob) -> JobResult {
    let items = &job.items;
    tracing::info!(
        target: LOG_TARGET,
        "Processing batch of {} reports to check if they are out of date.",
        items.len()
    );

    let report_ids: Vec<Uuid> = futures::future::join_all(items.iter().map(|item| async move {
        if is_checksum_report_outdated(item).await {
            item.report_id
        } else {
            None
        }
    }))
    .await
    .into_iter()
    .flatten()
    .collect();

    repo::delete_by_ids(&ctx.db.jobs, &report_ids).await?;

    tracing::info!(
        target: LOG_TARGET,
        "Processed {} paths and found {} report(s) out of date.",
        items.len(),
        report_ids.len()
    );
    Ok(JobStatus::Success)
}

pub fn properties_for(report_type: Option<IntegrityReport>) -> Vec<Option<ReportProperty>> {
    match report_type {
        Some(IntegrityReport::ChecksumMismatch) => vec![Some(ReportProperty::AssetId)],
        Some(IntegrityReport::MissingFile) => vec![
            Some(ReportProperty::AssetId),
            Some(ReportProperty::FileAssetId),
        ],
        Some(IntegrityReport::UntrackedFile) => vec![None],
        None => vec![
            None,
            Some(ReportProperty::AssetId),
            Some(ReportProperty::FileAssetId),
        ],
    }
}

async fn delete_report_type(ctx: &Ctx, job: &IntegrityDeleteReportTypeJob) -> JobResult {
    tracing::info!(
        target: LOG_TARGET,
        "Deleting all entries for {} integrity report",
        job.kind.map_or("all types of", IntegrityReport::as_str)
    );

    let filter = job.kind.map(IntegrityReport::as_str);
    for property in properties_for(job.kind) {
        let mut reports =
            repo::stream_integrity_reports_by_property(&ctx.db.jobs, property, filter);
        loop {
            let batch = next_batch(&mut reports, JOBS_LIBRARY_PAGINATION_SIZE).await?;
            if batch.is_empty() {
                break;
            }
            let count = batch.len();
            let reports = batch
                .into_iter()
                .map(|row| IntegrityReportRef {
                    id: row.id,
                    asset_id: row.asset_id,
                    file_asset_id: row.file_asset_id,
                    path: row.path,
                })
                .collect();
            queue(
                ctx,
                JobItem::IntegrityDeleteReports(IntegrityDeleteReportsJob { reports }),
            )
            .await?;
            tracing::info!(target: LOG_TARGET, "Queued {count} reports to delete.");
        }
    }

    Ok(JobStatus::Success)
}

async fn delete_reports(ctx: &Ctx, job: &IntegrityDeleteReportsJob) -> JobResult {
    let reports = &job.reports;
    let by_asset: Vec<&IntegrityReportRef> = reports
        .iter()
        .filter(|report| report.asset_id.is_some())
        .collect();
    let by_file_asset: Vec<Uuid> = reports
        .iter()
        .filter_map(|report| report.file_asset_id)
        .collect();
    let by_path: Vec<&IntegrityReportRef> = reports
        .iter()
        .filter(|report| report.asset_id.is_none() && report.file_asset_id.is_none())
        .collect();

    if !by_asset.is_empty() {
        let ids: Vec<Uuid> = by_asset
            .iter()
            .filter_map(|report| report.asset_id)
            .collect();
        asset_repo::update_all(&ctx.db.jobs, &ids, &trash_update()).await?;
        let report_ids: Vec<Uuid> = by_asset.iter().map(|report| report.id).collect();
        repo::delete_by_ids(&ctx.db.jobs, &report_ids).await?;
    }

    asset_repo::delete_files(&ctx.db.jobs, &by_file_asset).await?;

    if !by_path.is_empty() {
        let paths: Vec<String> = by_path.iter().map(|report| report.path.clone()).collect();
        let tracked: HashSet<String> = repo::get_tracked_paths(&ctx.db.jobs, &paths)
            .await?
            .into_iter()
            .collect();
        futures::future::join_all(
            by_path
                .iter()
                .filter(|report| !tracked.contains(&report.path))
                .map(|report| async move {
                    let _ = unlink(ctx, &report.path).await;
                }),
        )
        .await;
        let report_ids: Vec<Uuid> = by_path.iter().map(|report| report.id).collect();
        repo::delete_by_ids(&ctx.db.jobs, &report_ids).await?;
    }

    tracing::info!(target: LOG_TARGET, "Deleted {} reports.", reports.len());
    Ok(JobStatus::Success)
}
