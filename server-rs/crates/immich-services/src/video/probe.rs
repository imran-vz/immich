use std::process::Stdio;

use indexmap::IndexMap;
use tokio::io::AsyncReadExt;
use tokio::process::Command;

use super::ffmpeg::{FfmpegError, ffprobe_path};
use super::js;
use super::types::{
    AudioStreamInfo, VideoFormat, VideoInfo, VideoPacketInfo, VideoStreamInfo, color_matrix,
    color_primaries, color_transfer,
};

#[derive(Debug, Clone, PartialEq)]
pub enum ProbeValue {
    Number(f64),
    Text(String),
}

impl ProbeValue {
    fn as_js_string(&self) -> String {
        match self {
            ProbeValue::Number(value) => js::number(*value),
            ProbeValue::Text(value) => value.clone(),
        }
    }

    fn as_text(&self) -> Option<&str> {
        match self {
            ProbeValue::Text(value) => Some(value),
            ProbeValue::Number(_) => None,
        }
    }

    fn is_truthy(&self) -> bool {
        match self {
            ProbeValue::Number(value) => *value != 0.0 && !value.is_nan(),
            ProbeValue::Text(value) => !value.is_empty(),
        }
    }

    fn as_number(&self) -> Option<f64> {
        match self {
            ProbeValue::Number(value) => Some(*value),
            ProbeValue::Text(_) => None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProbeBlock {
    pub values: IndexMap<String, ProbeValue>,
    pub tags: IndexMap<String, ProbeValue>,
    pub disposition: IndexMap<String, ProbeValue>,
}

impl ProbeBlock {
    fn get(&self, key: &str) -> Option<&ProbeValue> {
        self.values.get(key)
    }

    fn text(&self, key: &str) -> Option<&str> {
        self.get(key).and_then(ProbeValue::as_text)
    }

    fn int(&self, key: &str) -> i64 {
        parse_int(self.get(key))
    }

    fn disposition(&self, key: &str) -> f64 {
        self.disposition
            .get(key)
            .and_then(ProbeValue::as_number)
            .unwrap_or(0.0)
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProbeData {
    pub streams: Vec<ProbeBlock>,
    pub format: ProbeBlock,
}

fn is_number(value: &str) -> bool {
    let (integer, fraction) = match value.split_once('.') {
        Some((integer, fraction)) => (integer, Some(fraction)),
        None => (value, None),
    };
    !integer.is_empty()
        && integer.bytes().all(|byte| byte.is_ascii_digit())
        && fraction.is_none_or(|fraction| {
            !fraction.is_empty() && fraction.bytes().all(|byte| byte.is_ascii_digit())
        })
}

fn parse_block<'a>(lines: &mut impl Iterator<Item = &'a str>, name: &str) -> ProbeBlock {
    let mut block = ProbeBlock::default();
    let end = format!("[/{name}]");
    for line in lines.by_ref() {
        if line.to_lowercase() == end {
            break;
        }
        if line.starts_with('[') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.is_empty() {
            continue;
        }
        let parsed = if !key.starts_with("TAG:") && is_number(value) {
            ProbeValue::Number(value.parse().unwrap_or(f64::NAN))
        } else {
            ProbeValue::Text(value.to_owned())
        };
        block.values.insert(key.to_owned(), parsed);
    }
    let keys: Vec<String> = block.values.keys().cloned().collect();
    for key in keys {
        if let Some(tag) = key.strip_prefix("TAG:") {
            if let Some(value) = block.values.shift_remove(&key) {
                block.tags.insert(tag.to_owned(), value);
            }
        } else if let Some(disposition) = key.strip_prefix("DISPOSITION:")
            && let Some(value) = block.values.shift_remove(&key)
        {
            block.disposition.insert(disposition.to_owned(), value);
        }
    }
    block
}

pub fn parse_ffprobe_output(output: &str) -> ProbeData {
    let mut data = ProbeData::default();
    let mut lines = output
        .split('\n')
        .flat_map(|line| line.split('\r'))
        .filter(|line| !line.is_empty());
    while let Some(line) = lines.next() {
        if line.len() >= 7 && line[..7].eq_ignore_ascii_case("[stream") {
            data.streams.push(parse_block(&mut lines, "stream"));
        } else if line.len() >= 8 && line[..8].eq_ignore_ascii_case("[chapter") {
            parse_block(&mut lines, "chapter");
        } else if line.to_lowercase() == "[format]" {
            data.format = parse_block(&mut lines, "format");
        }
    }
    data
}

fn parse_int(value: Option<&ProbeValue>) -> i64 {
    value
        .and_then(|value| js::parse_int(&value.as_js_string()))
        .filter(|value| *value != 0)
        .unwrap_or(0)
}

fn parse_optional_int(value: Option<&ProbeValue>) -> Option<i64> {
    value.and_then(|value| js::parse_int(&value.as_js_string()))
}

fn parse_float(value: Option<&ProbeValue>) -> f64 {
    value
        .and_then(|value| js::parse_float(&value.as_js_string()))
        .filter(|value| *value != 0.0 && !value.is_nan())
        .unwrap_or(0.0)
}

fn js_number(value: &str) -> f64 {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return 0.0;
    }
    trimmed.parse::<f64>().unwrap_or(f64::NAN)
}

fn parse_rational(value: Option<&ProbeValue>) -> Option<(f64, f64)> {
    let value = value.filter(|value| value.is_truthy())?.as_js_string();
    let mut parts = value.split('/').map(js_number);
    let num = parts.next().unwrap_or(f64::NAN);
    let den = parts.next().unwrap_or(1.0);
    let truthy = |value: f64| value != 0.0 && !value.is_nan();
    (truthy(num) && truthy(den)).then_some((num, den))
}

fn get_dar(value: Option<&ProbeValue>) -> f64 {
    let Some(value) = value.filter(|value| value.is_truthy()) else {
        return 0.0;
    };
    let value = value.as_js_string();
    let mut parts = value.split(':').map(js_number);
    let width = parts.next().unwrap_or(f64::NAN);
    let height = parts.next().unwrap_or(f64::NAN);
    let truthy = |value: f64| value != 0.0 && !value.is_nan();
    if truthy(width) && truthy(height) {
        width / height
    } else {
        0.0
    }
}

const COLOR_PRIMARIES: &[(&str, i64)] = &[
    ("Reserved", 0),
    ("Bt709", 1),
    ("Unknown", 2),
    ("Bt470M", 4),
    ("Bt470Bg", 5),
    ("Smpte170M", 6),
    ("Smpte240M", 7),
    ("Film", 8),
    ("Bt2020", 9),
    ("Smpte428", 10),
    ("Smpte431", 11),
    ("Smpte432", 12),
    ("Ebu3213", 22),
];

const COLOR_MATRIX: &[(&str, i64)] = &[
    ("Gbr", 0),
    ("Bt709", 1),
    ("Unknown", 2),
    ("Reserved", 3),
    ("Fcc", 4),
    ("Bt470Bg", 5),
    ("Smpte170M", 6),
    ("Smpte240M", 7),
    ("Ycgco", 8),
    ("Bt2020Nc", 9),
    ("Bt2020C", 10),
    ("Smpte2085", 11),
    ("ChromaDerivedNc", 12),
    ("ChromaDerivedC", 13),
    ("Ictcp", 14),
];

const COLOR_TRANSFER: &[(&str, i64)] = &[
    ("Reserved", 0),
    ("Bt709", 1),
    ("Unknown", 2),
    ("Bt470M", 4),
    ("Bt470Bg", 5),
    ("Smpte170M", 6),
    ("Smpte240M", 7),
    ("Linear", 8),
    ("Log100", 9),
    ("Log316", 10),
    ("Iec6196624", 11),
    ("Bt1361E", 12),
    ("Iec6196621", 13),
    ("Bt202010", 14),
    ("Bt202012", 15),
    ("Smpte2084", 16),
    ("Smpte428", 17),
    ("AribStdB67", 18),
];

const H264_PROFILE: &[(&str, i64)] = &[
    ("ConstrainedBaseline", 66),
    ("Baseline", 66),
    ("Main", 77),
    ("Extended", 88),
    ("ConstrainedHigh", 100),
    ("ProgressiveHigh", 100),
    ("High", 100),
    ("High10", 110),
    ("High422", 122),
    ("High444Predictive", 244),
];

const HEVC_PROFILE: &[(&str, i64)] = &[
    ("Main", 1),
    ("Main10", 2),
    ("MainStillPicture", 3),
    ("Rext", 4),
];

const AV1_PROFILE: &[(&str, i64)] = &[("Main", 0), ("High", 1), ("Professional", 2)];

const AAC_PROFILE: &[(&str, i64)] = &[
    ("Main", 1),
    ("Lc", 2),
    ("Ssr", 3),
    ("Ltp", 4),
    ("HeAac", 5),
    ("Ld", 23),
    ("HeAacv2", 29),
    ("Eld", 39),
    ("XheAac", 42),
];

fn parse_enum(table: &[(&str, i64)], value: Option<&str>) -> Option<i64> {
    let value = value.filter(|value| !value.is_empty())?;
    let key = js::pascal_case(value);
    table
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, value)| *value)
}

fn parse_video_profile(codec: Option<&str>, profile: Option<&str>) -> Option<i64> {
    match codec {
        Some("h264") => parse_enum(H264_PROFILE, profile),
        Some("h265" | "hevc") => parse_enum(HEVC_PROFILE, profile),
        Some("av1") => parse_enum(AV1_PROFILE, profile),
        _ => None,
    }
}

fn compare_streams(a: &ProbeBlock, b: &ProbeBlock) -> std::cmp::Ordering {
    let by_default = b.disposition("default") - a.disposition("default");
    if by_default != 0.0 {
        return by_default
            .partial_cmp(&0.0)
            .unwrap_or(std::cmp::Ordering::Equal);
    }
    (b.int("bit_rate") - a.int("bit_rate")).cmp(&0)
}

fn is_video(stream: &ProbeBlock) -> bool {
    stream.text("codec_type") == Some("video") && stream.disposition("attached_pic") == 0.0
}

pub fn to_video_info(data: &ProbeData, count_frames: bool) -> VideoInfo {
    let is_fragmented = data.format.text("format_long_name") == Some("QuickTime / MOV")
        && data
            .streams
            .iter()
            .find(|stream| is_video(stream))
            .is_some_and(|video| video.int("nb_frames") == 0);

    let mut video_streams: Vec<&ProbeBlock> = data
        .streams
        .iter()
        .filter(|stream| is_video(stream))
        .collect();
    video_streams.sort_by(|a, b| compare_streams(a, b));
    let mut audio_streams: Vec<&ProbeBlock> = data
        .streams
        .iter()
        .filter(|stream| {
            stream.text("codec_type") == Some("audio")
                && stream.text("codec_name") != Some("unknown")
        })
        .collect();
    audio_streams.sort_by(|a, b| compare_streams(a, b));

    VideoInfo {
        format: VideoFormat {
            format_name: data.format.get("format_name").map(ProbeValue::as_js_string),
            format_long_name: data
                .format
                .get("format_long_name")
                .map(ProbeValue::as_js_string),
            duration: parse_float(data.format.get("duration")),
            bitrate: data.format.int("bit_rate"),
            is_fragmented,
        },
        video_streams: video_streams
            .into_iter()
            .map(|stream| map_video_stream(stream, count_frames))
            .collect(),
        audio_streams: audio_streams.into_iter().map(map_audio_stream).collect(),
    }
}

fn map_video_stream(stream: &ProbeBlock, count_frames: bool) -> VideoStreamInfo {
    let height = stream.int("height");
    let dar = get_dar(stream.get("display_aspect_ratio"));
    let time_base = parse_rational(stream.get("time_base"));
    let codec_name = stream.get("codec_name").map(ProbeValue::as_js_string);
    let frame_rate_value = stream
        .get("avg_frame_rate")
        .or_else(|| stream.get("r_frame_rate"));
    VideoStreamInfo {
        index: stream.int("index"),
        height,
        width: if dar != 0.0 {
            js::round(height as f64 * dar) as i64
        } else {
            stream.int("width")
        },
        codec_name: if codec_name.as_deref() == Some("h265") {
            Some("hevc".to_owned())
        } else {
            codec_name.clone()
        },
        profile: parse_video_profile(codec_name.as_deref(), stream.text("profile")),
        level: parse_optional_int(stream.get("level")),
        frame_count: stream.int(if count_frames {
            "nb_read_packets"
        } else {
            "nb_frames"
        }),
        frame_rate: parse_rational(frame_rate_value).map(|(num, den)| num / den),
        time_base: time_base.map(|(_, den)| den as i64),
        time_base_num: time_base.map(|(num, _)| num as i64),
        rotation: stream.int("rotation"),
        bitrate: stream.int("bit_rate"),
        pixel_format: stream
            .get("pix_fmt")
            .filter(|value| value.is_truthy())
            .map_or_else(|| "yuv420p".to_owned(), ProbeValue::as_js_string),
        color_primaries: parse_enum(COLOR_PRIMARIES, stream.text("color_primaries"))
            .unwrap_or(color_primaries::UNKNOWN),
        color_matrix: parse_enum(COLOR_MATRIX, stream.text("color_space"))
            .unwrap_or(color_matrix::UNKNOWN),
        color_transfer: parse_enum(COLOR_TRANSFER, stream.text("color_transfer"))
            .unwrap_or(color_transfer::UNKNOWN),
        dv_profile: parse_optional_int(stream.get("dv_profile")),
        dv_level: parse_optional_int(stream.get("dv_level")),
        dv_bl_signal_compatibility_id: parse_optional_int(
            stream.get("dv_bl_signal_compatibility_id"),
        ),
    }
}

fn map_audio_stream(stream: &ProbeBlock) -> AudioStreamInfo {
    let codec_name = stream.get("codec_name").map(ProbeValue::as_js_string);
    AudioStreamInfo {
        index: stream.int("index"),
        profile: if codec_name.as_deref() == Some("aac") {
            parse_enum(AAC_PROFILE, stream.text("profile"))
        } else {
            None
        },
        codec_name,
        bitrate: stream.int("bit_rate"),
    }
}

pub fn ffprobe_args(input: &str, count_frames: bool) -> Vec<String> {
    let mut args = vec!["-show_streams".to_owned(), "-show_format".to_owned()];
    if count_frames {
        args.push("-count_packets".to_owned());
    }
    args.push(input.to_owned());
    args
}

async fn run_capture(
    program: &str,
    args: &[String],
) -> Result<(Option<i32>, String, String), FfmpegError> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| FfmpegError {
            message: error.to_string(),
            stderr: String::new(),
        })?;
    let mut stdout = child.stdout.take();
    let mut stderr = child.stderr.take();
    let read_out = async {
        let mut data = Vec::new();
        if let Some(stdout) = stdout.as_mut() {
            let _ = stdout.read_to_end(&mut data).await;
        }
        data
    };
    let read_err = async {
        let mut data = Vec::new();
        if let Some(stderr) = stderr.as_mut() {
            let _ = stderr.read_to_end(&mut data).await;
        }
        data
    };
    let (out, err) = tokio::join!(read_out, read_err);
    let status = child.wait().await.map_err(|error| FfmpegError {
        message: error.to_string(),
        stderr: String::new(),
    })?;
    Ok((
        status.code(),
        String::from_utf8_lossy(&out).into_owned(),
        String::from_utf8_lossy(&err).into_owned(),
    ))
}

