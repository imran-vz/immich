use std::sync::LazyLock;

use chrono::{DateTime, Utc};
use http::{HeaderMap, StatusCode};
use immich_core::{ApiError, ApiResult};
use immich_openapi::zod::{self, Field, Issues, Literal, Node, ObjectNode, Pattern, StringFormat};
use immich_openapi::{IssueCode, JsDate, ValidationIssue};
use regex::Regex;
use serde_json::{Map, Number, Value};
use uuid::Uuid;

use super::sfv::{BareItem, Member, parse_dictionary};
use crate::asset_media::upload::multipart::latin1;

pub const MIN_RUFH_INTEROP_VERSION: f64 = 6.0;
pub const MAX_RUFH_INTEROP_VERSION: f64 = 11.0;

const CONTENT_ENCODING: &str = "content-encoding";
const CONTENT_LENGTH: &str = "content-length";
const CONTENT_TYPE: &str = "content-type";
const INTEROP_VERSION: &str = "upload-draft-interop-version";
const REPR_DIGEST: &str = "repr-digest";
const UPLOAD_COMPLETE: &str = "upload-complete";
const UPLOAD_LENGTH: &str = "upload-length";
const UPLOAD_OFFSET: &str = "upload-offset";
const ASSET_DATA: &str = "x-immich-asset-data";
const INVALID_DICTIONARY: &str = "must be a valid structured dictionary";
const DATETIME_MESSAGE: &str = "Invalid input: expected ISO 8601 datetime string, received ";

static DATETIME_PATTERN: Pattern = Pattern {
    source: r"^(?:(?:\d\d[2468][048]|\d\d[13579][26]|\d\d0[48]|[02468][048]00|[13579][26]00)-02-29|\d{4}-(?:(?:0[13578]|1[02])-(?:0[1-9]|[12]\d|3[01])|(?:0[469]|11)-(?:0[1-9]|[12]\d|30)|(?:02)-(?:0[1-9]|1\d|2[0-8])))T(?:(?:[01]\d|2[0-3]):[0-5]\d:[0-5]\d(?:\.\d+)?(?:Z|([+-](?:[01]\d|2[0-3]):[0-5]\d)))$",
    flags: "",
    regex: LazyLock::new(|| {
        zod::compile_js_regex(
            r"^(?:(?:\d\d[2468][048]|\d\d[13579][26]|\d\d0[48]|[02468][048]00|[13579][26]00)-02-29|\d{4}-(?:(?:0[13578]|1[02])-(?:0[1-9]|[12]\d|3[01])|(?:0[469]|11)-(?:0[1-9]|[12]\d|30)|(?:02)-(?:0[1-9]|1\d|2[0-8])))T(?:(?:[01]\d|2[0-3]):[0-5]\d:[0-5]\d(?:\.\d+)?(?:Z|([+-](?:[01]\d|2[0-3]):[0-5]\d)))$",
        )
    }),
};

static UUID_PATTERN: Pattern = Pattern {
    source: "^([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-4[0-9a-fA-F]{3}-[89abAB][0-9a-fA-F]{3}-[0-9a-fA-F]{12})$",
    flags: "",
    regex: LazyLock::new(|| {
        zod::compile_js_regex(
            "^([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-4[0-9a-fA-F]{3}-[89abAB][0-9a-fA-F]{3}-[0-9a-fA-F]{12})$",
        )
    }),
};

static DATETIME: zod::StringNode = zod::StringNode {
    format: StringFormat::DateTime,
    pattern: Some(&DATETIME_PATTERN),
    min_length: None,
    max_length: None,
    type_message: zod::Message::Typeof(DATETIME_MESSAGE),
    format_message: zod::Message::Typeof(DATETIME_MESSAGE),
};

static FILE_NAME: zod::StringNode = zod::StringNode {
    format: StringFormat::None,
    pattern: None,
    min_length: Some(1),
    max_length: None,
    type_message: zod::Message::Default,
    format_message: zod::Message::Default,
};

static UUID: zod::StringNode = zod::StringNode {
    format: StringFormat::Uuid,
    pattern: Some(&UUID_PATTERN),
    min_length: None,
    max_length: None,
    type_message: zod::Message::Default,
    format_message: zod::Message::Default,
};

