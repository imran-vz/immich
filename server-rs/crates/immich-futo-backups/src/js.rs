use chrono::{DateTime, NaiveDate, NaiveDateTime, TimeZone, Utc};
use immich_openapi::js::JsDate;
use serde::Serialize;
use serde_json::{Map, Number, Value};

pub fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64().is_some_and(|number| number != 0.0 && !number.is_nan()),
        Value::String(text) => !text.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

pub fn opt_truthy(value: Option<&Value>) -> bool {
    value.is_some_and(truthy)
}

pub fn iso(date: DateTime<Utc>) -> String {
    JsDate::from_utc(date).to_iso_string()
}

pub fn now() -> DateTime<Utc> {
    JsDate::now().0
}

pub fn now_iso() -> String {
    iso(now())
}

pub fn now_ms() -> i64 {
    Utc::now().timestamp_millis()
}

pub fn from_ms(ms: i64) -> Option<DateTime<Utc>> {
    Utc.timestamp_millis_opt(ms).single()
}

pub fn parse_date(text: &str) -> Option<DateTime<Utc>> {
    let trimmed = text.trim();
    if let Ok(date) = DateTime::parse_from_rfc3339(trimmed) {
        return Some(JsDate::from_utc(date.with_timezone(&Utc)).0);
    }
    if let Ok(date) = DateTime::parse_from_str(trimmed, "%Y-%m-%dT%H:%M:%S%.f%:z") {
        return Some(JsDate::from_utc(date.with_timezone(&Utc)).0);
    }
    if let Ok(date) = NaiveDate::parse_from_str(trimmed, "%Y-%m-%d") {
        return date.and_hms_opt(0, 0, 0).map(|naive| Utc.from_utc_datetime(&naive));
    }
    for format in ["%Y-%m-%dT%H:%M:%S%.f", "%Y-%m-%dT%H:%M:%S", "%Y-%m-%dT%H:%M", "%Y-%m-%d %H:%M:%S%.f"] {
        if let Ok(naive) = NaiveDateTime::parse_from_str(trimmed, format) {
            return chrono::Local
                .from_local_datetime(&naive)
                .earliest()
                .map(|local| JsDate::from_utc(local.with_timezone(&Utc)).0);
        }
    }
    None
}

pub fn coerce_date(value: &Value) -> Option<DateTime<Utc>> {
    match value {
        Value::String(text) => parse_date(text),
        Value::Number(number) => number.as_f64().and_then(|ms| from_ms(ms_to_i64(ms))),
        Value::Null => from_ms(0),
        _ => None,
    }
}

#[allow(clippy::cast_possible_truncation)]
fn ms_to_i64(ms: f64) -> i64 {
    ms.trunc() as i64
}

pub fn num(value: f64) -> Value {
    if value.is_finite() && value.fract() == 0.0 && value.abs() < 9_007_199_254_740_992.0 {
        #[allow(clippy::cast_possible_truncation)]
        let integer = value as i64;
        return Value::Number(Number::from(integer));
    }
    Number::from_f64(value).map_or(Value::Null, Value::Number)
}

pub fn stringify(value: &impl Serialize) -> String {
    immich_openapi::js::to_json_string(value).unwrap_or_default()
}

pub fn get<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    value.as_object().and_then(|object| object.get(key)).filter(|value| !value.is_null())
}

pub fn get_str<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

pub fn get_f64(value: &Value, key: &str) -> Option<f64> {
    value.get(key).and_then(Value::as_f64)
}

pub fn object(entries: Vec<(&str, Value)>) -> Value {
    let mut map = Map::new();
    for (key, value) in entries {
        map.insert(key.to_owned(), value);
    }
    Value::Object(map)
}

pub fn object_skip_none(entries: Vec<(&str, Option<Value>)>) -> Value {
    let mut map = Map::new();
    for (key, value) in entries {
        if let Some(value) = value {
            map.insert(key.to_owned(), value);
        }
    }
    Value::Object(map)
}

pub fn spread(target: &mut Value, source: &Value) {
    if let (Some(target), Some(source)) = (target.as_object_mut(), source.as_object()) {
        for (key, value) in source {
            target.insert(key.clone(), value.clone());
        }
    }
}

pub fn to_string(value: &Value) -> String {
    match value {
        Value::Null => "null".to_owned(),
        Value::Bool(flag) => flag.to_string(),
        Value::Number(number) => number
            .as_f64()
            .map_or_else(|| number.to_string(), immich_openapi::js::number_to_string),
        Value::String(text) => text.clone(),
        Value::Array(items) => items
            .iter()
            .map(|item| if item.is_null() { String::new() } else { to_string(item) })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".to_owned(),
    }
}

pub fn uuid_v4() -> String {
    uuid::Uuid::new_v4().to_string()
}

pub fn random_hex_32() -> String {
    hex::encode(rand::random::<[u8; 32]>())
}

pub fn round(value: f64) -> f64 {
    (value + 0.5).floor()
}
