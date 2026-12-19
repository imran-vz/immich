use std::collections::BTreeMap;
use std::process::Stdio;

use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

use super::vendored::js;

#[derive(Debug, Clone, PartialEq)]
pub enum ProbeValue {
    Number(f64),
    Text(String),
}

impl ProbeValue {
    fn to_js_string(&self) -> String {
        match self {
            ProbeValue::Number(value) => js::number_to_string(*value),
            ProbeValue::Text(value) => value.clone(),
        }
    }

    fn as_text(&self) -> Option<&str> {
        match self {
            ProbeValue::Text(value) => Some(value),
            ProbeValue::Number(_) => None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProbeBlock {
    pub values: BTreeMap<String, ProbeValue>,
    pub disposition: BTreeMap<String, ProbeValue>,
}

impl ProbeBlock {
    fn get(&self, key: &str) -> Option<&ProbeValue> {
        self.values.get(key)
    }

    fn text(&self, key: &str) -> Option<String> {
        self.get(key).map(ProbeValue::to_js_string)
    }

    fn disposition_number(&self, key: &str) -> f64 {
        match self.disposition.get(key) {
            Some(ProbeValue::Number(value)) => *value,
            Some(ProbeValue::Text(text)) => js::string_to_number(text),
            None => 0.0,
        }
    }

    fn disposition_truthy(&self, key: &str) -> bool {
        match self.disposition.get(key) {
            Some(ProbeValue::Number(value)) => *value != 0.0 && !value.is_nan(),
            Some(ProbeValue::Text(text)) => !text.is_empty(),
            None => false,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProbeData {
    pub streams: Vec<ProbeBlock>,
    pub format: ProbeBlock,
}

fn parse_value(key: &str, value: &str) -> ProbeValue {
    let numeric = !key.starts_with("TAG:") && {
        let (whole, fraction) = value
            .split_once('.')
            .map_or((value, None), |(a, b)| (a, Some(b)));
        !whole.is_empty()
            && whole.bytes().all(|b| b.is_ascii_digit())
            && fraction.is_none_or(|fraction| {
                !fraction.is_empty() && fraction.bytes().all(|b| b.is_ascii_digit())
            })
    };
    if numeric {
        ProbeValue::Number(value.parse().unwrap_or(f64::NAN))
    } else {
        ProbeValue::Text(value.to_owned())
    }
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
        let parsed = parse_value(key, value);
        if let Some(disposition) = key.strip_prefix("DISPOSITION:") {
            block.values.remove(key);
            block.disposition.insert(disposition.to_owned(), parsed);
        } else {
            block.values.insert(key.to_owned(), parsed);
        }
    }
    block
}

pub fn parse_ffprobe_output(output: &str) -> ProbeData {
    let mut data = ProbeData::default();
    let mut lines = output.split(['\r', '\n']).filter(|line| !line.is_empty());
    while let Some(line) = lines.next() {
        let lower = line.to_lowercase();
        if lower.starts_with("[stream") {
            data.streams.push(parse_block(&mut lines, "stream"));
        } else if lower.starts_with("[chapter") {
            parse_block(&mut lines, "chapter");
        } else if lower == "[format]" {
            data.format = parse_block(&mut lines, "format");
        }
    }
    data
}

#[derive(Debug, Clone, PartialEq)]
pub struct VideoFormat {
    pub format_name: Option<String>,
    pub format_long_name: Option<String>,
    pub duration: f64,
    pub bitrate: f64,
    pub is_fragmented: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VideoStream {
    pub index: f64,
    pub height: f64,
    pub width: f64,
    pub codec_name: Option<String>,
    pub profile: Option<i32>,
    pub level: Option<f64>,
    pub frame_count: f64,
    pub frame_rate: Option<f64>,
    pub time_base: Option<f64>,
    pub time_base_num: Option<f64>,
    pub rotation: f64,
    pub bitrate: f64,
    pub pixel_format: String,
    pub color_primaries: i32,
    pub color_matrix: i32,
    pub color_transfer: i32,
    pub dv_profile: Option<f64>,
    pub dv_level: Option<f64>,
    pub dv_bl_signal_compatibility_id: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AudioStream {
    pub index: f64,
    pub codec_name: Option<String>,
    pub profile: Option<i32>,
    pub bitrate: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VideoInfo {
    pub format: VideoFormat,
    pub video_streams: Vec<VideoStream>,
    pub audio_streams: Vec<AudioStream>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VideoPacketInfo {
    pub total_duration: f64,
    pub packet_count: usize,
    pub output_frames: f64,
    pub keyframe_pts: Vec<f64>,
    pub keyframe_acc_duration: Vec<f64>,
    pub keyframe_own_duration: Vec<f64>,
}

pub fn pascal_case(value: &str) -> String {
    let lower = value.to_lowercase();
    let mut words: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut current_is_digit = false;
    for c in lower.chars() {
        let is_alpha = c.is_ascii_lowercase() || (c.is_alphabetic() && !c.is_ascii());
        let is_digit = c.is_ascii_digit();
        if !is_alpha && !is_digit {
            if !current.is_empty() {
                words.push(std::mem::take(&mut current));
            }
            continue;
        }
        if !current.is_empty() && is_digit != current_is_digit {
            words.push(std::mem::take(&mut current));
        }
        current_is_digit = is_digit;
        current.push(c);
    }
    if !current.is_empty() {
        words.push(current);
    }
    words
        .iter()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().chain(chars).collect::<String>(),
                None => String::new(),
            }
        })
        .collect()
}

fn lookup(table: &[(&str, i32)], value: Option<&ProbeValue>) -> Option<i32> {
    let text = value?.as_text()?;
    if text.is_empty() {
        return None;
    }
    let key = pascal_case(text);
    table
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, value)| *value)
}

const COLOR_PRIMARIES: &[(&str, i32)] = &[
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
const COLOR_TRANSFER: &[(&str, i32)] = &[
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
const COLOR_MATRIX: &[(&str, i32)] = &[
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
const H264_PROFILE: &[(&str, i32)] = &[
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
const HEVC_PROFILE: &[(&str, i32)] = &[
    ("Main", 1),
    ("Main10", 2),
    ("MainStillPicture", 3),
    ("Rext", 4),
];
const AV1_PROFILE: &[(&str, i32)] = &[("Main", 0), ("High", 1), ("Professional", 2)];
const AAC_PROFILE: &[(&str, i32)] = &[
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

fn parse_int(value: Option<&ProbeValue>) -> f64 {
    let parsed = value.map_or(f64::NAN, |value| js::parse_int(&value.to_js_string()));
    if parsed.is_nan() || parsed == 0.0 {
        0.0
    } else {
        parsed
    }
}

fn parse_float(value: Option<&ProbeValue>) -> f64 {
    let parsed = value.map_or(f64::NAN, |value| js::parse_float(&value.to_js_string()));
    if parsed.is_nan() || parsed == 0.0 {
        0.0
    } else {
        parsed
    }
}

fn parse_optional_int(value: Option<&ProbeValue>) -> Option<f64> {
    let parsed = js::parse_int(&value?.to_js_string());
    (!parsed.is_nan()).then_some(parsed)
}

fn parse_rational(value: Option<&ProbeValue>) -> Option<(f64, f64)> {
    let text = match value? {
        ProbeValue::Text(text) => text.clone(),
        ProbeValue::Number(_) => return None,
    };
    if text.is_empty() {
        return None;
    }
    let mut parts = text.split('/').map(js::string_to_number);
    let num = parts.next().unwrap_or(f64::NAN);
    let den = parts.next().unwrap_or(1.0);
    let truthy = |value: f64| value != 0.0 && !value.is_nan();
    (truthy(num) && truthy(den)).then_some((num, den))
}

fn get_dar(value: Option<&ProbeValue>) -> f64 {
    let Some(text) = value.map(ProbeValue::to_js_string) else {
        return 0.0;
    };
    if text.is_empty() {
        return 0.0;
    }
    let mut parts = text.split(':').map(js::string_to_number);
    let width = parts.next().unwrap_or(f64::NAN);
    let height = parts.next().unwrap_or(f64::NAN);
    let truthy = |value: f64| value != 0.0 && !value.is_nan();
    if truthy(width) && truthy(height) {
        width / height
    } else {
        0.0
    }
}

fn compare_streams(a: &ProbeBlock, b: &ProbeBlock) -> std::cmp::Ordering {
    let d = b.disposition_number("default") - a.disposition_number("default");
    let d = if d != 0.0 {
        d
    } else {
        parse_int(b.get("bit_rate")) - parse_int(a.get("bit_rate"))
    };
    d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
}

pub fn to_video_info(data: &ProbeData) -> VideoInfo {
    let is_video = |stream: &&ProbeBlock| {
        stream
            .get("codec_type")
            .map(ProbeValue::to_js_string)
            .as_deref()
            == Some("video")
            && !stream.disposition_truthy("attached_pic")
    };
    let first_video = data.streams.iter().find(is_video);
    let is_fragmented = data.format.text("format_long_name").as_deref() == Some("QuickTime / MOV")
        && first_video.is_some_and(|video| parse_int(video.get("nb_frames")) == 0.0);
    let mut videos: Vec<&ProbeBlock> = data.streams.iter().filter(is_video).collect();
    videos.sort_by(|a, b| compare_streams(a, b));
    let mut audios: Vec<&ProbeBlock> = data
        .streams
        .iter()
        .filter(|stream| {
            stream
                .get("codec_type")
                .map(ProbeValue::to_js_string)
                .as_deref()
                == Some("audio")
                && stream.text("codec_name").as_deref() != Some("unknown")
        })
        .collect();
    audios.sort_by(|a, b| compare_streams(a, b));
    VideoInfo {
        format: VideoFormat {
            format_name: data.format.text("format_name"),
            format_long_name: data.format.text("format_long_name"),
            duration: parse_float(data.format.get("duration")),
            bitrate: parse_int(data.format.get("bit_rate")),
            is_fragmented,
        },
        video_streams: videos
            .into_iter()
            .map(|stream| {
                let height = parse_int(stream.get("height"));
                let dar = get_dar(stream.get("display_aspect_ratio"));
                let time_base = parse_rational(stream.get("time_base"));
                let codec_name = stream.text("codec_name");
                let profile = match codec_name.as_deref() {
                    Some("h264") => lookup(H264_PROFILE, stream.get("profile")),
                    Some("h265" | "hevc") => lookup(HEVC_PROFILE, stream.get("profile")),
                    Some("av1") => lookup(AV1_PROFILE, stream.get("profile")),
                    _ => None,
                };
                let frame_rate_value = stream
                    .get("avg_frame_rate")
                    .or_else(|| stream.get("r_frame_rate"));
                let pixel_format = stream
                    .text("pix_fmt")
                    .filter(|value| !value.is_empty())
                    .unwrap_or_else(|| "yuv420p".to_owned());
                VideoStream {
                    index: stream.get("index").map_or(f64::NAN, |value| match value {
                        ProbeValue::Number(number) => *number,
                        ProbeValue::Text(text) => js::string_to_number(text),
                    }),
                    height,
                    width: if dar != 0.0 {
                        js::round(height * dar)
                    } else {
                        parse_int(stream.get("width"))
                    },
                    codec_name: if codec_name.as_deref() == Some("h265") {
                        Some("hevc".to_owned())
                    } else {
                        codec_name
                    },
                    profile,
                    level: parse_optional_int(stream.get("level")),
                    frame_count: parse_int(stream.get("nb_frames")),
                    frame_rate: parse_rational(frame_rate_value).map(|(num, den)| num / den),
                    time_base: time_base.map(|(_, den)| den),
                    time_base_num: time_base.map(|(num, _)| num),
                    rotation: parse_int(stream.get("rotation")),
                    bitrate: parse_int(stream.get("bit_rate")),
                    pixel_format,
                    color_primaries: lookup(COLOR_PRIMARIES, stream.get("color_primaries"))
                        .unwrap_or(2),
                    color_matrix: lookup(COLOR_MATRIX, stream.get("color_space")).unwrap_or(2),
                    color_transfer: lookup(COLOR_TRANSFER, stream.get("color_transfer"))
                        .unwrap_or(2),
                    dv_profile: parse_optional_int(stream.get("dv_profile")),
                    dv_level: parse_optional_int(stream.get("dv_level")),
                    dv_bl_signal_compatibility_id: parse_optional_int(
                        stream.get("dv_bl_signal_compatibility_id"),
                    ),
                }
            })
            .collect(),
        audio_streams: audios
            .into_iter()
            .map(|stream| {
                let codec_name = stream.text("codec_name");
                AudioStream {
                    index: stream.get("index").map_or(f64::NAN, |value| match value {
                        ProbeValue::Number(number) => *number,
                        ProbeValue::Text(text) => js::string_to_number(text),
                    }),
                    profile: if codec_name.as_deref() == Some("aac") {
                        lookup(AAC_PROFILE, stream.get("profile"))
                    } else {
                        None
                    },
                    codec_name,
                    bitrate: parse_int(stream.get("bit_rate")),
                }
            })
            .collect(),
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ProbeError {
    #[error("ffprobe failed to start: {0}")]
    Spawn(#[from] std::io::Error),
    #[error("ffprobe exited with code {code}: {stderr}")]
    Exit { code: i32, stderr: String },
}

pub async fn probe(input: &str) -> Result<VideoInfo, ProbeError> {
    let output = Command::new("ffprobe")
        .args(["-show_streams", "-show_format", input])
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .output()
        .await?;
    if !output.status.success() {
        return Err(ProbeError::Exit {
            code: output.status.code().unwrap_or(-1),
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        });
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(to_video_info(&parse_ffprobe_output(&stdout)))
}

#[derive(Debug, Default)]
pub struct PacketAccumulator {
    total_duration: f64,
    keyframe_pts: Vec<f64>,
    keyframe_acc_duration: Vec<f64>,
    keyframe_own_duration: Vec<f64>,
    post_discard: Vec<(f64, f64)>,
}

impl PacketAccumulator {
    pub fn parse_line(&mut self, line: &str) {
        if line.is_empty() {
            return;
        }
        let mut parts = line.splitn(4, ',');
        let pts = js::parse_int(parts.next().unwrap_or_default());
        let duration = parts.next().map_or(f64::NAN, js::parse_int);
        let flags = parts.next().unwrap_or_default();
        if pts.is_nan() || duration.is_nan() || flags.is_empty() {
            return;
        }
        self.total_duration += duration;
        let mut chars = flags.chars();
        let first = chars.next();
        if chars.next() != Some('D') {
            self.post_discard.push((pts, duration));
        }
        if first != Some('K') {
            return;
        }
        self.keyframe_pts.push(pts);
        self.keyframe_acc_duration.push(self.total_duration);
        self.keyframe_own_duration.push(duration);
    }

    pub fn finish(mut self) -> Option<VideoPacketInfo> {
        if self.post_discard.is_empty() {
            return None;
        }
        let packet_count = self.post_discard.len();
        let slots_per_tick = packet_count as f64 / self.total_duration;
        let output_frames = cfr_output_frames(&mut self.post_discard, slots_per_tick);
        Some(VideoPacketInfo {
            total_duration: self.total_duration,
            packet_count,
            output_frames,
            keyframe_pts: self.keyframe_pts,
            keyframe_acc_duration: self.keyframe_acc_duration,
            keyframe_own_duration: self.keyframe_own_duration,
        })
    }
}

pub fn cfr_output_frames(packets: &mut [(f64, f64)], slots_per_tick: f64) -> f64 {
    packets.sort_by(|a, b| {
        (a.0 - b.0)
            .partial_cmp(&0.0)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let Some(first_pts) = packets.first().map(|packet| packet.0) else {
        return 0.0;
    };
    let mut output_frames = 0.0;
    let mut next_pts = 0.0;
    let mut history = [0.0f64; 3];
    for (pts, duration) in packets.iter() {
        let sync_ipts = (pts - first_pts) * slots_per_tick;
        let duration = duration * slots_per_tick;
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
    history.sort_by(|a, b| {
        (a - b)
            .partial_cmp(&0.0)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    output_frames + history[1]
}

pub async fn probe_packets(
    input: &str,
    stream_index: f64,
) -> Result<Option<VideoPacketInfo>, ProbeError> {
    let mut child = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-select_streams",
            &js::number_to_string(stream_index),
            "-show_entries",
            "packet=pts,duration,flags",
            "-of",
            "csv=p=0",
            input,
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()?;
    let stderr_task = child.stderr.take().map(|stderr| {
        tokio::spawn(async move {
            let mut text = String::new();
            let mut reader = BufReader::new(stderr);
            let mut line = String::new();
            while reader.read_line(&mut line).await.unwrap_or(0) > 0 {
                text.push_str(&line);
                line.clear();
            }
            text
        })
    });
    let mut accumulator = PacketAccumulator::default();
    if let Some(stdout) = child.stdout.take() {
        let mut lines = BufReader::new(stdout).lines();
        while let Some(line) = lines.next_line().await? {
            accumulator.parse_line(&line);
        }
    }
    let status = child.wait().await?;
    let stderr = match stderr_task {
        Some(task) => task.await.unwrap_or_default(),
        None => String::new(),
    };
    if !status.success() {
        return Err(ProbeError::Exit {
            code: status.code().unwrap_or(-1),
            stderr: stderr.trim().to_owned(),
        });
    }
    Ok(accumulator.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pascal_cases_like_lodash() {
        assert_eq!(pascal_case("bt470bg"), "Bt470Bg");
        assert_eq!(pascal_case("arib-std-b67"), "AribStdB67");
        assert_eq!(pascal_case("High 4:4:4 Predictive"), "High444Predictive");
        assert_eq!(pascal_case("HE-AACv2"), "HeAacv2");
        assert_eq!(pascal_case("Constrained Baseline"), "ConstrainedBaseline");
        assert_eq!(pascal_case("iec61966-2-1"), "Iec6196621");
    }

    #[test]
    fn parses_ffprobe_text_output() {
        let output = "[STREAM]\nindex=0\ncodec_name=h264\nprofile=High\ncodec_type=video\nwidth=1920\nheight=1080\ndisplay_aspect_ratio=16:9\ncolor_primaries=bt709\ntime_base=1/90000\navg_frame_rate=30/1\nnb_frames=300\nbit_rate=5000000\nDISPOSITION:default=1\nDISPOSITION:attached_pic=0\n[SIDE_DATA]\nrotation=-90\n[/SIDE_DATA]\n[/STREAM]\n[STREAM]\nindex=1\ncodec_name=aac\nprofile=LC\ncodec_type=audio\nbit_rate=128000\n[/STREAM]\n[FORMAT]\nformat_name=mov,mp4,m4a,3gp,3g2,mj2\nformat_long_name=QuickTime / MOV\nduration=10.000000\nbit_rate=5100000\n[/FORMAT]\n";
        let info = to_video_info(&parse_ffprobe_output(output));
        let video = &info.video_streams[0];
        assert_eq!(video.width, 1920.0);
        assert_eq!(video.rotation, -90.0);
        assert_eq!(video.profile, Some(100));
        assert_eq!(video.color_primaries, 1);
        assert_eq!(video.time_base, Some(90000.0));
        assert_eq!(video.frame_rate, Some(30.0));
        assert_eq!(info.audio_streams[0].profile, Some(2));
        assert_eq!(info.format.duration, 10.0);
        assert!(!info.format.is_fragmented);
    }

    #[test]
    fn accumulates_packets() {
        let mut accumulator = PacketAccumulator::default();
        for line in ["0,512,K__", "512,512,___", "1024,512,K__", "1536,512,_D_"] {
            accumulator.parse_line(line);
        }
        let info = accumulator.finish().unwrap_or_else(|| panic!("packets"));
        assert_eq!(info.packet_count, 3);
        assert_eq!(info.keyframe_pts, vec![0.0, 1024.0]);
        assert_eq!(info.keyframe_acc_duration, vec![512.0, 1536.0]);
        assert_eq!(info.total_duration, 2048.0);
    }
}
