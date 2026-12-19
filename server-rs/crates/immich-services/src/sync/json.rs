use base64::Engine;
use immich_db::repos::sync::{SyncCell, SyncRow};
use immich_openapi::js::{JsDate, number_to_string};
use serde_json::Value;

pub type Data = Vec<(String, Value)>;

pub fn cell_to_value(cell: SyncCell) -> Value {
    match cell {
        SyncCell::Null => Value::Null,
        SyncCell::Bool(value) => Value::Bool(value),
        SyncCell::Int(value) => Value::from(value),
        SyncCell::Float(value) => {
            serde_json::Number::from_f64(value).map_or(Value::Null, Value::Number)
        }
        SyncCell::Text(value) => Value::String(value),
        SyncCell::Bytes(value) => {
            Value::String(base64::engine::general_purpose::STANDARD.encode(value))
        }
        SyncCell::Timestamp(value) => Value::String(JsDate::from_utc(value).to_iso_string()),
        SyncCell::Date(value) => {
            Value::String(format!("{}T00:00:00.000Z", value.format("%Y-%m-%d")))
        }
        SyncCell::Json(value) => value,
    }
}

pub fn row_to_data(row: SyncRow) -> Data {
    row.columns
        .into_iter()
        .map(|(key, cell)| (key, cell_to_value(cell)))
        .collect()
}

pub fn take(data: &mut Data, key: &str) -> Option<Value> {
    let index = data.iter().position(|(name, _)| name == key)?;
    Some(data.remove(index).1)
}

pub fn get<'a>(data: &'a Data, key: &str) -> Option<&'a Value> {
    data.iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value)
}

pub fn set(data: &mut Data, key: &str, value: Value) {
    match data.iter_mut().find(|(name, _)| name == key) {
        Some((_, slot)) => *slot = value,
        None => data.push((key.to_owned(), value)),
    }
}

pub fn value_to_text(value: Option<Value>) -> String {
    match value {
        Some(Value::String(text)) => text,
        Some(Value::Null) | None => String::new(),
        Some(other) => other.to_string(),
    }
}

fn write_number(out: &mut Vec<u8>, number: &serde_json::Number) {
    if let Some(value) = number.as_i64() {
        out.extend_from_slice(value.to_string().as_bytes());
    } else if let Some(value) = number.as_u64() {
        out.extend_from_slice(value.to_string().as_bytes());
    } else if let Some(value) = number.as_f64().filter(|value| value.is_finite()) {
        out.extend_from_slice(number_to_string(value).as_bytes());
    } else {
        out.extend_from_slice(b"null");
    }
}

fn write_string(out: &mut Vec<u8>, text: &str) {
    match serde_json::to_vec(text) {
        Ok(bytes) => out.extend_from_slice(&bytes),
        Err(_) => out.extend_from_slice(b"\"\""),
    }
}

pub fn write_value(out: &mut Vec<u8>, value: &Value) {
    match value {
        Value::Null => out.extend_from_slice(b"null"),
        Value::Bool(true) => out.extend_from_slice(b"true"),
        Value::Bool(false) => out.extend_from_slice(b"false"),
        Value::Number(number) => write_number(out, number),
        Value::String(text) => write_string(out, text),
        Value::Array(items) => {
            out.push(b'[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(b',');
                }
                write_value(out, item);
            }
            out.push(b']');
        }
        Value::Object(map) => {
            out.push(b'{');
            for (index, (key, item)) in map.iter().enumerate() {
                if index > 0 {
                    out.push(b',');
                }
                write_string(out, key);
                out.push(b':');
                write_value(out, item);
            }
            out.push(b'}');
        }
    }
}

pub fn write_data(out: &mut Vec<u8>, data: &Data) {
    out.push(b'{');
    for (index, (key, value)) in data.iter().enumerate() {
        if index > 0 {
            out.push(b',');
        }
        write_string(out, key);
        out.push(b':');
        write_value(out, value);
    }
    out.push(b'}');
}

pub fn line(kind: &str, data: &Data, ack: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(256);
    out.extend_from_slice(b"{\"type\":");
    write_string(&mut out, kind);
    out.extend_from_slice(b",\"data\":");
    write_data(&mut out, data);
    out.extend_from_slice(b",\"ack\":");
    write_string(&mut out, ack);
    out.extend_from_slice(b"}\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{NaiveDate, TimeZone, Utc};
    use serde_json::json;

    #[test]
    fn writes_js_numbers() {
        let mut out = Vec::new();
        write_value(
            &mut out,
            &json!({"a": 1.0, "b": 0.5, "c": [1e21, -0.0], "d": "x\n"}),
        );
        assert_eq!(
            String::from_utf8_lossy(&out),
            r#"{"a":1,"b":0.5,"c":[1e+21,0],"d":"x\n"}"#
        );
    }

    #[test]
    fn writes_line() {
        let data = vec![("id".to_owned(), json!("x")), ("n".to_owned(), Value::Null)];
        assert_eq!(
            String::from_utf8_lossy(&line("UserV1", &data, "UserV1|1")),
            "{\"type\":\"UserV1\",\"data\":{\"id\":\"x\",\"n\":null},\"ack\":\"UserV1|1\"}\n"
        );
    }

    #[test]
    fn converts_cells() {
        let date = NaiveDate::from_ymd_opt(1990, 1, 2).map(SyncCell::Date);
        assert_eq!(
            date.map(cell_to_value),
            Some(json!("1990-01-02T00:00:00.000Z"))
        );
        let stamp = Utc
            .timestamp_opt(1_700_000_000, 123_456_789)
            .single()
            .map(SyncCell::Timestamp);
        assert_eq!(
            stamp.map(cell_to_value),
            Some(json!("2023-11-14T22:13:20.123Z"))
        );
        assert_eq!(cell_to_value(SyncCell::Bytes(vec![1, 2, 3])), json!("AQID"));
    }
}
