use serde_json::json;

use super::default_ffmpeg_config;
use crate::video::{CodecConfig, TranscodeTarget, VideoStreamInfo};

fn motion_clip_beside_still_frame() -> VideoStreamInfo {
    serde_json::from_value(json!({
        "index": 0,
        "height": 720,
        "width": 1280,
        "codecName": "h264",
        "frameCount": 43,
        "rotation": 0,
        "bitrate": 8823939,
        "colorPrimaries": 5,
        "colorTransfer": 6,
        "colorMatrix": 6,
        "pixelFormat": "yuv420p",
        "frameRate": 19.86,
        "timeBase": 90000,
        "timeBaseNum": 1,
        "profile": 100,
        "level": 31,
        "dvBlSignalCompatibilityId": null,
        "dvLevel": null,
        "dvProfile": null
    }))
    .expect("video stream")
}

#[test]
fn thumbnail_reads_the_probed_video_stream_instead_of_ffmpegs_pick() {
    let mut video = motion_clip_beside_still_frame();
    for index in [0, 1, 3] {
        video.index = index;
        let command = CodecConfig::thumbnail(&default_ffmpeg_config())
            .get_command(TranscodeTarget::Video, &video, None, None)
            .expect("thumbnail command");
        let expected_map = format!("0:{index}");
        assert_eq!(
            command.output_options[..2],
            ["-map".to_owned(), expected_map]
        );
        assert_eq!(
            command
                .output_options
                .iter()
                .filter(|option| *option == "-map")
                .count(),
            1
        );
    }
}
