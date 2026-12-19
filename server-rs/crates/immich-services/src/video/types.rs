use immich_openapi::{
    AudioCodec, CQMode, ToneMapping, TranscodeHWAccel, TranscodePolicy, VideoCodec, VideoContainer,
};
use serde::{Deserialize, Deserializer, Serialize};

fn null_as_zero<'de, D: Deserializer<'de>>(deserializer: D) -> Result<i64, D::Error> {
    Ok(Option::<f64>::deserialize(deserializer)?.map_or(0, |value| value as i64))
}

fn null_as_default_pixel_format<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<String, D::Error> {
    Ok(Option::<String>::deserialize(deserializer)?.unwrap_or_default())
}

pub mod color_primaries {
    pub const RESERVED: i64 = 0;
    pub const UNKNOWN: i64 = 2;
}

pub mod color_matrix {
    pub const RESERVED: i64 = 3;
    pub const UNKNOWN: i64 = 2;
}

pub mod color_transfer {
    pub const RESERVED: i64 = 0;
    pub const UNKNOWN: i64 = 2;
    pub const SMPTE2084: i64 = 16;
    pub const ARIB_STD_B67: i64 = 18;
}

pub mod dv_signal_compatibility {
    pub const NONE: i64 = 0;
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoStreamInfo {
    pub index: i64,
    #[serde(deserialize_with = "null_as_zero")]
    pub height: i64,
    #[serde(deserialize_with = "null_as_zero")]
    pub width: i64,
    #[serde(deserialize_with = "null_as_zero")]
    pub rotation: i64,
    pub codec_name: Option<String>,
    pub profile: Option<i64>,
    pub level: Option<i64>,
    #[serde(deserialize_with = "null_as_zero")]
    pub frame_count: i64,
    pub frame_rate: Option<f64>,
    pub time_base: Option<i64>,
    pub time_base_num: Option<i64>,
    #[serde(deserialize_with = "null_as_zero")]
    pub bitrate: i64,
    #[serde(deserialize_with = "null_as_default_pixel_format")]
    pub pixel_format: String,
    pub color_primaries: i64,
    pub color_matrix: i64,
    pub color_transfer: i64,
    pub dv_profile: Option<i64>,
    pub dv_level: Option<i64>,
    pub dv_bl_signal_compatibility_id: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioStreamInfo {
    pub index: i64,
    pub codec_name: Option<String>,
    pub profile: Option<i64>,
    #[serde(deserialize_with = "null_as_zero")]
    pub bitrate: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoFormat {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format_long_name: Option<String>,
    #[serde(deserialize_with = "null_as_zero_f64")]
    pub duration: f64,
    #[serde(deserialize_with = "null_as_zero")]
    pub bitrate: i64,
    #[serde(default)]
    pub is_fragmented: bool,
}

fn null_as_zero_f64<'de, D: Deserializer<'de>>(deserializer: D) -> Result<f64, D::Error> {
    Ok(Option::<f64>::deserialize(deserializer)?.unwrap_or(0.0))
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoInfo {
    pub format: VideoFormat,
    pub video_streams: Vec<VideoStreamInfo>,
    pub audio_streams: Vec<AudioStreamInfo>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoPacketInfo {
    pub total_duration: i64,
    pub packet_count: i64,
    pub output_frames: i64,
    pub keyframe_pts: Vec<i64>,
    pub keyframe_acc_duration: Vec<i64>,
    pub keyframe_own_duration: Vec<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Progress {
    #[serde(rename = "frameCount")]
    pub frame_count: i64,
    #[serde(rename = "percentInterval")]
    pub percent_interval: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscodeCommand {
    pub input_options: Vec<String>,
    pub output_options: Vec<String>,
    pub two_pass: bool,
    pub progress: Progress,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoInterfaces {
    pub dri: Vec<String>,
    pub mali: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoTuning {
    pub strict_gop: bool,
    pub low_latency: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TranscodeTarget {
    #[serde(rename = "NONE")]
    None,
    #[serde(rename = "AUDIO")]
    Audio,
    #[serde(rename = "VIDEO")]
    Video,
    #[serde(rename = "ALL")]
    All,
}

impl TranscodeTarget {
    pub const fn includes_video(self) -> bool {
        matches!(self, TranscodeTarget::All | TranscodeTarget::Video)
    }

    pub const fn includes_audio(self) -> bool {
        matches!(self, TranscodeTarget::All | TranscodeTarget::Audio)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HlsCommandOptions {
    pub init_filename: String,
    pub input_path: String,
    pub packet_count: f64,
    pub playlist_filename: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seek_seconds: Option<f64>,
    pub segment_duration: f64,
    pub segment_filename: String,
    pub start_segment: f64,
    pub target: TranscodeTarget,
    pub time_base: f64,
    pub time_base_num: f64,
    pub total_duration: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegConfig {
    pub crf: i64,
    pub threads: i64,
    pub preset: String,
    pub target_video_codec: VideoCodec,
    pub accepted_video_codecs: Vec<VideoCodec>,
    pub target_audio_codec: AudioCodec,
    pub accepted_audio_codecs: Vec<AudioCodec>,
    pub accepted_containers: Vec<VideoContainer>,
    pub target_resolution: String,
    pub max_bitrate: String,
    pub bframes: i64,
    pub refs: i64,
    pub gop_size: i64,
    #[serde(rename = "temporalAQ")]
    pub temporal_aq: bool,
    pub cq_mode: CQMode,
    pub two_pass: bool,
    pub preferred_hw_device: String,
    pub transcode: TranscodePolicy,
    pub accel: TranscodeHWAccel,
    pub accel_decode: bool,
    pub tonemap: ToneMapping,
}
