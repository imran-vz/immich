use immich_openapi::VideoCodec;
use immich_openapi::js::number_to_string;

use crate::video::{VideoPacketInfo, VideoStreamInfo, get_codec_string, get_output_size};

pub const HLS_SEGMENT_DURATION: f64 = 2.0;
pub const HLS_VERSION: u32 = 7;

pub struct HlsVariant {
    pub resolution: i64,
    pub codec: VideoCodec,
    pub bitrate: i64,
}

const fn variant(resolution: i64, codec: VideoCodec, bitrate: i64) -> HlsVariant {
    HlsVariant {
        resolution,
        codec,
        bitrate,
    }
}

pub const HLS_VARIANTS: [HlsVariant; 15] = [
    variant(480, VideoCodec::Av1, 1_000_000),
    variant(480, VideoCodec::Hevc, 1_200_000),
    variant(480, VideoCodec::H264, 2_500_000),
    variant(720, VideoCodec::Av1, 2_000_000),
    variant(720, VideoCodec::Hevc, 2_500_000),
    variant(720, VideoCodec::H264, 5_000_000),
    variant(1080, VideoCodec::Av1, 4_000_000),
    variant(1080, VideoCodec::Hevc, 4_500_000),
    variant(1080, VideoCodec::H264, 8_000_000),
    variant(1440, VideoCodec::Av1, 7_000_000),
    variant(1440, VideoCodec::Hevc, 8_000_000),
    variant(1440, VideoCodec::H264, 14_000_000),
    variant(2160, VideoCodec::Av1, 12_000_000),
    variant(2160, VideoCodec::Hevc, 14_000_000),
    variant(2160, VideoCodec::H264, 25_000_000),
];

pub const fn hls_crf(codec: VideoCodec) -> i64 {
    match codec {
        VideoCodec::H264 => 23,
        VideoCodec::Hevc => 28,
        VideoCodec::Vp9 => 31,
        VideoCodec::Av1 => 35,
    }
}

pub struct StreamInfo {
    pub video_stream: VideoStreamInfo,
    pub packets: VideoPacketInfo,
}

