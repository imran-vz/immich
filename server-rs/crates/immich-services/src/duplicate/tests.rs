use immich_db::repos::asset::{ExifJson, TagJson};
use serde_json::json;

use super::*;

fn uuid(n: u128) -> Uuid {
    Uuid::from_u128(n)
}

fn asset(n: u128, exif: serde_json::Value) -> AssetJson {
    AssetJson {
        id: uuid(n),
        visibility: "timeline".to_owned(),
        exif_info: Some(serde_json::from_value::<ExifJson>(exif).expect("exif")),
        ..AssetJson::default()
    }
}

fn mapped(assets: &[AssetJson]) -> Vec<AssetResponseDto> {
    assets
        .iter()
        .map(|asset| map_asset_json(asset, &MapAssetOptions::for_user(uuid(0))))
        .collect()
}

#[test]
fn suggests_largest_then_richest_exif() {
    let assets = [
        asset(1, json!({"fileSizeInByte": 100, "make": "A"})),
        asset(2, json!({"fileSizeInByte": 300})),
        asset(3, json!({"fileSizeInByte": 300, "make": "B", "city": "X"})),
        asset(
            4,
            json!({"fileSizeInByte": 200, "make": "B", "city": "X", "iso": 100}),
        ),
    ];
    assert_eq!(
        suggest_duplicate_keep_asset_ids(&mapped(&assets)),
        vec![uuid(3)]
    );
}

#[test]
fn ties_keep_the_last_asset() {
    let assets = [
        asset(1, json!({"fileSizeInByte": 300, "make": "B"})),
        asset(2, json!({"fileSizeInByte": 300, "model": "C"})),
    ];
    assert_eq!(
        suggest_duplicate_keep_asset_ids(&mapped(&assets)),
        vec![uuid(2)]
    );
    assert!(suggest_duplicate_keep_asset_ids(&[]).is_empty());
}

#[test]
fn exif_count_counts_truthy_values() {
    let exif = mapped(&[asset(
        1,
        json!({"make": "", "model": "M", "iso": 0, "fNumber": 2.8, "rating": 0, "latitude": 0.0, "fileSizeInByte": 5}),
    )]);
    assert_eq!(get_exif_count(exif_of(&exif[0])), 3);
    assert_eq!(get_exif_count(None), 0);
}

#[test]
fn merge_plan_matches_node() {
    let row = |asset: u128, duplicate: Option<u128>| DuplicateSearchRow {
        asset_id: uuid(asset),
        duplicate_id: duplicate.map(uuid),
        distance: 0.0,
    };
    let fresh = || uuid(99);

    let (target, assets, sources) = plan_merge(uuid(1), None, &[row(2, None), row(3, None)], fresh);
    assert_eq!(target, uuid(99));
    assert_eq!(assets, vec![uuid(2), uuid(3), uuid(1)]);
    assert!(sources.is_empty());

    let (target, assets, sources) = plan_merge(
        uuid(1),
        None,
        &[
            row(2, Some(20)),
            row(3, Some(30)),
            row(4, Some(20)),
            row(5, None),
        ],
        fresh,
    );
    assert_eq!(target, uuid(20));
    assert_eq!(assets, vec![uuid(3), uuid(5), uuid(1)]);
    assert_eq!(sources, vec![uuid(30)]);

    let (target, assets, sources) = plan_merge(
        uuid(1),
        Some(uuid(10)),
        &[row(2, Some(20)), row(3, Some(10))],
        fresh,
    );
    assert_eq!(target, uuid(10));
    assert_eq!(assets, vec![uuid(2), uuid(1)]);
    assert_eq!(sources, vec![uuid(20)]);
}

#[test]
fn sync_merge_result_matches_node() {
    let mut a = asset(
        1,
        json!({"rating": 2, "description": "line one\r\nshared", "latitude": 1.5, "longitude": 2.5}),
    );
    a.is_favorite = true;
    a.visibility = "archive".to_owned();
    a.tags = Some(vec![TagJson {
        id: uuid(7),
        value: "a/b".to_owned(),
        ..TagJson::default()
    }]);
    let b = asset(
        2,
        json!({"rating": 4, "description": " shared \n\nline two", "latitude": 1.5, "longitude": 2.5}),
    );
    let result = get_sync_merge_result(&[a, b], &[vec![uuid(50), uuid(51)], vec![uuid(50)]]);
    assert!(result.is_favorite);
    assert_eq!(result.visibility, Some("archive"));
    assert_eq!(result.exif_update.rating, Some(Some(4)));
    assert_eq!(
        result.exif_update.description.as_deref(),
        Some("line one\nshared\nline two")
    );
    assert_eq!(result.exif_update.latitude, Some(1.5));
    assert_eq!(
        result.locked_columns,
        vec!["rating", "description", "latitude", "longitude"]
    );
    assert_eq!(result.merged_album_ids, vec![uuid(50), uuid(51)]);
    assert_eq!(result.merged_tag_ids, vec![uuid(7)]);
    assert_eq!(result.merged_tag_values, vec!["a/b"]);

    let c = asset(3, json!({"latitude": 1.0, "longitude": 2.0}));
    let d = asset(4, json!({"latitude": 1.1, "longitude": 2.0}));
    let result = get_sync_merge_result(&[c, d], &[]);
    assert_eq!(result.exif_update.latitude, None);
    assert!(result.exif_update.is_empty());
    assert!(!result.is_favorite);
    assert_eq!(result.visibility, Some("timeline"));
}