pub async fn probe(input: &str, count_frames: bool) -> Result<VideoInfo, FfmpegError> {
    let program = ffprobe_path();
    if program.is_empty() {
        return Err(FfmpegError {
            message: "Cannot find ffprobe".to_owned(),
            stderr: String::new(),
        });
    }
    let (code, stdout, stderr) = run_capture(&program, &ffprobe_args(input, count_frames)).await?;
    match code {
        Some(0) => Ok(to_video_info(&parse_ffprobe_output(&stdout), count_frames)),
        Some(code) => {
            let mut message = format!("ffprobe exited with code {code}");
            if !stderr.is_empty() {
                message.push('\n');
                message.push_str(&stderr);
            }
            Err(FfmpegError { message, stderr })
        }
        None => Err(FfmpegError {
            message: "ffprobe was killed with signal".to_owned(),
            stderr,
        }),
    }
}

pub fn probe_packets_args(input: &str, stream_index: i64) -> Vec<String> {
    vec![
        "-v".to_owned(),
        "error".to_owned(),
        "-select_streams".to_owned(),
        stream_index.to_string(),
        "-show_entries".to_owned(),
        "packet=pts,duration,flags".to_owned(),
        "-of".to_owned(),
        "csv=p=0".to_owned(),
        input.to_owned(),
    ]
}

