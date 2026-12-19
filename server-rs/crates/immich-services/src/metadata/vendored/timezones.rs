use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Map, Value};

use super::datetime::ExifDateTime;
use super::js;
use super::luxon::{self, Zone};

pub const UNSET_ZONE_OFFSET_MINUTES: i32 = -1;
pub const UNSET_ZONE_NAME: &str = "UTC-0:1";
pub const MAX_VALID_OFFSET_MINUTES: f64 = 30.0;

const VALID_TIMEZONE_OFFSETS: [i32; 42] = [
    -660, -600, -570, -540, -510, -480, -420, -360, -300, -240, -210, -180, -150, -120, -60, 0, 60,
    120, 180, 210, 240, 270, 300, 330, 345, 360, 390, 420, 480, 510, 525, 540, 570, 585, 600, 630,
    660, 720, 765, 780, 825, 840,
];

const TZ_ABBREVIATION_OFFSET_MINUTES: &[(&str, i32)] = &[
    ("UTC", 0),
    ("GMT", 0),
    ("NST", -210),
    ("NDT", -150),
    ("ADT", -180),
    ("EST", -300),
    ("EDT", -240),
    ("CDT", -300),
    ("MST", -420),
    ("MDT", -360),
    ("PST", -480),
    ("PDT", -420),
    ("AKST", -540),
    ("AKDT", -480),
    ("HST", -600),
    ("WET", 0),
    ("WEST", 60),
    ("CET", 60),
    ("CEST", 120),
    ("EET", 120),
    ("EEST", 180),
    ("MSK", 180),
    ("TRT", 180),
    ("WAT", 60),
    ("CAT", 120),
    ("SAST", 120),
    ("EAT", 180),
    ("IRST", 210),
    ("IRDT", 270),
    ("AFT", 270),
    ("PKT", 300),
    ("NPT", 345),
    ("MMT", 390),
    ("ICT", 420),
    ("SGT", 480),
    ("HKT", 480),
    ("PHT", 480),
    ("JST", 540),
    ("KST", 540),
    ("AWST", 480),
    ("ACST", 570),
    ("ACDT", 630),
    ("AEST", 600),
    ("AEDT", 660),
    ("NZST", 720),
    ("NZDT", 780),
    ("CHAST", 765),
    ("CHADT", 825),
    ("COT", -300),
    ("PET", -300),
    ("VET", -240),
    ("BOT", -240),
    ("CLT", -240),
    ("CLST", -180),
    ("ART", -180),
    ("BRT", -180),
    ("UYT", -180),
    ("CVT", -60),
    ("AZOT", -60),
    ("MUT", 240),
    ("SCT", 240),
];

const ZULUS: [&str; 14] = [
    "0",
    "UTC",
    "GMT",
    "Z",
    "Etc/UTC",
    "+0",
    "+00",
    "-00",
    "+00:00",
    "-00:00",
    "UTC+0",
    "GMT+0",
    "UTC+00:00",
    "GMT+00:00",
];

pub const TIMEZONE_OFFSET_TAGNAMES: [&str; 4] = [
    "TimeZone",
    "OffsetTimeOriginal",
    "OffsetTimeDigitized",
    "TimeZoneOffset",
];

pub const CAPTURED_AT_TAG_NAMES: [&str; 8] = [
    "SubSecDateTimeOriginal",
    "SubSecCreateDate",
    "DateTimeOriginal",
    "CreateDate",
    "MediaCreateDate",
    "CreationDate",
    "DateTimeCreated",
    "TimeCreated",
];

