use immich_openapi::{AudioCodec, CQMode, ToneMapping, TranscodeHWAccel, VideoCodec};

use super::js;
use super::types::{
    AudioStreamInfo, FfmpegConfig, HlsCommandOptions, Progress, TranscodeCommand, TranscodeTarget,
    VideoFormat, VideoInterfaces, VideoStreamInfo, VideoTuning, color_matrix, color_primaries,
    color_transfer, dv_signal_compatibility,
};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct CodecError(pub String);

type CodecResult<T> = Result<T, CodecError>;

const PRESETS: [&str; 9] = [
    "veryslow",
    "slower",
    "slow",
    "medium",
    "fast",
    "faster",
    "veryfast",
    "superfast",
    "ultrafast",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoder {
    H264,
    Hevc,
    Vp9,
    Av1,
    Thumbnail,
    NvencSwDecode,
    NvencHwDecode,
    QsvSwDecode,
    QsvHwDecode,
    VaapiSwDecode,
    VaapiHwDecode,
    RkmppSwDecode,
    RkmppHwDecode,
}

impl Encoder {
    pub const fn class_name(self) -> &'static str {
        match self {
            Encoder::H264 => "H264Config",
            Encoder::Hevc => "HEVCConfig",
            Encoder::Vp9 => "VP9Config",
            Encoder::Av1 => "AV1Config",
            Encoder::Thumbnail => "ThumbnailConfig",
            Encoder::NvencSwDecode => "NvencSwDecodeConfig",
            Encoder::NvencHwDecode => "NvencHwDecodeConfig",
            Encoder::QsvSwDecode => "QsvSwDecodeConfig",
            Encoder::QsvHwDecode => "QsvHwDecodeConfig",
            Encoder::VaapiSwDecode => "VaapiSwDecodeConfig",
            Encoder::VaapiHwDecode => "VaapiHwDecodeConfig",
            Encoder::RkmppSwDecode => "RkmppSwDecodeConfig",
            Encoder::RkmppHwDecode => "RkmppHwDecodeConfig",
        }
    }

    const fn is_hw(self) -> bool {
        !matches!(
            self,
            Encoder::H264 | Encoder::Hevc | Encoder::Vp9 | Encoder::Av1 | Encoder::Thumbnail
        )
    }

    const fn is_nvenc(self) -> bool {
        matches!(self, Encoder::NvencSwDecode | Encoder::NvencHwDecode)
    }

    const fn is_qsv(self) -> bool {
        matches!(self, Encoder::QsvSwDecode | Encoder::QsvHwDecode)
    }

    const fn is_vaapi(self) -> bool {
        matches!(self, Encoder::VaapiSwDecode | Encoder::VaapiHwDecode)
    }

    const fn is_rkmpp(self) -> bool {
        matches!(self, Encoder::RkmppSwDecode | Encoder::RkmppHwDecode)
    }

    const fn keeps_stored_orientation(self) -> bool {
        matches!(
            self,
            Encoder::NvencHwDecode
                | Encoder::QsvHwDecode
                | Encoder::VaapiHwDecode
                | Encoder::RkmppHwDecode
        )
    }
}

pub const fn software_video_encoder(codec: VideoCodec) -> &'static str {
    match codec {
        VideoCodec::H264 => "libx264",
        VideoCodec::Hevc => "libx265",
        VideoCodec::Vp9 => "libvpx-vp9",
        VideoCodec::Av1 => "libsvtav1",
    }
}

pub const fn audio_encoder(codec: AudioCodec) -> &'static str {
    match codec {
        AudioCodec::Aac => "aac",
        AudioCodec::Mp3 => "mp3",
        AudioCodec::Opus => "libopus",
        AudioCodec::PcmS16le => "pcm_s16le",
    }
}

pub fn supported_hwa_codecs(accel: TranscodeHWAccel) -> &'static [VideoCodec] {
    match accel {
        TranscodeHWAccel::Nvenc => &[VideoCodec::H264, VideoCodec::Hevc, VideoCodec::Av1],
        TranscodeHWAccel::Rkmpp => &[VideoCodec::H264, VideoCodec::Hevc],
        TranscodeHWAccel::Qsv | TranscodeHWAccel::Vaapi | TranscodeHWAccel::Disabled => &[
            VideoCodec::H264,
            VideoCodec::Hevc,
            VideoCodec::Vp9,
            VideoCodec::Av1,
        ],
    }
}

pub fn is_video_rotated(video: &VideoStreamInfo) -> bool {
    video.rotation.abs() == 90
}

pub fn is_video_vertical(video: &VideoStreamInfo) -> bool {
    (video.height > video.width) != is_video_rotated(video)
}

pub fn get_output_size(video: &VideoStreamInfo, target_res: i64) -> (i64, i64) {
    let factor = video.height.max(video.width) as f64 / video.height.min(video.width) as f64;
    let mut larger = js::round(target_res as f64 * factor) as i64;
    if larger % 2 != 0 {
        larger -= 1;
    }
    if is_video_vertical(video) {
        (target_res, larger)
    } else {
        (larger, target_res)
    }
}

struct CodecLevel {
    max_frame: f64,
    max_rate: f64,
    token: &'static str,
}

const fn level(max_frame: f64, max_rate: f64, token: &'static str) -> CodecLevel {
    CodecLevel {
        max_frame,
        max_rate,
        token,
    }
}

const H264_LEVELS: [CodecLevel; 11] = [
    level(1620.0, 40_500.0, "1e"),
    level(3600.0, 108_000.0, "1f"),
    level(5120.0, 216_000.0, "20"),
    level(8192.0, 245_760.0, "28"),
    level(8704.0, 522_240.0, "2a"),
    level(22_080.0, 589_824.0, "32"),
    level(36_864.0, 983_040.0, "33"),
    level(36_864.0, 2_073_600.0, "34"),
    level(139_264.0, 4_177_920.0, "3c"),
    level(139_264.0, 8_355_840.0, "3d"),
    level(139_264.0, 16_711_680.0, "3e"),
];

