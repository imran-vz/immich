use std::sync::LazyLock;

use regex::Regex;

use super::js;
use super::luxon::{self, DateTime, Fields, ObjectInput, Zone};
use super::timezones::{self, UNSET_ZONE_OFFSET_MINUTES};

#[derive(Debug, Clone)]
struct TimeFormat {
    fmt: String,
    zone: Option<String>,
    unset_milliseconds: bool,
    inferred_zone: bool,
}

const TIME_FMTS: [(&str, bool); 3] = [("HH:mm:ss.u", false), ("HH:mm:ss", true), ("HH:mm", true)];

fn time_formats(prefixes: &[&str], default_zone: Option<&str>) -> Vec<TimeFormat> {
    let inferred_zone = default_zone.is_some_and(|zone| !js::blank(zone));
    prefixes
        .iter()
        .flat_map(|prefix| {
            TIME_FMTS
                .iter()
                .map(move |(fmt, unset_milliseconds)| TimeFormat {
                    fmt: format!("{prefix}{fmt}"),
                    zone: default_zone.map(str::to_owned),
                    unset_milliseconds: *unset_milliseconds,
                    inferred_zone,
                })
        })
        .collect()
}

fn loose_formats(default_zone: Option<&str>) -> Vec<TimeFormat> {
    let zone = default_zone
        .filter(|zone| !js::blank(zone))
        .map(str::to_owned);
    [
        "MMM d y HH:mm:ss",
        "MMM d y, HH:mm:ss",
        "ccc MMM d HH:mm:ss y",
        "ccc d MMM y h:mm:ss a",
        "ccc d MMM y HH:mm:ss",
        "d MMM y h:mm:ss a",
        "d MMM y HH:mm:ss",
    ]
    .into_iter()
    .map(|fmt| TimeFormat {
        fmt: fmt.to_owned(),
        zone: zone.clone(),
        unset_milliseconds: false,
        inferred_zone: true,
    })
    .collect()
}

#[derive(Debug, Clone)]
struct ParseResult {
    dt: DateTime,
    unset_zone: bool,
    inferred_zone: bool,
    unset_milliseconds: bool,
}

fn resolve_zone(zone: Option<&str>) -> Option<Zone> {
    match zone {
        Some(zone) => luxon::normalize_zone_str(zone),
        None => Some(Zone::Fixed(UNSET_ZONE_OFFSET_MINUTES)),
    }
}

fn parse_date_time(text: &str, fmts: &[TimeFormat]) -> Option<ParseResult> {
    let s = js::trim(text);
    if s.is_empty() {
        return None;
    }
    let extracted = timezones::extract_zone_str(s);
    let input = extracted
        .as_ref()
        .and_then(|zone| zone.leftovers.as_deref())
        .unwrap_or(s);
    let extracted_tz = extracted.as_ref().map(|zone| zone.tz.as_str());
    for ea in fmts {
        let zone_spec = extracted_tz.or(ea.zone.as_deref());
        let Some(zone) = resolve_zone(zone_spec) else {
            continue;
        };
        let Some(dt) = luxon::from_format(input, &ea.fmt, &zone) else {
            continue;
        };
        let unset_zone = extracted_tz.is_none() && zone_spec.is_none();
        let inferred_zone = if extracted_tz.is_some() || unset_zone {
            false
        } else {
            ea.inferred_zone
        };
        return Some(ParseResult {
            dt,
            unset_zone,
            inferred_zone,
            unset_milliseconds: ea.unset_milliseconds,
        });
    }
    None
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExifDateTime {
    pub year: i64,
    pub month: i64,
    pub day: i64,
    pub hour: i64,
    pub minute: i64,
    pub second: i64,
    pub millisecond: Option<i64>,
    pub tzoffset_minutes: Option<f64>,
    pub raw_value: Option<String>,
    pub zone_name: Option<String>,
    pub inferred_zone: Option<bool>,
    pub zone: Option<String>,
}

static DIGITS_ONLY: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new("^[0-9]+$").ok());

impl ExifDateTime {
    pub fn from(text: &str, default_zone: Option<&str>) -> Option<Self> {
        if js::blank(text) {
            return None;
        }
        Self::from_exif_strict(text, default_zone)
            .or_else(|| Self::from_iso(text, default_zone))
            .or_else(|| Self::from_exif_loose(text, default_zone))
    }

