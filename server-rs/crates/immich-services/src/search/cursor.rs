use chrono::{DateTime, SubsecRound, Utc};
use immich_core::{ApiError, ApiResult};
use immich_db::repos::search::{CursorValue, MetadataCursor, SearchAssetRow};
use immich_openapi::js::JsDate;
use immich_openapi::{AssetOrder, SearchOrderField};
use serde_json::{Map, Value};
use uuid::Uuid;

use super::convert::{decode_base64_lenient, encode_base64url};

const INVALID_CURSOR: &str = "Invalid cursor";
const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

fn invalid() -> ApiError {
    ApiError::bad_request(INVALID_CURSOR)
}

fn decode_json(cursor: &str) -> ApiResult<Map<String, Value>> {
    let bytes = decode_base64_lenient(cursor);
    let text = String::from_utf8_lossy(&bytes);
    match serde_json::from_str::<Value>(&text) {
        Ok(Value::Object(object)) => Ok(object),
        _ => Err(invalid()),
    }
}

fn is_uuid_v4(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() != 36 {
        return false;
    }
    let hex = |index: usize| bytes[index].is_ascii_hexdigit();
    let dashes = [8, 13, 18, 23];
    (0..36).all(|index| {
        if dashes.contains(&index) {
            bytes[index] == b'-'
        } else {
            hex(index)
        }
    }) && bytes[14] == b'4'
        && matches!(bytes[19], b'8' | b'9' | b'a' | b'b' | b'A' | b'B')
}

fn parse_offset_datetime(text: &str) -> Option<DateTime<Utc>> {
    let pattern = regex::Regex::new(
        r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(?::\d{2}(?:\.\d+)?)?(?:Z|[+-]\d{2}:\d{2})$",
    )
    .ok()?;
    if !pattern.is_match(text) {
        return None;
    }
    let normalized = if text.len() >= 17 && text.as_bytes().get(16) != Some(&b':') {
        let (head, tail) = text.split_at(16);
        format!("{head}:00{tail}")
    } else {
        text.to_owned()
    };
    DateTime::parse_from_rfc3339(&normalized)
        .ok()
        .map(|date| date.with_timezone(&Utc).trunc_subsecs(3))
}

fn integer(value: &Value) -> Option<i64> {
    let number = value.as_f64()?;
    if number.fract() != 0.0 || number.abs() > MAX_SAFE_INTEGER {
        return None;
    }
    if let Some(int) = value.as_i64() {
        return Some(int);
    }
    Some(number as i64)
}

fn order_field_value(text: &str) -> Option<SearchOrderField> {
    text.parse().ok()
}

fn direction_value(text: &str) -> Option<AssetOrder> {
    text.parse().ok()
}

pub fn decode_metadata_cursor(
    field: SearchOrderField,
    direction: AssetOrder,
    cursor: Option<&str>,
) -> ApiResult<Option<MetadataCursor>> {
    let Some(cursor) = cursor else {
        return Ok(None);
    };
    let object = decode_json(cursor)?;
    let keys = ["field", "value", "direction", "id"];
    if object.keys().any(|key| !keys.contains(&key.as_str())) {
        return Err(invalid());
    }
    let decoded_field = object
        .get("field")
        .and_then(Value::as_str)
        .and_then(order_field_value)
        .ok_or_else(invalid)?;
    let decoded_direction = object
        .get("direction")
        .and_then(Value::as_str)
        .and_then(direction_value)
        .ok_or_else(invalid)?;
    let id = object
        .get("id")
        .and_then(Value::as_str)
        .filter(|id| is_uuid_v4(id))
        .and_then(|id| Uuid::parse_str(id).ok())
        .ok_or_else(invalid)?;
    let raw = object.get("value").ok_or_else(invalid)?;
    let value = match decoded_field {
        SearchOrderField::FileCreatedAt | SearchOrderField::LocalDateTime => raw
            .as_str()
            .and_then(parse_offset_datetime)
            .map(CursorValue::Date)
            .ok_or_else(invalid)?,
        SearchOrderField::FileSizeInBytes => match raw {
            Value::Null => CursorValue::Null,
            other => integer(other)
                .filter(|number| *number >= 0)
                .map(CursorValue::Number)
                .ok_or_else(invalid)?,
        },
        SearchOrderField::Rating => match raw {
            Value::Null => CursorValue::Null,
            other => integer(other)
                .filter(|number| i32::try_from(*number).is_ok())
                .map(CursorValue::Number)
                .ok_or_else(invalid)?,
        },
    };

    if decoded_field != field || decoded_direction != direction {
        return Err(ApiError::bad_request(format!(
            "Cursor is for ordering by {} {}, not {} {}",
            decoded_field.as_str(),
            decoded_direction.as_str(),
            field.as_str(),
            direction.as_str()
        )));
    }

    Ok(Some(MetadataCursor { value, id }))
}