const HEVC_LEVELS: [CodecLevel; 10] = [
    level(552_960.0, 16_588_800.0, "L90"),
    level(983_040.0, 33_177_600.0, "L93"),
    level(2_228_224.0, 66_846_720.0, "L120"),
    level(2_228_224.0, 133_693_440.0, "L123"),
    level(8_912_896.0, 267_386_880.0, "L150"),
    level(8_912_896.0, 534_773_760.0, "L153"),
    level(8_912_896.0, 1_069_547_520.0, "L156"),
    level(35_651_584.0, 1_069_547_520.0, "L180"),
    level(35_651_584.0, 2_139_095_040.0, "L183"),
    level(35_651_584.0, 4_278_190_080.0, "L186"),
];

const AV1_LEVELS: [CodecLevel; 10] = [
    level(665_856.0, 19_975_168.0, "04M"),
    level(1_065_024.0, 31_950_336.0, "05M"),
    level(2_359_296.0, 70_778_880.0, "08M"),
    level(2_359_296.0, 141_557_760.0, "09M"),
    level(8_912_896.0, 267_386_880.0, "12M"),
    level(8_912_896.0, 534_773_760.0, "13M"),
    level(8_912_896.0, 1_069_547_520.0, "14M"),
    level(35_651_584.0, 1_069_547_520.0, "16M"),
    level(35_651_584.0, 2_139_095_040.0, "17M"),
    level(35_651_584.0, 4_278_190_080.0, "18M"),
];

fn pick_level(levels: &[CodecLevel], frame: f64, rate: f64) -> &'static str {
    levels
        .iter()
        .find(|level| frame <= level.max_frame && rate <= level.max_rate)
        .or(levels.last())
        .map_or("", |level| level.token)
}

pub fn get_codec_string(
    codec: VideoCodec,
    width: i64,
    height: i64,
    fps: f64,
) -> CodecResult<String> {
    let (width, height) = (width as f64, height as f64);
    match codec {
        VideoCodec::H264 => {
            let macroblocks = (width / 16.0).ceil() * (height / 16.0).ceil();
            Ok(format!(
                "avc1.6400{}",
                pick_level(&H264_LEVELS, macroblocks, macroblocks * fps)
            ))
        }
        VideoCodec::Hevc => {
            let samples = width * height;
            Ok(format!(
                "hvc1.1.6.{}.B0",
                pick_level(&HEVC_LEVELS, samples, samples * fps)
            ))
        }
        VideoCodec::Av1 => {
            let samples = width * height;
            Ok(format!(
                "av01.0.{}.08",
                pick_level(&AV1_LEVELS, samples, samples * fps)
            ))
        }
        VideoCodec::Vp9 => Err(CodecError(format!(
            "Codec '{}' does not support HLS codec strings",
            codec.as_str()
        ))),
    }
}

struct BitrateDistribution {
    max: f64,
    target: f64,
    min: f64,
    unit: String,
}

impl BitrateDistribution {
    fn max(&self) -> String {
        format!("{}{}", js::number(self.max), self.unit)
    }

    fn target(&self) -> String {
        format!("{}{}", js::number(self.target), self.unit)
    }

    fn min(&self) -> String {
        format!("{}{}", js::number(self.min), self.unit)
    }

    fn double_max(&self) -> String {
        format!("{}{}", js::number(self.max * 2.0), self.unit)
    }
}