    pub fn from_iso(text: &str, default_zone: Option<&str>) -> Option<Self> {
        if js::blank(text) || DIGITS_ONLY.as_ref().is_some_and(|re| re.is_match(text)) {
            return None;
        }
        Self::from_patterns(
            text,
            &time_formats(&["y-MM-dd'T'", "y-MM-dd ", "y-M-d "], default_zone),
        )
    }

    pub fn from_exif(text: &str, default_zone: Option<&str>) -> Option<Self> {
        if js::blank(text) {
            return None;
        }
        Self::from_exif_strict(text, default_zone)
            .or_else(|| Self::from_exif_loose(text, default_zone))
    }

    pub fn from_exif_strict(text: &str, default_zone: Option<&str>) -> Option<Self> {
        if js::blank(text) {
            return None;
        }
        Self::from_patterns(text, &time_formats(&["y:MM:dd ", "y:M:d "], default_zone))
            .or_else(|| Self::from_iso(text, default_zone))
    }

    pub fn from_exif_loose(text: &str, default_zone: Option<&str>) -> Option<Self> {
        if js::blank(text) {
            return None;
        }
        Self::from_patterns(text, &loose_formats(default_zone))
    }

    fn from_patterns(text: &str, fmts: &[TimeFormat]) -> Option<Self> {
        let result = parse_date_time(text, fmts)?;
        Self::from_date_time(
            &result.dt,
            Some(text.to_owned()),
            result.unset_milliseconds,
            Some(result.inferred_zone),
        )
    }

    pub fn from_date_time(
        dt: &DateTime,
        raw_value: Option<String>,
        unset_milliseconds: bool,
        inferred_zone: Option<bool>,
    ) -> Option<Self> {
        if dt.c.year == 0 || dt.c.year == 1 {
            return None;
        }
        let offset = dt.offset_minutes();
        let zone_name = dt.zone.name();
        let tzoffset_minutes = (offset != f64::from(UNSET_ZONE_OFFSET_MINUTES)).then_some(offset);
        let zone_name = (zone_name != timezones::UNSET_ZONE_NAME).then_some(zone_name);
        let zone = timezones::get_zone_name(None, zone_name.as_deref(), tzoffset_minutes);
        Some(Self {
            year: dt.c.year,
            month: dt.c.month,
            day: dt.c.day,
            hour: dt.c.hour,
            minute: dt.c.minute,
            second: dt.c.second,
            millisecond: if dt.c.millisecond == 0 && unset_milliseconds {
                None
            } else {
                Some(dt.c.millisecond)
            },
            tzoffset_minutes,
            raw_value,
            zone_name,
            inferred_zone,
            zone,
        })
    }

    pub fn has_zone(&self) -> bool {
        self.zone.is_some()
    }

    fn object(&self) -> ObjectInput {
        ObjectInput {
            year: Some(self.year),
            month: Some(self.month),
            day: Some(self.day),
            hour: Some(self.hour),
            minute: Some(self.minute),
            second: Some(self.second),
            millisecond: self.millisecond,
            weekday: None,
        }
    }

    fn zone_for(zone: Option<&str>) -> Option<Zone> {
        match zone {
            None => Some(Zone::system()),
            Some(zone) => {
                timezones::normalize_zone_str(zone).or_else(|| luxon::normalize_zone_str(zone))
            }
        }
    }

    pub fn to_date_time(&self, override_zone: Option<&str>) -> Option<DateTime> {
        let zone = Self::zone_for(override_zone.or(self.zone.as_deref()))?;
        DateTime::from_object(&self.object(), &zone)
    }

    pub fn to_epoch_seconds(&self, override_zone: Option<&str>) -> Option<i64> {
        self.to_date_time(override_zone)
            .map(|dt| dt.to_unix_integer())
    }

    pub fn set_zone(
        &self,
        zone: &str,
        keep_local_time: Option<bool>,
        inferred_zone: Option<bool>,
    ) -> Option<Self> {
        let target = luxon::normalize_zone_str(zone)?;
        let src = self.to_date_time(None)?;
        let keep_local_time = keep_local_time.unwrap_or(!self.has_zone());
        let dt = src.set_zone(&target, keep_local_time);
        Self::from_date_time(
            &dt,
            self.raw_value.clone(),
            self.millisecond.is_none(),
            Some(inferred_zone.unwrap_or(true)),
        )
    }