pub struct RealtimeOptions {
    pub video_codecs: Vec<String>,
    pub resolutions: Vec<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Segmentation {
    pub fps: f64,
    pub frames_per_segment: f64,
    pub segment_count: f64,
    pub segment_duration: f64,
}

pub fn time_base(video: &VideoStreamInfo) -> (f64, f64) {
    (
        video.time_base.unwrap_or(0) as f64,
        video.time_base_num.unwrap_or(0) as f64,
    )
}

pub fn stream_fps(video: &VideoStreamInfo, packets: &VideoPacketInfo) -> f64 {
    let (time_base, time_base_num) = time_base(video);
    (packets.packet_count as f64 * time_base) / (packets.total_duration as f64 * time_base_num)
}

pub fn to_fixed(value: f64, digits: usize) -> String {
    if !value.is_finite() {
        return number_to_string(value);
    }
    if value.abs() >= 1e21 {
        return number_to_string(value);
    }
    let negative = value < 0.0;
    let exact = format!("{:.1100}", value.abs());
    let (integer, fraction) = exact.split_once('.').unwrap_or((exact.as_str(), ""));
    let mut kept: Vec<u8> = integer
        .bytes()
        .chain(fraction.bytes().take(digits))
        .collect();
    let round_up = fraction
        .as_bytes()
        .get(digits)
        .is_some_and(|digit| *digit >= b'5');
    if round_up {
        let mut index = kept.len();
        loop {
            if index == 0 {
                kept.insert(0, b'1');
                break;
            }
            index -= 1;
            if kept[index] == b'9' {
                kept[index] = b'0';
            } else {
                kept[index] += 1;
                break;
            }
        }
    }
    let split = kept.len() - digits;
    let integer_part = String::from_utf8_lossy(&kept[..split]).to_string();
    let fraction_part = String::from_utf8_lossy(&kept[split..]).to_string();
    let body = if digits == 0 {
        integer_part
    } else {
        format!("{integer_part}.{fraction_part}")
    };
    if negative { format!("-{body}") } else { body }
}

pub fn segmentation(info: &StreamInfo) -> Segmentation {
    let fps = stream_fps(&info.video_stream, &info.packets);
    let frames_per_segment = (HLS_SEGMENT_DURATION * fps).ceil();
    let segment_count = (info.packets.output_frames as f64 / frames_per_segment).ceil();
    Segmentation {
        fps,
        frames_per_segment,
        segment_count,
        segment_duration: frames_per_segment / fps,
    }
}

pub fn position_to_segment_index(segmentation: &Segmentation, position: f64) -> f64 {
    (position / segmentation.segment_duration)
        .floor()
        .max(0.0)
        .min(segmentation.segment_count - 1.0)
}

pub fn generate_main_playlist(
    session_id: &str,
    realtime: &RealtimeOptions,
    info: &StreamInfo,
) -> Option<String> {
    let video = &info.video_stream;
    let fps = stream_fps(video, &info.packets);
    let rounded_fps = to_fixed(fps, 3);
    let source_resolution = video.height.min(video.width);
    let target_resolution = source_resolution.max(HLS_VARIANTS[0].resolution);
    let mut lines = vec![
        "#EXTM3U".to_owned(),
        format!("#EXT-X-VERSION:{HLS_VERSION}"),
        "#EXT-X-INDEPENDENT-SEGMENTS".to_owned(),
    ];
    for (index, variant) in HLS_VARIANTS.iter().enumerate() {
        if variant.resolution > target_resolution
            || !realtime
                .video_codecs
                .iter()
                .any(|codec| codec == variant.codec.as_str())
            || !realtime.resolutions.contains(&(variant.resolution as f64))
        {
            continue;
        }
        let (width, height) = get_output_size(video, variant.resolution);
        let codec_string = get_codec_string(variant.codec, width, height, fps).ok()?;
        let bandwidth = number_to_string((variant.bitrate as f64 * 1.35).round());
        lines.push(format!(
            "#EXT-X-STREAM-INF:BANDWIDTH={bandwidth},RESOLUTION={width}x{height},CODECS=\"{codec_string},mp4a.40.2\",VIDEO-RANGE=SDR,FRAME-RATE={rounded_fps}"
        ));
        lines.push(format!("{session_id}/{index}/playlist.m3u8"));
    }
    lines.push(String::new());
    if lines.len() == 4 {
        return None;
    }
    Some(lines.join("\n"))
}

pub fn generate_media_playlist(info: &StreamInfo, segmentation: &Segmentation) -> String {
    let Segmentation {
        fps,
        frames_per_segment,
        segment_count,
        segment_duration,
    } = *segmentation;
    let last_segment_frames =
        info.packets.output_frames as f64 - frames_per_segment * (segment_count - 1.0);
    let last_segment_duration = last_segment_frames / fps;
    let mut lines = vec![
        "#EXTM3U".to_owned(),
        format!("#EXT-X-VERSION:{HLS_VERSION}"),
        "#EXT-X-INDEPENDENT-SEGMENTS".to_owned(),
        format!(
            "#EXT-X-TARGETDURATION:{}",
            number_to_string(HLS_SEGMENT_DURATION)
        ),
        "#EXT-X-MEDIA-SEQUENCE:0".to_owned(),
        "#EXT-X-PLAYLIST-TYPE:VOD".to_owned(),
        "#EXT-X-MAP:URI=\"init.mp4\"".to_owned(),
    ];
    let full = to_fixed(segment_duration, 6);
    let mut index = 0.0;
    while index < segment_count - 1.0 {
        lines.push(format!("#EXTINF:{full},"));
        lines.push(format!("seg_{}.m4s", number_to_string(index)));
        index += 1.0;
    }
    lines.push(format!("#EXTINF:{},", to_fixed(last_segment_duration, 6)));
    lines.push(format!("seg_{}.m4s", number_to_string(segment_count - 1.0)));
    lines.push("#EXT-X-ENDLIST".to_owned());
    lines.push(String::new());
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_fixed_matches_javascript() {
        assert_eq!(to_fixed(29.97002997, 3), "29.970");
        assert_eq!(to_fixed(0.0078125, 6), "0.007813");
        assert_eq!(to_fixed(29.9375, 3), "29.938");
        assert_eq!(to_fixed(2.5, 0), "3");
        assert_eq!(to_fixed(1.005, 2), "1.00");
        assert_eq!(to_fixed(9.9999999, 6), "10.000000");
        assert_eq!(to_fixed(2.0, 6), "2.000000");
        assert_eq!(to_fixed(-0.0000001, 6), "-0.000000");
        assert_eq!(to_fixed(-0.0, 2), "0.00");
        assert_eq!(to_fixed(f64::NAN, 6), "NaN");
        assert_eq!(to_fixed(f64::INFINITY, 3), "Infinity");
    }

    fn info(width: i64, height: i64, packets: i64, frames: i64) -> StreamInfo {
        let video = serde_json::json!({
            "index": 0, "codecName": "h264", "profile": 100, "level": 40, "bitrate": 1000,
            "width": width, "height": height, "pixelFormat": "yuv420p", "frameCount": frames,
            "frameRate": 30, "timeBase": 30000, "timeBaseNum": 1001, "rotation": 0,
            "colorPrimaries": 1, "colorMatrix": 1, "colorTransfer": 1,
            "dvProfile": null, "dvLevel": null, "dvBlSignalCompatibilityId": null
        });
        let packets = serde_json::json!({
            "keyframePts": [0], "keyframeAccDuration": [0], "keyframeOwnDuration": [0],
            "totalDuration": packets, "packetCount": packets, "outputFrames": frames
        });
        StreamInfo {
            video_stream: serde_json::from_value(video).unwrap_or_else(|error| panic!("{error}")),
            packets: serde_json::from_value(packets).unwrap_or_else(|error| panic!("{error}")),
        }
    }

    #[test]
    fn generates_media_playlist() {
        let info = info(1920, 1080, 301, 301);
        let segmentation = segmentation(&info);
        let playlist = generate_media_playlist(&info, &segmentation);
        assert!(playlist.starts_with("#EXTM3U\n#EXT-X-VERSION:7\n#EXT-X-INDEPENDENT-SEGMENTS\n#EXT-X-TARGETDURATION:2\n#EXT-X-MEDIA-SEQUENCE:0\n#EXT-X-PLAYLIST-TYPE:VOD\n#EXT-X-MAP:URI=\"init.mp4\"\n#EXTINF:2.002000,\nseg_0.m4s\n"));
        assert!(playlist.ends_with("#EXTINF:0.033367,\nseg_5.m4s\n#EXT-X-ENDLIST\n"));
        assert_eq!(position_to_segment_index(&segmentation, 5.0), 2.0);
        assert_eq!(position_to_segment_index(&segmentation, 500.0), 5.0);
    }

    #[test]
    fn generates_main_playlist_for_enabled_variants() {
        let info = info(1920, 1080, 300, 300);
        let realtime = RealtimeOptions {
            video_codecs: vec!["h264".to_owned()],
            resolutions: vec![480.0, 720.0, 2160.0],
        };
        let playlist = generate_main_playlist("s", &realtime, &info);
        assert_eq!(
            playlist.as_deref(),
            Some(
                "#EXTM3U\n#EXT-X-VERSION:7\n#EXT-X-INDEPENDENT-SEGMENTS\n#EXT-X-STREAM-INF:BANDWIDTH=3375000,RESOLUTION=852x480,CODECS=\"avc1.64001f,mp4a.40.2\",VIDEO-RANGE=SDR,FRAME-RATE=29.970\ns/2/playlist.m3u8\n#EXT-X-STREAM-INF:BANDWIDTH=6750000,RESOLUTION=1280x720,CODECS=\"avc1.64001f,mp4a.40.2\",VIDEO-RANGE=SDR,FRAME-RATE=29.970\ns/5/playlist.m3u8\n"
            )
        );
        let none = RealtimeOptions {
            video_codecs: vec!["vp9".to_owned()],
            resolutions: vec![480.0],
        };
        assert_eq!(generate_main_playlist("s", &none, &info), None);
    }
}
