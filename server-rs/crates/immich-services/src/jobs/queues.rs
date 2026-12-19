use immich_core::error::{ApiError, ApiResult};
use immich_db::repos::job::{self as job_repo, CLEAN_BATCH_SIZE, JobCounts, JobRow, SEARCH_LIMIT};
use immich_db::repos::user as user_repo;
use immich_openapi::{
    IntegrityReport, JobCreateDto, JobName, ManualJobName, QueueCommand, QueueCommandDto,
    QueueDeleteDto, QueueJobResponseDto, QueueJobStatus, QueueName, QueueResponseDto,
    QueueResponseLegacyDto, QueueStatisticsDto, QueueStatusLegacyDto, QueueUpdateDto,
    QueuesResponseLegacyDto,
};
use serde_json::Value;

use super::item::JobItem;
use super::payload::{
    BaseJob, FacialRecognitionQueueAllJob, IntegrityDeleteReportTypeJob, IntegrityJob,
};
use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::resource::{self, ResourceEvent, paths};

#[cfg(test)]
mod tests;

const LOG_TARGET: &str = "QueueService";

fn statistics(counts: &JobCounts) -> QueueStatisticsDto {
    QueueStatisticsDto {
        active: counts.active,
        completed: counts.completed,
        failed: counts.failed,
        delayed: counts.delayed,
        waiting: counts.waiting,
        paused: 0,
    }
}

fn to_response(name: QueueName, counts: &JobCounts) -> QueueResponseDto {
    QueueResponseDto {
        name,
        is_paused: counts.is_paused,
        statistics: statistics(counts),
    }
}

pub fn map_queue_legacy(response: &QueueResponseDto) -> QueueResponseLegacyDto {
    QueueResponseLegacyDto {
        queue_status: QueueStatusLegacyDto {
            is_paused: response.is_paused,
            is_active: response.statistics.active > 0,
        },
        job_counts: response.statistics.clone(),
    }
}

async fn get_many(ctx: &Ctx, names: &[QueueName]) -> ApiResult<Vec<QueueResponseDto>> {
    let queues: Vec<&str> = names.iter().map(|name| name.as_str()).collect();
    let counts = job_repo::get_job_counts(&ctx.db.api, &queues).await?;
    Ok(names
        .iter()
        .map(|name| {
            let found = counts.iter().find(|count| count.queue == name.as_str());
            match found {
                Some(count) => to_response(*name, count),
                None => to_response(*name, &JobCounts::default()),
            }
        })
        .collect())
}

async fn get_by_name(ctx: &Ctx, name: QueueName) -> ApiResult<QueueResponseDto> {
    let mut responses = get_many(ctx, &[name]).await?;
    responses
        .pop()
        .ok_or_else(|| ApiError::internal(anyhow::anyhow!("Queue {} not found", name.as_str())))
}

pub async fn get_all(ctx: &Ctx, _auth: &Auth) -> ApiResult<Vec<QueueResponseDto>> {
    get_many(ctx, QueueName::ALL).await
}

pub async fn get_all_legacy(ctx: &Ctx, auth: &Auth) -> ApiResult<QueuesResponseLegacyDto> {
    let responses = get_all(ctx, auth).await?;
    let legacy = |name: QueueName| {
        responses
            .iter()
            .find(|response| response.name == name)
            .map(map_queue_legacy)
            .ok_or_else(|| ApiError::internal(anyhow::anyhow!("Queue {} not found", name.as_str())))
    };
    Ok(QueuesResponseLegacyDto {
        thumbnail_generation: legacy(QueueName::ThumbnailGeneration)?,
        metadata_extraction: legacy(QueueName::MetadataExtraction)?,
        video_conversion: legacy(QueueName::VideoConversion)?,
        face_detection: legacy(QueueName::FaceDetection)?,
        facial_recognition: legacy(QueueName::FacialRecognition)?,
        smart_search: legacy(QueueName::SmartSearch)?,
        duplicate_detection: legacy(QueueName::DuplicateDetection)?,
        background_task: legacy(QueueName::BackgroundTask)?,
        storage_template_migration: legacy(QueueName::StorageTemplateMigration)?,
        migration: legacy(QueueName::Migration)?,
        search: legacy(QueueName::Search)?,
        sidecar: legacy(QueueName::Sidecar)?,
        library: legacy(QueueName::Library)?,
        notifications: legacy(QueueName::Notifications)?,
        backup_database: legacy(QueueName::BackupDatabase)?,
        ocr: legacy(QueueName::Ocr)?,
        workflow: legacy(QueueName::Workflow)?,
        integrity_check: legacy(QueueName::IntegrityCheck)?,
        editor: legacy(QueueName::Editor)?,
    })
}