    pub fn fields(&self) -> Fields {
        Fields {
            year: self.year,
            month: self.month,
            day: self.day,
            hour: self.hour,
            minute: self.minute,
            second: self.second,
            millisecond: self.millisecond.unwrap_or(0),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExifTime {
    pub hour: i64,
    pub minute: i64,
    pub second: i64,
    pub millisecond: Option<i64>,
    pub raw_value: String,
    pub zone: Option<String>,
    pub inferred_zone: bool,
}

impl ExifTime {
    pub fn from_exif(text: &str, default_zone: Option<&str>) -> Option<Self> {
        if js::trim(text).is_empty() {
            return None;
        }
        let result = parse_date_time(text, &time_formats(&[""], default_zone))?;
        let zone = if result.unset_zone {
            None
        } else {
            timezones::get_zone_name(Some(&result.dt.zone.name()), None, None)
        };
        Some(Self {
            hour: result.dt.c.hour,
            minute: result.dt.c.minute,
            second: result.dt.c.second,
            millisecond: if result.unset_milliseconds {
                None
            } else {
                Some(result.dt.c.millisecond)
            },
            raw_value: text.to_owned(),
            zone,
            inferred_zone: result.inferred_zone,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExifDate {
    pub year: i64,
    pub month: Option<i64>,
    pub day: Option<i64>,
    pub raw_value: String,
}

static STRICT_EXIF_RE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^[0-9]{1,4}:[0-9]{1,2}:[0-9]{1,2}|[0-9]{1,4}-[0-9]{1,2}-[0-9]{1,2}$").ok()
});
static YEAR_MONTH_RE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^[0-9]{1,4}[:-][0-9]{1,2}$").ok());
static YEAR_ONLY_RE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^[0-9]{1,4}$").ok());
static LOOSE_EXIF_RE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^\S+\s+\S+\s+\S+$").ok());
static ISO_DATE_RE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^([0-9]{4})-([0-9]{2})-([0-9]{2})(?:[T ][0-9]{2}(?::?[0-9]{2}(?::?[0-9]{2}(?:[.,][0-9]+)?)?)?(?:Z|[+-][0-9]{2}(?::?[0-9]{2})?)?)?$").ok()
});
static ISO_TIME_RE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^T?([0-9]{2})(?::?([0-9]{2})(?::?([0-9]{2})(?:[.,][0-9]+)?)?)?(?:Z|[+-][0-9]{2}(?::?[0-9]{2})?)?$").ok()
});

fn re_test(re: &LazyLock<Option<Regex>>, value: &str) -> bool {
    re.as_ref().is_some_and(|re| re.is_match(value))
}

impl ExifDate {
    pub fn from_number(value: f64) -> Option<Self> {
        Self::from_year(&js::number_to_string(value))
    }

    pub fn from(text: &str) -> Option<Self> {
        Self::from_exif_strict(text)
            .or_else(|| Self::from_year_month(text))
            .or_else(|| Self::from_year(text))
            .or_else(|| Self::from_iso(text))
            .or_else(|| Self::from_exif_loose(text))
    }

    fn from_patterns(text: &str, fmts: &[&str]) -> Option<Self> {
        if js::blank(text) {
            return None;
        }
        let text = js::trim(text);
        for fmt in fmts {
            if let Some(dt) = luxon::from_format(text, fmt, &Zone::system()) {
                return Some(Self {
                    year: dt.c.year,
                    month: Some(dt.c.month),
                    day: Some(dt.c.day),
                    raw_value: text.to_owned(),
                });
            }
        }
        None
    }

    fn from_exif_strict(text: &str) -> Option<Self> {
        if !re_test(&STRICT_EXIF_RE, js::trim(text)) {
            return None;
        }
        Self::from_patterns(text, &["y:MM:dd", "y-MM-dd", "y:M:d"])
    }

    fn from_year_month(text: &str) -> Option<Self> {
        let text = js::trim(text);
        if !re_test(&YEAR_MONTH_RE, text) {
            return None;
        }
        for fmt in ["y:MM", "y-MM", "y:M", "y-M"] {
            if let Some(dt) = luxon::from_format(text, fmt, &Zone::system()) {
                return Some(Self {
                    year: dt.c.year,
                    month: Some(dt.c.month),
                    day: None,
                    raw_value: text.to_owned(),
                });
            }
        }
        None
    }

