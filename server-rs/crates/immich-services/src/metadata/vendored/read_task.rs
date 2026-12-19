use std::cell::OnceCell;
use std::sync::LazyLock;

use indexmap::IndexMap;
use regex::Regex;
use serde_json::{Map, Value};

use super::datetime::{ExifDate, ExifDateTime, ExifTime};
use super::gps::{self, GpsLocation};
use super::js;
use super::timezones::{self, TypeError, TzSrc};

pub const INVALID_UTF8_MARKER: &str = "__etvInvalidUtf8V1";

const PASSTHROUGH_TAGS: [&str; 5] = [
    "ExifToolVersion",
    "DateStampMode",
    "Sharpness",
    "Firmware",
    "DateDisplayFormat",
];
const NULLISH: [&str; 3] = ["undef", "null", "undefined"];

static MAYBE_DATE_OR_TIME_RE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)when|date|time|subsec|creat|modif").ok());
static ONLY_ZEROS_RE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^0+$").ok());
static BINARY_FIELD_RE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)Binary(?: data)? ([0-9]{1,10}) bytes").ok());
static TIME_KEY_RE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?i)subsec|time").ok());
static DATE_KEY_RE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?i)date").ok());
static WHEN_KEY_RE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?i)when").ok());

fn test(re: &LazyLock<Option<Regex>>, value: &str) -> bool {
    re.as_ref().is_some_and(|re| re.is_match(value))
}

#[derive(Debug, Clone, PartialEq)]
pub enum TagValue {
    Undefined,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<TagValue>),
    Object(IndexMap<String, TagValue>),
    DateTime(ExifDateTime),
    Date(ExifDate),
    Time(ExifTime),
    Binary { bytes: i64, raw_value: String },
}

impl TagValue {
    pub fn from_json(value: &Value) -> TagValue {
        match value {
            Value::Null => TagValue::Undefined,
            Value::Bool(value) => TagValue::Bool(*value),
            Value::Number(number) => TagValue::Number(number.as_f64().unwrap_or(f64::NAN)),
            Value::String(value) => TagValue::String(value.clone()),
            Value::Array(values) => {
                TagValue::Array(values.iter().map(TagValue::from_json).collect())
            }
            Value::Object(map) => TagValue::Object(
                map.iter()
                    .map(|(key, value)| (key.clone(), TagValue::from_json(value)))
                    .collect(),
            ),
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            TagValue::String(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_number(&self) -> Option<f64> {
        match self {
            TagValue::Number(value) => Some(*value),
            _ => None,
        }
    }

    pub fn is_nullish(&self) -> bool {
        matches!(self, TagValue::Undefined)
    }

    pub fn truthy(&self) -> bool {
        match self {
            TagValue::Undefined => false,
            TagValue::Bool(value) => *value,
            TagValue::Number(value) => *value != 0.0 && !value.is_nan(),
            TagValue::String(value) => !value.is_empty(),
            _ => true,
        }
    }

    pub fn get(&self, key: &str) -> Option<&TagValue> {
        match self {
            TagValue::Object(map) => map.get(key).filter(|value| !value.is_nullish()),
            _ => None,
        }
    }

    pub fn to_js_string(&self) -> String {
        match self {
            TagValue::Undefined => "undefined".to_owned(),
            TagValue::Bool(value) => value.to_string(),
            TagValue::Number(value) => js::number_to_string(*value),
            TagValue::String(value) => value.clone(),
            TagValue::Array(values) => values
                .iter()
                .map(|value| match value {
                    TagValue::Undefined => String::new(),
                    other => other.to_js_string(),
                })
                .collect::<Vec<_>>()
                .join(","),
            TagValue::Object(_) | TagValue::Binary { .. } => "[object Object]".to_owned(),
            TagValue::DateTime(value) => value.raw_value.clone().unwrap_or_default(),
            TagValue::Date(value) => value.raw_value.clone(),
            TagValue::Time(value) => value.raw_value.clone(),
        }
    }

    pub fn to_js_number(&self) -> f64 {
        match self {
            TagValue::Undefined => f64::NAN,
            TagValue::Bool(value) => f64::from(u8::from(*value)),
            TagValue::Number(value) => *value,
            TagValue::String(value) => js::string_to_number(value),
            TagValue::Array(_) => js::string_to_number(&self.to_js_string()),
            _ => f64::NAN,
        }
    }
}

pub type Tags = IndexMap<String, TagValue>;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct ReadError(pub String);

impl From<TypeError> for ReadError {
    fn from(error: TypeError) -> Self {
        ReadError(error.0)
    }
}

pub trait GeoTz {
    fn find(&self, latitude: f64, longitude: f64) -> Result<Option<String>, String>;
}

impl<F> GeoTz for F
where
    F: Fn(f64, f64) -> Result<Option<String>, String>,
{
    fn find(&self, latitude: f64, longitude: f64) -> Result<Option<String>, String> {
        self(latitude, longitude)
    }
}

pub fn unwrap_invalid_utf8(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            if map.len() == 1
                && let Some(Value::Object(payload)) = map.get(INVALID_UTF8_MARKER)
                && payload.len() == 2
                && let (Some(Value::String(replacement)), Some(Value::String(raw))) =
                    (payload.get("replacement"), payload.get("rawBase64"))
                && replacement.starts_with("s:")
                && raw.starts_with("b64:")
            {
                return Value::String(replacement["s:".len()..].to_owned());
            }
            Value::Object(
                map.into_iter()
                    .map(|(key, value)| (key, unwrap_invalid_utf8(value)))
                    .collect(),
            )
        }
        Value::Array(values) => Value::Array(values.into_iter().map(unwrap_invalid_utf8).collect()),
        other => other,
    }
}

pub fn parse_json_output(stdout: &str) -> Result<Map<String, Value>, ReadError> {
    let parsed: Value =
        serde_json::from_str(stdout).map_err(|error| ReadError(error.to_string()))?;
    let first = match parsed {
        Value::Array(mut values) if !values.is_empty() => values.swap_remove(0),
        _ => return Err(ReadError("Unexpected exiftool output".to_owned())),
    };
    match unwrap_invalid_utf8(first) {
        Value::Object(mut map) => {
            if let Some(Value::Number(version)) = map.get("ExifToolVersion") {
                let text = version.to_string();
                map.insert("ExifToolVersion".to_owned(), Value::String(text));
            }
            Ok(map)
        }
        _ => Err(ReadError("Unexpected exiftool output".to_owned())),
    }
}

struct Parser<'a> {
    raw: &'a Map<String, Value>,
    geo_tz: &'a dyn GeoTz,
    gps: OnceCell<GpsLocation>,
    tz: OnceCell<Option<TzSrc>>,
    warnings: Vec<String>,
}