#[derive(Debug, Clone, Copy)]
struct Packet {
    pts: i64,
    duration: i64,
}

pub fn parse_packets(output: &str) -> Option<VideoPacketInfo> {
    let mut total_duration: i64 = 0;
    let mut keyframe_pts = Vec::new();
    let mut keyframe_acc_duration = Vec::new();
    let mut keyframe_own_duration = Vec::new();
    let mut post_discard = Vec::new();
    for line in output.split('\n') {
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split(',').take(3);
        let pts = parts.next().and_then(js::parse_int);
        let duration = parts.next().and_then(js::parse_int);
        let flags = parts.next().unwrap_or_default();
        let (Some(pts), Some(duration)) = (pts, duration) else {
            continue;
        };
        if flags.is_empty() {
            continue;
        }
        total_duration += duration;
        let flag_bytes: Vec<char> = flags.chars().collect();
        if flag_bytes.get(1) != Some(&'D') {
            post_discard.push(Packet { pts, duration });
        }
        if flag_bytes.first() != Some(&'K') {
            continue;
        }
        keyframe_pts.push(pts);
        keyframe_acc_duration.push(total_duration);
        keyframe_own_duration.push(duration);
    }
    if post_discard.is_empty() {
        return None;
    }
    let packet_count = post_discard.len() as i64;
    let slots_per_tick = packet_count as f64 / total_duration as f64;
    Some(VideoPacketInfo {
        total_duration,
        packet_count,
        output_frames: cfr_output_frames(&mut post_discard, slots_per_tick),
        keyframe_pts,
        keyframe_acc_duration,
        keyframe_own_duration,
    })
}