    fn from_year(text: &str) -> Option<Self> {
        let text = js::trim(text);
        if !re_test(&YEAR_ONLY_RE, text) {
            return None;
        }
        let year: i64 = text.parse().ok()?;
        (year > 0 && year <= 9999).then(|| Self {
            year,
            month: None,
            day: None,
            raw_value: text.to_owned(),
        })
    }

    fn from_iso(text: &str) -> Option<Self> {
        if !re_test(&STRICT_EXIF_RE, js::trim(text)) {
            return None;
        }
        if let Some(captures) = ISO_DATE_RE.as_ref().and_then(|re| re.captures(text)) {
            let parse =
                |index: usize| -> Option<i64> { captures.get(index)?.as_str().parse().ok() };
            let (year, month, day) = (parse(1)?, parse(2)?, parse(3)?);
            if (1..=12).contains(&month) && day >= 1 && day <= luxon::days_in_month(year, month) {
                return Some(Self {
                    year,
                    month: Some(month),
                    day: Some(day),
                    raw_value: text.to_owned(),
                });
            }
            return None;
        }
        if re_test(&ISO_TIME_RE, text) {
            let now = DateTime::from_ts(chrono::Utc::now().timestamp_millis(), Zone::system());
            return Some(Self {
                year: now.c.year,
                month: Some(now.c.month),
                day: Some(now.c.day),
                raw_value: text.to_owned(),
            });
        }
        None
    }

    fn from_exif_loose(text: &str) -> Option<Self> {
        if !re_test(&LOOSE_EXIF_RE, js::trim(text)) {
            return None;
        }
        Self::from_patterns(text, &["MMM d y", "MMMM d y"])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_exif_date_times() {
        let dt = ExifDateTime::from("2023:06:15 10:30:00", None).unwrap_or_else(|| panic!("parse"));
        assert_eq!(
            (dt.year, dt.hour, dt.millisecond, dt.zone.clone()),
            (2023, 10, None, None)
        );
        let dt = ExifDateTime::from("2023:06:15 10:30:00.123+05:30", None)
            .unwrap_or_else(|| panic!("parse"));
        assert_eq!(dt.zone.as_deref(), Some("UTC+5:30"));
        assert_eq!(dt.millisecond, Some(123));
        assert_eq!(dt.inferred_zone, Some(false));
        let dt = ExifDateTime::from("2023:06:15 10:30:00", Some("America/New_York"))
            .unwrap_or_else(|| panic!("parse"));
        assert_eq!(dt.zone.as_deref(), Some("America/New_York"));
        assert_eq!(dt.tzoffset_minutes, Some(-240.0));
        assert_eq!(dt.inferred_zone, Some(true));
        let dt =
            ExifDateTime::from("2023-06-15T10:30:00Z", None).unwrap_or_else(|| panic!("parse"));
        assert_eq!(dt.zone.as_deref(), Some("UTC"));
        assert!(ExifDateTime::from("0000:00:00 00:00:00", None).is_none());
        assert!(ExifDateTime::from("1/250", None).is_none());
        let dt =
            ExifDateTime::from("Mon Jan 2 10:00:00 2023", None).unwrap_or_else(|| panic!("parse"));
        assert_eq!((dt.month, dt.day), (1, 2));
    }

    #[test]
    fn converts_zones() {
        let dt = ExifDateTime::from("2023:06:15 10:30:00", Some("UTC"))
            .unwrap_or_else(|| panic!("parse"));
        let converted = dt
            .set_zone("America/New_York", None, None)
            .unwrap_or_else(|| panic!("zone"));
        assert_eq!(converted.hour, 6);
        assert_eq!(converted.zone.as_deref(), Some("America/New_York"));
    }

    #[test]
    fn parses_dates_and_times() {
        assert!(ExifDate::from("2023:06:15").is_some());
        assert!(ExifDate::from("2023").is_some());
        assert!(ExifDate::from("hello").is_none());
        assert!(ExifTime::from_exif("10:30:00", None).is_some());
        assert!(ExifTime::from_exif("+05:00", None).is_none());
    }
}
