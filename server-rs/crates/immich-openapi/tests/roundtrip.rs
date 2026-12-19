use immich_openapi::{
    ActivityResponseDto, ExifResponseDto, HlsVideoResolution, JsDate, Permission,
    PluginTemplateStepResponseDto, ServerFeatureLevel, UserAvatarColor, UserResponseDto,
};
use serde::Serialize;
use serde::de::DeserializeOwned;

fn roundtrip<T: Serialize + DeserializeOwned>(json: &str) -> T {
    let parsed: T = serde_json::from_str(json).expect("deserializes");
    let expected: serde_json::Value = serde_json::from_str(json).expect("valid json");
    let text = serde_json::to_string(&parsed).expect("serializes");
    let reparsed: serde_json::Value = serde_json::from_str(&text).expect("output is json");
    assert_eq!(reparsed, expected, "round trip changed {json}");
    let compact = serde_json::to_string(&expected).expect("compact");
    assert_eq!(text, compact, "text differs");
    parsed
}

const USER: &str = r#"{"id":"2b2a6f1e-5c6d-4b8e-9f00-1a2b3c4d5e6f","email":"admin@immich.app","name":"Admin","profileImagePath":"","avatarColor":"primary","profileChangedAt":"2024-01-01T00:00:00.000Z"}"#;

#[test]
fn user_response_round_trips() {
    let user: UserResponseDto = roundtrip(USER);
    assert_eq!(user.avatar_color, UserAvatarColor::Primary);
    assert_eq!(
        user.profile_changed_at.to_string(),
        "2024-01-01T00:00:00.000Z"
    );
}

#[test]
fn activity_with_null_and_nested_user_round_trips() {
    let json = format!(
        r#"{{"id":"0c5d0c8e-2a3b-4c5d-8e9f-0a1b2c3d4e5f","assetId":null,"createdAt":"2024-05-06T07:08:09.123Z","comment":null,"type":"like","user":{USER}}}"#
    );
    let activity: ActivityResponseDto = roundtrip(&json);
    assert_eq!(activity.comment, Some(None));
    assert_eq!(activity.asset_id, None);
}

#[test]
fn optional_nullable_distinguishes_absent_and_null() {
    let absent: ActivityResponseDto = serde_json::from_str(&format!(
        r#"{{"assetId":null,"createdAt":"2024-05-06T07:08:09.123Z","id":"0c5d0c8e-2a3b-4c5d-8e9f-0a1b2c3d4e5f","type":"like","user":{USER}}}"#
    ))
    .expect("deserializes");
    assert_eq!(absent.comment, None);
    let text = serde_json::to_string(&absent).expect("serializes");
    assert!(!text.contains("\"comment\""));
}

#[test]
fn exif_numbers_serialize_like_javascript() {
    let json = r#"{"exifImageWidth":4000,"exifImageHeight":3000,"dateTimeOriginal":"2023-12-31T23:59:59.999Z","fNumber":2.8,"focalLength":50,"latitude":59.9139,"longitude":-10,"city":"Oslo","rating":null}"#;
    let exif: ExifResponseDto = roundtrip(json);
    assert_eq!(exif.focal_length, Some(Some(50.0)));
    let text = serde_json::to_string(&exif).expect("serializes");
    assert!(text.contains(r#""focalLength":50,"#));
    assert!(text.contains(r#""longitude":-10,"#));
    assert!(text.starts_with(r#"{"exifImageWidth":4000,"exifImageHeight":3000,"#));
}

#[test]
fn record_values_round_trip_in_order() {
    let json = r#"{"method":"immich-core#filter","config":{"zeta":1,"alpha":{"nested":[1,2]},"mid":"x"},"enabled":true}"#;
    let step: PluginTemplateStepResponseDto = roundtrip(json);
    let keys: Vec<&String> = step.config.as_ref().expect("config").keys().collect();
    assert_eq!(keys, ["zeta", "alpha", "mid"]);
}

#[test]
fn string_enums_expose_wire_values() {
    assert_eq!(Permission::AssetRead.as_str(), "asset.read");
    assert_eq!(
        "asset.read".parse::<Permission>(),
        Ok(Permission::AssetRead)
    );
    assert_eq!(Permission::AssetRead.to_string(), "asset.read");
    assert!("nope".parse::<Permission>().is_err());
    assert_eq!(
        serde_json::to_string(&UserAvatarColor::Pink).expect("serializes"),
        r#""pink""#
    );
}

#[test]
fn integer_enums_serialize_as_numbers() {
    assert_eq!(
        serde_json::to_string(&HlsVideoResolution::V1080).expect("serializes"),
        "1080"
    );
    let level: ServerFeatureLevel = serde_json::from_str("2").expect("deserializes");
    assert_eq!(level, ServerFeatureLevel::Passkeys);
    assert!(serde_json::from_str::<ServerFeatureLevel>("9").is_err());
}

#[test]
fn js_date_matches_to_iso_string() {
    let date: JsDate = "2024-02-29T12:34:56.789123+02:00".parse().expect("parses");
    assert_eq!(date.to_string(), "2024-02-29T10:34:56.789Z");
    let whole: JsDate = "2024-02-29T00:00:00Z".parse().expect("parses");
    assert_eq!(
        serde_json::to_string(&whole).expect("serializes"),
        r#""2024-02-29T00:00:00.000Z""#
    );
}
