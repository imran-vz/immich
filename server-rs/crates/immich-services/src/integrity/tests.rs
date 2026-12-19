use std::collections::HashSet;

use chrono::{TimeZone, Utc};
use immich_db::repos::integrity::{IntegrityReportListRow, ReportProperty};
use immich_openapi::IntegrityReport;
use serde_json::json;
use uuid::Uuid;

use super::jobs::{
    checkpoint_value, find_untracked, lookup_paths, parse_checkpoint, properties_for,
};
use super::{csv_file_name, csv_line};

#[test]
fn csv_line_quotes_path_and_prints_null_ids() {
    let id = Uuid::nil();
    let asset_id = Uuid::from_u128(1);
    let row = IntegrityReportListRow {
        id,
        report_type: "missing_file".to_owned(),
        path: "/data/a \"b\",c.jpg".to_owned(),
        asset_id: Some(asset_id),
        file_asset_id: None,
    };
    assert_eq!(
        csv_line(&row),
        format!("{id},missing_file,{asset_id},null,\"/data/a \"\"b\"\",c.jpg\"\n")
    );
}

#[test]
fn csv_disposition_matches_node() {
    assert_eq!(
        csv_file_name(1_734_567_890_123, IntegrityReport::UntrackedFile),
        "attachment; filename=\"1734567890123-untracked_file.csv\""
    );
}

#[test]
fn lookup_paths_include_nfc_and_nfd_forms() {
    let decomposed = "/data/upload/cafe\u{301}.jpg".to_owned();
    let composed = "/data/upload/caf\u{e9}.jpg".to_owned();
    let lookup = lookup_paths(std::slice::from_ref(&decomposed));
    assert_eq!(lookup, vec![decomposed.clone(), composed.clone()]);

    let tracked: HashSet<String> = [composed].into_iter().collect();
    let other = "/data/upload/other.jpg".to_owned();
    assert_eq!(
        find_untracked(
            &[decomposed.clone(), other.clone(), other.clone()],
            &tracked
        ),
        vec![other]
    );
}

#[test]
fn checkpoint_round_trip() {
    let date = Utc.with_ymd_and_hms(2024, 1, 2, 3, 4, 5).single();
    let value = checkpoint_value(date);
    assert_eq!(value, json!({ "date": "2024-01-02T03:04:05.000Z" }));
    assert_eq!(parse_checkpoint(Some(&value)), date);
    assert_eq!(checkpoint_value(None), json!({}));
    assert_eq!(parse_checkpoint(Some(&json!({}))), None);
    assert_eq!(parse_checkpoint(None), None);
}

#[test]
fn delete_properties_per_type() {
    assert_eq!(
        properties_for(Some(IntegrityReport::ChecksumMismatch)),
        vec![Some(ReportProperty::AssetId)]
    );
    assert_eq!(
        properties_for(Some(IntegrityReport::MissingFile)),
        vec![
            Some(ReportProperty::AssetId),
            Some(ReportProperty::FileAssetId)
        ]
    );
    assert_eq!(
        properties_for(Some(IntegrityReport::UntrackedFile)),
        vec![None]
    );
    assert_eq!(properties_for(None).len(), 3);
}