pub async fn get(ctx: &Ctx, _auth: &Auth, name: QueueName) -> ApiResult<QueueResponseDto> {
    get_by_name(ctx, name).await
}

pub async fn pause(ctx: &Ctx, name: QueueName) -> ApiResult<()> {
    job_repo::pause(&ctx.db.api, name.as_str()).await?;
    Ok(())
}

pub async fn resume(ctx: &Ctx, name: QueueName) -> ApiResult<()> {
    job_repo::resume(&ctx.db.api, name.as_str()).await?;
    Ok(())
}

pub async fn empty(ctx: &Ctx, name: QueueName) -> ApiResult<u64> {
    Ok(job_repo::drain(&ctx.db.api, name.as_str()).await?)
}

pub async fn clear_failed(ctx: &Ctx, name: QueueName) -> ApiResult<u64> {
    let mut total = 0;
    loop {
        let removed =
            job_repo::clean_failed_batch(&ctx.db.api, name.as_str(), CLEAN_BATCH_SIZE).await?;
        total += removed;
        if removed != u64::try_from(CLEAN_BATCH_SIZE).unwrap_or(u64::MAX) {
            return Ok(total);
        }
    }
}

pub async fn is_active(ctx: &Ctx, name: QueueName) -> ApiResult<bool> {
    Ok(job_repo::is_active(&ctx.db.api, name.as_str()).await?)
}

pub async fn update(
    ctx: &Ctx,
    _auth: &Auth,
    name: QueueName,
    dto: QueueUpdateDto,
) -> ApiResult<QueueResponseDto> {
    match dto.is_paused {
        Some(true) => {
            if name == QueueName::BackgroundTask {
                return Err(ApiError::bad_request(
                    "The BackgroundTask queue cannot be paused",
                ));
            }
            pause(ctx, name).await?;
        }
        Some(false) => resume(ctx, name).await?,
        None => {}
    }
    if dto.is_paused.is_some() {
        send_queue_update(ctx, name).await?;
    }
    get_by_name(ctx, name).await
}

fn map_job(row: JobRow) -> Option<QueueJobResponseDto> {
    let name = row.name.parse::<JobName>().ok()?;
    let id = row.job_id();
    let data = match row.data.0 {
        Value::Object(map) => map.into_iter().collect(),
        _ => indexmap::IndexMap::new(),
    };
    Some(QueueJobResponseDto {
        id: Some(id),
        name,
        timestamp: row.created_at.timestamp_millis(),
        data,
    })
}

pub async fn search_jobs(
    ctx: &Ctx,
    _auth: &Auth,
    name: QueueName,
    status: Option<Vec<QueueJobStatus>>,
) -> ApiResult<Vec<QueueJobResponseDto>> {
    let mut states: Vec<&str> = Vec::new();
    for state in status.unwrap_or_else(|| QueueJobStatus::ALL.to_vec()) {
        if !states.contains(&state.as_str()) {
            states.push(state.as_str());
        }
    }
    let rows = job_repo::search_jobs(&ctx.db.api, name.as_str(), &states, SEARCH_LIMIT).await?;
    Ok(rows.into_iter().filter_map(map_job).collect())
}

pub async fn empty_queue(
    ctx: &Ctx,
    _auth: &Auth,
    name: QueueName,
    dto: QueueDeleteDto,
) -> ApiResult<()> {
    empty(ctx, name).await?;
    if dto.failed == Some(true) {
        clear_failed(ctx, name).await?;
    }
    send_queue_update(ctx, name).await
}

async fn send_queue_update(ctx: &Ctx, name: QueueName) -> ApiResult<()> {
    let user_ids = user_repo::get_admin_ids(&ctx.db.api).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids,
            changed: vec![paths::queue(name), paths::jobs()],
            deleted: Vec::new(),
        },
    );
    Ok(())
}

pub async fn run_command_legacy(
    ctx: &Ctx,
    name: QueueName,
    dto: QueueCommandDto,
) -> ApiResult<QueueResponseLegacyDto> {
    tracing::debug!(
        target: LOG_TARGET,
        "Handling command: queue={},command={},force={}",
        name.as_str(),
        dto.command.as_str(),
        dto.force.map_or_else(|| "undefined".to_owned(), |force| force.to_string())
    );
    match dto.command {
        QueueCommand::Start => start(ctx, name, dto.force).await?,
        QueueCommand::Pause => pause(ctx, name).await?,
        QueueCommand::Resume => resume(ctx, name).await?,
        QueueCommand::Empty => {
            empty(ctx, name).await?;
        }
        QueueCommand::ClearFailed => {
            let count = clear_failed(ctx, name).await?;
            tracing::debug!(target: LOG_TARGET, "Cleared {count} failed jobs");
        }
    }
    if dto.command != QueueCommand::Start {
        send_queue_update(ctx, name).await?;
    }
    let response = get_by_name(ctx, name).await?;
    Ok(map_queue_legacy(&response))
}