fn cfr_output_frames(packets: &mut [Packet], slots_per_tick: f64) -> i64 {
    packets.sort_by_key(|packet| packet.pts);
    let Some(first_pts) = packets.first().map(|packet| packet.pts) else {
        return 0;
    };
    let mut output_frames = 0.0;
    let mut next_pts = 0.0;
    let mut history = [0.0_f64; 3];
    for packet in packets.iter() {
        let sync_ipts = (packet.pts - first_pts) as f64 * slots_per_tick;
        let duration = packet.duration as f64 * slots_per_tick;
        let mut delta0 = sync_ipts - next_pts;
        let delta = delta0 + duration;
        if delta0 < 0.0 && delta > 0.0 {
            delta0 = 0.0;
        }
        let mut nb = 1.0;
        let mut nb_prev = 0.0;
        if delta < -1.1 {
            nb = 0.0;
        } else if delta > 1.1 {
            nb = js::round(delta);
            if delta0 > 1.1 {
                nb_prev = js::round(delta0 - 0.6);
            }
        }
        output_frames += nb;
        next_pts += nb;
        history[2] = history[1];
        history[1] = history[0];
        history[0] = nb_prev;
    }
    history.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    (output_frames + history[1]) as i64
}

pub async fn probe_packets(
    input: &str,
    stream_index: i64,
) -> Result<Option<VideoPacketInfo>, FfmpegError> {
    let (code, stdout, stderr) =
        run_capture(&ffprobe_path(), &probe_packets_args(input, stream_index)).await?;
    if code != Some(0) {
        let code = code.map_or_else(|| "null".to_owned(), |code| code.to_string());
        return Err(FfmpegError {
            message: format!("ffprobe exited with code {code}: {}", stderr.trim()),
            stderr,
        });
    }
    Ok(parse_packets(&stdout))
}

