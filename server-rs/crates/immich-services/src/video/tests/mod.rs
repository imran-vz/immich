mod rotation;
mod thumbnail;

use std::collections::BTreeSet;
use std::future::Future;

use serde::Deserialize;
use serde_json::Value;

use super::{
    AudioStreamInfo, CodecConfig, ConversionAsset, ConversionOutcome, FfmpegConfig, FfmpegError,
    HlsCommandOptions, TranscodeCommand, TranscodeTarget, Transcoder, VideoFormat, VideoInterfaces,
    VideoStreamInfo, VideoTuning, convert, hls_seek_seconds,
};
use crate::storage::StorageCore;

const COMMANDS: &str = include_str!("fixtures/commands.json");
const CONVERSIONS: &str = include_str!("fixtures/conversions.json");
const CREATE_ERRORS: &str = include_str!("fixtures/create_errors.json");
const PROBES: &str = include_str!("fixtures/probes.json");
const SWEEP_COMMANDS: &str = include_str!("fixtures/sweep_commands.json");
const SWEEP_CREATE_ERRORS: &str = include_str!("fixtures/sweep_create_errors.json");

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CommandRecord {
    #[serde(default)]
    test: String,
    kind: String,
    class_name: String,
    config: FfmpegConfig,
    interfaces: Option<VideoInterfaces>,
    tune: Option<VideoTuning>,
    #[serde(default)]
    thumbnail: bool,
    args: Value,
    result: Value,
    error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CommandArgs {
    target: TranscodeTarget,
    video: VideoStreamInfo,
    audio: Option<AudioStreamInfo>,
    format: Option<VideoFormat>,
}

#[derive(Debug, Deserialize)]
struct HlsArgs {
    options: HlsCommandOptions,
    video: VideoStreamInfo,
    audio: Option<AudioStreamInfo>,
}

fn records<T: for<'de> Deserialize<'de>>(source: &str) -> Vec<T> {
    serde_json::from_str(source).expect("fixture parses")
}

fn codec_for(record: &CommandRecord) -> Result<CodecConfig, String> {
    if record.thumbnail {
        return Ok(CodecConfig::thumbnail(&record.config));
    }
    CodecConfig::create(
        &record.config,
        &record.interfaces.clone().unwrap_or_default(),
        record.tune,
    )
    .map_err(|error| error.0)
}

#[test]
fn golden_commands() {
    let records: Vec<CommandRecord> = records(COMMANDS);
    assert!(records.len() > 100);
    assert_command_corpus(&records);
}

#[test]
fn sweep_commands() {
    let records: Vec<CommandRecord> = records(SWEEP_COMMANDS);
    assert!(records.len() > 500);
    assert_command_corpus(&records);
}

fn assert_command_corpus(records: &[CommandRecord]) {
    let mut failures = Vec::new();
    for (index, record) in records.iter().enumerate() {
        let codec = match codec_for(record) {
            Ok(codec) => codec,
            Err(error) => {
                failures.push(format!("#{index} {}: create failed: {error}", record.test));
                continue;
            }
        };
        if codec.encoder.class_name() != record.class_name {
            failures.push(format!(
                "{}: class {} != {}",
                record.test,
                codec.encoder.class_name(),
                record.class_name
            ));
            continue;
        }
        let (actual, expected) = match record.kind.as_str() {
            "command" => {
                let args: CommandArgs =
                    serde_json::from_value(record.args.clone()).expect("command args");
                let actual = codec
                    .get_command(
                        args.target,
                        &args.video,
                        args.audio.as_ref(),
                        args.format.as_ref(),
                    )
                    .map(|command| serde_json::to_value(command).expect("serializable"))
                    .map_err(|error| error.0);
                (actual, record.result.clone())
            }
            "hls" => {
                let args: HlsArgs = serde_json::from_value(record.args.clone()).expect("hls args");
                let options = with_computed_seek(&args.options);
                let actual = codec
                    .get_hls_command(&options, &args.video, args.audio.as_ref())
                    .map(|command| serde_json::to_value(command).expect("serializable"))
                    .map_err(|error| error.0);
                (actual, record.result.clone())
            }
            other => panic!("unknown kind {other}"),
        };
        match (&actual, &record.error) {
            (Ok(actual), None) if *actual == expected => {}
            (Err(actual), Some(expected)) if actual == expected => {}
            _ => failures.push(format!(
                "#{index} {} [{}]:\n  expected {:?} {}\n  actual   {:?}",
                record.test, record.class_name, record.error, expected, actual
            )),
        }
    }
    assert!(
        failures.is_empty(),
        "{} golden command mismatches:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

fn computed_seek(options: &HlsCommandOptions) -> (f64, f64) {
    hls_seek_seconds(
        options.packet_count,
        options.total_duration,
        options.time_base,
        options.time_base_num,
        options.segment_duration,
        options.start_segment,
    )
}

fn with_computed_seek(options: &HlsCommandOptions) -> HlsCommandOptions {
    let mut options = options.clone();
    let computed = computed_seek(&options).1;
    if options
        .seek_seconds
        .is_some_and(|seek| (seek - computed).abs() < 1e-9)
    {
        options.seek_seconds = Some(computed);
    }
    options
}

#[test]
fn golden_hls_seek_and_gop() {
    let records: Vec<CommandRecord> = records(COMMANDS);
    let mut checked = 0;
    for record in records.iter().filter(|record| record.kind == "hls") {
        let args: HlsArgs = serde_json::from_value(record.args.clone()).expect("hls args");
        let (gop, seek) = computed_seek(&args.options);
        assert_eq!(gop, record.config.gop_size as f64, "{}", record.test);
        let result: Vec<String> = serde_json::from_value(record.result.clone()).expect("hls argv");
        let expected_seek = result
            .iter()
            .position(|arg| arg == "-ss")
            .map_or_else(|| "0".to_owned(), |index| result[index + 1].clone());
        assert_eq!(super::js::number(seek), expected_seek, "{}", record.test);
        checked += 1;
    }
    assert!(checked > 50);
}

#[derive(Debug, Deserialize)]
struct CreateErrorRecord {
    #[serde(default)]
    test: String,
    config: FfmpegConfig,
    interfaces: VideoInterfaces,
    tune: Option<VideoTuning>,
    error: String,
}

#[test]
fn golden_create_errors() {
    assert_create_errors(records(CREATE_ERRORS));
}

#[test]
fn sweep_create_errors() {
    assert_create_errors(records(SWEEP_CREATE_ERRORS));
}

fn assert_create_errors(records: Vec<CreateErrorRecord>) {
    assert!(!records.is_empty());
    for record in records {
        let actual = CodecConfig::create(&record.config, &record.interfaces, record.tune);
        assert_eq!(
            actual.map(|_| ()).map_err(|error| error.0),
            Err(record.error),
            "{}",
            record.test
        );
    }
}

#[derive(Debug, Clone, Deserialize)]
struct TranscodeCall {
    input: String,
    output: String,
    command: TranscodeCommand,
    outcome: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpsertedFile {
    asset_id: String,
    #[serde(rename = "type")]
    file_type: String,
    path: String,
    is_edited: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ConversionRecord {
    test: String,
    ffmpeg: Option<FfmpegConfig>,
    video_interfaces: VideoInterfaces,
    asset: Option<ConversionAsset>,
    transcode: Vec<TranscodeCall>,
    queued_file_deletes: Vec<Vec<String>>,
    deleted_file_ids: Vec<Vec<String>>,
    upserted_files: Vec<UpsertedFile>,
    status: Option<String>,
    error: Option<String>,
}

fn default_ffmpeg_config() -> FfmpegConfig {
    let defaults = crate::system_config::default_config();
    serde_json::from_value(defaults.get("ffmpeg").cloned().expect("ffmpeg defaults"))
        .expect("ffmpeg config")
}

struct ScriptedTranscoder {
    outcomes: Vec<String>,
    calls: Vec<(String, String, TranscodeCommand)>,
}

impl Transcoder for ScriptedTranscoder {
    fn transcode(
        &mut self,
        input: &str,
        output: &str,
        command: &TranscodeCommand,
    ) -> impl Future<Output = Result<(), FfmpegError>> + Send {
        let outcome = self
            .outcomes
            .get(self.calls.len())
            .cloned()
            .unwrap_or_else(|| "fulfilled".to_owned());
        self.calls
            .push((input.to_owned(), output.to_owned(), command.clone()));
        async move {
            if outcome == "rejected" {
                Err(FfmpegError {
                    message: "Error transcoding video".to_owned(),
                    stderr: String::new(),
                })
            } else {
                Ok(())
            }
        }
    }
}

#[tokio::test]
async fn golden_conversions() {
    let records: Vec<ConversionRecord> = records(CONVERSIONS);
    assert!(records.len() > 100);
    let storage = StorageCore::new("/data");
    let mut failures = Vec::new();
    for record in records {
        let Some(asset) = record.asset else {
            assert_eq!(record.status.as_deref(), Some("failed"), "{}", record.test);
            continue;
        };
        let config = record.ffmpeg.unwrap_or_else(default_ffmpeg_config);
        let output = storage.get_encoded_video_path(&asset.owner_id, &asset.id);
        let mut transcoder = ScriptedTranscoder {
            outcomes: record
                .transcode
                .iter()
                .map(|call| call.outcome.clone())
                .collect(),
            calls: Vec::new(),
        };
        let result = convert(
            &asset,
            &config,
            &record.video_interfaces,
            &output,
            &mut transcoder,
        )
        .await;

        let expected_calls: Vec<(String, String, TranscodeCommand)> = record
            .transcode
            .iter()
            .map(|call| {
                (
                    call.input.clone(),
                    call.output.clone(),
                    call.command.clone(),
                )
            })
            .collect();
        if transcoder.calls != expected_calls {
            failures.push(format!(
                "{}: transcode calls differ\n  expected {:#?}\n  actual   {:#?}",
                record.test, expected_calls, transcoder.calls
            ));
            continue;
        }

        let matches = match (&result, record.status.as_deref(), &record.error) {
            (Err(error), None, Some(expected)) => error.to_string() == *expected,
            (Ok(ConversionOutcome::Failed), Some("failed"), None) => {
                record.upserted_files.is_empty() && record.queued_file_deletes.is_empty()
            }
            (Ok(ConversionOutcome::Skipped { stale }), Some("skipped"), None) => match stale {
                Some(stale) => {
                    record.queued_file_deletes == vec![vec![stale.path.clone()]]
                        && record.deleted_file_ids
                            == vec![stale.id.clone().into_iter().collect::<Vec<_>>()]
                }
                None => record.queued_file_deletes.is_empty() && record.deleted_file_ids.is_empty(),
            },
            (Ok(ConversionOutcome::Success { path }), Some("success"), None) => {
                record.upserted_files.len() == 1
                    && record.upserted_files[0].path == *path
                    && record.upserted_files[0].asset_id == asset.id
                    && record.upserted_files[0].file_type == "encoded_video"
                    && !record.upserted_files[0].is_edited
            }
            _ => false,
        };
        if !matches {
            failures.push(format!(
                "{}: outcome {:?} vs status {:?} error {:?}",
                record.test, result, record.status, record.error
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} conversion mismatches:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn golden_corpus_covers_every_codec_class() {
    let records: Vec<CommandRecord> = records(COMMANDS);
    let classes: BTreeSet<&str> = records
        .iter()
        .map(|record| record.class_name.as_str())
        .collect();
    for class in [
        "H264Config",
        "HEVCConfig",
        "VP9Config",
        "AV1Config",
        "ThumbnailConfig",
        "NvencSwDecodeConfig",
        "NvencHwDecodeConfig",
        "QsvSwDecodeConfig",
        "QsvHwDecodeConfig",
        "VaapiSwDecodeConfig",
        "VaapiHwDecodeConfig",
        "RkmppSwDecodeConfig",
        "RkmppHwDecodeConfig",
    ] {
        assert!(classes.contains(class), "missing {class}");
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProbeRecord {
    file: String,
    ffprobe_output: String,
    count_frames: bool,
    expected: super::VideoInfo,
    packets_output: Option<String>,
    expected_packets: Option<super::VideoPacketInfo>,
}

#[test]
fn golden_probes() {
    let records: Vec<ProbeRecord> = records(PROBES);
    for record in records {
        let actual = super::to_video_info(
            &super::parse_ffprobe_output(&record.ffprobe_output),
            record.count_frames,
        );
        assert_eq!(actual, record.expected, "{}", record.file);
        if let Some(output) = &record.packets_output {
            assert_eq!(
                super::parse_packets(output),
                record.expected_packets,
                "{} packets",
                record.file
            );
        }
    }
}

#[tokio::test]
#[ignore = "needs ffprobe and e2e/test-assets/videos"]
async fn live_probe_matches_node() {
    let records: Vec<ProbeRecord> = records(PROBES);
    let base = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../e2e/test-assets/videos"
    );
    for record in records {
        let path = format!("{base}/{}", record.file);
        let actual = super::probe(&path, record.count_frames)
            .await
            .expect("ffprobe runs");
        assert_eq!(actual, record.expected, "{}", record.file);
        if record.packets_output.is_some() {
            let index = record.expected.video_streams[0].index;
            let packets = super::probe_packets(&path, index)
                .await
                .expect("ffprobe runs")
                .expect("packets");
            let expected = record.expected_packets.clone().expect("expected packets");
            assert_eq!(
                packets.packet_count, expected.packet_count,
                "{} packets",
                record.file
            );
            assert_eq!(
                packets.output_frames, expected.output_frames,
                "{} frames",
                record.file
            );
            assert_eq!(
                packets.keyframe_pts, expected.keyframe_pts,
                "{} keyframes",
                record.file
            );
        }
    }
}