static IANA_FORMAT_RE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9_]{2,15}(?:/[A-Za-z0-9_]{3,15}){0,2}$").ok());
static OFFSET_STRING_RE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^(?:UTC|GMT)?(?<sign>[+−-])(?<hours>[0-9]{1,2})(?::?(?<minutes>[0-9]{2})(?::(?<seconds>[0-9]{2}))?)?$").ok()
});
static ZULU_PREFIX_RE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:Zulu|Z|GMT)(?:(?-u:\b)|$)").ok());
static TZ_RE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?<Z>Z)|((UTC)?(?<sign>[+−-])(?<hours>[0-9][0-9]?)(?::?(?<minutes>[0-9][0-9])(?::(?<seconds>[0-9][0-9]))?)?)$").ok()
});
static UTC_SUFFIX_RE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"[.0-9\s](?:UTC|Z)$").ok());
static TZA_RE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?i)\s([a-z]{2,5})$").ok());
static NIKON_RE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)(?-u:\b)nikon(?-u:\b)").ok());

fn matches(re: &LazyLock<Option<Regex>>, value: &str) -> bool {
    re.as_ref().is_some_and(|re| re.is_match(value))
}

#[derive(Debug, Clone, PartialEq)]
pub struct TzSrc {
    pub zone: String,
    pub tz: String,
    pub src: String,
    pub leftovers: Option<String>,
}

impl TzSrc {
    fn new(zone: String, src: &str) -> Self {
        Self {
            tz: zone.clone(),
            zone,
            src: src.to_owned(),
            leftovers: None,
        }
    }

    fn with_leftovers(mut self, leftovers: &str) -> Self {
        if !js::blank(leftovers) {
            self.leftovers = Some(leftovers.to_owned());
        }
        self
    }

    fn with_src(mut self, src: &str) -> Self {
        src.clone_into(&mut self.src);
        self
    }
}

pub fn is_utc_str(value: &str) -> bool {
    ZULUS.contains(&value)
}

pub fn is_utc_number(value: f64) -> bool {
    value == 0.0
}

pub fn valid_tz_offset_minutes(minutes: f64) -> bool {
    minutes.is_finite()
        && minutes != f64::from(UNSET_ZONE_OFFSET_MINUTES)
        && VALID_TIMEZONE_OFFSETS
            .iter()
            .any(|valid| f64::from(*valid) == minutes)
}

pub fn parse_timezone_offset_to_minutes(value: &str) -> Option<f64> {
    if is_utc_str(value) {
        return Some(0.0);
    }
    let captures = OFFSET_STRING_RE.as_ref()?.captures(value)?;
    let hours: f64 = captures.name("hours")?.as_str().parse().ok()?;
    let minutes: f64 = captures
        .name("minutes")
        .and_then(|value| value.as_str().parse().ok())
        .unwrap_or(0.0);
    let seconds: f64 = captures
        .name("seconds")
        .and_then(|value| value.as_str().parse().ok())
        .unwrap_or(0.0);
    if !(0.0..=14.0).contains(&hours)
        || !(0.0..60.0).contains(&minutes)
        || !(0.0..60.0).contains(&seconds)
    {
        return None;
    }
    let sign = if captures.name("sign")?.as_str() == "+" {
        1.0
    } else {
        -1.0
    };
    Some(sign * (hours * 60.0 + minutes + seconds / 60.0))
}

fn fixed_zone_from_minutes(minutes: f64) -> Option<Zone> {
    if !js::is_integer(minutes) {
        return None;
    }
    Some(Zone::Fixed(minutes as i32))
}

fn is_zone_valid(zone: &Zone) -> bool {
    match zone {
        Zone::Fixed(minutes) => {
            *minutes != UNSET_ZONE_OFFSET_MINUTES && valid_tz_offset_minutes(f64::from(*minutes))
        }
        Zone::Iana(_, _) | Zone::System(_) => true,
    }
}

