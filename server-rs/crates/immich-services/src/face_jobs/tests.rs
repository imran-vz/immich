use immich_db::repos::face_jobs::ExistingFace;
use serde_json::json;
use uuid::Uuid;

use super::*;
use crate::asset::transform::{Dimensions, EditAction};
use crate::ml_client::faces::{BoundingBox, DetectedFace};

fn existing(id: u128, source: &str, b: [i32; 4], w: i32, h: i32) -> ExistingFace {
    ExistingFace {
        id: Uuid::from_u128(id),
        source_type: source.to_owned(),
        image_width: w,
        image_height: h,
        bounding_box_x1: b[0],
        bounding_box_y1: b[1],
        bounding_box_x2: b[2],
        bounding_box_y2: b[3],
    }
}

fn detected(b: [f64; 4], embedding: &str) -> DetectedFace {
    DetectedFace {
        bounding_box: BoundingBox {
            x1: b[0],
            y1: b[1],
            x2: b[2],
            y2: b[3],
        },
        embedding: embedding.to_owned(),
        score: 0.9,
    }
}

fn dims(width: f64, height: f64) -> Dimensions {
    Dimensions { width, height }
}

fn ids() -> impl FnMut() -> Uuid {
    let mut next = 100_u128;
    move || {
        next += 1;
        Uuid::from_u128(next)
    }
}

#[test]
fn new_faces_are_added_with_embeddings() {
    let asset = Uuid::from_u128(1);
    let changes = match_detected_faces(
        asset,
        &[],
        &[
            detected([10.0, 20.0, 110.0, 140.0], "[1]"),
            detected([200.0, 20.0, 300.0, 140.0], "[2]"),
        ],
        dims(1440.0, 1080.0),
        &[],
        dims(4000.0, 3000.0),
        ids(),
    );
    assert_eq!(changes.faces_to_add.len(), 2);
    assert_eq!(changes.faces_to_add[0].id, Uuid::from_u128(101));
    assert_eq!(changes.faces_to_add[0].image_width, 1440);
    assert_eq!(changes.faces_to_add[0].bounding_box_x2, 110);
    assert_eq!(changes.embeddings[1].face_id, Uuid::from_u128(102));
    assert_eq!(changes.embeddings[1].embedding, "[2]");
    assert!(changes.face_ids_to_remove.is_empty());
}

#[test]
fn matching_ml_face_is_kept_without_embedding_and_unmatched_ml_faces_are_removed() {
    let kept = existing(1, "machine-learning", [100, 100, 200, 200], 1000, 1000);
    let stale = existing(2, "machine-learning", [600, 600, 700, 700], 1000, 1000);
    let changes = match_detected_faces(
        Uuid::from_u128(9),
        &[kept, stale],
        &[detected([51.0, 50.0, 100.0, 100.0], "[1]")],
        dims(500.0, 500.0),
        &[],
        dims(1000.0, 1000.0),
        ids(),
    );
    assert!(changes.faces_to_add.is_empty());
    assert!(changes.embeddings.is_empty());
    assert_eq!(changes.face_ids_to_remove, vec![Uuid::from_u128(2)]);
}

#[test]
fn metadata_faces_are_preferred_and_receive_the_embedding() {
    let ml = existing(1, "machine-learning", [100, 100, 200, 200], 1000, 1000);
    let exif = existing(2, "exif", [102, 101, 201, 199], 1000, 1000);
    let changes = match_detected_faces(
        Uuid::from_u128(9),
        &[ml, exif],
        &[detected([50.0, 50.0, 100.0, 100.0], "[7]")],
        dims(500.0, 500.0),
        &[],
        dims(1000.0, 1000.0),
        ids(),
    );
    assert!(changes.faces_to_add.is_empty());
    assert_eq!(changes.embeddings.len(), 1);
    assert_eq!(changes.embeddings[0].face_id, Uuid::from_u128(2));
    assert_eq!(changes.face_ids_to_remove, vec![Uuid::from_u128(1)]);
}

#[test]
fn second_detection_of_same_ml_face_updates_its_embedding() {
    let ml = existing(1, "machine-learning", [100, 100, 200, 200], 1000, 1000);
    let changes = match_detected_faces(
        Uuid::from_u128(9),
        &[ml],
        &[
            detected([50.0, 50.0, 100.0, 100.0], "[1]"),
            detected([50.0, 50.0, 100.0, 100.0], "[2]"),
        ],
        dims(500.0, 500.0),
        &[],
        dims(1000.0, 1000.0),
        ids(),
    );
    assert!(changes.faces_to_add.is_empty());
    assert_eq!(changes.embeddings.len(), 1);
    assert_eq!(changes.embeddings[0].embedding, "[2]");
    assert!(changes.face_ids_to_remove.is_empty());
}

#[test]
fn edited_preview_boxes_map_back_to_original_space() {
    let edits = [EditAction::parse(
        "crop",
        &json!({"x": 100, "y": 50, "width": 400, "height": 300}),
    )];
    let changes = match_detected_faces(
        Uuid::from_u128(9),
        &[],
        &[detected([25.0, 25.0, 75.0, 75.0], "[1]")],
        dims(200.0, 150.0),
        &edits,
        dims(1000.0, 800.0),
        ids(),
    );
    let face = changes.faces_to_add[0];
    assert_eq!(
        (
            face.bounding_box_x1,
            face.bounding_box_y1,
            face.bounding_box_x2,
            face.bounding_box_y2,
            face.image_width,
            face.image_height
        ),
        (150, 100, 250, 200, 1000, 800)
    );
}

#[test]
fn nightly_skip_uses_string_comparison_like_node() {
    assert!(!is_nightly_up_to_date(None, Some("2026-12-19 05:00:00+00")));
    assert!(!is_nightly_up_to_date(
        Some("2026-12-19T05:00:00.000Z"),
        None
    ));
    assert!(is_nightly_up_to_date(
        Some("2026-12-19T05:00:00.000Z"),
        Some("2026-12-19 06:00:00.123+00")
    ));
    assert!(!is_nightly_up_to_date(
        Some("2026-12-18T05:00:00.000Z"),
        Some("2026-12-19 01:00:00+00")
    ));
    assert!(!is_nightly_up_to_date(
        Some(""),
        Some("2026-12-19 01:00:00+00")
    ));
}

#[test]
fn config_requires_both_switches() {
    let mut value = crate::system_config::defaults().as_ref().clone();
    let config = |value: &serde_json::Value| crate::system_config::SystemConfig {
        value: std::sync::Arc::new(value.clone()),
        dto: crate::system_config::default_config().dto.clone(),
    };
    let parsed = FacialRecognitionConfig::from_system_config(&config(&value)).expect("enabled");
    assert_eq!(parsed.model_name, "buffalo_l");
    assert_eq!(parsed.min_score, 0.7);
    assert_eq!(parsed.max_distance, 0.5);
    assert_eq!(parsed.min_faces, 3);
    value["machineLearning"]["facialRecognition"]["enabled"] = json!(false);
    assert!(FacialRecognitionConfig::from_system_config(&config(&value)).is_none());
    value["machineLearning"]["facialRecognition"]["enabled"] = json!(true);
    value["machineLearning"]["enabled"] = json!(false);
    assert!(FacialRecognitionConfig::from_system_config(&config(&value)).is_none());
}