fn is_utc_tag_name(tag_name: &str) -> bool {
    tag_name.contains("UTC") || tag_name.starts_with("GPS")
}

fn nullish(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(text) => NULLISH.contains(&js::trim(text)),
        _ => false,
    }
}

impl<'a> Parser<'a> {
    fn gps(&self) -> &GpsLocation {
        self.gps
            .get_or_init(|| gps::parse_gps_location(self.raw, true))
    }

    fn is_video(&self) -> bool {
        self.raw
            .get("MIMEType")
            .map_or_else(|| "undefined".to_owned(), timezones::value_to_js_string)
            .starts_with("video/")
    }

    fn default_to_utc(&self) -> bool {
        self.is_video()
    }

    fn extract_tz_offset_from_gps(&mut self) -> Option<TzSrc> {
        let gps = self.gps().clone();
        let result = gps.result.filter(|_| !gps.invalid)?;
        if let Some(zone) = self
            .raw
            .get("GeolocationTimeZone")
            .and_then(timezones::normalize_zone_value)
        {
            let name = zone.name();
            return Some(TzSrc {
                zone: name.clone(),
                tz: name,
                src: "GeolocationTimeZone".to_owned(),
                leftovers: None,
            });
        }
        match self.geo_tz.find(result.latitude, result.longitude) {
            Ok(found) => {
                let zone = found.as_deref().and_then(timezones::normalize_zone_str)?;
                let name = zone.name();
                Some(TzSrc {
                    zone: name.clone(),
                    tz: name,
                    src: "GPSLatitude/GPSLongitude".to_owned(),
                    leftovers: None,
                })
            }
            Err(error) => {
                self.warnings.push(format!(
                    "Failed to determine timezone from GPS coordinates: {error}"
                ));
                None
            }
        }
    }

