mod codec;
mod decision;
mod ffmpeg;
mod js;
mod probe;
#[cfg(test)]
mod tests;
mod types;

use std::future::Future;

use futures::StreamExt;
use immich_core::{ApiError, ApiResult};
use immich_db::repos::video as repo;
use immich_openapi::{AssetFileType, TranscodeHWAccel};
use serde::Deserialize;
use tokio::sync::OnceCell;
use uuid::Uuid;

use crate::ctx::Ctx;
use crate::jobs::{self, BaseJob, DeleteFilesJob, EntityJob, JobItem, JobStatus};
use crate::storage::StorageCore;

pub use codec::{
    CodecConfig, CodecError, Encoder, audio_encoder, get_codec_string, get_output_size,
    hls_seek_seconds, is_video_rotated, is_video_vertical, software_video_encoder,
    supported_hwa_codecs,
};
pub use decision::{
    get_transcode_target, is_audio_transcode_required, is_remux_required,
    is_video_transcode_required, parse_bitrate_to_bps,
};
pub use ffmpeg::{
    FfmpegError, extract_error, ffmpeg_extract_frame_args, first_pass_args, get_video_frame,
    nice_args, second_pass_args, split_options, stream_args, transcode, transcode_args,
};
pub use probe::{
    ProbeData, duration_ms, format_duration, parse_ffprobe_output, parse_packets, probe,
    probe_packets, to_video_info,
};
pub use types::{
    AudioStreamInfo, FfmpegConfig, HlsCommandOptions, Progress, TranscodeCommand, TranscodeTarget,
    VideoFormat, VideoInfo, VideoInterfaces, VideoPacketInfo, VideoStreamInfo, VideoTuning,
};