const fn field(name: &'static str, node: Node, optional: bool) -> Field {
    Field {
        name,
        node,
        optional,
        default: None,
        check: None,
    }
}

static UPLOAD_ASSET_DATA: ObjectNode = ObjectNode {
    name: "UploadAssetData",
    fields: &[
        field("fileCreatedAt", Node::String(&DATETIME), false),
        field("fileModifiedAt", Node::String(&DATETIME), false),
        field("originalFileName", Node::String(&FILE_NAME), false),
        field("isFavorite", Node::Boolean, true),
        field(
            "visibility",
            Node::Enum(&[
                Literal::Str("archive"),
                Literal::Str("timeline"),
                Literal::Str("hidden"),
                Literal::Str("locked"),
            ]),
            true,
        ),
        field("livePhotoVideoId", Node::String(&UUID), true),
        field("iCloudId", Node::String(&FILE_NAME), true),
    ],
    unknown: zod::Unknown::Strip,
    refine: None,
};

static SF_BOOLEAN: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\?[01]$").ok());
static SF_INTEGER: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\d{1,15}$").ok());
static PARTIAL_UPLOAD: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)^application/partial-upload\s*(;|$)").ok());

#[derive(Debug, Clone, PartialEq)]
pub struct UploadAssetData {
    pub file_created_at: DateTime<Utc>,
    pub file_modified_at: DateTime<Utc>,
    pub original_file_name: String,
    pub is_favorite: Option<bool>,
    pub visibility: Option<String>,
    pub live_photo_video_id: Option<Uuid>,
    pub i_cloud_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StartUploadDto {
    pub content_length: f64,
    pub is_resumable: bool,
    pub version: Option<f64>,
    pub asset_data: UploadAssetData,
    pub checksum: Vec<u8>,
    pub upload_length: Option<f64>,
    pub is_complete: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResumeUploadDto {
    pub content_length: f64,
    pub upload_length: Option<f64>,
    pub upload_offset: f64,
    pub upload_complete: bool,
}

pub fn header(headers: &HeaderMap, name: &str) -> Option<String> {
    let mut values = headers
        .get_all(name)
        .iter()
        .map(|value| latin1(value.as_bytes()));
    let first = values.next()?;
    if matches!(name, CONTENT_TYPE | CONTENT_LENGTH) {
        return Some(first);
    }
    Some(values.fold(first, |joined, value| format!("{joined}, {value}")))
}

fn sf_item(value: Option<String>, pattern: &LazyLock<Option<Regex>>) -> Option<String> {
    let value = value?;
    let item = value.split(';').next().unwrap_or_default().to_owned();
    pattern
        .as_ref()
        .is_some_and(|regex| regex.is_match(&item))
        .then_some(item)
}

fn sf_integer(value: Option<String>) -> Option<f64> {
    sf_item(value, &SF_INTEGER).and_then(|item| item.parse().ok())
}

fn sf_boolean(value: Option<String>) -> Option<bool> {
    sf_item(value, &SF_BOOLEAN).map(|item| item == "?1")
}

fn missing_string(name: &str) -> ValidationIssue {
    ValidationIssue::new(
        IssueCode::InvalidType,
        vec![name.to_owned()],
        "Invalid input: expected string, received undefined",
    )
}

fn custom(path: Vec<String>, message: &str) -> ValidationIssue {
    ValidationIssue::new(IssueCode::Custom, path, message)
}

fn from_wire_key(key: &str) -> String {
    let mut output = String::with_capacity(key.len());
    let mut chars = key.chars().peekable();
    while let Some(char) = chars.next() {
        match (char, chars.peek()) {
            ('-', Some(next)) if next.is_ascii_lowercase() => {
                output.push(next.to_ascii_uppercase());
                chars.next();
            }
            _ => output.push(char),
        }
    }
    output
}

enum Plain {
    Value(Value),
    Bytes(Vec<u8>),
    Date,
}

fn number(value: f64) -> Value {
    Number::from_f64(value).map_or(Value::Null, Value::Number)
}

fn bare_to_json(item: &BareItem) -> Value {
    match item {
        BareItem::Number(value) => number(*value),
        BareItem::String(text) | BareItem::Token(text) | BareItem::DisplayString(text) => {
            Value::String(text.clone())
        }
        BareItem::Boolean(flag) => Value::Bool(*flag),
        BareItem::Bytes(_) | BareItem::Date(_) => Value::Object(Map::new()),
    }
}

fn to_plain(member: &Member) -> Plain {
    match member {
        Member::Item(BareItem::Bytes(bytes)) => Plain::Bytes(bytes.clone()),
        Member::Item(BareItem::Date(_)) => Plain::Date,
        Member::Item(item) => Plain::Value(bare_to_json(item)),
        Member::InnerList(items) => Plain::Value(Value::Array(
            items
                .iter()
                .map(|item| Value::Array(vec![bare_to_json(item), Value::Object(Map::new())]))
                .collect(),
        )),
    }
}

fn structured_dictionary(name: &str, value: &str) -> Result<Vec<(String, Plain)>, ValidationIssue> {
    parse_dictionary(value)
        .map(|entries| {
            entries
                .iter()
                .map(|(key, member)| (from_wire_key(key), to_plain(member)))
                .collect()
        })
        .map_err(|_| custom(vec![name.to_owned()], INVALID_DICTIONARY))
}

fn exotic_type_name(plain: &Plain) -> Option<&'static str> {
    match plain {
        Plain::Bytes(_) => Some("ArrayBuffer"),
        Plain::Date => Some("Date"),
        Plain::Value(_) => None,
    }
}

fn parse_asset_data(
    value: Option<String>,
    issues: &mut Vec<ValidationIssue>,
) -> Option<UploadAssetData> {
    let Some(value) = value else {
        issues.push(missing_string(ASSET_DATA));
        return None;
    };
    let entries = match structured_dictionary(ASSET_DATA, &value) {
        Ok(entries) => entries,
        Err(issue) => {
            issues.push(issue);
            return None;
        }
    };
    let mut object = Map::new();
    for (key, plain) in &entries {
        let json = match plain {
            Plain::Value(value) => value.clone(),
            Plain::Bytes(_) | Plain::Date => Value::Object(Map::new()),
        };
        object.insert(key.clone(), json);
    }
    let input = Value::Object(object);
    let mut path = vec![ASSET_DATA.to_owned()];
    let mut collected = Issues::default();
    let output = zod::run(
        Node::Object(&UPLOAD_ASSET_DATA),
        Some(&input),
        &mut path,
        &mut collected,
    );
    let found = collected.into_vec();
    if !found.is_empty() {
        issues.extend(found.into_iter().map(|mut issue| {
            let exotic = issue
                .path
                .get(1)
                .and_then(|key| entries.iter().find(|(name, _)| name == key))
                .and_then(|(_, plain)| exotic_type_name(plain));
            if let Some(name) = exotic
                && issue.code == IssueCode::InvalidType
                && issue.message.starts_with("Invalid input: expected ")
                && !issue.message.starts_with(DATETIME_MESSAGE)
                && let Some(prefix) = issue.message.strip_suffix("received object")
            {
                issue.message = format!("{prefix}received {name}");
            }
            issue
        }));
        return None;
    }
    let output = output?;
    let text = |key: &str| output.get(key).and_then(Value::as_str).map(str::to_owned);
    let date = |key: &str| {
        text(key)
            .and_then(|value| JsDate::parse(&value))
            .map(|date| date.0)
    };
    Some(UploadAssetData {
        file_created_at: date("fileCreatedAt")?,
        file_modified_at: date("fileModifiedAt")?,
        original_file_name: text("originalFileName")?,
        is_favorite: output.get("isFavorite").and_then(Value::as_bool),
        visibility: text("visibility"),
        live_photo_video_id: text("livePhotoVideoId").and_then(|id| Uuid::parse_str(&id).ok()),
        i_cloud_id: text("iCloudId"),
    })
}

fn parse_checksum(value: Option<String>, issues: &mut Vec<ValidationIssue>) -> Option<Vec<u8>> {
    let Some(value) = value else {
        issues.push(missing_string(REPR_DIGEST));
        return None;
    };
    let entries = match structured_dictionary(REPR_DIGEST, &value) {
        Ok(entries) => entries,
        Err(issue) => {
            issues.push(issue);
            return None;
        }
    };
    let path = vec![REPR_DIGEST.to_owned(), "sha".to_owned()];
    match entries.into_iter().find(|(key, _)| key == "sha") {
        Some((_, Plain::Bytes(bytes))) if bytes.len() == 20 => Some(bytes),
        Some((_, Plain::Bytes(_))) => {
            issues.push(custom(path, "Invalid repr-digest header"));
            None
        }
        _ => {
            issues.push(custom(path, "Invalid input"));
            None
        }
    }
}

fn content_length(headers: &HeaderMap) -> ApiResult<f64> {
    let value = header(headers, CONTENT_LENGTH).ok_or_else(|| {
        ApiError::http(
            StatusCode::LENGTH_REQUIRED,
            format!("{CONTENT_LENGTH} is required"),
        )
    })?;
    Ok(immich_openapi::js::string_to_number(&value))
}

pub fn parse_start(headers: &HeaderMap) -> ApiResult<StartUploadDto> {
    let mut issues = Vec::new();
    let version = sf_integer(header(headers, INTEROP_VERSION));
    let asset_data = parse_asset_data(header(headers, ASSET_DATA), &mut issues);
    let checksum = parse_checksum(header(headers, REPR_DIGEST), &mut issues);
    let upload_length = sf_integer(header(headers, UPLOAD_LENGTH));
    let complete = sf_boolean(header(headers, UPLOAD_COMPLETE));
    let (Some(asset_data), Some(checksum)) = (asset_data, checksum) else {
        return Err(ApiError::validation(issues));
    };
    if !issues.is_empty() {
        return Err(ApiError::validation(issues));
    }

    let content_length = content_length(headers)?;
    let is_supported = version.is_none_or(|version| {
        (MIN_RUFH_INTEROP_VERSION..=MAX_RUFH_INTEROP_VERSION).contains(&version)
    });
    let is_resumable = is_supported && complete.is_some();
    let is_complete = !is_supported || complete.unwrap_or(true);
    Ok(StartUploadDto {
        content_length,
        is_resumable,
        version,
        asset_data,
        checksum,
        upload_length: upload_length.or(is_complete.then_some(content_length)),
        is_complete,
    })
}

pub fn parse_resume(headers: &HeaderMap) -> ApiResult<ResumeUploadDto> {
    let mut issues = Vec::new();
    let upload_length = sf_integer(header(headers, UPLOAD_LENGTH));
    let offset_header = header(headers, UPLOAD_OFFSET);
    let upload_offset = match &offset_header {
        None => {
            issues.push(missing_string(UPLOAD_OFFSET));
            None
        }
        Some(_) => {
            let offset = sf_integer(offset_header.clone());
            if offset.is_none() {
                issues.push(ValidationIssue::new(
                    IssueCode::InvalidType,
                    vec![UPLOAD_OFFSET.to_owned()],
                    "Invalid input: expected number, received undefined",
                ));
            }
            offset
        }
    };
    let complete_header = header(headers, UPLOAD_COMPLETE);
    let upload_complete = match &complete_header {
        None => {
            issues.push(missing_string(UPLOAD_COMPLETE));
            None
        }
        Some(_) => {
            let complete = sf_boolean(complete_header.clone());
            if complete.is_none() {
                issues.push(ValidationIssue::new(
                    IssueCode::InvalidType,
                    vec![UPLOAD_COMPLETE.to_owned()],
                    "Invalid input: expected boolean, received undefined",
                ));
            }
            complete
        }
    };
    let (Some(upload_offset), Some(upload_complete)) = (upload_offset, upload_complete) else {
        return Err(ApiError::validation(issues));
    };

    let content_length = content_length(headers)?;
    if header(headers, CONTENT_ENCODING).is_some() {
        return Err(ApiError::http(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            format!("{CONTENT_ENCODING} is not allowed when appending"),
        ));
    }
    let content_type = header(headers, CONTENT_TYPE).unwrap_or_else(|| "undefined".to_owned());
    if !PARTIAL_UPLOAD
        .as_ref()
        .is_some_and(|regex| regex.is_match(&content_type))
    {
        return Err(ApiError::http(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            format!("{CONTENT_TYPE} must be application/partial-upload when appending"),
        ));
    }

    Ok(ResumeUploadDto {
        content_length,
        upload_length,
        upload_offset,
        upload_complete,
    })
}

#[cfg(test)]
mod tests {
    use http::HeaderValue;
    use serde_json::json;

