use chrono::{TimeZone, Utc};

use super::extract::{self, ExtractInput, Extracted, FileStats};
use super::vendored::read_task::{TagValue, Tags};

fn run(entries: Vec<(&str, TagValue)>, dimensions: Option<(f64, f64)>) -> Extracted {
    let tags: Tags = entries
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value))
        .collect();
    let file_created_at = Utc
        .timestamp_millis_opt(1_717_243_200_000)
        .single()
        .unwrap_or_default();
    let input = ExtractInput {
        file_created_at,
        is_edited: false,
        width: None,
        height: None,
        stats: FileStats {
            size: 123_456.0,
            mtime_ms: 1_717_243_200_000.0,
            birthtime_ms: 1_717_243_200_000.0,
        },
        dimensions,
        video: None,
    };
    match extract::build(&input, &tags, None) {
        Ok(extracted) => extracted,
        Err(error) => panic!("build: {error}"),
    }
}

fn rating(value: TagValue) -> Option<f64> {
    run(vec![("Rating", value)], None).exif.rating
}

#[test]
fn handles_invalid_rating_value() {
    assert_eq!(rating(TagValue::Number(6.0)), None);
}

#[test]
fn handles_valid_rating_value() {
    assert_eq!(rating(TagValue::Number(5.0)), Some(5.0));
}

#[test]
fn keeps_minus_one_as_rejected() {
    assert_eq!(rating(TagValue::Number(-1.0)), Some(-1.0));
}

#[test]
fn handles_zero_as_unrated() {
    assert_eq!(rating(TagValue::Number(0.0)), None);
}

#[test]
fn rounds_rating_before_validating() {
    assert_eq!(rating(TagValue::Number(0.6)), Some(1.0));
    assert_eq!(rating(TagValue::Number(0.4)), None);
    assert_eq!(rating(TagValue::Number(-1.4)), Some(-1.0));
    assert_eq!(rating(TagValue::Number(-1.5)), Some(-1.0));
    assert_eq!(rating(TagValue::Number(-1.6)), None);
    assert_eq!(rating(TagValue::Number(5.4)), Some(5.0));
    assert_eq!(rating(TagValue::Number(5.5)), None);
    assert_eq!(rating(TagValue::String("3".to_owned())), None);
    assert_eq!(
        rating(TagValue::Array(vec![TagValue::Number(-1.0)])),
        Some(-1.0)
    );
    assert_eq!(rating(TagValue::Bool(true)), Some(1.0));
    assert_eq!(rating(TagValue::Bool(false)), None);
    assert_eq!(run(vec![], None).exif.rating, None);
}

#[test]
fn sets_width_and_height_for_normal_images() {
    let extracted = run(
        vec![
            ("ImageWidth", TagValue::Number(1000.0)),
            ("ImageHeight", TagValue::Number(2000.0)),
        ],
        None,
    );
    assert_eq!(extracted.exif.exif_image_width, Some(1000.0));
    assert_eq!(extracted.exif.exif_image_height, Some(2000.0));
    assert_eq!(extracted.asset.width, Some(Some(1000.0)));
    assert_eq!(extracted.asset.height, Some(Some(2000.0)));
}

#[test]
fn stores_non_positive_width_and_height_as_unknown() {
    let extracted = run(
        vec![
            ("ImageWidth", TagValue::Number(0.0)),
            ("ImageHeight", TagValue::Number(-1.0)),
        ],
        None,
    );
    assert_eq!(extracted.exif.exif_image_width, None);
    assert_eq!(extracted.exif.exif_image_height, None);
    assert_eq!(extracted.asset.width, Some(None));
    assert_eq!(extracted.asset.height, Some(None));
}

#[test]
fn stores_non_integer_width_and_height_as_unknown() {
    let extracted = run(
        vec![
            ("ImageWidth", TagValue::Number(100.5)),
            ("ImageHeight", TagValue::String("200".to_owned())),
        ],
        None,
    );
    assert_eq!(extracted.exif.exif_image_width, None);
    assert_eq!(extracted.exif.exif_image_height, None);
}

#[test]
fn swaps_asset_width_and_height_for_rotated_images() {
    let extracted = run(
        vec![
            ("ImageWidth", TagValue::Number(1000.0)),
            ("ImageHeight", TagValue::Number(2000.0)),
            ("Orientation", TagValue::Number(6.0)),
        ],
        None,
    );
    assert_eq!(extracted.asset.width, Some(Some(2000.0)));
    assert_eq!(extracted.asset.height, Some(Some(1000.0)));
}

#[test]
fn rotated_images_with_one_unknown_dimension_keep_it_unknown() {
    let extracted = run(
        vec![
            ("ImageWidth", TagValue::Number(1000.0)),
            ("ImageHeight", TagValue::Number(0.0)),
            ("Orientation", TagValue::Number(6.0)),
        ],
        None,
    );
    assert_eq!(extracted.exif.exif_image_width, Some(1000.0));
    assert_eq!(extracted.exif.exif_image_height, None);
    assert_eq!(extracted.asset.width, Some(None));
    assert_eq!(extracted.asset.height, Some(Some(1000.0)));
}

#[test]
fn decoder_dimensions_are_validated_too() {
    let extracted = run(
        vec![
            ("ImageWidth", TagValue::Number(7168.0)),
            ("ImageHeight", TagValue::Number(5120.0)),
        ],
        Some((0.0, 4688.0)),
    );
    assert_eq!(extracted.exif.exif_image_width, None);
    assert_eq!(extracted.exif.exif_image_height, Some(4688.0));
}