pub fn encode_metadata_cursor(
    field: SearchOrderField,
    direction: AssetOrder,
    row: &SearchAssetRow,
) -> ApiResult<String> {
    let asset = &row.asset.asset;
    let value = match field {
        SearchOrderField::FileCreatedAt => {
            Value::String(JsDate::from_utc(asset.file_created_at).to_iso_string())
        }
        SearchOrderField::LocalDateTime => {
            Value::String(JsDate::from_utc(asset.local_date_time).to_iso_string())
        }
        SearchOrderField::FileSizeInBytes => row.file_size_in_byte.map_or(Value::Null, Value::from),
        SearchOrderField::Rating => row.rating.map_or(Value::Null, Value::from),
    };
    let mut payload = Map::new();
    payload.insert("field".to_owned(), Value::String(field.as_str().to_owned()));
    payload.insert(
        "direction".to_owned(),
        Value::String(direction.as_str().to_owned()),
    );
    payload.insert("value".to_owned(), value);
    payload.insert("id".to_owned(), Value::String(asset.id.to_string()));
    let json = Value::Object(payload).to_string();
    let encoded = encode_base64url(json.as_bytes());
    decode_metadata_cursor(field, direction, Some(&encoded))
        .map_err(|_| ApiError::internal(anyhow::anyhow!("generated an invalid search cursor")))?;
    Ok(encoded)
}

pub fn decode_smart_cursor(cursor: Option<&str>) -> ApiResult<Option<f64>> {
    let Some(cursor) = cursor else {
        return Ok(None);
    };
    let object = decode_json(cursor)?;
    if object.len() != 1 {
        return Err(invalid());
    }
    object
        .get("distance")
        .and_then(Value::as_f64)
        .map(Some)
        .ok_or_else(invalid)
}

pub fn encode_smart_cursor(distance: f64) -> String {
    let json = format!(
        r#"{{"distance":{}}}"#,
        immich_openapi::js::number_to_string(distance)
    );
    encode_base64url(json.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "c6e94849-bad0-482f-9467-096e463bc9bc";

    fn encode(json: &str) -> String {
        encode_base64url(json.as_bytes())
    }

    #[test]
    fn decodes_date_cursor() {
        let cursor = encode(&format!(
            r#"{{"field":"fileCreatedAt","direction":"desc","value":"2024-01-01T00:00:00.123456Z","id":"{ID}"}}"#
        ));
        let decoded = decode_metadata_cursor(
            SearchOrderField::FileCreatedAt,
            AssetOrder::Desc,
            Some(&cursor),
        )
        .expect("valid")
        .expect("present");
        match decoded.value {
            CursorValue::Date(date) => {
                assert_eq!(
                    JsDate::from_utc(date).to_iso_string(),
                    "2024-01-01T00:00:00.123Z"
                );
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn rejects_mismatched_order() {
        let cursor = encode(&format!(
            r#"{{"field":"rating","direction":"asc","value":null,"id":"{ID}"}}"#
        ));
        let error =
            decode_metadata_cursor(SearchOrderField::Rating, AssetOrder::Desc, Some(&cursor))
                .expect_err("mismatch");
        assert_eq!(
            error.to_string(),
            ApiError::bad_request("Cursor is for ordering by rating asc, not rating desc")
                .to_string()
        );
    }

    #[test]
    fn rejects_invalid_cursors() {
        for json in [
            "not json".to_owned(),
            format!(r#"{{"field":"rating","direction":"asc","value":1.5,"id":"{ID}"}}"#),
            format!(r#"{{"field":"fileSizeInBytes","direction":"asc","value":-1,"id":"{ID}"}}"#),
            format!(r#"{{"field":"rating","direction":"asc","value":1,"id":"{ID}","extra":1}}"#),
            r#"{"field":"rating","direction":"asc","value":1,"id":"0190a0a0-0000-7000-8000-000000000000"}"#.to_owned(),
            format!(r#"{{"field":"fileCreatedAt","direction":"asc","value":"2024-01-01","id":"{ID}"}}"#),
        ] {
            let error = decode_metadata_cursor(
                SearchOrderField::Rating,
                AssetOrder::Asc,
                Some(&encode(&json)),
            )
            .expect_err(&json);
            assert_eq!(error.to_string(), invalid().to_string(), "{json}");
        }
    }

    #[test]
    fn smart_cursor_round_trip() {
        let cursor = encode_smart_cursor(0.25);
        assert_eq!(cursor, encode(r#"{"distance":0.25}"#));
        assert_eq!(
            decode_smart_cursor(Some(&cursor)).expect("valid"),
            Some(0.25)
        );
        assert!(decode_smart_cursor(Some(&encode(r#"{"distance":"x"}"#))).is_err());
        assert!(decode_smart_cursor(Some(&encode(r#"{"distance":1,"x":2}"#))).is_err());
        assert_eq!(decode_smart_cursor(None).expect("valid"), None);
    }

    #[test]
    fn minute_precision_dates() {
        assert!(parse_offset_datetime("2024-01-01T00:00Z").is_some());
        assert!(parse_offset_datetime("2024-01-01T00:00:00+02:00").is_some());
        assert!(parse_offset_datetime("2024-01-01T00:00:00").is_none());
    }
}