    fn compute_tz(&mut self) -> Result<Option<TzSrc>, ReadError> {
        if let Some(found) = timezones::extract_tz_offset_from_tags(self.raw) {
            return Ok(Some(found));
        }
        if let Some(found) = self.extract_tz_offset_from_gps() {
            return Ok(Some(found));
        }
        if let Some(found) = timezones::extract_tz_offset_from_datestamps(self.raw) {
            return Ok(Some(found));
        }
        if self.default_to_utc() {
            return Ok(Some(TzSrc {
                zone: "UTC".to_owned(),
                tz: "UTC".to_owned(),
                src: "defaultVideosToUTC".to_owned(),
                leftovers: None,
            }));
        }
        if let Some(found) = timezones::extract_tz_offset_from_utc_offset(self.raw) {
            return Ok(Some(found));
        }
        Ok(timezones::extract_tz_offset_from_time_stamp(self.raw)?)
    }

    fn tz(&self) -> Option<String> {
        self.tz
            .get()
            .and_then(|tz| tz.as_ref().map(|tz| tz.tz.clone()))
    }

    fn parse_tag(&mut self, tag_name: &str, value: &Value) -> TagValue {
        if nullish(value) {
            return TagValue::Undefined;
        }
        if PASSTHROUGH_TAGS.contains(&tag_name) {
            return TagValue::from_json(value);
        }
        if tag_name.starts_with("GPS") || tag_name.starts_with("Geolocation") {
            let gps = self.gps();
            if gps.invalid {
                return TagValue::Undefined;
            }
            if let Some(result) = &gps.result {
                match tag_name {
                    "GPSLatitude" => return TagValue::Number(result.latitude),
                    "GPSLongitude" => return TagValue::Number(result.longitude),
                    "GPSLatitudeRef" => return TagValue::String(result.latitude_ref.to_owned()),
                    "GPSLongitudeRef" => return TagValue::String(result.longitude_ref.to_owned()),
                    _ => {}
                }
            }
        }
        if tag_name == "Duration"
            && let Value::Object(map) = value
        {
            let number = |key: &str| match map.get(key) {
                Some(Value::Number(number)) => number.as_f64().filter(|value| value.is_finite()),
                _ => None,
            };
            return match (number("Value"), number("Scale")) {
                (Some(value), Some(scale)) => TagValue::Number(value * scale),
                _ => {
                    self.warnings.push(format!("Failed to parse {tag_name}"));
                    TagValue::from_json(value)
                }
            };
        }
        match value {
            Value::Array(values) => TagValue::Array(
                values
                    .iter()
                    .map(|value| self.parse_tag(tag_name, value))
                    .collect(),
            ),
            Value::Object(map) => TagValue::Object(
                map.iter()
                    .map(|(key, value)| {
                        (
                            key.clone(),
                            self.parse_tag(&format!("{tag_name}.{key}"), value),
                        )
                    })
                    .collect(),
            ),
            Value::String(text) => self.parse_string(tag_name, text),
            other => TagValue::from_json(other),
        }
    }

    fn parse_string(&mut self, tag_name: &str, text: &str) -> TagValue {
        if let Some(captures) = BINARY_FIELD_RE.as_ref().and_then(|re| re.captures(text))
            && let Some(bytes) = captures
                .get(1)
                .and_then(|value| value.as_str().parse::<i64>().ok())
        {
            return TagValue::Binary {
                bytes,
                raw_value: text.to_owned(),
            };
        }
        if tag_name.ends_with("Valid")
            && let Some(value) = timezones::to_boolean(&Value::String(text.to_owned()))
        {
            return TagValue::Bool(value);
        }
        if !test(&MAYBE_DATE_OR_TIME_RE, tag_name) || test(&ONLY_ZEROS_RE, text) {
            return TagValue::String(text.to_owned());
        }
        let utc_tag = is_utc_tag_name(tag_name);
        let default_to_utc = self.default_to_utc();
        let tz = if utc_tag || default_to_utc {
            Some("UTC".to_owned())
        } else {
            self.tz()
        };
        let key_includes_time = test(&TIME_KEY_RE, tag_name);
        let key_includes_date = test(&DATE_KEY_RE, tag_name);
        let key_includes_when = test(&WHEN_KEY_RE, tag_name);
        let mut result = None;
        if key_includes_time || key_includes_date || key_includes_when {
            result = ExifDateTime::from(text, tz.as_deref()).map(TagValue::DateTime);
        }
        if result.is_none() && (key_includes_time || key_includes_when) {
            result = ExifTime::from_exif(text, tz.as_deref()).map(TagValue::Time);
        }
        if result.is_none() && (key_includes_date || key_includes_when) {
            result = ExifDate::from(text).map(TagValue::Date);
        }
        let result = result.unwrap_or_else(|| TagValue::String(text.to_owned()));
        if let TagValue::DateTime(date_time) = &result
            && let Some(default_tz) = self.tz()
            && default_to_utc
            && !utc_tag
            && date_time.inferred_zone == Some(true)
        {
            return date_time
                .set_zone(&default_tz, None, None)
                .map_or(TagValue::Undefined, TagValue::DateTime);
        }
        result
    }
}