const LOG_CONTEXT: &str = "MediaService";
const PAGINATION_SIZE: usize = 1000;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversionFile {
    #[serde(default)]
    pub id: Option<String>,
    pub path: String,
    #[serde(rename = "type")]
    pub file_type: String,
    #[serde(default)]
    pub is_edited: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversionAsset {
    pub id: String,
    pub owner_id: String,
    pub original_path: String,
    #[serde(default)]
    pub files: Vec<ConversionFile>,
    #[serde(default)]
    pub video_stream: Option<VideoStreamInfo>,
    #[serde(default)]
    pub audio_stream: Option<AudioStreamInfo>,
    #[serde(default)]
    pub format: Option<VideoFormat>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ConversionOutcome {
    Failed,
    Skipped { stale: Option<ConversionFile> },
    Success { path: String },
}

#[derive(Debug, thiserror::Error)]
pub enum ConversionError {
    #[error(transparent)]
    Codec(#[from] CodecError),
    #[error(transparent)]
    Ffmpeg(#[from] FfmpegError),
}

pub trait Transcoder {
    fn transcode(
        &mut self,
        input: &str,
        output: &str,
        command: &TranscodeCommand,
    ) -> impl Future<Output = Result<(), FfmpegError>> + Send;
}

pub struct FfmpegTranscoder;

impl Transcoder for FfmpegTranscoder {
    fn transcode(
        &mut self,
        input: &str,
        output: &str,
        command: &TranscodeCommand,
    ) -> impl Future<Output = Result<(), FfmpegError>> + Send {
        let (input, output, command) = (input.to_owned(), output.to_owned(), command.clone());
        async move { ffmpeg::transcode(&input, &output, &command).await }
    }
}

fn accel_name(accel: TranscodeHWAccel) -> String {
    accel.as_str().to_uppercase()
}

pub async fn convert<T: Transcoder>(
    asset: &ConversionAsset,
    config: &FfmpegConfig,
    interfaces: &VideoInterfaces,
    output: &str,
    transcoder: &mut T,
) -> Result<ConversionOutcome, ConversionError> {
    let id = &asset.id;
    let (Some(video), Some(format)) = (asset.video_stream.as_ref(), asset.format.as_ref()) else {
        tracing::warn!(target: LOG_CONTEXT, "Skipped transcoding for asset {id}: missing metadata; re-run extraction first");
        return Ok(ConversionOutcome::Failed);
    };
    if video.height == 0 || video.width == 0 {
        tracing::warn!(target: LOG_CONTEXT, "Skipped transcoding for asset {id}: no video dimensions");
        return Ok(ConversionOutcome::Failed);
    }
    let audio = asset.audio_stream.as_ref();

    let mut config = config.clone();
    let target = get_transcode_target(&config, video, audio);
    if target == TranscodeTarget::None && !is_remux_required(&config, format) {
        let stale = asset
            .files
            .iter()
            .find(|file| file.file_type == AssetFileType::EncodedVideo.as_str() && !file.is_edited)
            .cloned();
        if stale.is_some() {
            tracing::info!(target: LOG_CONTEXT, "Transcoded video exists for asset {id}, but is no longer required. Deleting...");
        } else {
            tracing::trace!(target: LOG_CONTEXT, "Asset {id} does not require transcoding based on current policy, skipping");
        }
        return Ok(ConversionOutcome::Skipped { stale });
    }

    let command =
        CodecConfig::create(&config, interfaces, None)?.get_command(target, video, audio, None)?;
    if config.accel == TranscodeHWAccel::Disabled {
        tracing::info!(target: LOG_CONTEXT, "Transcoding video {id} without hardware acceleration");
    } else {
        tracing::info!(
            target: LOG_CONTEXT,
            "Transcoding video {id} with {}-accelerated encoding and{} decoding",
            accel_name(config.accel),
            if config.accel_decode { "" } else { " software" }
        );
    }

    let input = asset.original_path.as_str();
    if let Err(error) = transcoder.transcode(input, output, &command).await {
        tracing::error!(target: LOG_CONTEXT, "Error occurred during transcoding: {}", error.message);
        if config.accel == TranscodeHWAccel::Disabled {
            return Ok(ConversionOutcome::Failed);
        }

        let mut is_partial_fallback_success = false;
        if config.accel_decode {
            tracing::error!(
                target: LOG_CONTEXT,
                "Retrying with {}-accelerated encoding and software decoding",
                accel_name(config.accel)
            );
            config.accel_decode = false;
            let attempt = match CodecConfig::create(&config, interfaces, None)
                .and_then(|codec| codec.get_command(target, video, audio, None))
            {
                Ok(command) => transcoder
                    .transcode(input, output, &command)
                    .await
                    .map_err(|error| error.message),
                Err(error) => Err(error.0),
            };
            match attempt {
                Ok(()) => is_partial_fallback_success = true,
                Err(message) => {
                    tracing::error!(target: LOG_CONTEXT, "Error occurred during transcoding: {message}");
                }
            }
        }

        if !is_partial_fallback_success {
            tracing::error!(target: LOG_CONTEXT, "Retrying with {} acceleration disabled", accel_name(config.accel));
            config.accel = TranscodeHWAccel::Disabled;
            let command = CodecConfig::create(&config, interfaces, None)?
                .get_command(target, video, audio, None)?;
            transcoder.transcode(input, output, &command).await?;
        }
    }

    tracing::info!(target: LOG_CONTEXT, "Successfully encoded {id}");
    Ok(ConversionOutcome::Success {
        path: output.to_owned(),
    })
}

static VIDEO_INTERFACES: OnceCell<VideoInterfaces> = OnceCell::const_new();

pub async fn get_video_interfaces() -> VideoInterfaces {
    VIDEO_INTERFACES
        .get_or_init(|| async {
            let dri = match tokio::fs::read_dir("/dev/dri").await {
                Ok(mut entries) => {
                    let mut names = Vec::new();
                    while let Ok(Some(entry)) = entries.next_entry().await {
                        names.push(entry.file_name().to_string_lossy().into_owned());
                    }
                    names.sort();
                    names
                }
                Err(_) => {
                    tracing::debug!(target: "StorageCore", "No devices found in /dev/dri.");
                    Vec::new()
                }
            };
            let mali = has_mali_opencl().await;
            VideoInterfaces { dri, mali }
        })
        .await
        .clone()
}

async fn has_mali_opencl() -> bool {
    use std::os::unix::fs::FileTypeExt;
    let (icd, device) = tokio::join!(
        tokio::fs::metadata("/etc/OpenCL/vendors/mali.icd"),
        tokio::fs::metadata("/dev/mali0")
    );
    match (icd, device) {
        (Ok(icd), Ok(device)) => icd.is_file() && device.file_type().is_char_device(),
        _ => {
            tracing::debug!(
                target: "StorageCore",
                "OpenCL not available for transcoding, so RKMPP acceleration will use CPU tonemapping"
            );
            false
        }
    }
}

pub async fn get_ffmpeg_config(ctx: &Ctx) -> ApiResult<FfmpegConfig> {
    let config = crate::system_config::get_config(ctx, true).await?;
    let value = config
        .get("ffmpeg")
        .cloned()
        .ok_or_else(|| ApiError::internal(anyhow::anyhow!("Missing ffmpeg config")))?;
    serde_json::from_value(value).map_err(ApiError::internal)
}

pub async fn handle_queue_video_conversion(ctx: &Ctx, job: &BaseJob) -> ApiResult<JobStatus> {
    let force = job.force.unwrap_or(false);
    let mut stream = repo::stream_for_video_conversion(&ctx.db.jobs, force);
    let mut batch = Vec::with_capacity(PAGINATION_SIZE);
    while let Some(id) = stream.next().await {
        batch.push(JobItem::AssetEncodeVideo(EntityJob::new(id?)));
        if batch.len() >= PAGINATION_SIZE {
            jobs::queue_all(ctx, std::mem::take(&mut batch)).await?;
        }
    }
    if !batch.is_empty() {
        jobs::queue_all(ctx, batch).await?;
    }
    Ok(JobStatus::Success)
}

fn parse_json<T: for<'de> Deserialize<'de>>(
    value: Option<sqlx::types::Json<serde_json::Value>>,
) -> ApiResult<Option<T>> {
    match value {
        Some(value) if !value.0.is_null() => serde_json::from_value(value.0)
            .map(Some)
            .map_err(ApiError::internal),
        _ => Ok(None),
    }
}

pub async fn handle_video_conversion(ctx: &Ctx, job: &EntityJob) -> ApiResult<JobStatus> {
    let Some(row) = repo::get_for_video_conversion(&ctx.db.jobs, job.id).await? else {
        return Ok(JobStatus::Failed);
    };
    let asset = ConversionAsset {
        id: row.id.to_string(),
        owner_id: row.owner_id.to_string(),
        original_path: row.original_path.clone(),
        files: serde_json::from_value(row.files.0).map_err(ApiError::internal)?,
        video_stream: parse_json(row.video_stream)?,
        audio_stream: parse_json(row.audio_stream)?,
        format: parse_json(row.format)?,
    };

    let storage = StorageCore::from_ctx(ctx);
    let output = storage.get_encoded_video_path(&asset.owner_id, &asset.id);
    storage
        .ensure_folders(&output)
        .map_err(ApiError::internal)?;

    let config = get_ffmpeg_config(ctx).await?;
    let interfaces = get_video_interfaces().await;
    let outcome = convert(&asset, &config, &interfaces, &output, &mut FfmpegTranscoder)
        .await
        .map_err(ApiError::internal)?;

    match outcome {
        ConversionOutcome::Failed => Ok(JobStatus::Failed),
        ConversionOutcome::Skipped { stale } => {
            if let Some(stale) = stale {
                jobs::queue(
                    ctx,
                    JobItem::FileDelete(DeleteFilesJob::new([stale.path.clone()])),
                )
                .await?;
                let ids: Vec<Uuid> = stale.id.iter().filter_map(|id| id.parse().ok()).collect();
                repo::delete_files(&ctx.db.jobs, &ids).await?;
            }
            Ok(JobStatus::Skipped)
        }
        ConversionOutcome::Success { path } => {
            repo::upsert_file(
                &ctx.db.jobs,
                row.id,
                AssetFileType::EncodedVideo.as_str(),
                &path,
                false,
            )
            .await?;
            Ok(JobStatus::Success)
        }
    }
}

pub async fn handle_queue_video_conversion_job(ctx: Ctx, item: JobItem) -> jobs::JobResult {
    match item {
        JobItem::AssetEncodeVideoQueueAll(job) => handle_queue_video_conversion(&ctx, &job).await,
        _ => Ok(JobStatus::Failed),
    }
}

pub async fn handle_video_conversion_job(ctx: Ctx, item: JobItem) -> jobs::JobResult {
    match item {
        JobItem::AssetEncodeVideo(job) => handle_video_conversion(&ctx, &job).await,
        _ => Ok(JobStatus::Failed),
    }
}