pub fn normalize_zone_str(input: &str) -> Option<Zone> {
    if js::blank(input) {
        return None;
    }
    if is_utc_str(input) {
        return Some(Zone::UTC);
    }
    let replaced = match ZULU_PREFIX_RE.as_ref() {
        Some(re) => re.replace(input, "UTC").into_owned(),
        None => input.to_owned(),
    };
    if js::blank(&replaced) {
        return None;
    }
    if let Some(fixed) = parse_timezone_offset_to_minutes(&replaced)
        && valid_tz_offset_minutes(fixed)
    {
        return fixed_zone_from_minutes(fixed);
    }
    if !matches(&IANA_FORMAT_RE, &replaced) {
        return None;
    }
    let result = luxon::normalize_zone_str(&replaced)?;
    if is_zone_valid(&result) && result.name() != UNSET_ZONE_NAME {
        Some(result)
    } else {
        None
    }
}

pub fn normalize_zone_number(input: f64) -> Option<Zone> {
    if input == f64::from(UNSET_ZONE_OFFSET_MINUTES) {
        return None;
    }
    if is_utc_number(input) {
        return Some(Zone::UTC);
    }
    if !valid_tz_offset_minutes(input) {
        return None;
    }
    fixed_zone_from_minutes(input)
}

pub fn normalize_zone_value(input: &Value) -> Option<Zone> {
    match input {
        Value::String(value) => normalize_zone_str(value),
        Value::Number(value) => value.as_f64().and_then(normalize_zone_number),
        _ => None,
    }
}

pub fn offset_minutes_to_zone_name(offset_minutes: f64) -> Option<String> {
    if !valid_tz_offset_minutes(offset_minutes) {
        return None;
    }
    if offset_minutes == 0.0 {
        return Some("UTC".to_owned());
    }
    let sign = if offset_minutes < 0.0 { "-" } else { "+" };
    let abs_minutes = offset_minutes.abs();
    let hours = (abs_minutes / 60.0).floor();
    let minutes = (abs_minutes % 60.0).abs();
    let hours = js::number_to_string(hours);
    if minutes == 0.0 {
        Some(format!("UTC{sign}{hours}"))
    } else {
        Some(format!("UTC{sign}{hours}:{:02}", minutes as i64))
    }
}

fn tz_hour_to_offset(hours: f64) -> Option<String> {
    if hours.is_finite() && valid_tz_offset_minutes(hours * 60.0) {
        offset_minutes_to_zone_name(hours * 60.0)
    } else {
        None
    }
}

pub fn extract_zone(value: &Value) -> Option<TzSrc> {
    match value {
        Value::Null | Value::Bool(_) | Value::Object(_) => None,
        Value::Array(values) => values
            .iter()
            .find(|value| !value.is_null())
            .and_then(extract_zone),
        Value::Number(number) => {
            let hours = number.as_f64()?;
            tz_hour_to_offset(hours).map(|zone| TzSrc::new(zone, "hourOffset"))
        }
        Value::String(value) => extract_zone_str(value),
    }
}