fn strings<const N: usize>(values: [&str; N]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct CodecConfig {
    pub encoder: Encoder,
    config: FfmpegConfig,
    tune: VideoTuning,
    interfaces: VideoInterfaces,
    device: String,
}

impl CodecConfig {
    pub fn create(
        config: &FfmpegConfig,
        interfaces: &VideoInterfaces,
        tune: Option<VideoTuning>,
    ) -> CodecResult<Self> {
        let tune = tune.unwrap_or_default();
        if config.accel == TranscodeHWAccel::Disabled {
            let encoder = match config.target_video_codec {
                VideoCodec::H264 => Encoder::H264,
                VideoCodec::Hevc => Encoder::Hevc,
                VideoCodec::Vp9 => Encoder::Vp9,
                VideoCodec::Av1 => Encoder::Av1,
            };
            return Ok(Self::new(encoder, config, interfaces, tune, String::new()));
        }

        let supported = supported_hwa_codecs(config.accel);
        if !supported.contains(&config.target_video_codec) {
            return Err(CodecError(format!(
                "{} acceleration does not support codec '{}'. Supported codecs: {}",
                config.accel.as_str().to_uppercase(),
                config.target_video_codec.as_str().to_uppercase(),
                supported
                    .iter()
                    .map(|codec| codec.as_str())
                    .collect::<Vec<_>>()
                    .join(",")
            )));
        }

        let encoder = match (config.accel, config.accel_decode) {
            (TranscodeHWAccel::Nvenc, true) => Encoder::NvencHwDecode,
            (TranscodeHWAccel::Nvenc, false) => Encoder::NvencSwDecode,
            (TranscodeHWAccel::Qsv, true) => Encoder::QsvHwDecode,
            (TranscodeHWAccel::Qsv, false) => Encoder::QsvSwDecode,
            (TranscodeHWAccel::Vaapi, true) => Encoder::VaapiHwDecode,
            (TranscodeHWAccel::Vaapi, false) => Encoder::VaapiSwDecode,
            (TranscodeHWAccel::Rkmpp, true) => Encoder::RkmppHwDecode,
            (TranscodeHWAccel::Rkmpp, false) => Encoder::RkmppSwDecode,
            (TranscodeHWAccel::Disabled, _) => {
                return Err(CodecError(
                    "DISABLED acceleration is unsupported".to_owned(),
                ));
            }
        };
        let device = if encoder.is_nvenc() {
            "0".to_owned()
        } else {
            get_device(config, interfaces)?
        };
        Ok(Self::new(encoder, config, interfaces, tune, device))
    }

    pub fn thumbnail(config: &FfmpegConfig) -> Self {
        Self::new(
            Encoder::Thumbnail,
            config,
            &VideoInterfaces::default(),
            VideoTuning::default(),
            String::new(),
        )
    }

    fn new(
        encoder: Encoder,
        config: &FfmpegConfig,
        interfaces: &VideoInterfaces,
        tune: VideoTuning,
        device: String,
    ) -> Self {
        Self {
            encoder,
            config: config.clone(),
            tune,
            interfaces: interfaces.clone(),
            device,
        }
    }

    pub fn get_command(
        &self,
        target: TranscodeTarget,
        video: &VideoStreamInfo,
        audio: Option<&AudioStreamInfo>,
        format: Option<&VideoFormat>,
    ) -> CodecResult<TranscodeCommand> {
        let mut output_options = self.get_base_output_options(target, video, audio);
        output_options.extend(self.get_preset_options()?);
        output_options.extend(self.get_bitrate_options());
        output_options.extend(self.get_encoder_options());
        output_options.extend(strings([
            "-movflags",
            "faststart",
            "-fps_mode",
            "passthrough",
            "-enc_time_base:v",
            "filter",
            "-v",
            "verbose",
        ]));
        if target.includes_video() {
            let filters = self.get_filter_options(video);
            if !filters.is_empty() {
                output_options.push("-vf".to_owned());
                output_options.push(filters.join(","));
            }
        }
        Ok(TranscodeCommand {
            input_options: self.get_base_input_options(video, format),
            output_options,
            two_pass: self.eligible_for_two_pass(),
            progress: Progress {
                frame_count: video.frame_count,
                percent_interval: 5,
            },
        })
    }

    pub fn get_hls_command(
        &self,
        options: &HlsCommandOptions,
        video: &VideoStreamInfo,
        audio: Option<&AudioStreamInfo>,
    ) -> CodecResult<Vec<String>> {
        let mut args = self.get_base_input_options(video, None);
        if let Some(seek) = options
            .seek_seconds
            .filter(|seek| *seek != 0.0 && !seek.is_nan())
        {
            args.push("-ss".to_owned());
            args.push(js::number(seek));
        }
        args.extend(strings(["-nostdin", "-nostats", "-i"]));
        args.push(options.input_path.clone());
        args.extend(self.get_base_output_options(options.target, video, audio));
        args.extend(self.get_preset_options()?);
        args.extend(self.get_bitrate_options());
        args.extend(self.get_encoder_options());
        args.extend(strings(["-copyts", "-r"]));
        args.push(format!(
            "{}/{}",
            js::number(options.packet_count * options.time_base),
            js::number(options.total_duration * options.time_base_num)
        ));
        args.extend(strings([
            "-avoid_negative_ts",
            "disabled",
            "-f",
            "hls",
            "-hls_time",
        ]));
        args.push(js::number(options.segment_duration));
        args.extend(strings([
            "-hls_list_size",
            "0",
            "-hls_segment_type",
            "fmp4",
            "-hls_fmp4_init_filename",
        ]));
        args.push(options.init_filename.clone());
        args.extend(strings([
            "-hls_segment_options",
            "movflags=+frag_discont",
            "-hls_flags",
            "temp_file",
            "-hls_segment_filename",
        ]));
        args.push(options.segment_filename.clone());
        args.push("-start_number".to_owned());
        args.push(js::number(options.start_segment));
        if options.target.includes_video() {
            let filters = self.get_filter_options(video);
            if !filters.is_empty() {
                args.push("-vf".to_owned());
                args.push(filters.join(","));
            }
        }
        args.push(options.playlist_filename.clone());
        Ok(args)
    }

    fn get_base_input_options(
        &self,
        video: &VideoStreamInfo,
        format: Option<&VideoFormat>,
    ) -> Vec<String> {
        let device = self.device.clone();
        match self.encoder {
            Encoder::H264 | Encoder::Hevc | Encoder::Vp9 | Encoder::Av1 => {
                self.get_input_thread_options()
            }
            Encoder::Thumbnail => thumbnail_input_options(video, format),
            Encoder::NvencSwDecode => vec![
                "-init_hw_device".to_owned(),
                format!("cuda=cuda:{device}"),
                "-filter_hw_device".to_owned(),
                "cuda".to_owned(),
            ],
            Encoder::NvencHwDecode => {
                let mut options = strings([
                    "-hwaccel",
                    "cuda",
                    "-hwaccel_output_format",
                    "cuda",
                    "-noautorotate",
                ]);
                options.extend(self.get_input_thread_options());
                options
            }
            Encoder::QsvSwDecode => vec![
                "-init_hw_device".to_owned(),
                format!("qsv=hw,child_device={device}"),
                "-filter_hw_device".to_owned(),
                "hw".to_owned(),
            ],
            Encoder::QsvHwDecode => {
                let mut options = strings([
                    "-hwaccel",
                    "qsv",
                    "-hwaccel_output_format",
                    "qsv",
                    "-async_depth",
                    "4",
                    "-noautorotate",
                    "-qsv_device",
                ]);
                options.push(device);
                options.extend(self.get_input_thread_options());
                options
            }
            Encoder::VaapiSwDecode => vec![
                "-init_hw_device".to_owned(),
                format!("vaapi=accel:{device}"),
                "-filter_hw_device".to_owned(),
                "accel".to_owned(),
            ],
            Encoder::VaapiHwDecode => {
                let mut options = strings([
                    "-hwaccel",
                    "vaapi",
                    "-hwaccel_output_format",
                    "vaapi",
                    "-noautorotate",
                    "-hwaccel_device",
                ]);
                options.push(device);
                options.extend(self.get_input_thread_options());
                options
            }
            Encoder::RkmppSwDecode => Vec::new(),
            Encoder::RkmppHwDecode => strings([
                "-hwaccel",
                "rkmpp",
                "-hwaccel_output_format",
                "drm_prime",
                "-afbc",
                "rga",
                "-noautorotate",
            ]),
        }
    }

    fn get_base_output_options(
        &self,
        target: TranscodeTarget,
        video: &VideoStreamInfo,
        audio: Option<&AudioStreamInfo>,
    ) -> Vec<String> {
        match self.encoder {
            Encoder::Thumbnail => strings([
                "-frames:v",
                "1",
                "-c:v",
                "png",
                "-compression_level",
                "0",
                "-f",
                "image2pipe",
            ]),
            Encoder::NvencSwDecode | Encoder::NvencHwDecode => {
                let mut options = strings([
                    "-tune",
                    "hq",
                    "-qmin",
                    "0",
                    "-rc-lookahead",
                    "20",
                    "-i_qfactor",
                    "0.75",
                ]);
                options.extend(self.base_output_options(target, video, audio));
                if self.get_bframes() > 0 {
                    options.extend(strings(["-b_ref_mode", "middle", "-b_qfactor", "1.1"]));
                }
                if self.config.temporal_aq {
                    options.extend(strings(["-temporal-aq", "1"]));
                }
                options
            }
            Encoder::QsvSwDecode | Encoder::QsvHwDecode => {
                let mut options = self.base_output_options(target, video, audio);
                if self.config.target_video_codec == VideoCodec::Vp9 {
                    options.extend(strings(["-low_power", "1"]));
                }
                options
            }
            _ => self.base_output_options(target, video, audio),
        }
    }

    fn base_output_options(
        &self,
        target: TranscodeTarget,
        video: &VideoStreamInfo,
        audio: Option<&AudioStreamInfo>,
    ) -> Vec<String> {
        let video_codec = if target.includes_video() {
            self.get_video_codec()
        } else {
            "copy".to_owned()
        };
        let audio_codec = if target.includes_audio() {
            audio_encoder(self.config.target_audio_codec).to_owned()
        } else {
            "copy".to_owned()
        };
        let is_copy = video_codec == "copy";
        let mut options = vec![
            "-c:v".to_owned(),
            video_codec,
            "-c:a".to_owned(),
            audio_codec,
            "-map".to_owned(),
            format!("0:{}", video.index),
            "-map_metadata".to_owned(),
            "-1".to_owned(),
        ];
        if let Some(audio) = audio {
            options.push("-map".to_owned());
            options.push(format!("0:{}", audio.index));
            if target.includes_audio() {
                options.push("-ac".to_owned());
                options.push("2".to_owned());
            }
        }
        if self.get_bframes() > -1 {
            options.push("-bf".to_owned());
            options.push(self.get_bframes().to_string());
        }
        if self.get_refs() > 0 {
            options.push("-refs".to_owned());
            options.push(self.get_refs().to_string());
        }
        if self.get_gop_size() > 0 {
            options.push("-g".to_owned());
            options.push(self.get_gop_size().to_string());
            if self.tune.strict_gop {
                options.push("-keyint_min".to_owned());
                options.push(self.get_gop_size().to_string());
            }
        }
        let is_hvc = self.config.target_video_codec == VideoCodec::Hevc
            && (!is_copy || video.codec_name.as_deref() == Some("hevc"));
        if is_hvc {
            options.push("-tag:v".to_owned());
            options.push("hvc1".to_owned());
        }
        options
    }

    fn get_encoder_options(&self) -> Vec<String> {
        match self.encoder {
            Encoder::H264 => {
                let mut out = self.get_output_thread_options();
                if self.tune.strict_gop {
                    out.extend(strings(["-sc_threshold:v", "0"]));
                }
                if self.config.threads == 1 {
                    out.extend(strings(["-x264-params", "frame-threads=1:pools=none"]));
                }
                out
            }
            Encoder::Hevc => {
                let mut out = self.get_output_thread_options();
                let mut params: Vec<&str> = Vec::new();
                if self.tune.strict_gop {
                    params.extend(["no-scenecut=1", "no-open-gop=1"]);
                }
                if self.config.threads == 1 {
                    params.extend(["frame-threads=1", "pools=none"]);
                }
                if !params.is_empty() {
                    out.push("-x265-params".to_owned());
                    out.push(params.join(":"));
                }
                out
            }
            Encoder::Vp9 => {
                let mut out = strings(["-row-mt", "1"]);
                out.extend(self.get_output_thread_options());
                out
            }
            Encoder::Av1 => {
                let mut params: Vec<String> = Vec::new();
                if self.tune.low_latency {
                    params.extend(strings([
                        "hierarchical-levels=3",
                        "lookahead=0",
                        "enable-tf=0",
                    ]));
                }
                if self.config.threads > 0 {
                    params.push(format!("lp={}", self.config.threads));
                }
                let bitrates = self.get_bitrate_distribution();
                if bitrates.max > 0.0 {
                    params.push(format!("mbr={}", bitrates.max()));
                }
                if params.is_empty() {
                    Vec::new()
                } else {
                    vec!["-svtav1-params".to_owned(), params.join(":")]
                }
            }
            Encoder::NvencSwDecode => {
                let mut out = self.get_output_thread_options();
                if self.tune.strict_gop {
                    out.extend(strings(["-forced-idr", "1"]));
                }
                out
            }
            Encoder::NvencHwDecode => {
                if self.tune.strict_gop {
                    strings(["-forced-idr", "1"])
                } else {
                    Vec::new()
                }
            }
            Encoder::QsvSwDecode
            | Encoder::QsvHwDecode
            | Encoder::VaapiSwDecode
            | Encoder::VaapiHwDecode => {
                let mut out = self.get_output_thread_options();
                if self.tune.strict_gop {
                    out.extend(strings(["-idr_interval", "0"]));
                }
                out
            }
            Encoder::Thumbnail | Encoder::RkmppSwDecode | Encoder::RkmppHwDecode => Vec::new(),
        }
    }

    fn get_filter_options(&self, video: &VideoStreamInfo) -> Vec<String> {
        match self.encoder {
            Encoder::Thumbnail => {
                let mut filters = Vec::new();
                if video.dv_bl_signal_compatibility_id == Some(dv_signal_compatibility::NONE) {
                    filters.push(
                        "tonemapx=tonemap=none:p=bt2020:t=smpte2084:m=bt2020:r=pc:format=yuv420p10le".to_owned(),
                    );
                }
                filters.extend(strings([
                    "scale=flags=accurate_rnd+full_chroma_int:out_range=pc",
                    "format=rgb48be",
                ]));
                filters
            }
            Encoder::NvencSwDecode => {
                let mut options = self.get_tone_mapping(video);
                options.push("hwupload_cuda".to_owned());
                if self.should_scale(video) {
                    options.push(format!(
                        "scale_cuda={}:format=nv12",
                        self.get_scaling(video)
                    ));
                }
                options
            }
            Encoder::NvencHwDecode => {
                let mut options = Vec::new();
                let tonemap = self.get_tone_mapping(video);
                if self.should_scale(video)
                    || (tonemap.is_empty() && !video.pixel_format.ends_with("420p"))
                {
                    options.push(format!("scale_cuda={}", self.get_scaling(video)));
                }
                options.extend(tonemap);
                if let Some(last) = options.last_mut() {
                    last.push_str(":format=nv12");
                }
                options
            }
            Encoder::QsvSwDecode => {
                let mut options = self.get_tone_mapping(video);
                options.push("hwupload=extra_hw_frames=64".to_owned());
                if self.should_scale(video) {
                    options.push(format!(
                        "scale_qsv={}:mode=hq:format=nv12",
                        self.get_scaling(video)
                    ));
                }
                options
            }
            Encoder::QsvHwDecode => {
                let mut options = Vec::new();
                let tonemap = self.get_tone_mapping(video);
                if tonemap.is_empty() && !video.pixel_format.ends_with("420p") {
                    options.push(format!(
                        "scale_qsv={}:async_depth=4:mode=hq:format=nv12",
                        self.get_scaling(video)
                    ));
                } else if self.should_scale(video) {
                    options.push(format!(
                        "scale_qsv={}:async_depth=4:mode=hq",
                        self.get_scaling(video)
                    ));
                }
                options.extend(tonemap);
                options
            }
            Encoder::VaapiSwDecode => {
                let mut options = self.get_tone_mapping(video);
                options.push("hwupload=extra_hw_frames=64".to_owned());
                if self.should_scale(video) {
                    options.push(format!(
                        "scale_vaapi={}:mode=hq:format=nv12",
                        self.get_scaling(video)
                    ));
                }
                options
            }
            Encoder::VaapiHwDecode => {
                let mut options = Vec::new();
                let tonemap = self.get_tone_mapping(video);
                if tonemap.is_empty() && !video.pixel_format.ends_with("420p") {
                    options.push(format!(
                        "scale_vaapi={}:mode=hq:format=nv12",
                        self.get_scaling(video)
                    ));
                } else if self.should_scale(video) {
                    options.push(format!("scale_vaapi={}:mode=hq", self.get_scaling(video)));
                }
                options.extend(tonemap);
                options
            }
            Encoder::RkmppHwDecode => self.rkmpp_hw_filter_options(video),
            Encoder::H264
            | Encoder::Hevc
            | Encoder::Vp9
            | Encoder::Av1
            | Encoder::RkmppSwDecode => {
                let mut options = Vec::new();
                if self.should_scale(video) {
                    options.push(format!("scale={}", self.get_scaling(video)));
                }
                let tonemap = self.get_tone_mapping(video);
                if !tonemap.is_empty() {
                    options.extend(tonemap);
                } else if !video.pixel_format.ends_with("420p") {
                    options.push("format=yuv420p".to_owned());
                }
                options
            }
        }
    }

    fn rkmpp_hw_filter_options(&self, video: &VideoStreamInfo) -> Vec<String> {
        let tonemap = self.config.tonemap.as_str();
        if self.should_tone_map(video) {
            let (primaries, transfer, matrix) = COLORS;
            let scaling = self.get_scaling(video);
            if self.interfaces.mali {
                return vec![
                    format!("scale_rkrga={scaling}:format=p010:afbc=1:async_depth=4"),
                    "hwmap=derive_device=opencl:mode=read".to_owned(),
                    format!(
                        "tonemap_opencl=format=nv12:r=pc:p={primaries}:t={transfer}:m={matrix}:tonemap={tonemap}:desat=0:tonemap_mode=lum:peak=100"
                    ),
                    "hwmap=derive_device=rkmpp:mode=write:reverse=1".to_owned(),
                    "format=drm_prime".to_owned(),
                ];
            }
            return vec![
                format!("scale_rkrga={scaling}:format=p010:afbc=1:async_depth=4"),
                "hwdownload".to_owned(),
                "format=p010".to_owned(),
                format!(
                    "tonemapx=tonemap={tonemap}:desat=0:p={primaries}:t={transfer}:m={matrix}:r=pc:peak=100:format=yuv420p"
                ),
                "hwupload".to_owned(),
            ];
        }
        if self.should_scale(video) {
            return vec![format!(
                "scale_rkrga={}:format=nv12:afbc=1:async_depth=4",
                self.get_scaling(video)
            )];
        }
        Vec::new()
    }

    fn get_tone_mapping(&self, video: &VideoStreamInfo) -> Vec<String> {
        match self.encoder {
            Encoder::QsvSwDecode | Encoder::VaapiSwDecode => {
                let mut options = self.base_tone_mapping(video, "nv12");
                if options.is_empty() && video.pixel_format != "nv12" {
                    options.push("format=nv12".to_owned());
                }
                options
            }
            Encoder::NvencHwDecode => {
                if !self.should_tone_map(video) {
                    return Vec::new();
                }
                let (primaries, transfer, matrix) = COLORS;
                let options = [
                    "desat=0".to_owned(),
                    format!("matrix={matrix}"),
                    format!("primaries={primaries}"),
                    "range=pc".to_owned(),
                    format!("tonemap={}", self.config.tonemap.as_str()),
                    "tonemap_mode=lum".to_owned(),
                    format!("transfer={transfer}"),
                    "peak=100".to_owned(),
                ];
                vec![format!("tonemap_cuda={}", options.join(":"))]
            }
            Encoder::QsvHwDecode | Encoder::VaapiHwDecode => {
                if !self.should_tone_map(video) {
                    return Vec::new();
                }
                let (primaries, transfer, matrix) = COLORS;
                let options = [
                    "desat=0".to_owned(),
                    "format=nv12".to_owned(),
                    format!("matrix={matrix}"),
                    format!("primaries={primaries}"),
                    format!("transfer={transfer}"),
                    "range=pc".to_owned(),
                    format!("tonemap={}", self.config.tonemap.as_str()),
                    "tonemap_mode=lum".to_owned(),
                    "peak=100".to_owned(),
                ];
                let device = if self.encoder == Encoder::QsvHwDecode {
                    "qsv"
                } else {
                    "vaapi"
                };
                vec![
                    "hwmap=derive_device=opencl".to_owned(),
                    format!("tonemap_opencl={}", options.join(":")),
                    format!("hwmap=derive_device={device}:reverse=1,format={device}"),
                ]
            }
            _ => self.base_tone_mapping(video, "yuv420p"),
        }
    }

    fn base_tone_mapping(&self, video: &VideoStreamInfo, format: &str) -> Vec<String> {
        if !self.should_tone_map(video) {
            return Vec::new();
        }
        let (primaries, transfer, matrix) = COLORS;
        vec![format!(
            "tonemapx=tonemap={}:desat=0:p={primaries}:t={transfer}:m={matrix}:r=pc:peak=100:format={format}",
            self.config.tonemap.as_str()
        )]
    }

    fn get_preset_options(&self) -> CodecResult<Vec<String>> {
        let index = self.get_preset_index();
        Ok(match self.encoder {
            Encoder::Thumbnail => Vec::new(),
            Encoder::Vp9 => {
                let speed = index.min(5);
                if speed >= 0 {
                    vec!["-cpu-used".to_owned(), speed.to_string()]
                } else {
                    Vec::new()
                }
            }
            Encoder::Av1 => {
                let speed = index + 4;
                if speed >= 0 {
                    vec!["-preset".to_owned(), speed.to_string()]
                } else {
                    Vec::new()
                }
            }
            Encoder::NvencSwDecode | Encoder::NvencHwDecode => {
                if index < 0 {
                    Vec::new()
                } else {
                    vec!["-preset".to_owned(), format!("p{}", 7 - index.min(6))]
                }
            }
            Encoder::QsvSwDecode | Encoder::QsvHwDecode => {
                if index < 0 {
                    Vec::new()
                } else {
                    vec!["-preset".to_owned(), (index.min(6) + 1).to_string()]
                }
            }
            Encoder::VaapiSwDecode | Encoder::VaapiHwDecode => {
                if index < 0 {
                    Vec::new()
                } else {
                    vec![
                        "-compression_level".to_owned(),
                        (index.min(6) + 1).to_string(),
                    ]
                }
            }
            Encoder::RkmppSwDecode | Encoder::RkmppHwDecode => match self.config.target_video_codec
            {
                VideoCodec::H264 => strings(["-level", "51"]),
                VideoCodec::Hevc => strings(["-level", "153"]),
                codec => {
                    return Err(CodecError(format!(
                        "Incompatible video codec for RKMPP: {}",
                        codec.as_str()
                    )));
                }
            },
            Encoder::H264 | Encoder::Hevc => vec!["-preset".to_owned(), self.config.preset.clone()],
        })
    }

    fn quality_flag(&self) -> &'static str {
        if self.use_cqp() { "-q:v" } else { "-crf" }
    }

    fn get_bitrate_options(&self) -> Vec<String> {
        let bitrates = self.get_bitrate_distribution();
        let crf = self.config.crf.to_string();
        match self.encoder {
            Encoder::Thumbnail => Vec::new(),
            Encoder::Vp9 => {
                if bitrates.max > 0.0 && self.eligible_for_two_pass() {
                    vec![
                        "-b:v".to_owned(),
                        bitrates.target(),
                        "-minrate".to_owned(),
                        bitrates.min(),
                        "-maxrate".to_owned(),
                        bitrates.max(),
                    ]
                } else {
                    vec![
                        self.quality_flag().to_owned(),
                        crf,
                        "-b:v".to_owned(),
                        bitrates.max(),
                    ]
                }
            }
            Encoder::Av1 => vec!["-crf".to_owned(), crf],
            Encoder::NvencSwDecode | Encoder::NvencHwDecode => {
                if bitrates.max > 0.0 && self.config.two_pass {
                    vec![
                        "-b:v".to_owned(),
                        bitrates.target(),
                        "-maxrate".to_owned(),
                        bitrates.max(),
                        "-bufsize".to_owned(),
                        bitrates.target(),
                        "-multipass".to_owned(),
                        "2".to_owned(),
                    ]
                } else if bitrates.max > 0.0 {
                    vec![
                        "-cq:v".to_owned(),
                        crf,
                        "-maxrate".to_owned(),
                        bitrates.max(),
                        "-bufsize".to_owned(),
                        bitrates.target(),
                    ]
                } else {
                    vec!["-cq:v".to_owned(), crf]
                }
            }
            Encoder::QsvSwDecode | Encoder::QsvHwDecode => {
                let flag = if self.use_cqp() {
                    "-q:v"
                } else {
                    "-global_quality:v"
                };
                let mut options = vec![flag.to_owned(), crf];
                if bitrates.max > 0.0 {
                    if !self.use_cqp() {
                        options.push("-b:v".to_owned());
                        options.push(bitrates.target());
                    }
                    options.push("-maxrate".to_owned());
                    options.push(bitrates.max());
                    options.push("-bufsize".to_owned());
                    options.push(bitrates.double_max());
                }
                options
            }
            Encoder::VaapiSwDecode | Encoder::VaapiHwDecode => {
                let mut options = Vec::new();
                if self.config.target_video_codec == VideoCodec::Vp9 {
                    options.extend(strings(["-bsf:v", "vp9_raw_reorder,vp9_superframe"]));
                }
                if bitrates.max > 0.0 {
                    options.extend([
                        "-b:v".to_owned(),
                        bitrates.target(),
                        "-maxrate".to_owned(),
                        bitrates.max(),
                        "-minrate".to_owned(),
                        bitrates.min(),
                        "-rc_mode".to_owned(),
                        "3".to_owned(),
                    ]);
                } else if self.use_cqp() {
                    options.extend([
                        "-qp:v".to_owned(),
                        crf.clone(),
                        "-global_quality:v".to_owned(),
                        crf,
                        "-rc_mode".to_owned(),
                        "1".to_owned(),
                    ]);
                } else {
                    options.extend([
                        "-global_quality:v".to_owned(),
                        crf,
                        "-rc_mode".to_owned(),
                        "4".to_owned(),
                    ]);
                }
                options
            }
            Encoder::RkmppSwDecode | Encoder::RkmppHwDecode => {
                let bitrate = self.get_max_bitrate_value();
                if bitrate > 0 {
                    vec![
                        "-rc_mode".to_owned(),
                        "AVBR".to_owned(),
                        "-b:v".to_owned(),
                        format!("{bitrate}{}", self.get_bitrate_unit()),
                    ]
                } else {
                    vec![
                        "-rc_mode".to_owned(),
                        "CQP".to_owned(),
                        "-qp_init".to_owned(),
                        crf,
                    ]
                }
            }
            Encoder::H264 | Encoder::Hevc => {
                if self.eligible_for_two_pass() {
                    vec![
                        "-b:v".to_owned(),
                        bitrates.target(),
                        "-minrate".to_owned(),
                        bitrates.min(),
                        "-maxrate".to_owned(),
                        bitrates.max(),
                    ]
                } else if bitrates.max > 0.0 {
                    vec![
                        self.quality_flag().to_owned(),
                        crf,
                        "-maxrate".to_owned(),
                        bitrates.max(),
                        "-bufsize".to_owned(),
                        bitrates.double_max(),
                    ]
                } else {
                    vec![self.quality_flag().to_owned(), crf]
                }
            }
        }
    }

    fn get_input_thread_options(&self) -> Vec<String> {
        match self.encoder {
            Encoder::NvencHwDecode | Encoder::QsvHwDecode | Encoder::VaapiHwDecode => {
                strings(["-threads", "1"])
            }
            _ => Vec::new(),
        }
    }

    fn get_output_thread_options(&self) -> Vec<String> {
        if self.config.threads <= 0 {
            Vec::new()
        } else {
            vec!["-threads".to_owned(), self.config.threads.to_string()]
        }
    }

    pub fn eligible_for_two_pass(&self) -> bool {
        match self.encoder {
            Encoder::Thumbnail | Encoder::RkmppSwDecode | Encoder::RkmppHwDecode => false,
            Encoder::Vp9 | Encoder::Av1 => self.config.two_pass,
            _ => {
                if !self.config.two_pass || self.config.accel != TranscodeHWAccel::Disabled {
                    return false;
                }
                self.is_bitrate_constrained()
            }
        }
    }

    fn get_bitrate_distribution(&self) -> BitrateDistribution {
        let max = self.get_max_bitrate_value() as f64;
        let target = (max / 1.45).ceil();
        BitrateDistribution {
            max,
            target,
            min: target / 2.0,
            unit: self.get_bitrate_unit(),
        }
    }

    fn get_target_resolution(&self, video: &VideoStreamInfo) -> Option<i64> {
        let target = if self.config.target_resolution == "original" {
            Some(video.height.min(video.width))
        } else {
            js::parse_int(&self.config.target_resolution)
        };
        target.map(|target| if target % 2 != 0 { target - 1 } else { target })
    }

    fn should_scale(&self, video: &VideoStreamInfo) -> bool {
        let is_odd = video.height % 2 != 0 || video.width % 2 != 0;
        let is_larger = self
            .get_target_resolution(video)
            .is_some_and(|target| video.height.min(video.width) > target);
        is_odd || is_larger
    }

    fn should_tone_map(&self, video: &VideoStreamInfo) -> bool {
        self.config.tonemap != ToneMapping::Disabled
            && (video.color_transfer == color_transfer::SMPTE2084
                || video.color_transfer == color_transfer::ARIB_STD_B67)
    }

    fn get_scaling(&self, video: &VideoStreamInfo) -> String {
        let mult = if self.encoder.is_qsv() { 1 } else { 2 };
        let target = self
            .get_target_resolution(video)
            .map_or_else(|| "NaN".to_owned(), |target| target.to_string());
        if self.is_frame_vertical(video) {
            format!("{target}:-{mult}")
        } else {
            format!("-{mult}:{target}")
        }
    }

    fn is_frame_vertical(&self, video: &VideoStreamInfo) -> bool {
        if self.encoder.keeps_stored_orientation() {
            video.height > video.width
        } else {
            is_video_vertical(video)
        }
    }

    fn is_bitrate_constrained(&self) -> bool {
        self.get_max_bitrate_value() > 0
    }

    fn get_bitrate_unit(&self) -> String {
        let max = self.get_max_bitrate_value().to_string();
        let trimmed: Vec<char> = self.config.max_bitrate.trim().chars().collect();
        let unit: String = trimmed.iter().skip(max.chars().count()).collect();
        if unit.is_empty() {
            "k".to_owned()
        } else {
            unit
        }
    }

    fn get_max_bitrate_value(&self) -> i64 {
        js::parse_int(&self.config.max_bitrate).unwrap_or(0)
    }

    fn get_preset_index(&self) -> i64 {
        PRESETS
            .iter()
            .position(|preset| *preset == self.config.preset)
            .map_or(-1, |index| index as i64)
    }

    fn get_video_codec(&self) -> String {
        if self.encoder.is_rkmpp() {
            return format!("{}_rkmpp", self.config.target_video_codec.as_str());
        }
        if self.encoder.is_hw() {
            return format!(
                "{}_{}",
                self.config.target_video_codec.as_str(),
                self.config.accel.as_str()
            );
        }
        software_video_encoder(self.config.target_video_codec).to_owned()
    }

    fn get_bframes(&self) -> i64 {
        if self.encoder.is_qsv() && self.config.bframes < 0 {
            return 7;
        }
        self.config.bframes
    }

    fn get_refs(&self) -> i64 {
        if self.encoder.is_nvenc() {
            let bframes = self.get_bframes();
            if bframes > 0 && bframes < 3 && self.config.refs < 3 {
                return 0;
            }
            return self.config.refs;
        }
        if self.encoder.is_qsv() && self.config.refs <= 0 {
            return 5;
        }
        self.config.refs
    }

    fn get_gop_size(&self) -> i64 {
        if self.encoder.is_hw() && self.config.gop_size <= 0 {
            return 256;
        }
        self.config.gop_size
    }

    fn use_cqp(&self) -> bool {
        if self.encoder.is_qsv() {
            return self.config.cq_mode == CQMode::Cqp
                || self.config.target_video_codec == VideoCodec::Vp9;
        }
        if self.encoder.is_vaapi() {
            return self.config.cq_mode != CQMode::Icq
                || self.config.target_video_codec == VideoCodec::Vp9;
        }
        self.config.cq_mode == CQMode::Cqp
    }
}