    use super::*;

    const ASSET: &str = r#"original-file-name="test-image.jpg", file-created-at="2025-01-02T00:00:00.000Z", file-modified-at="2025-01-01T00:00:00.000Z""#;
    const DIGEST: &str = "sha=:qUqP5cyxm6YcTAhz05Hph5gvu9M=:";

    fn headers(pairs: &[(&'static str, &str)]) -> HeaderMap {
        let mut map = HeaderMap::new();
        for (name, value) in pairs {
            if let Ok(value) = HeaderValue::from_bytes(value.as_bytes()) {
                map.append(*name, value);
            }
        }
        map
    }

    fn issues(result: ApiResult<impl std::fmt::Debug>) -> Value {
        match result {
            Err(ApiError::Validation(issues)) => serde_json::to_value(issues).unwrap_or_default(),
            other => json!(format!("{other:?}")),
        }
    }

    fn start(extra: &[(&'static str, &str)]) -> ApiResult<StartUploadDto> {
        let mut pairs = vec![
            (ASSET_DATA, ASSET),
            (REPR_DIGEST, DIGEST),
            (CONTENT_LENGTH, "4"),
        ];
        for (name, value) in extra {
            pairs.retain(|(existing, _)| existing != name);
            pairs.push((name, value));
        }
        parse_start(&headers(&pairs))
    }

    #[test]
    fn parses_resumable_flags() {
        let parsed = start(&[(UPLOAD_COMPLETE, "?1;foo=bar")]).ok();
        assert_eq!(
            parsed
                .as_ref()
                .map(|dto| (dto.is_resumable, dto.version, dto.is_complete)),
            Some((true, None, true))
        );
        let parsed = start(&[(INTEROP_VERSION, "11"), (UPLOAD_COMPLETE, "?0")]).ok();
        assert_eq!(
            parsed
                .as_ref()
                .map(|dto| (dto.is_resumable, dto.version, dto.is_complete)),
            Some((true, Some(11.0), false))
        );
        let parsed = start(&[(UPLOAD_COMPLETE, "true")]).ok();
        assert_eq!(
            parsed
                .as_ref()
                .map(|dto| (dto.is_resumable, dto.is_complete, dto.upload_length)),
            Some((false, true, Some(4.0)))
        );
        let parsed = start(&[(INTEROP_VERSION, "3"), (UPLOAD_COMPLETE, "?0")]).ok();
        assert_eq!(
            parsed
                .as_ref()
                .map(|dto| (dto.is_resumable, dto.is_complete)),
            Some((false, true))
        );
    }

    #[test]
    fn parses_display_string_file_names() {
        let parsed = start(&[(
            ASSET_DATA,
            r#"original-file-name=%"%c3%a9t%c3%a9.jpg", file-created-at="2025-01-02T00:00:00.000Z", file-modified-at="2025-01-01T00:00:00.000Z""#,
        )]);
        assert_eq!(
            parsed.ok().map(|dto| dto.asset_data.original_file_name),
            Some("été.jpg".to_owned())
        );
    }

    #[test]
    fn reports_validation_issues_like_node() {
        assert_eq!(
            issues(parse_start(&headers(&[(CONTENT_LENGTH, "4")]))),
            json!([
                {"code": "invalid_type", "path": ["x-immich-asset-data"], "message": "Invalid input: expected string, received undefined"},
                {"code": "invalid_type", "path": ["repr-digest"], "message": "Invalid input: expected string, received undefined"}
            ])
        );
        assert_eq!(
            issues(start(&[(REPR_DIGEST, "invalid-format")])),
            json!([{"code": "custom", "path": ["repr-digest", "sha"], "message": "Invalid input"}])
        );
        assert_eq!(
            issues(start(&[(REPR_DIGEST, "sha=:qUqP5cyx:")])),
            json!([{"code": "custom", "path": ["repr-digest", "sha"], "message": "Invalid repr-digest header"}])
        );
        assert_eq!(
            issues(start(&[(ASSET_DATA, r#"original-file-name="x.jpg","#)])),
            json!([{"code": "custom", "path": ["x-immich-asset-data"], "message": "must be a valid structured dictionary"}])
        );
        assert_eq!(
            issues(start(&[(
                ASSET_DATA,
                r#"original-file-name="x.jpg", file-created-at="2025-01-02", file-modified-at=5, visibility=bogus, live-photo-video-id="x", is-favorite=?0, i-cloud-id="""#
            )])),
            json!([
                {"code": "invalid_format", "path": ["x-immich-asset-data", "fileCreatedAt"], "message": "Invalid input: expected ISO 8601 datetime string, received string", "format": "datetime"},
                {"code": "invalid_type", "path": ["x-immich-asset-data", "fileModifiedAt"], "message": "Invalid input: expected ISO 8601 datetime string, received number"},
                {"code": "invalid_value", "path": ["x-immich-asset-data", "visibility"], "message": "Invalid option: expected one of \"archive\"|\"timeline\"|\"hidden\"|\"locked\""},
                {"code": "invalid_format", "path": ["x-immich-asset-data", "livePhotoVideoId"], "message": "Invalid UUID", "format": "uuid"},
                {"code": "too_small", "path": ["x-immich-asset-data", "iCloudId"], "message": "Too small: expected string to have >=1 characters", "minimum": 1, "inclusive": true}
            ])
        );
        assert_eq!(
            issues(start(&[(
                ASSET_DATA,
                r#"original-file-name=:AAAA:, file-created-at="2025-01-02T00:00:00.000Z", file-modified-at=@5"#
            )])),
            json!([
                {"code": "invalid_type", "path": ["x-immich-asset-data", "fileModifiedAt"], "message": "Invalid input: expected ISO 8601 datetime string, received object"},
                {"code": "invalid_type", "path": ["x-immich-asset-data", "originalFileName"], "message": "Invalid input: expected string, received ArrayBuffer"}
            ])
        );
    }

    #[test]
    fn requires_content_length() {
        let result = parse_start(&headers(&[(ASSET_DATA, ASSET), (REPR_DIGEST, DIGEST)]));
        assert!(
            matches!(result, Err(ref error) if error.status_code() == StatusCode::LENGTH_REQUIRED)
        );
    }

    #[test]
    fn validates_resume_headers() {
        let valid = [
            (UPLOAD_OFFSET, "0"),
            (UPLOAD_COMPLETE, "?0"),
            (CONTENT_LENGTH, "4"),
            (CONTENT_TYPE, "application/partial-upload"),
        ];
        assert!(parse_resume(&headers(&valid)).is_ok());
        assert_eq!(
            issues(parse_resume(&headers(&[
                (UPLOAD_OFFSET, "-50"),
                (CONTENT_LENGTH, "4")
            ]))),
            json!([
                {"code": "invalid_type", "path": ["upload-offset"], "message": "Invalid input: expected number, received undefined"},
                {"code": "invalid_type", "path": ["upload-complete"], "message": "Invalid input: expected string, received undefined"}
            ])
        );
        let status = |pairs: &[(&'static str, &str)]| {
            parse_resume(&headers(pairs))
                .err()
                .map(|error| error.status_code())
        };
        assert_eq!(
            status(&[
                (UPLOAD_OFFSET, "0"),
                (UPLOAD_COMPLETE, "?0"),
                (CONTENT_LENGTH, "4"),
                (CONTENT_ENCODING, "gzip")
            ]),
            Some(StatusCode::UNSUPPORTED_MEDIA_TYPE)
        );
        assert_eq!(
            status(&[
                (UPLOAD_OFFSET, "0"),
                (UPLOAD_COMPLETE, "?0"),
                (CONTENT_LENGTH, "4"),
                (CONTENT_TYPE, "application/octet-stream")
            ]),
            Some(StatusCode::UNSUPPORTED_MEDIA_TYPE)
        );
        assert_eq!(
            status(&[(UPLOAD_OFFSET, "0"), (UPLOAD_COMPLETE, "?0")]),
            Some(StatusCode::LENGTH_REQUIRED)
        );
    }
}
