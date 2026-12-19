use std::str::FromStr;

use immich_openapi::{ADMIN_CONFIG_DTO, OperationId, validate_request};
use serde_json::{Value, json};

const CASES: &str = include_str!("data/parity_f5.json");

fn cases() -> Vec<Value> {
    let data: Value = serde_json::from_str(CASES).expect("cases parse");
    data.get("cases")
        .and_then(Value::as_array)
        .cloned()
        .expect("cases array")
}

fn case(name: &str) -> Value {
    cases()
        .into_iter()
        .find(|case| case.get("name").and_then(Value::as_str) == Some(name))
        .expect("case exists")
}

fn pairs(case: &Value, key: &str) -> Vec<(String, String)> {
    case.get(key)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|pair| {
                    Some((
                        pair.get(0)?.as_str()?.to_owned(),
                        pair.get(1)?.as_str()?.to_owned(),
                    ))
                })
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn validation_issues_match_node_exactly() {
    let mut failures = Vec::new();
    for case in cases() {
        let name = case.get("name").and_then(Value::as_str).unwrap_or_default();
        let operation = case
            .get("operationId")
            .and_then(Value::as_str)
            .and_then(|id| OperationId::from_str(id).ok())
            .expect("operation");
        let result = validate_request(
            operation,
            &pairs(&case, "pathParams"),
            &pairs(&case, "query"),
            case.get("body").filter(|body| !body.is_null()),
        );
        let actual = match result {
            Ok(()) => Value::Null,
            Err(issues) => serde_json::to_value(issues).expect("issues serialize"),
        };
        let expected = case.get("errors").cloned().unwrap_or(Value::Null);
        if actual != expected {
            failures.push(format!("{name}:\n  node: {expected}\n  rust: {actual}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn system_config_coerces_like_node() {
    let body = case("cfg-coerce").get("body").cloned().expect("body");
    let parsed = immich_openapi::zod::validate(ADMIN_CONFIG_DTO, &body).expect("valid");
    assert_eq!(parsed["ffmpeg"]["crf"], json!(30));
    assert_eq!(parsed["ffmpeg"]["threads"], json!(2));
    assert_eq!(parsed["ffmpeg"]["twoPass"], json!(true));
    assert_eq!(parsed["map"]["enabled"], json!(false));
    assert_eq!(parsed["oauth"]["enabled"], json!(false));

    let body = case("cfg-edge").get("body").cloned().expect("body");
    let parsed = immich_openapi::zod::validate(ADMIN_CONFIG_DTO, &body).expect("valid");
    assert_eq!(parsed["ffmpeg"]["crf"], json!(0));
    assert_eq!(parsed["ffmpeg"]["bframes"], json!(1));
    assert_eq!(parsed["ffmpeg"]["refs"], json!(0));
}

#[test]
fn folder_view_path_is_optional_like_node() {
    let parsed = immich_openapi::GetAssetsByOriginalPathParams::parse(&[], &[]).expect("valid");
    assert_eq!(parsed.path, "");
    let query = [("path".to_owned(), "a/b".to_owned())];
    let parsed = immich_openapi::GetAssetsByOriginalPathParams::parse(&[], &query).expect("valid");
    assert_eq!(parsed.path, "a/b");
}

fn messages(issues: &[immich_openapi::ValidationIssue]) -> Vec<(String, String)> {
    issues
        .iter()
        .map(|issue| (issue.path.join("."), issue.message.clone()))
        .collect()
}

fn pair(name: &str, value: &str) -> (String, String) {
    (name.to_owned(), value.to_owned())
}

#[test]
fn hls_headers_validate_like_node() {
    let id = "4434bad0-6cda-43f9-8065-c93f03b017c4";
    let path = [
        pair("id", id),
        pair("sessionId", id),
        pair("variantIndex", "0"),
    ];
    let playlist = |value: &str| {
        immich_openapi::GetMediaPlaylistParams::parse_with_headers(
            &path,
            &[],
            &[pair("X-Immich-Hls-Pos", value)],
        )
    };
    let issues = playlist("abc").expect_err("invalid");
    assert_eq!(
        messages(&issues),
        [pair(
            "x-immich-hls-pos",
            "Invalid input: expected number, received NaN"
        )]
    );
    let issues = playlist("1e400").expect_err("invalid");
    assert_eq!(
        messages(&issues),
        [pair(
            "x-immich-hls-pos",
            "Invalid input: expected number, received number"
        )]
    );
    let issues = playlist("-1").expect_err("invalid");
    assert_eq!(
        messages(&issues),
        [pair(
            "x-immich-hls-pos",
            "Too small: expected number to be >=0"
        )]
    );
    assert_eq!(
        playlist("12.5").expect("valid").x_immich_hls_pos,
        Some(12.5)
    );

    let segment_path = [
        pair("id", id),
        pair("sessionId", id),
        pair("variantIndex", "0"),
        pair("filename", "init.mp4"),
    ];
    let segment = |headers: &[(String, String)]| {
        immich_openapi::GetSegmentParams::parse_with_headers(&segment_path, &[], headers)
    };
    let issues = segment(&[pair("x-immich-hls-msn", "1.5")]).expect_err("invalid");
    assert_eq!(
        messages(&issues),
        [pair(
            "x-immich-hls-msn",
            "Invalid input: expected int, received number"
        )]
    );
    let issues = segment(&[pair("x-immich-hls-msn", "1"), pair("x-immich-hls-msn", "2")])
        .expect_err("invalid");
    assert_eq!(
        messages(&issues),
        [pair(
            "x-immich-hls-msn",
            "Invalid input: expected number, received NaN"
        )]
    );
    assert_eq!(segment(&[]).expect("valid").x_immich_hls_msn, None);

    let bad_path = [
        pair("id", "bad"),
        pair("sessionId", id),
        pair("variantIndex", "0"),
    ];
    let issues = immich_openapi::GetMediaPlaylistParams::parse_with_headers(
        &bad_path,
        &[],
        &[pair("x-immich-hls-pos", "abc")],
    )
    .expect_err("invalid");
    assert_eq!(messages(&issues), [pair("id", "Invalid UUID")]);
}

#[test]
fn upload_multipart_fields_validate_like_node() {
    let data: Value =
        serde_json::from_str(include_str!("data/multipart_f5.json")).expect("multipart cases");
    let cases = data.get("cases").and_then(Value::as_array).expect("cases");
    for case in cases {
        let fields: Vec<(String, String)> = case
            .get("fields")
            .and_then(Value::as_array)
            .expect("fields")
            .iter()
            .filter_map(|pair| {
                Some((
                    pair.get(0)?.as_str()?.to_owned(),
                    pair.get(1)?.as_str()?.to_owned(),
                ))
            })
            .collect();
        let issues =
            immich_openapi::parse_multipart_asset_media_create_dto(&fields).expect_err("invalid");
        let actual = serde_json::to_value(issues).expect("issues serialize");
        assert_eq!(Some(&actual), case.get("errors"), "fields {fields:?}");
    }
    let fields = [
        pair("fileCreatedAt", "2024-01-01T00:00:00Z"),
        pair("fileModifiedAt", "2024-01-01T00:00:00Z"),
        pair("duration", "1500"),
        pair("isFavorite", "true"),
        pair("metadata", "[]"),
    ];
    let dto = immich_openapi::parse_multipart_asset_media_create_dto(&fields).expect("valid");
    assert_eq!(dto.duration, Some(1500));
    assert_eq!(dto.is_favorite, Some(true));
    assert_eq!(dto.metadata, Some(Vec::new()));
}
