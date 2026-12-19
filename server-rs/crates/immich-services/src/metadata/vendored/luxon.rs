use std::collections::HashMap;
use std::str::FromStr;
use std::sync::{Arc, LazyLock, Mutex};

use chrono::{Offset, TimeZone};
use chrono_tz::Tz;
use regex::Regex;

const MS_PER_DAY: i64 = 86_400_000;

#[derive(Debug, Clone)]
pub enum Zone {
    Fixed(i32),
    Iana(Arc<str>, Tz),
    System(Option<Tz>),
}

impl Zone {
    pub const UTC: Zone = Zone::Fixed(0);

    pub fn fixed(minutes: i32) -> Zone {
        Zone::Fixed(minutes)
    }

    pub fn name(&self) -> String {
        match self {
            Zone::Fixed(minutes) => fixed_name(*minutes),
            Zone::Iana(name, _) => name.to_string(),
            Zone::System(Some(tz)) => tz.name().to_owned(),
            Zone::System(None) => "UTC".to_owned(),
        }
    }

    pub fn is_universal(&self) -> bool {
        matches!(self, Zone::Fixed(_))
    }

    pub fn offset_secs(&self, ts: i64) -> i64 {
        match self {
            Zone::Fixed(minutes) => i64::from(*minutes) * 60,
            Zone::Iana(_, tz) | Zone::System(Some(tz)) => tz_offset_secs(*tz, ts),
            Zone::System(None) => 0,
        }
    }

    pub fn offset_minutes(&self, ts: i64) -> f64 {
        offset_secs_to_minutes(self.offset_secs(ts))
    }

    pub fn equals(&self, other: &Zone) -> bool {
        match (self, other) {
            (Zone::Fixed(a), Zone::Fixed(b)) => a == b,
            (Zone::Iana(a, _), Zone::Iana(b, _)) => a == b,
            (Zone::System(_), Zone::System(_)) => true,
            _ => false,
        }
    }

    pub fn system() -> Zone {
        let tz = std::env::var("TZ")
            .ok()
            .map(|value| value.trim_start_matches(':').to_owned())
            .and_then(|value| Tz::from_str_insensitive(&value).ok());
        Zone::System(tz)
    }
}

pub fn offset_secs_to_minutes(secs: i64) -> f64 {
    if secs % 60 == 0 {
        (secs / 60) as f64
    } else {
        secs as f64 / 60.0
    }
}

fn tz_offset_secs(tz: Tz, ts: i64) -> i64 {
    let seconds = ts.div_euclid(1000);
    match chrono::DateTime::from_timestamp(seconds, 0) {
        Some(utc) => i64::from(
            tz.offset_from_utc_datetime(&utc.naive_utc())
                .fix()
                .local_minus_utc(),
        ),
        None => 0,
    }
}

pub fn format_offset_narrow(minutes: i32) -> String {
    let hours = (minutes / 60).abs();
    let mins = (minutes % 60).abs();
    let sign = if minutes >= 0 { "+" } else { "-" };
    if mins > 0 {
        format!("{sign}{hours}:{mins}")
    } else {
        format!("{sign}{hours}")
    }
}

pub fn format_offset_short(minutes: f64) -> String {
    let hours = (minutes / 60.0).abs().trunc();
    let mins = (minutes % 60.0).abs().trunc();
    let sign = if minutes >= 0.0 { "+" } else { "-" };
    format!("{sign}{:02}:{:02}", hours as i64, mins as i64)
}

fn fixed_name(minutes: i32) -> String {
    if minutes == 0 {
        "UTC".to_owned()
    } else {
        format!("UTC{}", format_offset_narrow(minutes))
    }
}

static FIXED_SPECIFIER: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^(?i)utc(?:([+-][0-9]{1,2})(?::([0-9]{2}))?)?$").ok());

fn parse_specifier(lowered: &str) -> Option<Zone> {
    let captures = FIXED_SPECIFIER.as_ref()?.captures(lowered)?;
    let hours = captures
        .get(1)
        .and_then(|value| value.as_str().parse::<i32>().ok())
        .unwrap_or(0);
    let minutes = captures
        .get(2)
        .and_then(|value| value.as_str().parse::<i32>().ok())
        .unwrap_or(0);
    let negative_hours = captures
        .get(1)
        .is_some_and(|value| value.as_str().starts_with('-'));
    let signed_minutes = if hours < 0 || negative_hours {
        -minutes
    } else {
        minutes
    };
    Some(Zone::Fixed(hours * 60 + signed_minutes))
}

