use immich_openapi::{TranscodePolicy, VideoContainer};

use super::js;
use super::types::{AudioStreamInfo, FfmpegConfig, TranscodeTarget, VideoFormat, VideoStreamInfo};

const LOG_CONTEXT: &str = "MediaService";

pub fn get_transcode_target(
    config: &FfmpegConfig,
    video: &VideoStreamInfo,
    audio: Option<&AudioStreamInfo>,
) -> TranscodeTarget {
    let audio_required = is_audio_transcode_required(config, audio);
    let video_required = is_video_transcode_required(config, video);
    match (audio_required, video_required) {
        (true, true) => TranscodeTarget::All,
        (true, false) => TranscodeTarget::Audio,
        (false, true) => TranscodeTarget::Video,
        (false, false) => TranscodeTarget::None,
    }
}

pub fn is_audio_transcode_required(config: &FfmpegConfig, audio: Option<&AudioStreamInfo>) -> bool {
    let Some(audio) = audio else {
        return false;
    };
    match config.transcode {
        TranscodePolicy::Disabled => false,
        TranscodePolicy::All => true,
        TranscodePolicy::Required | TranscodePolicy::Optimal | TranscodePolicy::Bitrate => !config
            .accepted_audio_codecs
            .iter()
            .any(|codec| Some(codec.as_str()) == audio.codec_name.as_deref()),
    }
}

pub fn is_video_transcode_required(config: &FfmpegConfig, video: &VideoStreamInfo) -> bool {
    let is_scaling_enabled = config.target_resolution != "original";
    let is_larger_than_target_res = is_scaling_enabled
        && js::parse_int(&config.target_resolution)
            .is_some_and(|target| video.height.min(video.width) > target);
    let max_bitrate = parse_bitrate_to_bps(&config.max_bitrate);
    let is_larger_than_target_bitrate = max_bitrate > 0 && video.bitrate > max_bitrate;

    let is_target_video_codec = config
        .accepted_video_codecs
        .iter()
        .any(|codec| Some(codec.as_str()) == video.codec_name.as_deref());
    let is_required = !is_target_video_codec || !video.pixel_format.ends_with("420p");

    match config.transcode {
        TranscodePolicy::Disabled => false,
        TranscodePolicy::All => true,
        TranscodePolicy::Required => is_required,
        TranscodePolicy::Optimal => is_required || is_larger_than_target_res,
        TranscodePolicy::Bitrate => is_required || is_larger_than_target_bitrate,
    }
}

pub fn is_remux_required(config: &FfmpegConfig, format: &VideoFormat) -> bool {
    if config.transcode == TranscodePolicy::Disabled {
        return false;
    }
    let mapped = match format.format_long_name.as_deref() {
        Some("QuickTime / MOV") => Some(VideoContainer::Mov.as_str()),
        Some("Matroska / WebM") => Some(VideoContainer::Webm.as_str()),
        _ => None,
    };
    let name = mapped.or(format.format_name.as_deref());
    format.is_fragmented
        || (name != Some(VideoContainer::Mp4.as_str())
            && !config
                .accepted_containers
                .iter()
                .any(|container| Some(container.as_str()) == name))
}

pub fn parse_bitrate_to_bps(bitrate: &str) -> i64 {
    let Some(value) = js::parse_int(bitrate) else {
        tracing::info!(target: LOG_CONTEXT, "Maximum bitrate '{bitrate} is not a number and will be ignored.");
        return 0;
    };
    let lower = bitrate.to_lowercase();
    if lower.ends_with('k') {
        return value * 1000;
    }
    if lower.ends_with('m') {
        return value * 1_000_000;
    }
    value
}
