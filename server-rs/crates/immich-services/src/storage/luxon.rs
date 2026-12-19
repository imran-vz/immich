use chrono::{DateTime, Datelike, TimeZone, Timelike};

pub const SECOND_OPTIONS: &[&str] = &["s", "ss", "SSS"];
pub const MINUTE_OPTIONS: &[&str] = &["m", "mm"];
pub const DAY_OPTIONS: &[&str] = &["d", "dd"];
pub const WEEK_OPTIONS: &[&str] = &["W", "WW"];
pub const HOUR_OPTIONS: &[&str] = &["h", "hh", "H", "HH"];
pub const YEAR_OPTIONS: &[&str] = &["y", "yy"];
pub const MONTH_OPTIONS: &[&str] = &["M", "MM", "MMM", "MMMM"];

pub const STORAGE_TOKENS: [&[&str]; 7] = [
    SECOND_OPTIONS,
    MINUTE_OPTIONS,
    DAY_OPTIONS,
    WEEK_OPTIONS,
    HOUR_OPTIONS,
    YEAR_OPTIONS,
    MONTH_OPTIONS,
];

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

pub fn all_tokens() -> impl Iterator<Item = &'static str> {
    STORAGE_TOKENS
        .iter()
        .flat_map(|group| group.iter().copied())
}

fn pad(value: i64, width: usize) -> String {
    if value < 0 {
        format!("-{:0>width$}", value.unsigned_abs())
    } else {
        format!("{value:0>width$}")
    }
}

fn pad_str(value: &str, width: usize) -> String {
    match value.strip_prefix('-') {
        Some(rest) => format!("-{rest:0>width$}"),
        None => format!("{value:0>width$}"),
    }
}

fn last_two(year: i32) -> String {
    let text = year.to_string();
    let units: Vec<char> = text.chars().collect();
    let start = units.len().saturating_sub(2);
    pad_str(&units[start..].iter().collect::<String>(), 2)
}

pub fn format_token<Tz: TimeZone>(dt: &DateTime<Tz>, token: &str) -> Option<String> {
    let month_index = usize::try_from(dt.month0()).ok()?;
    let hour12 = match dt.hour() % 12 {
        0 => 12,
        hour => hour,
    };
    let millis = i64::from(dt.nanosecond() / 1_000_000).min(999);
    Some(match token {
        "s" => pad(i64::from(dt.second()), 0),
        "ss" => pad(i64::from(dt.second()), 2),
        "SSS" => pad(millis, 3),
        "m" => pad(i64::from(dt.minute()), 0),
        "mm" => pad(i64::from(dt.minute()), 2),
        "d" => pad(i64::from(dt.day()), 0),
        "dd" => pad(i64::from(dt.day()), 2),
        "W" => pad(i64::from(dt.iso_week().week()), 0),
        "WW" => pad(i64::from(dt.iso_week().week()), 2),
        "h" => pad(i64::from(hour12), 0),
        "hh" => pad(i64::from(hour12), 2),
        "H" => pad(i64::from(dt.hour()), 0),
        "HH" => pad(i64::from(dt.hour()), 2),
        "y" => pad(i64::from(dt.year()), 0),
        "yy" => last_two(dt.year()),
        "M" => pad(i64::from(dt.month()), 0),
        "MM" => pad(i64::from(dt.month()), 2),
        "MMM" => MONTHS_SHORT.get(month_index)?.to_string(),
        "MMMM" => MONTHS_LONG.get(month_index)?.to_string(),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};
    use chrono_tz::Tz;

    use super::*;

    fn render(zone: Tz, millis: i64) -> Vec<String> {
        let Some(utc) = Utc.timestamp_millis_opt(millis).single() else {
            return Vec::new();
        };
        let local = utc.with_timezone(&zone);
        all_tokens()
            .map(|token| format_token(&local, token).unwrap_or_default())
            .collect()
    }

    #[test]
    fn example_metadata_tokens() {
        assert_eq!(
            render(Tz::UTC, 1_643_864_165_250),
            [
                "5", "05", "250", "56", "56", "3", "03", "5", "05", "4", "04", "4", "04", "2022",
                "22", "2", "02", "Feb", "February"
            ]
        );
    }

    #[test]
    fn zone_and_week_boundaries() {
        assert_eq!(
            render(chrono_tz::America::New_York, 1_609_459_200_000),
            [
                "0", "00", "000", "0", "00", "31", "31", "53", "53", "7", "07", "19", "19", "2020",
                "20", "12", "12", "Dec", "December"
            ]
        );
        assert_eq!(
            render(Tz::UTC, -62_135_596_800_000 + 86_400_000 * 400),
            [
                "0", "00", "000", "0", "00", "5", "05", "6", "06", "12", "12", "0", "00", "2",
                "02", "2", "02", "Feb", "February"
            ]
        );
    }
}