const COLORS: (&str, &str, &str) = ("bt709", "bt709", "bt709");

fn thumbnail_input_options(video: &VideoStreamInfo, format: Option<&VideoFormat>) -> Vec<String> {
    let mut options = if format.and_then(|format| format.format_name.as_deref()) == Some("mpegts") {
        strings(["-sws_flags", "accurate_rnd+full_chroma_int"])
    } else {
        strings([
            "-skip_frame",
            "nointra",
            "-sws_flags",
            "accurate_rnd+full_chroma_int",
        ])
    };
    let mut overrides = Vec::new();
    if video.color_primaries == color_primaries::RESERVED {
        overrides.push("colour_primaries=1");
    }
    if video.color_matrix == color_matrix::RESERVED {
        overrides.push("matrix_coefficients=1");
    }
    if video.color_transfer == color_transfer::RESERVED {
        overrides.push("transfer_characteristics=1");
    }
    if !overrides.is_empty() {
        options.push(format!("-bsf:{}", video.index));
        options.push(format!(
            "{}_metadata={}",
            video.codec_name.as_deref().unwrap_or("null"),
            overrides.join(":")
        ));
    }
    options
}

fn get_device(config: &FfmpegConfig, interfaces: &VideoInterfaces) -> CodecResult<String> {
    let dri = &interfaces.dri;
    if config.preferred_hw_device == "auto" {
        if dri.is_empty() {
            return Err(CodecError(
                "No /dev/dri devices found. If using Docker, make sure at least one /dev/dri device is mounted"
                    .to_owned(),
            ));
        }
        let device = dri
            .iter()
            .filter(|device| device.starts_with("renderD") || device.starts_with("card"))
            .fold(None::<&String>, |best, device| match best {
                Some(best) if js::locale_compare(best, device).is_lt() => Some(device),
                Some(best) => Some(best),
                None => Some(device),
            })
            .ok_or_else(|| CodecError("Reduce of empty array with no initial value".to_owned()))?;
        return Ok(format!("/dev/dri/{device}"));
    }

    let name = config.preferred_hw_device.replacen("/dev/dri/", "", 1);
    if !dri.contains(&name) {
        return Err(CodecError(format!(
            "Device '{name}' does not exist. If using Docker, make sure this device is mounted"
        )));
    }
    Ok(format!("/dev/dri/{name}"))
}

pub fn hls_seek_seconds(
    packet_count: f64,
    total_duration: f64,
    time_base: f64,
    time_base_num: f64,
    segment_duration: f64,
    start_segment: f64,
) -> (f64, f64) {
    let fps = (packet_count * time_base) / (total_duration * time_base_num);
    let gop = (segment_duration * fps).ceil();
    let seek_tick = ((((start_segment * gop - 0.5) / fps) * time_base) / time_base_num).ceil();
    let seek = if start_segment > 0.0 {
        (seek_tick * time_base_num) / time_base
    } else {
        0.0
    };
    (gop, seek)
}