pub fn iana_zone(name: &str) -> Option<Zone> {
    if name.is_empty() {
        return None;
    }
    let tz = Tz::from_str(name)
        .ok()
        .or_else(|| Tz::from_str_insensitive(name).ok())?;
    Some(Zone::Iana(Arc::from(name), tz))
}

pub fn normalize_zone_str(input: &str) -> Option<Zone> {
    let lowered = input.to_lowercase();
    match lowered.as_str() {
        "default" | "local" | "system" => Some(Zone::system()),
        "utc" | "gmt" => Some(Zone::UTC),
        _ => parse_specifier(&lowered).or_else(|| iana_zone(input)),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Fields {
    pub year: i64,
    pub month: i64,
    pub day: i64,
    pub hour: i64,
    pub minute: i64,
    pub second: i64,
    pub millisecond: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ObjectInput {
    pub year: Option<i64>,
    pub month: Option<i64>,
    pub day: Option<i64>,
    pub hour: Option<i64>,
    pub minute: Option<i64>,
    pub second: Option<i64>,
    pub millisecond: Option<i64>,
    pub weekday: Option<i64>,
}

impl From<Fields> for ObjectInput {
    fn from(fields: Fields) -> Self {
        Self {
            year: Some(fields.year),
            month: Some(fields.month),
            day: Some(fields.day),
            hour: Some(fields.hour),
            minute: Some(fields.minute),
            second: Some(fields.second),
            millisecond: Some(fields.millisecond),
            weekday: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct DateTime {
    pub ts: i64,
    pub zone: Zone,
    pub offset_secs: i64,
    pub c: Fields,
}

pub fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

pub fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

pub fn is_leap_year(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        2 if is_leap_year(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

pub fn obj_to_local_ts(fields: &Fields) -> i64 {
    days_from_civil(fields.year, fields.month, fields.day) * MS_PER_DAY
        + fields.hour * 3_600_000
        + fields.minute * 60_000
        + fields.second * 1000
        + fields.millisecond
}

pub fn ts_to_obj(ts: i64, offset_secs: i64) -> Fields {
    let local = ts + offset_secs * 1000;
    let days = local.div_euclid(MS_PER_DAY);
    let ms_of_day = local.rem_euclid(MS_PER_DAY);
    let (year, month, day) = civil_from_days(days);
    Fields {
        year,
        month,
        day,
        hour: ms_of_day / 3_600_000,
        minute: (ms_of_day / 60_000) % 60,
        second: (ms_of_day / 1000) % 60,
        millisecond: ms_of_day % 1000,
    }
}

fn fix_offset(local_ts: i64, offset: i64, zone: &Zone) -> (i64, i64) {
    let mut utc_guess = local_ts - offset * 1000;
    let o2 = zone.offset_secs(utc_guess);
    if offset == o2 {
        return (utc_guess, offset);
    }
    utc_guess -= (o2 - offset) * 1000;
    let o3 = zone.offset_secs(utc_guess);
    if o2 == o3 {
        return (utc_guess, o2);
    }
    (local_ts - o2.min(o3) * 1000, o2.max(o3))
}

pub fn obj_to_ts(fields: &Fields, offset: i64, zone: &Zone) -> (i64, i64) {
    fix_offset(obj_to_local_ts(fields), offset, zone)
}

pub fn weekday_of(fields: &Fields) -> i64 {
    (days_from_civil(fields.year, fields.month, fields.day) + 3).rem_euclid(7) + 1
}

fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

impl DateTime {
    pub fn from_ts(ts: i64, zone: Zone) -> Self {
        let offset_secs = zone.offset_secs(ts);
        Self {
            ts,
            c: ts_to_obj(ts, offset_secs),
            zone,
            offset_secs,
        }
    }

    pub fn from_object(input: &ObjectInput, zone: &Zone) -> Option<Self> {
        let now = now_ms();
        let offset_provis = zone.offset_secs(now);
        let obj_now = ts_to_obj(now, offset_provis);
        let values = [
            (input.year, obj_now.year, 1),
            (input.month, obj_now.month, 1),
            (input.day, obj_now.day, 1),
            (input.hour, obj_now.hour, 0),
            (input.minute, obj_now.minute, 0),
            (input.second, obj_now.second, 0),
            (input.millisecond, obj_now.millisecond, 0),
        ];
        let mut found_first = false;
        let mut resolved = [0i64; 7];
        for (index, (value, now_value, default_value)) in values.iter().enumerate() {
            resolved[index] = match value {
                Some(value) => {
                    found_first = true;
                    *value
                }
                None if found_first => *default_value,
                None => *now_value,
            };
        }
        let fields = Fields {
            year: resolved[0],
            month: resolved[1],
            day: resolved[2],
            hour: resolved[3],
            minute: resolved[4],
            second: resolved[5],
            millisecond: resolved[6],
        };
        if !(1..=12).contains(&fields.month)
            || fields.day < 1
            || fields.day > days_in_month(fields.year, fields.month)
        {
            return None;
        }
        let valid_hour = (0..=23).contains(&fields.hour)
            || (fields.hour == 24
                && fields.minute == 0
                && fields.second == 0
                && fields.millisecond == 0);
        if !valid_hour
            || !(0..=59).contains(&fields.minute)
            || !(0..=59).contains(&fields.second)
            || !(0..=999).contains(&fields.millisecond)
        {
            return None;
        }
        let (ts, offset_secs) = obj_to_ts(&fields, offset_provis, zone);
        let instance = Self {
            ts,
            c: ts_to_obj(ts, offset_secs),
            zone: zone.clone(),
            offset_secs,
        };
        if let Some(weekday) = input.weekday
            && weekday != weekday_of(&instance.c)
        {
            return None;
        }
        Some(instance)
    }

    pub fn set_zone(&self, zone: &Zone, keep_local_time: bool) -> Self {
        if zone.equals(&self.zone) {
            return self.clone();
        }
        let mut ts = self.ts;
        if keep_local_time {
            let offset_guess = zone.offset_secs(self.ts);
            ts = obj_to_ts(&self.c, offset_guess, zone).0;
        }
        Self::from_ts(ts, zone.clone())
    }

    pub fn offset_minutes(&self) -> f64 {
        offset_secs_to_minutes(self.offset_secs)
    }

    pub fn to_unix_integer(&self) -> i64 {
        self.ts.div_euclid(1000)
    }

    pub fn to_utc(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        chrono::DateTime::from_timestamp_millis(self.ts)
    }

    pub fn to_iso(&self) -> String {
        let c = &self.c;
        let year = if (0..=9999).contains(&c.year) {
            format!("{:04}", c.year)
        } else if c.year < 0 {
            format!("-{:06}", -c.year)
        } else {
            format!("+{:06}", c.year)
        };
        let offset = if self.zone.is_universal() && self.offset_secs == 0 {
            "Z".to_owned()
        } else {
            format_offset_short(self.offset_minutes())
        };
        format!(
            "{year}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}{offset}",
            c.month, c.day, c.hour, c.minute, c.second, c.millisecond
        )
    }
}

#[derive(Debug, Clone)]
enum Unit {
    Literal,
    Int(char),
    Fraction,
    Month,
    Weekday,
    Meridiem,
}

#[derive(Debug, Clone)]
struct CompiledFormat {
    regex: Regex,
    units: Vec<Unit>,
}

const MONTHS_SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const MONTHS_LONG: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const WEEKDAYS_SHORT: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

struct Token {
    literal: bool,
    val: String,
}

fn is_js_whitespace_run(value: &str) -> bool {
    !value.is_empty() && value.chars().all(super::js::is_whitespace)
}

fn parse_format(fmt: &str) -> Vec<Token> {
    let mut current: Option<char> = None;
    let mut current_full = String::new();
    let mut bracketed = false;
    let mut splits = Vec::new();
    for c in fmt.chars() {
        if c == '\'' {
            if !current_full.is_empty() || bracketed {
                splits.push(Token {
                    literal: bracketed || is_js_whitespace_run(&current_full),
                    val: if current_full.is_empty() {
                        "'".to_owned()
                    } else {
                        current_full.clone()
                    },
                });
            }
            current = None;
            current_full.clear();
            bracketed = !bracketed;
        } else if bracketed || Some(c) == current {
            current_full.push(c);
        } else {
            if !current_full.is_empty() {
                splits.push(Token {
                    literal: is_js_whitespace_run(&current_full),
                    val: current_full.clone(),
                });
            }
            current_full = c.to_string();
            current = Some(c);
        }
    }
    if !current_full.is_empty() {
        splits.push(Token {
            literal: bracketed || is_js_whitespace_run(&current_full),
            val: current_full,
        });
    }
    splits
}

fn list_regex(values: &[&str]) -> String {
    values
        .iter()
        .map(|value| {
            regex::escape(value)
                .replace("\\.", "\\.?")
                .replace(' ', "[ \u{a0}]")
        })
        .collect::<Vec<_>>()
        .join("|")
}

fn compile_format(fmt: &str) -> Option<CompiledFormat> {
    let mut pattern = String::from("(?i)^");
    let mut units = Vec::new();
    for token in parse_format(fmt) {
        let (regex, unit) = if token.literal {
            (regex::escape(&token.val), Unit::Literal)
        } else {
            match token.val.as_str() {
                "y" => ("[0-9]{1,6}".to_owned(), Unit::Int('y')),
                "M" => ("[0-9]{1,2}".to_owned(), Unit::Int('M')),
                "MM" => ("[0-9]{2}".to_owned(), Unit::Int('M')),
                "MMM" => (list_regex(&MONTHS_SHORT), Unit::Month),
                "MMMM" => (list_regex(&MONTHS_LONG), Unit::Month),
                "d" => ("[0-9]{1,2}".to_owned(), Unit::Int('d')),
                "dd" => ("[0-9]{2}".to_owned(), Unit::Int('d')),
                "H" => ("[0-9]{1,2}".to_owned(), Unit::Int('H')),
                "HH" => ("[0-9]{2}".to_owned(), Unit::Int('H')),
                "h" => ("[0-9]{1,2}".to_owned(), Unit::Int('h')),
                "hh" => ("[0-9]{2}".to_owned(), Unit::Int('h')),
                "m" => ("[0-9]{1,2}".to_owned(), Unit::Int('m')),
                "mm" => ("[0-9]{2}".to_owned(), Unit::Int('m')),
                "s" => ("[0-9]{1,2}".to_owned(), Unit::Int('s')),
                "ss" => ("[0-9]{2}".to_owned(), Unit::Int('s')),
                "u" => ("[0-9]{1,9}".to_owned(), Unit::Fraction),
                "a" => (list_regex(&["AM", "PM"]), Unit::Meridiem),
                "ccc" | "EEE" => (list_regex(&WEEKDAYS_SHORT), Unit::Weekday),
                _ => (regex::escape(&token.val), Unit::Literal),
            }
        };
        pattern.push('(');
        pattern.push_str(&regex);
        pattern.push(')');
        units.push(unit);
    }
    pattern.push('$');
    Some(CompiledFormat {
        regex: Regex::new(&pattern).ok()?,
        units,
    })
}

static FORMAT_CACHE: LazyLock<Mutex<HashMap<String, Option<Arc<CompiledFormat>>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn compiled(fmt: &str) -> Option<Arc<CompiledFormat>> {
    let mut cache = match FORMAT_CACHE.lock() {
        Ok(cache) => cache,
        Err(poisoned) => poisoned.into_inner(),
    };
    cache
        .entry(fmt.to_owned())
        .or_insert_with(|| compile_format(fmt).map(Arc::new))
        .clone()
}

fn strip_insensitivities(value: &str) -> String {
    value.replace('.', "").replace('\u{a0}', " ").to_lowercase()
}

fn index_of(values: &[&str], matched: &str) -> Option<i64> {
    let needle = strip_insensitivities(matched);
    values
        .iter()
        .position(|value| strip_insensitivities(value) == needle)
        .and_then(|index| i64::try_from(index).ok())
}

pub fn parse_millis(fraction: &str) -> Option<i64> {
    if fraction.is_empty() {
        return None;
    }
    let value: f64 = format!("0.{fraction}").parse().ok()?;
    Some((value * 1000.0).floor() as i64)
}

pub fn parse_format_values(input: &str, fmt: &str) -> Option<ObjectInput> {
    let compiled = compiled(fmt)?;
    let captures = compiled.regex.captures(input)?;
    let mut result = ObjectInput::default();
    let mut hour12: Option<i64> = None;
    let mut meridiem: Option<i64> = None;
    let mut any = false;
    for (index, unit) in compiled.units.iter().enumerate() {
        let Some(matched) = captures.get(index + 1).map(|value| value.as_str()) else {
            continue;
        };
        match unit {
            Unit::Literal => {}
            Unit::Int(field) => {
                let value: i64 = matched.parse().ok()?;
                any = true;
                match field {
                    'y' => result.year = Some(value),
                    'M' => result.month = Some(value),
                    'd' => result.day = Some(value),
                    'H' => result.hour = Some(value),
                    'h' => hour12 = Some(value),
                    'm' => result.minute = Some(value),
                    's' => result.second = Some(value),
                    _ => {}
                }
            }
            Unit::Fraction => {
                any = true;
                result.millisecond = parse_millis(matched);
            }
            Unit::Month => {
                any = true;
                let values: &[&str] =
                    if matched.len() > 3 && index_of(&MONTHS_SHORT, matched).is_none() {
                        &MONTHS_LONG
                    } else {
                        &MONTHS_SHORT
                    };
                result.month = index_of(values, matched).map(|index| index + 1);
            }
            Unit::Weekday => {
                any = true;
                result.weekday = index_of(&WEEKDAYS_SHORT, matched).map(|index| index + 1);
            }
            Unit::Meridiem => {
                meridiem = index_of(&["AM", "PM"], matched);
            }
        }
    }
    if let Some(mut hour) = hour12 {
        if hour < 12 && meridiem == Some(1) {
            hour += 12;
        } else if hour == 12 && meridiem == Some(0) {
            hour = 0;
        }
        result.hour = Some(hour);
    }
    if !any && result.hour.is_none() {
        return None;
    }
    Some(result)
}

pub fn from_format(input: &str, fmt: &str, zone: &Zone) -> Option<DateTime> {
    let values = parse_format_values(input, fmt)?;
    DateTime::from_object(&values, zone)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_exif_formats() {
        let dt = from_format("2023:06:15 10:30:00", "y:MM:dd HH:mm:ss", &Zone::UTC)
            .unwrap_or_else(|| panic!("parse"));
        assert_eq!(dt.c.year, 2023);
        assert_eq!(dt.c.hour, 10);
        assert!(from_format("2023:06:15 10:30:00", "y:MM:dd HH:mm:ss.u", &Zone::UTC).is_none());
        let dt = from_format("2023:06:15 10:30:00.575", "y:MM:dd HH:mm:ss.u", &Zone::UTC)
            .unwrap_or_else(|| panic!("parse"));
        assert_eq!(dt.c.millisecond, 575);
        let dt = from_format("2023-06-15t10:30", "y-MM-dd'T'HH:mm", &Zone::UTC)
            .unwrap_or_else(|| panic!("parse"));
        assert_eq!(dt.c.minute, 30);
        let dt = from_format(
            "Mon Jan 2 10:00:00 2023",
            "ccc MMM d HH:mm:ss y",
            &Zone::UTC,
        )
        .unwrap_or_else(|| panic!("parse"));
        assert_eq!(dt.c.day, 2);
        assert!(
            from_format(
                "Tue Jan 2 10:00:00 2023",
                "ccc MMM d HH:mm:ss y",
                &Zone::UTC
            )
            .is_none()
        );
        let dt = from_format("2 Jan 2023 1:00:00 pm", "d MMM y h:mm:ss a", &Zone::UTC)
            .unwrap_or_else(|| panic!("parse"));
        assert_eq!(dt.c.hour, 13);
    }

    #[test]
    fn keeps_local_time_across_zones() {
        let ny = iana_zone("America/New_York").unwrap_or_else(|| panic!("zone"));
        let dt = from_format("2023:06:15 10:30:00", "y:MM:dd HH:mm:ss", &ny)
            .unwrap_or_else(|| panic!("parse"));
        assert_eq!(dt.offset_minutes(), -240.0);
        let utc = dt.set_zone(&Zone::UTC, true);
        assert_eq!(utc.c.hour, 10);
        assert_eq!(dt.set_zone(&Zone::UTC, false).c.hour, 14);
    }

    #[test]
    fn names_fixed_zones() {
        assert_eq!(Zone::Fixed(330).name(), "UTC+5:30");
        assert_eq!(Zone::Fixed(-480).name(), "UTC-8");
        assert_eq!(Zone::Fixed(-1).name(), "UTC-0:1");
        assert_eq!(
            normalize_zone_str("UTC+5:30").map(|zone| zone.name()),
            Some("UTC+5:30".to_owned())
        );
        assert_eq!(
            normalize_zone_str("utc+0").map(|zone| zone.name()),
            Some("UTC".to_owned())
        );
    }
}
