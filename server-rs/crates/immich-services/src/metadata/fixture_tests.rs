use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde_json::Value;

use super::extract::{self, ExtractInput, FileStats, MotionSource};
use super::geo_tz::GeoTzData;
use super::vendored::js;
use super::vendored::read_task;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn parse_ts(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_str(value, "%Y-%m-%dT%H:%M:%S%.f%:z")
        .ok()
        .map(|value| value.with_timezone(&Utc))
}

fn sha1_hex(data: &[u8]) -> String {
    hex::encode(ring::digest::digest(&ring::digest::SHA1_FOR_LEGACY_USE_ONLY, data).as_ref())
}

#[derive(Default)]
struct Diffs {
    by_column: BTreeMap<String, Vec<String>>,
}

impl Diffs {
    fn push(&mut self, column: &str, file: &str, expected: &Value, actual: &Value) {
        self.by_column
            .entry(column.to_owned())
            .or_default()
            .push(format!("{file}: expected {expected} actual {actual}"));
    }
}

fn number(value: Option<f64>) -> Value {
    value
        .and_then(serde_json::Number::from_f64)
        .map_or(Value::Null, Value::Number)
}

fn text(value: Option<&str>) -> Value {
    value.map_or(Value::Null, |value| Value::String(value.to_owned()))
}

fn ts(value: DateTime<Utc>) -> Value {
    Value::String(value.to_rfc3339())
}

fn same(expected: &Value, actual: &Value) -> bool {
    match (expected, actual) {
        (Value::String(expected), Value::String(actual)) => {
            match (parse_ts(expected), parse_ts(actual)) {
                (Some(expected), Some(actual)) => expected == actual,
                _ => expected == actual,
            }
        }
        (Value::Number(expected), Value::Number(actual)) => expected.as_f64() == actual.as_f64(),
        (Value::Array(expected), Value::Array(actual)) => {
            let mut expected: Vec<String> = expected.iter().map(Value::to_string).collect();
            let mut actual: Vec<String> = actual.iter().map(Value::to_string).collect();
            expected.sort();
            actual.sort();
            expected == actual
        }
        _ => expected == actual,
    }
}