pub fn extract_zone_str(value: &str) -> Option<TzSrc> {
    if js::blank(value) {
        return None;
    }
    if let Some(zone) = normalize_zone_str(value) {
        return Some(TzSrc::new(zone.name(), "normalizeZone"));
    }
    let mut text = js::trim(value).to_owned();
    let mut stripped_tza: Option<String> = None;
    if !matches(&UTC_SUFFIX_RE, &text)
        && let Some(captures) = TZA_RE.as_ref().and_then(|re| re.captures(&text))
        && let (Some(whole), Some(tza)) = (captures.get(0), captures.get(1))
    {
        stripped_tza = Some(tza.as_str().to_owned());
        let start = whole.start();
        text.truncate(start);
    }
    if js::blank(&text) {
        return None;
    }
    if let Some(zone) = normalize_zone_str(&text) {
        return Some(TzSrc::new(zone.name(), "normalizeZone"));
    }
    if let Some(captures) = TZ_RE.as_ref().and_then(|re| re.captures(&text))
        && let Some(whole) = captures.get(0)
    {
        let leftovers = &text[..whole.start()];
        if captures.name("Z").is_some() {
            return Some(TzSrc::new("UTC".to_owned(), "Z").with_leftovers(leftovers));
        }
        let parse = |name: &str| -> f64 {
            captures
                .name(name)
                .map_or(0.0, |value| js::parse_int(value.as_str()))
        };
        let hours = parse("hours");
        let minutes = parse("minutes");
        let seconds = parse("seconds");
        let sign = if captures
            .name("sign")
            .is_some_and(|value| value.as_str() == "+")
        {
            1.0
        } else {
            -1.0
        };
        let offset_minutes = sign * (hours * 60.0 + minutes + seconds / 60.0);
        if let Some(zone) = offset_minutes_to_zone_name(offset_minutes) {
            return Some(TzSrc::new(zone, "offsetMinutesToZoneName").with_leftovers(leftovers));
        }
    }
    if let Some(tza) = stripped_tza {
        let key = tza.to_uppercase();
        let offset = TZ_ABBREVIATION_OFFSET_MINUTES
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, offset)| *offset);
        if let Some(offset) = offset
            && let Some(zone) = offset_minutes_to_zone_name(f64::from(offset))
        {
            return Some(TzSrc::new(zone, "tzAbbreviation").with_leftovers(&text));
        }
    }
    None
}

pub fn to_boolean(value: &Value) -> Option<bool> {
    let text = match value {
        Value::Null => return None,
        Value::Bool(value) => return Some(*value),
        other => value_to_js_string(other),
    };
    match js::trim(&text).to_lowercase().as_str() {
        "true" | "yes" | "1" | "on" => Some(true),
        "false" | "no" | "0" | "off" => Some(false),
        _ => None,
    }
}

