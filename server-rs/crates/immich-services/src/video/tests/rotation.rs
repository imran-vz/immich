use regex::Regex;
use serde_json::{Value, json};

use super::{ScriptedTranscoder, default_ffmpeg_config};
use crate::video::{ConversionAsset, VideoInterfaces, convert};

fn stream(height: i64, width: i64, rotation: i64, pixel_format: &str, transfer: i64) -> Value {
    json!({
        "index": 0,
        "height": height,
        "width": width,
        "codecName": "h264",
        "frameCount": 100,
        "rotation": rotation,
        "bitrate": 0,
        "colorPrimaries": 1,
        "colorTransfer": transfer,
        "colorMatrix": 1,
        "pixelFormat": pixel_format,
        "frameRate": 60,
        "timeBase": 600,
        "timeBaseNum": 1,
        "profile": 1,
        "level": null,
        "dvBlSignalCompatibilityId": null,
        "dvLevel": null,
        "dvProfile": null
    })
}

fn sdr() -> Value {
    stream(2160, 3840, 90, "yuv420p", 1)
}

fn hdr() -> Value {
    stream(2160, 3840, 90, "yuv420p10le", 18)
}

struct Command {
    input_options: Vec<String>,
    filters: String,
}

async fn get_command(video_stream: Value, ffmpeg: Value) -> Command {
    let asset: ConversionAsset = serde_json::from_value(json!({
        "id": "video-id",
        "ownerId": "user-id",
        "originalPath": "/original/path.ext",
        "videoStream": video_stream,
        "audioStream": { "index": 3, "codecName": "mp3", "bitrate": 100, "profile": null },
        "format": {
            "formatName": "mov,mp4,m4a,3gp,3g2,mj2",
            "formatLongName": "QuickTime / MOV",
            "duration": 0,
            "bitrate": 0,
            "isFragmented": false
        }
    }))
    .expect("asset");
    let mut config = serde_json::to_value(default_ffmpeg_config()).expect("config");
    if let (Some(config), Some(overrides)) = (config.as_object_mut(), ffmpeg.as_object()) {
        config.extend(overrides.clone());
    }
    let config = serde_json::from_value(config).expect("ffmpeg config");
    let interfaces = VideoInterfaces {
        dri: vec!["renderD128".to_owned()],
        mali: true,
    };
    let mut transcoder = ScriptedTranscoder {
        outcomes: Vec::new(),
        calls: Vec::new(),
    };
    convert(&asset, &config, &interfaces, "/out.mp4", &mut transcoder)
        .await
        .expect("conversion");
    let (_, _, command) = transcoder.calls.first().cloned().expect("transcoded");
    let filters = command
        .output_options
        .iter()
        .position(|option| option == "-vf")
        .and_then(|index| command.output_options.get(index + 1))
        .cloned()
        .unwrap_or_default();
    Command {
        input_options: command.input_options,
        filters,
    }
}

fn hw(accel: &str) -> Value {
    json!({ "accel": accel, "accelDecode": true, "transcode": "all" })
}

#[tokio::test]
async fn scales_by_the_stored_dimensions_and_transposes() {
    for (accel, filters) in [
        ("nvenc", "scale_cuda=w=-2:h=720,transpose_cuda=dir=cclock"),
        ("qsv", "vpp_qsv=w=-1:h=720:transpose=cclock:scale_mode=hq"),
        (
            "vaapi",
            "scale_vaapi=w=-2:h=720:mode=hq,transpose_vaapi=dir=cclock",
        ),
        (
            "rkmpp",
            "vpp_rkrga=w=-2:h=720:transpose=cclock:afbc=1:async_depth=4",
        ),
    ] {
        let command = get_command(sdr(), hw(accel)).await;
        assert_eq!(command.filters, filters, "{accel}");
        assert!(
            command
                .input_options
                .windows(2)
                .any(|pair| pair == ["-display_rotation", "0"]),
            "{accel}: {:?}",
            command.input_options
        );
    }
}

#[tokio::test]
async fn transposes_once_when_tone_mapping() {
    for (accel, pattern) in [
        (
            "nvenc",
            r"^scale_cuda=w=-2:h=720,tonemap_cuda=[^,]+,transpose_cuda=dir=cclock$",
        ),
        (
            "qsv",
            r"^vpp_qsv=w=-1:h=720:transpose=cclock:[^,]+,hwmap=[^,]+,tonemap_opencl=[^,]+,hwmap=[^,]+,format=qsv$",
        ),
        (
            "vaapi",
            r"^scale_vaapi=[^,]+,hwmap=[^,]+,tonemap_opencl=[^,]+,transpose_opencl=dir=cclock,hwmap=[^,]+,format=vaapi$",
        ),
        (
            "rkmpp",
            r"^vpp_rkrga=w=-2:h=720:transpose=cclock:format=p010:[^,]+,hwmap=[^,]+,tonemap_opencl=",
        ),
    ] {
        let command = get_command(hdr(), hw(accel)).await;
        let regex = Regex::new(pattern).expect("regex");
        assert!(
            regex.is_match(&command.filters),
            "{accel}: {}",
            command.filters
        );
    }
}

#[tokio::test]
async fn maps_rotations_to_transpose_directions() {
    for (rotation, direction) in [(-90, "clock"), (180, "reversal")] {
        let command = get_command(stream(2160, 3840, rotation, "yuv420p", 1), hw("nvenc")).await;
        assert!(
            command
                .filters
                .contains(&format!("transpose_cuda=dir={direction}")),
            "{rotation}: {}",
            command.filters
        );
    }
}

#[tokio::test]
async fn keeps_the_rotation_when_only_transcoding_audio() {
    let command = get_command(
        sdr(),
        json!({
            "accel": "nvenc",
            "accelDecode": true,
            "transcode": "required",
            "acceptedAudioCodecs": []
        }),
    )
    .await;
    assert!(
        command.input_options.is_empty(),
        "{:?}",
        command.input_options
    );
}

#[tokio::test]
async fn converts_small_10_bit_video_to_nv12_without_scaling() {
    for (accel, filters) in [
        ("nvenc", "scale_cuda=format=nv12"),
        ("qsv", "vpp_qsv=format=nv12:scale_mode=hq"),
        ("vaapi", "scale_vaapi=format=nv12:mode=hq"),
        ("rkmpp", "vpp_rkrga=format=nv12:afbc=1:async_depth=4"),
    ] {
        let command = get_command(
            stream(480, 480, 0, "yuv420p10le", 1),
            json!({ "accel": accel, "accelDecode": true }),
        )
        .await;
        assert_eq!(command.filters, filters, "{accel}");
    }
}