#[test]
fn metadata_fixtures_match_node_snapshot() {
    let root = repo_root();
    let fixtures_path = root.join("e2e/test-assets/metadata/fixtures/exiftool.jsonl");
    let snapshot_path =
        root.join("server/test/medium/specs/exif/__snapshots__/metadata-fixtures.txt");
    let geo_tz_folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.build/geo-tz");
    let (Ok(fixtures), Ok(snapshot), Ok(geo)) = (
        std::fs::read_to_string(&fixtures_path),
        std::fs::read_to_string(&snapshot_path),
        GeoTzData::load(&geo_tz_folder),
    ) else {
        return;
    };
    let geo_tz = |lat: f64, lon: f64| -> Result<Option<String>, String> {
        Ok(geo.find(lat, lon)?.into_iter().next())
    };

    let mut expected_by_file: HashMap<String, Value> = HashMap::new();
    for line in snapshot.lines() {
        let Some((name, json)) = line.split_once(' ') else {
            continue;
        };
        if let Ok(value) = serde_json::from_str::<Value>(json) {
            expected_by_file.insert(name.to_owned(), value);
        }
    }

    let mtime = parse_ts("2024-06-01T12:00:00+00:00").unwrap_or_default();
    let now = Utc::now();
    let mut diffs = Diffs::default();
    let mut checked = 0;
    for line in fixtures.trim_end().split('\n') {
        let Ok(Value::Object(raw)) = serde_json::from_str::<Value>(line) else {
            panic!("invalid fixture line");
        };
        let path = raw
            .get("SourceFile")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let file_name = path.rsplit('/').next().unwrap_or_default().to_owned();
        let size = raw.get("FileSize").map_or(0.0, |value| match value {
            Value::Number(number) => number.as_f64().unwrap_or(0.0),
            Value::String(text) => js::string_to_number(text),
            _ => 0.0,
        });
        let Some(expected) = expected_by_file.get(&file_name) else {
            diffs.push("missing", &file_name, &Value::Null, &Value::Null);
            continue;
        };
        let parsed = read_task::parse_json_output(&format!("[{line}]"))
            .unwrap_or_else(|error| panic!("{error}"));
        let media = read_task::parse_tags(&parsed, &path, &geo_tz)
            .unwrap_or_else(|error| panic!("{file_name}: {error}"));
        let tags = extract::merge_tags(&path, media, None, None);
        let input = ExtractInput {
            file_created_at: now,
            is_edited: false,
            width: None,
            height: None,
            stats: FileStats {
                size,
                mtime_ms: mtime.timestamp_millis() as f64,
                birthtime_ms: 0.0,
            },
            dimensions: None,
            video: None,
        };
        let result = match extract::build(&input, &tags, None) {
            Ok(result) => result,
            Err(error) => {
                diffs.push("error", &file_name, &Value::Null, &Value::String(error.0));
                continue;
            }
        };
        checked += 1;

        let motion_checksum = if extract::is_motion_photo(true, &tags) {
            match extract::motion_source(&tags, size) {
                Some(MotionSource::BinaryTag(tag)) => {
                    Some(sha1_hex(format!("{path}:{tag}").as_bytes()))
                }
                Some(MotionSource::Range { position, length }) => Some(sha1_hex(
                    format!(
                        "{path}:{}:{}",
                        js::number_to_string(position),
                        js::number_to_string(length)
                    )
                    .as_bytes(),
                )),
                Some(MotionSource::OutsideFile) | None => None,
            }
        } else {
            None
        };
        let tag_values = result
            .exif
            .tags
            .as_deref()
            .map(extract::distinct_tag_values)
            .filter(|values| !values.is_empty())
            .map(|values| Value::Array(values.into_iter().map(Value::String).collect()))
            .unwrap_or(Value::Null);

        let asset = &result.asset;
        let actual_asset: Vec<(&str, Value)> = vec![
            ("fileCreatedAt", ts(asset.file_created_at)),
            ("localDateTime", ts(asset.local_date_time)),
            ("fileModifiedAt", ts(asset.file_modified_at)),
            ("width", number(asset.width.flatten())),
            ("height", number(asset.height.flatten())),
            ("duration", number(asset.duration)),
            ("motionChecksum", text(motion_checksum.as_deref())),
            ("tags", tag_values),
        ];
        let exif = &result.exif;
        let actual_exif: Vec<(&str, Value)> = vec![
            ("dateTimeOriginal", ts(exif.date_time_original)),
            ("modifyDate", ts(exif.modify_date)),
            ("timeZone", text(exif.time_zone.as_deref())),
            ("latitude", number(exif.latitude)),
            ("longitude", number(exif.longitude)),
            ("fileSizeInByte", number(Some(exif.file_size_in_byte))),
            ("exifImageHeight", number(exif.exif_image_height)),
            ("exifImageWidth", number(exif.exif_image_width)),
            ("orientation", text(exif.orientation.as_deref())),
            ("projectionType", text(exif.projection_type.as_deref())),
            ("bitsPerSample", number(exif.bits_per_sample)),
            ("colorspace", text(exif.colorspace.as_deref())),
            ("make", text(exif.make.as_deref())),
            ("model", text(exif.model.as_deref())),
            ("fps", number(exif.fps)),
            ("iso", number(exif.iso)),
            ("exposureTime", text(exif.exposure_time.as_deref())),
            ("lensModel", text(exif.lens_model.as_deref())),
            ("fNumber", number(exif.f_number)),
            ("focalLength", number(exif.focal_length)),
            ("description", Value::String(exif.description.clone())),
            (
                "profileDescription",
                text(exif.profile_description.as_deref()),
            ),
            ("rating", number(exif.rating)),
            ("livePhotoCID", text(exif.live_photo_cid.as_deref())),
            ("autoStackId", text(exif.auto_stack_id.as_deref())),
            (
                "tags",
                exif.tags.as_ref().map_or(Value::Null, |tags| {
                    Value::Array(tags.iter().cloned().map(Value::String).collect())
                }),
            ),
        ];
        for (section, actual) in [("asset", actual_asset), ("exif", actual_exif)] {
            let expected_section = expected.get(section).cloned().unwrap_or(Value::Null);
            for (column, actual) in actual {
                let expected_value = expected_section.get(column).cloned().unwrap_or(Value::Null);
                if !same(&expected_value, &actual) {
                    diffs.push(
                        &format!("{section}.{column}"),
                        &file_name,
                        &expected_value,
                        &actual,
                    );
                }
            }
        }
    }

    let mut report = String::new();
    for (column, entries) in &diffs.by_column {
        report.push_str(&format!("{column}: {} diffs\n", entries.len()));
        for entry in entries.iter().take(5) {
            report.push_str(&format!("  {entry}\n"));
        }
    }
    assert!(checked > 2500, "only {checked} fixtures checked\n{report}");
    assert!(diffs.by_column.is_empty(), "{report}");
}