pub fn start_item(name: QueueName, force: Option<bool>) -> Option<JobItem> {
    let base = BaseJob { force };
    Some(match name {
        QueueName::VideoConversion => JobItem::AssetEncodeVideoQueueAll(base),
        QueueName::StorageTemplateMigration => {
            JobItem::StorageTemplateMigration(BaseJob::default())
        }
        QueueName::Migration => JobItem::FileMigrationQueueAll(BaseJob::default()),
        QueueName::SmartSearch => JobItem::SmartSearchQueueAll(base),
        QueueName::DuplicateDetection => JobItem::AssetDetectDuplicatesQueueAll(base),
        QueueName::MetadataExtraction => JobItem::AssetExtractMetadataQueueAll(base),
        QueueName::Sidecar => JobItem::SidecarQueueAll(base),
        QueueName::ThumbnailGeneration => JobItem::AssetGenerateThumbnailsQueueAll(base),
        QueueName::FaceDetection => JobItem::AssetDetectFacesQueueAll(base),
        QueueName::FacialRecognition => {
            JobItem::FacialRecognitionQueueAll(FacialRecognitionQueueAllJob {
                force,
                nightly: None,
                cluster_group_id: None,
            })
        }
        QueueName::Library => JobItem::LibraryScanQueueAll(base),
        QueueName::BackupDatabase => JobItem::DatabaseBackup(base),
        QueueName::Ocr => JobItem::OcrQueueAll(base),
        QueueName::BackgroundTask
        | QueueName::Search
        | QueueName::Notifications
        | QueueName::Workflow
        | QueueName::IntegrityCheck
        | QueueName::Editor => return None,
    })
}

async fn start(ctx: &Ctx, name: QueueName, force: Option<bool>) -> ApiResult<()> {
    if is_active(ctx, name).await? {
        return Err(ApiError::bad_request("Job is already running"));
    }
    immich_core::telemetry::on_queue_start(name.as_str());
    let Some(item) = start_item(name, force) else {
        return Err(ApiError::bad_request(format!(
            "Invalid job name: {}",
            name.as_str()
        )));
    };
    super::queue(ctx, item).await
}

pub fn manual_job_item(name: ManualJobName) -> JobItem {
    let refresh = || IntegrityJob {
        refresh_only: Some(true),
    };
    let delete_all = |kind| IntegrityDeleteReportTypeJob { kind: Some(kind) };
    match name {
        ManualJobName::TagCleanup => JobItem::TagCleanup(BaseJob::default()),
        ManualJobName::PersonCleanup => JobItem::PersonCleanup(BaseJob::default()),
        ManualJobName::UserCleanup => JobItem::UserDeleteCheck(BaseJob::default()),
        ManualJobName::MemoryCleanup => JobItem::MemoryCleanup(BaseJob::default()),
        ManualJobName::MemoryCreate => JobItem::MemoryGenerate(BaseJob::default()),
        ManualJobName::BackupDatabase => JobItem::DatabaseBackup(BaseJob::default()),
        ManualJobName::IntegrityMissingFiles => {
            JobItem::IntegrityMissingFilesQueueAll(IntegrityJob::default())
        }
        ManualJobName::IntegrityUntrackedFiles => {
            JobItem::IntegrityUntrackedFilesQueueAll(IntegrityJob::default())
        }
        ManualJobName::IntegrityChecksumMismatch => {
            JobItem::IntegrityChecksumFiles(IntegrityJob::default())
        }
        ManualJobName::IntegrityMissingFilesRefresh => {
            JobItem::IntegrityMissingFilesQueueAll(refresh())
        }
        ManualJobName::IntegrityUntrackedFilesRefresh => {
            JobItem::IntegrityUntrackedFilesQueueAll(refresh())
        }
        ManualJobName::IntegrityChecksumMismatchRefresh => {
            JobItem::IntegrityChecksumFiles(refresh())
        }
        ManualJobName::IntegrityMissingFilesDeleteAll => {
            JobItem::IntegrityDeleteReportType(delete_all(IntegrityReport::MissingFile))
        }
        ManualJobName::IntegrityUntrackedFilesDeleteAll => {
            JobItem::IntegrityDeleteReportType(delete_all(IntegrityReport::UntrackedFile))
        }
        ManualJobName::IntegrityChecksumMismatchDeleteAll => {
            JobItem::IntegrityDeleteReportType(delete_all(IntegrityReport::ChecksumMismatch))
        }
    }
}

pub async fn create_manual_job(ctx: &Ctx, dto: JobCreateDto) -> ApiResult<()> {
    super::queue(ctx, manual_job_item(dto.name)).await
}