pub fn value_to_js_string(value: &Value) -> String {
    match value {
        Value::Null => "null".to_owned(),
        Value::Bool(value) => value.to_string(),
        Value::Number(number) => number
            .as_f64()
            .map_or_else(|| number.to_string(), js::number_to_string),
        Value::String(value) => value.clone(),
        Value::Array(values) => values
            .iter()
            .map(|value| match value {
                Value::Null => String::new(),
                other => value_to_js_string(other),
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".to_owned(),
    }
}

fn adjust_time_zone_if_daylight_savings(tags: &Map<String, Value>) -> Option<i32> {
    let dst = tags.get("DaylightSavings").and_then(to_boolean) == Some(true);
    let make = tags
        .get("Make")
        .map_or_else(|| "undefined".to_owned(), value_to_js_string);
    (dst && matches(&NIKON_RE, &make)).then_some(60)
}

fn increment_zone(tz: &str, minutes: i32) -> Option<Zone> {
    match normalize_zone_str(tz)? {
        Zone::Fixed(fixed) => Some(Zone::Fixed(fixed + minutes)),
        _ => None,
    }
}

pub fn extract_tz_offset_from_tags(tags: &Map<String, Value>) -> Option<TzSrc> {
    for tag_name in TIMEZONE_OFFSET_TAGNAMES {
        let Some(offset) = tags.get(tag_name).and_then(extract_zone) else {
            continue;
        };
        if let Some(minutes) = adjust_time_zone_if_daylight_savings(tags)
            && let Some(adjusted) = increment_zone(&offset.tz, minutes)
        {
            let name = adjusted.name();
            return Some(TzSrc::new(
                name,
                &format!("{tag_name} (adjusted for DaylightSavings)"),
            ));
        }
        return Some(offset.with_src(tag_name));
    }
    None
}

pub fn extract_tz_offset_from_datestamps(tags: &Map<String, Value>) -> Option<TzSrc> {
    for tag_name in CAPTURED_AT_TAG_NAMES {
        let Some(value) = tags.get(tag_name).filter(|value| !value.is_null()) else {
            continue;
        };
        if let Some(offset) = extract_zone(value)
            && !is_utc_str(&offset.tz)
        {
            return Some(offset.with_src(tag_name));
        }
    }
    None
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeError(pub String);

pub fn extract_tz_offset_from_time_stamp(
    tags: &Map<String, Value>,
) -> Result<Option<TzSrc>, TypeError> {
    let time_stamp = match tags.get("TimeStamp") {
        None | Some(Value::Null) => return Ok(None),
        Some(Value::String(value)) => ExifDateTime::from(value, None),
        Some(other) => {
            if js::blank(&value_to_js_string(other)) {
                return Ok(None);
            }
            return Err(TypeError("iso.match is not a function".to_owned()));
        }
    };
    let Some(time_stamp) = time_stamp else {
        return Ok(None);
    };
    for tag_name in CAPTURED_AT_TAG_NAMES {
        let Some(Value::String(value)) = tags.get(tag_name) else {
            continue;
        };
        let Some(captured) = ExifDateTime::from(value, None) else {
            continue;
        };
        if let Some(zone) = &captured.zone {
            return Ok(Some(TzSrc::new(zone.clone(), tag_name)));
        }
        let (Some(captured_seconds), Some(stamp_seconds)) = (
            captured.to_epoch_seconds(Some("UTC")),
            time_stamp.to_epoch_seconds(None),
        ) else {
            continue;
        };
        let delta_minutes = ((captured_seconds - stamp_seconds) as f64 / 60.0).floor();
        if let Some(zone) =
            infer_likely_offset_minutes(delta_minutes).and_then(offset_minutes_to_zone_name)
        {
            return Ok(Some(TzSrc::new(
                zone,
                &format!("offset between {tag_name} and TimeStamp"),
            )));
        }
    }
    Ok(None)
}

pub fn infer_likely_offset_minutes(delta_minutes: f64) -> Option<f64> {
    let mut min: Option<f64> = None;
    let mut result = None;
    for offset in VALID_TIMEZONE_OFFSETS {
        let diff = (f64::from(offset) - delta_minutes).abs();
        if diff > MAX_VALID_OFFSET_MINUTES || diff.is_nan() {
            continue;
        }
        if min.is_none_or(|min| diff < min) {
            min = Some(diff);
            result = Some(f64::from(offset));
        }
    }
    result
}

fn to_not_blank(value: Option<&Value>) -> Option<&Value> {
    match value {
        None | Some(Value::Null) => None,
        Some(Value::String(text)) if js::blank(text) => None,
        Some(other) => Some(other),
    }
}

fn utc_epoch(edt: &ExifDateTime, require_unset: bool) -> Option<i64> {
    let acceptable = if require_unset {
        edt.zone.is_none()
    } else {
        edt.zone.as_deref().is_none_or(is_utc_str)
    };
    if !acceptable {
        return None;
    }
    edt.set_zone("UTC", Some(true), None)?
        .to_epoch_seconds(None)
}

pub fn extract_tz_offset_from_utc_offset(tags: &Map<String, Value>) -> Option<TzSrc> {
    let gps_date_time_stamp = match (
        to_not_blank(tags.get("GPSDateStamp")),
        to_not_blank(tags.get("GPSTimeStamp")),
    ) {
        (Some(date), Some(time)) => Some(Value::String(format!(
            "{} {}",
            value_to_js_string(date),
            value_to_js_string(time)
        ))),
        _ => None,
    };
    let mut utc = None;
    for tag_name in [
        "GPSDateTime",
        "DateTimeUTC",
        "GPSDateTimeStamp",
        "SonyDateTime2",
    ] {
        let value = if tag_name == "GPSDateTimeStamp" {
            gps_date_time_stamp.as_ref()
        } else {
            tags.get(tag_name)
        };
        let Some(Value::String(value)) = value else {
            continue;
        };
        if let Some(seconds) =
            ExifDateTime::from_exif_strict(value, None).and_then(|edt| utc_epoch(&edt, false))
        {
            utc = Some((tag_name, seconds));
            break;
        }
    }
    let (utc_tag, utc_seconds) = utc?;
    let mut captured = None;
    for tag_name in CAPTURED_AT_TAG_NAMES {
        let Some(Value::String(value)) = tags.get(tag_name) else {
            continue;
        };
        if let Some(seconds) =
            ExifDateTime::from_exif_strict(value, None).and_then(|edt| utc_epoch(&edt, true))
        {
            captured = Some((tag_name, seconds));
            break;
        }
    }
    let (captured_tag, captured_seconds) = captured?;
    let diff_seconds = (captured_seconds - utc_seconds) as f64;
    let offset = infer_likely_offset_minutes(diff_seconds / 60.0)?;
    offset_minutes_to_zone_name(offset).map(|zone| {
        TzSrc::new(
            zone,
            &format!("offset between {captured_tag} and {utc_tag}"),
        )
    })
}

pub fn get_zone_name(
    zone: Option<&str>,
    zone_name: Option<&str>,
    tzoffset_minutes: Option<f64>,
) -> Option<String> {
    let result = zone
        .and_then(normalize_zone_str)
        .map(|zone| zone.name())
        .or_else(|| {
            zone_name
                .and_then(normalize_zone_str)
                .map(|zone| zone.name())
        })
        .or_else(|| tzoffset_minutes.and_then(offset_minutes_to_zone_name));
    result.filter(|name| !js::blank(name) && name != UNSET_ZONE_NAME)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn normalizes_zones() {
        assert_eq!(
            normalize_zone_str("+05:30").map(|zone| zone.name()),
            Some("UTC+5:30".to_owned())
        );
        assert_eq!(
            normalize_zone_str("GMT+2").map(|zone| zone.name()),
            Some("UTC+2".to_owned())
        );
        assert_eq!(
            normalize_zone_str("Z").map(|zone| zone.name()),
            Some("UTC".to_owned())
        );
        assert_eq!(
            normalize_zone_str("America/New_York").map(|zone| zone.name()),
            Some("America/New_York".to_owned())
        );
        assert!(normalize_zone_str("Etc/GMT+5").is_none());
        assert_eq!(normalize_zone_str("+05:17").map(|zone| zone.name()), None);
        assert!(normalize_zone_str("Not/AZone").is_none());
    }

    #[test]
    fn extracts_zones() {
        let zone = |value: Value| extract_zone(&value).map(|src| src.zone);
        assert_eq!(
            zone(json!("2023:01:01 12:00:00+02:00")),
            Some("UTC+2".to_owned())
        );
        assert_eq!(
            zone(json!("2023:01:01 12:00:00 PST")),
            Some("UTC-8".to_owned())
        );
        assert_eq!(zone(json!("2023:01:01 12:00:00Z")), Some("UTC".to_owned()));
        assert_eq!(zone(json!("2023:01:01 12:00:00")), None);
        assert_eq!(zone(json!(-5)), Some("UTC-5".to_owned()));
        assert_eq!(zone(json!([5.5, 0])), Some("UTC+5:30".to_owned()));
        let src =
            extract_zone_str("2023:01:01 12:00:00.123-07:00").unwrap_or_else(|| panic!("zone"));
        assert_eq!(src.leftovers.as_deref(), Some("2023:01:01 12:00:00.123"));
    }

    #[test]
    fn names_offsets() {
        assert_eq!(
            offset_minutes_to_zone_name(345.0),
            Some("UTC+5:45".to_owned())
        );
        assert_eq!(
            offset_minutes_to_zone_name(-570.0),
            Some("UTC-9:30".to_owned())
        );
        assert_eq!(offset_minutes_to_zone_name(17.0), None);
        assert_eq!(infer_likely_offset_minutes(-299.0), Some(-300.0));
        assert_eq!(infer_likely_offset_minutes(1000.0), None);
    }
}