pub fn parse_tags(
    raw: &Map<String, Value>,
    source_file: &str,
    geo_tz: &dyn GeoTz,
) -> Result<Tags, ReadError> {
    let mut parser = Parser {
        raw,
        geo_tz,
        gps: OnceCell::new(),
        tz: OnceCell::new(),
        warnings: Vec::new(),
    };
    let mut tags = Tags::new();
    tags.insert(
        "SourceFile".to_owned(),
        TagValue::String(source_file.to_owned()),
    );
    let gps = parser.gps().clone();
    if !gps.invalid
        && let Some(result) = gps.result
    {
        tags.insert("GPSLatitude".to_owned(), TagValue::Number(result.latitude));
        tags.insert(
            "GPSLongitude".to_owned(),
            TagValue::Number(result.longitude),
        );
        tags.insert(
            "GPSLatitudeRef".to_owned(),
            TagValue::String(result.latitude_ref.to_owned()),
        );
        tags.insert(
            "GPSLongitudeRef".to_owned(),
            TagValue::String(result.longitude_ref.to_owned()),
        );
    }
    let tz = parser.compute_tz()?;
    let _ = parser.tz.set(tz.clone());
    if let Some(tz) = tz {
        tags.insert("zone".to_owned(), TagValue::String(tz.zone.clone()));
        tags.insert("tz".to_owned(), TagValue::String(tz.tz.clone()));
        tags.insert("tzSource".to_owned(), TagValue::String(tz.src.clone()));
        tags.insert("zoneSource".to_owned(), TagValue::String(tz.src));
    }
    let reserved: Vec<String> = tags.keys().cloned().collect();
    for (key, value) in raw {
        if reserved.contains(key) {
            continue;
        }
        let parsed = parser.parse_tag(key, value);
        if parsed.is_nullish() {
            tags.shift_remove(key);
        } else {
            tags.insert(key.clone(), parsed);
        }
    }
    Ok(tags)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn no_geo(_: f64, _: f64) -> Result<Option<String>, String> {
        Ok(None)
    }

    fn parse(value: Value) -> Tags {
        let Value::Object(map) = value else {
            panic!("object expected");
        };
        parse_tags(&map, "/test.jpg", &no_geo).unwrap_or_else(|error| panic!("{error}"))
    }

    #[test]
    fn backfills_zone_from_offset_tags() {
        let tags = parse(json!({
            "DateTimeOriginal": "2026:01:30 15:23:09",
            "OffsetTimeOriginal": "-05:00",
            "ExposureTime": "1/877",
        }));
        assert_eq!(
            tags.get("zone"),
            Some(&TagValue::String("UTC-5".to_owned()))
        );
        let Some(TagValue::DateTime(dto)) = tags.get("DateTimeOriginal") else {
            panic!("date time expected");
        };
        assert_eq!(dto.zone.as_deref(), Some("UTC-5"));
        assert_eq!(
            tags.get("ExposureTime"),
            Some(&TagValue::String("1/877".to_owned()))
        );
    }

    #[test]
    fn converts_video_dates_from_utc() {
        let tags = parse(json!({
            "MIMEType": "video/mp4",
            "CreateDate": "2023:06:15 14:30:00",
            "GeolocationTimeZone": "America/New_York",
            "GPSLatitude": 40.7,
            "GPSLongitude": -74.0,
        }));
        let Some(TagValue::DateTime(created)) = tags.get("CreateDate") else {
            panic!("date time expected");
        };
        assert_eq!(created.zone.as_deref(), Some("America/New_York"));
        assert_eq!(created.hour, 10);
    }

    #[test]
    fn drops_zero_gps() {
        let tags = parse(json!({"GPSLatitude": 0, "GPSLongitude": 0, "GPSAltitude": 10}));
        assert!(!tags.contains_key("GPSLatitude"));
        assert!(!tags.contains_key("GPSAltitude"));
    }

    #[test]
    fn unwraps_invalid_utf8() {
        let raw = json!([{"Make": {INVALID_UTF8_MARKER: {"replacement": "s:Ab\u{fffd}", "rawBase64": "b64:QWLp"}}}]);
        let map = parse_json_output(&raw.to_string()).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(map.get("Make"), Some(&json!("Ab\u{fffd}")));
    }
}