pub fn duration_ms(seconds: f64) -> Option<i64> {
    seconds
        .is_finite()
        .then(|| js::round(seconds * 1000.0) as i64)
}

pub fn format_duration(seconds: f64) -> String {
    let total_ms = js::round(seconds.max(0.0) * 1000.0) as i64;
    let hours = total_ms / 3_600_000;
    let minutes = (total_ms / 60_000) % 60;
    let secs = (total_ms / 1000) % 60;
    let millis = total_ms % 1000;
    format!("{hours:02}:{minutes:02}:{secs:02}.{millis:03}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_durations() {
        assert_eq!(format_duration(22.616_236), "00:00:22.616");
        assert_eq!(format_duration(3725.5), "01:02:05.500");
        assert_eq!(duration_ms(22.616_236), Some(22616));
        assert_eq!(duration_ms(f64::NAN), None);
    }

    #[test]
    fn parses_side_data_into_stream() {
        let output = "[STREAM]\nindex=0\ncodec_name=h264\nprofile=High\ncodec_type=video\nwidth=1920\nheight=1080\n\
pix_fmt=yuv420p\ncolor_transfer=arib-std-b67\ntime_base=1/600\navg_frame_rate=30/1\nbit_rate=N/A\nnb_frames=10\n\
DISPOSITION:default=1\nDISPOSITION:attached_pic=0\nTAG:language=und\n[SIDE_DATA]\nside_data_type=Display Matrix\n\
displaymatrix=\n00000000:            0       65536           0\nrotation=-90\n[/SIDE_DATA]\n[/STREAM]\n\
[FORMAT]\nformat_name=mov,mp4,m4a,3gp,3g2,mj2\nformat_long_name=QuickTime / MOV\nduration=1.500000\nbit_rate=1000\n[/FORMAT]\n";
        let info = to_video_info(&parse_ffprobe_output(output), false);
        let video = &info.video_streams[0];
        assert_eq!(video.rotation, -90);
        assert_eq!(video.profile, Some(100));
        assert_eq!(video.color_transfer, 18);
        assert_eq!(video.time_base, Some(600));
        assert_eq!(video.frame_rate, Some(30.0));
        assert_eq!(video.bitrate, 0);
        assert_eq!(info.format.duration, 1.5);
        assert!(!info.format.is_fragmented);
    }

    #[test]
    fn maps_aac_profiles_and_rejects_unknown_ones() {
        for (profile, expected) in [("LC", Some(2)), ("HE-AAC", Some(5)), ("-1", None)] {
            let output = format!(
                "[STREAM]\nindex=0\ncodec_name=aac\nprofile={profile}\ncodec_type=audio\n[/STREAM]\n\
[FORMAT]\nformat_name=mov\nformat_long_name=QuickTime / MOV\n[/FORMAT]\n"
            );
            let info = to_video_info(&parse_ffprobe_output(&output), false);
            assert_eq!(info.audio_streams[0].profile, expected, "{profile}");
        }
    }

    #[test]
    fn parses_packets() {
        let output = "0,512,K__\n512,512,__\n1024,512,_D\n1536,512,K_\n";
        let info = parse_packets(output);
        assert_eq!(
            info,
            Some(VideoPacketInfo {
                total_duration: 2048,
                packet_count: 3,
                output_frames: 3,
                keyframe_pts: vec![0, 1536],
                keyframe_acc_duration: vec![512, 2048],
                keyframe_own_duration: vec![512, 512],
            })
        );
    }
}
