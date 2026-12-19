use immich_openapi::{
    GetAllAlbumsParams, GetAssetInfoParams, GetQueueJobsParams, GetWorkflowLogsParams, IssueCode,
    OperationId, QueueJobStatus, RemoveAssetFromAlbumRequest, SearchLargeAssetsParams,
    SearchMemoriesParams, UpdateAssetRequest, ValidationIssue, validate_request,
    validate_update_asset_dto,
};
use serde_json::json;

const ID: &str = "9d6f4d5e-3b3c-4a3c-9f5e-1b2c3d4e5f60";

fn pairs(items: &[(&str, &str)]) -> Vec<(String, String)> {
    items
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

fn messages(issues: &[ValidationIssue]) -> Vec<(Vec<String>, String)> {
    issues
        .iter()
        .map(|issue| (issue.path.clone(), issue.message.clone()))
        .collect()
}

fn one(path: &[&str], message: &str) -> Vec<(Vec<String>, String)> {
    vec![(
        path.iter().map(|segment| (*segment).to_owned()).collect(),
        message.to_owned(),
    )]
}

#[test]
fn path_uuid_is_checked() {
    let issues = GetAssetInfoParams::parse(&pairs(&[("id", "123")]), &[]).expect_err("invalid");
    assert_eq!(messages(&issues), one(&["id"], "Invalid UUID"));
    assert_eq!(issues[0].code, IssueCode::InvalidFormat);
    assert_eq!(issues[0].format.as_deref(), Some("uuid"));
    let parsed =
        GetAssetInfoParams::parse(&pairs(&[("id", ID)]), &pairs(&[("key", "abc")])).expect("valid");
    assert_eq!(parsed.key.as_deref(), Some("abc"));
}

#[test]
fn query_booleans_only_accept_true_and_false() {
    let issues =
        GetAllAlbumsParams::parse(&[], &pairs(&[("isShared", "yes")])).expect_err("invalid");
    assert_eq!(
        messages(&issues),
        one(
            &["isShared"],
            r#"Invalid option: expected one of "true"|"false""#
        )
    );
    let issues =
        GetAllAlbumsParams::parse(&[], &pairs(&[("isShared", "true"), ("isShared", "false")]))
            .expect_err("invalid");
    assert_eq!(
        messages(&issues),
        one(
            &["isShared"],
            "Invalid input: expected string, received array"
        )
    );
    let parsed = GetAllAlbumsParams::parse(&[], &pairs(&[("isShared", "false")])).expect("valid");
    assert_eq!(parsed.is_shared, Some(false));
}

#[test]
fn query_numbers_are_coerced() {
    let check = |value: &str| {
        SearchMemoriesParams::parse(&[], &pairs(&[("size", value)])).expect_err("invalid")
    };
    assert_eq!(
        messages(&check("0")),
        one(&["size"], "Too small: expected number to be >=1")
    );
    assert_eq!(
        messages(&check("")),
        one(&["size"], "Too small: expected number to be >=1")
    );
    assert_eq!(
        messages(&check("abc")),
        one(&["size"], "Invalid input: expected number, received NaN")
    );
    assert_eq!(
        messages(&check("1.5")),
        one(&["size"], "Invalid input: expected int, received number")
    );
    let parsed = SearchMemoriesParams::parse(&[], &pairs(&[("size", " 0x10 ")])).expect("valid");
    assert_eq!(parsed.size, Some(16));
}

#[test]
fn query_defaults_are_applied() {
    let parsed = GetWorkflowLogsParams::parse(&pairs(&[("id", ID)]), &[]).expect("valid");
    assert_eq!(parsed.limit, 50);
}

#[test]
fn comma_separated_query_arrays_are_split() {
    let path = pairs(&[("name", "thumbnailGeneration")]);
    let parsed =
        GetQueueJobsParams::parse(&path, &pairs(&[("status", "active,failed")])).expect("valid");
    assert_eq!(
        parsed.status,
        Some(vec![QueueJobStatus::Active, QueueJobStatus::Failed])
    );
    let issues = GetQueueJobsParams::parse(&path, &pairs(&[("status", "active,bogus")]))
        .expect_err("invalid");
    assert_eq!(issues[0].path, ["status", "1"]);
    assert_eq!(issues[0].code, IssueCode::InvalidValue);
}

#[test]
fn strict_query_fields_reject_strings() {
    let issues = SearchLargeAssetsParams::parse(&[], &pairs(&[("isFavorite", "true")]))
        .expect_err("invalid");
    assert_eq!(
        messages(&issues),
        one(
            &["isFavorite"],
            "Invalid input: expected boolean, received string"
        )
    );
    let parsed = SearchLargeAssetsParams::parse(&[], &[]).expect("valid");
    assert_eq!(parsed.size, 250);
}

#[test]
fn body_is_validated_before_path_by_default() {
    let body = json!({ "latitude": "x" });
    let issues =
        UpdateAssetRequest::parse(&pairs(&[("id", "123")]), &[], Some(&body)).expect_err("invalid");
    assert_eq!(
        messages(&issues),
        one(
            &["latitude"],
            "Invalid input: expected number, received string"
        )
    );
    let issues =
        UpdateAssetRequest::parse(&pairs(&[("id", "123")]), &[], None).expect_err("invalid");
    assert_eq!(
        messages(&issues),
        one(&[], "Invalid input: expected object, received undefined")
    );
}

#[test]
fn body_declared_first_is_validated_after_path() {
    let body = json!({ "ids": ["bad"] });
    let issues = RemoveAssetFromAlbumRequest::parse(&pairs(&[("id", "123")]), &[], Some(&body))
        .expect_err("invalid");
    assert_eq!(messages(&issues), one(&["id"], "Invalid UUID"));
}

#[test]
fn strict_objects_report_unrecognized_keys() {
    let body = json!({ "filter": { "bogus": 1, "other": 2 } });
    let issues =
        validate_request(OperationId::SearchAssets, &[], &[], Some(&body)).expect_err("invalid");
    assert_eq!(
        messages(&issues),
        one(&["filter"], r#"Unrecognized keys: "bogus", "other""#)
    );
    assert_eq!(issues[0].code, IssueCode::UnrecognizedKeys);
}

#[test]
fn issues_serialize_like_node() {
    let issues =
        validate_update_asset_dto(&json!({ "latitude": 91, "longitude": 0 })).expect_err("invalid");
    let text = serde_json::to_string(&issues).expect("serializes");
    assert_eq!(
        text,
        r#"[{"code":"too_big","path":["latitude"],"message":"Too big: expected number to be <=90","maximum":90,"inclusive":true}]"#
    );
}

#[test]
fn transforms_and_defaults_apply_to_bodies() {
    let parsed =
        validate_update_asset_dto(&json!({ "description": null, "unknown": true })).expect("valid");
    assert_eq!(parsed.description, Some(Some(String::new())));
    let issues = validate_update_asset_dto(&json!({ "rating": 0 })).expect_err("invalid");
    assert_eq!(
        messages(&issues),
        one(
            &["rating"],
            "Rating must be -1 (rejected), 1–5 (starred), or null (unrated); 0 is not valid"
        )
    );
}

#[test]
fn every_spec_pattern_compiles() {
    for pattern in immich_openapi::BODY_PATTERNS
        .iter()
        .chain(immich_openapi::PARAM_PATTERNS)
    {
        assert!(
            pattern.compiles(),
            "pattern {} does not compile",
            pattern.source
        );
    }
    assert!(immich_openapi::BODY_PATTERNS.len() > 5);
}

#[test]
fn email_pattern_accepts_unicode_and_lowercases() {
    let body = json!({ "email": "Ünïcode@Exämple.COM", "password": "x" });
    let parsed = immich_openapi::validate_login_credential_dto(&body).expect("valid");
    assert_eq!(parsed.email, "ünïcode@exämple.com");
    let issues =
        immich_openapi::validate_login_credential_dto(&json!({ "email": "nope", "password": "x" }))
            .expect_err("invalid");
    assert_eq!(
        messages(&issues),
        one(&["email"], "Invalid input: expected email, received string")
    );
    assert_eq!(issues[0].format.as_deref(), Some("email"));
}
