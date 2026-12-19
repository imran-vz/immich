use super::*;

fn crop(x: f64, y: f64, size: f64) -> EditAction {
    EditAction::Crop {
        x,
        y,
        width: size,
        height: size,
    }
}

#[test]
fn face_crops_match_node() {
    let cases = [
        (
            (2160.0, 2880.0),
            (2160.0, 3840.0),
            (5.0, 5.0, 505.0, 505.0),
            crop(0.0, 85.0, 510.0),
        ),
        (
            (400.0, 500.0),
            (1000.0, 1000.0),
            (100.0, 100.0, 200.0, 200.0),
            crop(238.0, 163.0, 274.0),
        ),
        (
            (500.0, 500.0),
            (1000.0, 1000.0),
            (300.0, 300.0, 495.0, 495.0),
            crop(591.0, 591.0, 408.0),
        ),
        (
            (2162.0, 1440.0),
            (4624.0, 3080.0),
            (-176.0, -230.0, 193.0, 251.0),
            crop(0.0, 62.0, 412.0),
        ),
        (
            (2162.0, 1440.0),
            (4624.0, 3080.0),
            (2097.0, 0.0, 2171.0, 152.0),
            crop(4485.0, 94.0, 138.0),
        ),
    ];
    for (old, new, face, expected) in cases {
        assert_eq!(get_crop(old, new, face), expected, "{face:?}");
    }
}

#[test]
fn srgb_detection_matches_node() {
    assert!(is_srgb(Some("sRGB"), None, None));
    assert!(is_srgb(None, Some("sRGB v1.31"), None));
    assert!(is_srgb(None, None, Some(8)));
    assert!(is_srgb(None, None, None));
    assert!(!is_srgb(Some("Adobe RGB"), None, None));
    assert!(!is_srgb(None, Some("sP3C"), None));
    assert!(!is_srgb(None, None, Some(16)));
    assert!(is_srgb(Some("sRGB"), None, Some(16)));
    assert!(is_srgb(None, Some("sRGB"), Some(16)));
}

#[test]
fn image_config_parses_defaults() {
    let defaults = crate::system_config::defaults();
    let config: Option<ImageConfig> = defaults
        .get("image")
        .cloned()
        .and_then(|value| serde_json::from_value(value).ok());
    let Some(config) = config else {
        panic!("default image config does not parse");
    };
    assert_eq!(config.thumbnail.format(), Format::Webp);
    assert_eq!(config.thumbnail.size, Some(360));
    assert_eq!(config.preview.format(), Format::Jpeg);
    assert_eq!(config.preview.size, Some(1440));
    assert!(!config.fullsize.enabled);
    assert!(!config.extract_embedded);
    assert_eq!(config.colorspace, "p3");
}

#[test]
fn extracted_format_by_tag() {
    assert_eq!(ExtractedFormat::for_tag("PreviewJXL"), ExtractedFormat::Jxl);
    assert_eq!(
        ExtractedFormat::for_tag("JpgFromRaw2"),
        ExtractedFormat::Jpeg
    );
    assert!(!mime_types::is_web_supported_image(" .jxl"));
    assert!(mime_types::is_web_supported_image(" .jpeg"));
}

#[test]
fn crop_box_spans_the_crop_edit() {
    let edits = [
        EditAction::Rotate { angle: 90.0 },
        EditAction::Crop {
            x: 10.0,
            y: 20.0,
            width: 30.0,
            height: 40.0,
        },
    ];
    assert_eq!(
        crop_box(&edits),
        Some(BoundingBox {
            x1: 10.0,
            y1: 20.0,
            x2: 40.0,
            y2: 60.0
        })
    );
    assert_eq!(crop_box(&[]), None);
}

#[test]
fn orientation_is_parsed_like_number() {
    assert_eq!(js_int("6"), Some(6));
    assert_eq!(js_int(""), None);
    assert_eq!(js_int("x"), None);
}
