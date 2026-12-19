use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Map, Value};

use super::js;
use super::timezones::value_to_js_string;

const MAX_LATITUDE_DEGREES: f64 = 90.0;
const MAX_LONGITUDE_DEGREES: f64 = 180.0;
const EARTH_RADIUS_KM: f64 = 6371.0;
const GEOLOCATION_DISTANCE_TOLERANCE_KM: f64 = 0.035;

#[derive(Debug, Clone, PartialEq)]
pub struct CoordinateError(pub String);

type CoordResult<T> = Result<T, CoordinateError>;

fn error<T>(message: &str) -> CoordResult<T> {
    Err(CoordinateError(message.to_owned()))
}

static DECIMAL_COORDS_RE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^-?[0-9]+(?:\.[0-9]+)?[,\s]+-?[0-9]+(?:\.[0-9]+)?$").ok());
static DECIMAL_COORD_RE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^-?[0-9]+(?:\.[0-9]+)?$").ok());
static SPLIT_RE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"[\s,]+").ok());
static DMS_RE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r#"(?i)^(?<degrees>-?[0-9]+)\s*(?:°|DEG)\s*(?<minutes>[0-9]+)\s*['′]\s*(?<seconds>[0-9]+(?:\.[0-9]+)?)\s*["″]\s?(?<direction>[NSEW])?[\s,]{0,3}(?<remainder>.*)$"#).ok()
});
static DM_RE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?<degrees>-?[0-9]+)\s*(?:°|DEG)\s*(?<minutes>[0-9]+(?:\.[0-9]+)?)\s?['′]\s?(?<direction>[NSEW])?(?<remainder>.*)$").ok()
});
static D_RE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?<degrees>-?[0-9]+(?:\.[0-9]+)?)\s*(?:°|DEG)\s?(?<direction>[NSEW])?(?<remainder>.*)$").ok()
});

fn test(re: &LazyLock<Option<Regex>>, value: &str) -> bool {
    re.as_ref().is_some_and(|re| re.is_match(value))
}

pub fn round_gps_decimal(value: f64) -> f64 {
    js::round_to_decimal_places(value, 6)
}

fn to_float(value: &str) -> Option<f64> {
    let parsed = js::parse_float(js::trim(value));
    parsed.is_finite().then_some(parsed)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Coordinates {
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Debug, Clone, PartialEq)]
struct Coordinate {
    degrees: f64,
    minutes: Option<f64>,
    seconds: Option<f64>,
    direction: Option<String>,
    format: &'static str,
    remainder: String,
    decimal: f64,
}

fn to_decimal_degrees(
    degrees: f64,
    minutes: Option<f64>,
    seconds: Option<f64>,
    direction: Option<&str>,
) -> CoordResult<f64> {
    let sign = if degrees > 0.0 {
        1.0
    } else if degrees < 0.0 {
        -1.0
    } else {
        0.0
    };
    let mut decimal = degrees.abs();
    decimal += minutes.unwrap_or(0.0).abs() / 60.0;
    decimal += seconds.unwrap_or(0.0).abs() / 3600.0;
    if matches!(direction, Some("S" | "W")) || sign < 0.0 {
        decimal = -decimal;
    }
    let is_latitude = matches!(direction, Some("N" | "S"));
    let max = if is_latitude {
        MAX_LATITUDE_DEGREES
    } else {
        MAX_LONGITUDE_DEGREES
    };
    if decimal.abs() > max {
        return error("Degrees out of range");
    }
    Ok(round_gps_decimal(decimal))
}

fn parse_coordinate(input: &str, expect_remainders: bool) -> CoordResult<Coordinate> {
    let input = js::trim(input);
    if input.is_empty() {
        return error("Input string cannot be empty");
    }
    if test(&DECIMAL_COORD_RE, input) {
        let Some(value) = to_float(input) else {
            return error("Failed to parse decimal coordinate");
        };
        let rounded = round_gps_decimal(value);
        return Ok(Coordinate {
            degrees: rounded,
            minutes: None,
            seconds: None,
            direction: None,
            format: "D",
            remainder: String::new(),
            decimal: rounded,
        });
    }
    let patterns: [(&LazyLock<Option<Regex>>, &'static str); 3] =
        [(&DMS_RE, "DMS"), (&DM_RE, "DM"), (&D_RE, "D")];
    let mut found = None;
    for (re, format) in patterns {
        if let Some(captures) = re.as_ref().and_then(|re| re.captures(input)) {
            found = Some((captures, format));
            break;
        }
    }
    let Some((captures, format)) = found else {
        return error("Invalid coordinate format");
    };
    let remainder = captures
        .name("remainder")
        .map_or("", |value| value.as_str());
    if !expect_remainders && !js::blank(remainder) {
        return error("Invalid coordinate format");
    }
    let direction = captures
        .name("direction")
        .map(|value| value.as_str().to_uppercase());
    let Some(degrees_text) = captures.name("degrees") else {
        return error("Missing degrees in coordinate");
    };
    let degrees = js::parse_float(degrees_text.as_str());
    let mut minutes = None;
    let mut seconds = None;
    if format == "DMS" {
        let (Some(minutes_text), Some(seconds_text)) =
            (captures.name("minutes"), captures.name("seconds"))
        else {
            return error("Missing minutes or seconds in DMS coordinate");
        };
        let minutes_value = js::parse_int(minutes_text.as_str());
        let seconds_value = js::parse_float(seconds_text.as_str());
        if minutes_value >= 60.0 {
            return error("Minutes must be between 0 and 59");
        }
        if seconds_value >= 60.0 {
            return error("Seconds must be between 0 and 59.999...");
        }
        minutes = Some(minutes_value);
        seconds = Some(seconds_value);
    } else if format == "DM" {
        let Some(minutes_text) = captures.name("minutes") else {
            return error("Missing minutes in DM coordinate");
        };
        let minutes_value = js::parse_float(minutes_text.as_str());
        if minutes_value >= 60.0 {
            return error("Minutes must be between 0 and 59.999...");
        }
        minutes = Some(minutes_value);
    }
    let max = if matches!(direction.as_deref(), Some("N" | "S")) {
        MAX_LATITUDE_DEGREES
    } else {
        MAX_LONGITUDE_DEGREES
    };
    if degrees.abs() > max {
        return error("Degrees out of range");
    }
    let decimal = to_decimal_degrees(degrees, minutes, seconds, direction.as_deref())?;
    Ok(Coordinate {
        degrees,
        minutes,
        seconds,
        direction,
        format,
        remainder: js::trim(remainder).to_owned(),
        decimal,
    })
}

pub fn parse_coordinates(input: &str) -> CoordResult<Coordinates> {
    let input = js::trim(input);
    if input.is_empty() {
        return error("Input string cannot be empty");
    }
    if test(&DECIMAL_COORDS_RE, input) {
        let parts: Vec<Option<f64>> = match SPLIT_RE.as_ref() {
            Some(re) => re
                .split(input)
                .map(|part| to_float(part).map(round_gps_decimal))
                .collect(),
            None => Vec::new(),
        };
        let (Some(Some(latitude)), Some(Some(longitude))) = (parts.first(), parts.get(1)) else {
            return error("Failed to parse decimal coordinates");
        };
        return Ok(Coordinates {
            latitude: *latitude,
            longitude: *longitude,
        });
    }
    let first = parse_coordinate(input, true)?;
    if js::blank(&first.remainder) {
        return error("Expected multiple coordinates");
    }
    let second = parse_coordinate(&first.remainder, false)?;
    let mut latitude = None;
    let mut longitude = None;
    for coord in [first, second] {
        let Some(direction) = coord.direction.as_deref() else {
            return error("Direction is required for position parsing");
        };
        let value =
            to_decimal_degrees(coord.degrees, coord.minutes, coord.seconds, Some(direction))?;
        if direction == "S" || direction == "N" {
            if latitude.is_some() {
                return error("Multiple latitude values found");
            }
            latitude = Some(value);
        } else {
            if longitude.is_some() {
                return error("Multiple longitude values found");
            }
            longitude = Some(value);
        }
    }
    match (latitude, longitude) {
        (Some(latitude), Some(longitude)) => Ok(Coordinates {
            latitude,
            longitude,
        }),
        _ => error("Missing latitude or longitude"),
    }
}

struct Axis {
    positive: &'static str,
    negative: &'static str,
    max: f64,
}

const LATITUDE: Axis = Axis {
    positive: "N",
    negative: "S",
    max: MAX_LATITUDE_DEGREES,
};
const LONGITUDE: Axis = Axis {
    positive: "E",
    negative: "W",
    max: MAX_LONGITUDE_DEGREES,
};

struct Processed {
    value: f64,
    reference: &'static str,
    is_invalid: bool,
}

fn is_blank_value(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => true,
        Some(value) => js::blank(&value_to_js_string(value)),
    }
}

fn process_coordinate(value: f64, raw_ref: Option<&Value>, axis: &Axis) -> Processed {
    let ref_text = raw_ref.map_or_else(String::new, |value| match value {
        Value::Null => String::new(),
        other => value_to_js_string(other),
    });
    let ref_char: String = js::trim(&ref_text).to_uppercase().chars().take(1).collect();
    let mut reference: Option<&'static str> = if ref_char == axis.positive {
        Some(axis.positive)
    } else if ref_char == axis.negative {
        Some(axis.negative)
    } else {
        None
    };
    if !is_blank_value(raw_ref) && reference.is_none() {
        reference = Some(if value < 0.0 {
            axis.negative
        } else {
            axis.positive
        });
    }
    if value.abs() > axis.max {
        return Processed {
            value,
            reference: reference.unwrap_or(""),
            is_invalid: true,
        };
    }
    let mut value = value;
    if reference == Some(axis.negative) {
        value = -value.abs();
    }
    let expected = if value < 0.0 {
        axis.negative
    } else {
        axis.positive
    };
    Processed {
        value: round_gps_decimal(value),
        reference: expected,
        is_invalid: false,
    }
}

fn parse_single(value: Option<&Value>) -> CoordResult<Option<f64>> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(number)) => Ok(number.as_f64()),
        Some(other) => {
            let text = value_to_js_string(other);
            if js::blank(&text) {
                return Ok(None);
            }
            parse_coordinate(&text, false).map(|coord| Some(coord.decimal))
        }
    }
}

fn parse_pair(value: Option<&Value>) -> CoordResult<Option<Coordinates>> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(other) => {
            let text = value_to_js_string(other);
            if js::blank(&text) {
                return Ok(None);
            }
            parse_coordinates(&text).map(Some)
        }
    }
}

fn distance_km(a: &Coordinates, b: &Coordinates) -> f64 {
    let rad = std::f64::consts::PI / 180.0;
    let sin_d_lat = (((b.latitude - a.latitude) * rad) / 2.0).sin();
    let sin_d_lon = (((b.longitude - a.longitude) * rad) / 2.0).sin();
    let h =
        sin_d_lat.powi(2) + (a.latitude * rad).cos() * (b.latitude * rad).cos() * sin_d_lon.powi(2);
    2.0 * EARTH_RADIUS_KM * h.sqrt().atan2((1.0 - h).sqrt())
}

fn signs_at_geolocation_distance(
    coords: &Coordinates,
    geo: &Coordinates,
    distance: f64,
) -> Option<(f64, f64)> {
    let matches: Vec<((f64, f64), Coordinates)> =
        [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)]
            .into_iter()
            .map(|signs: (f64, f64)| {
                (
                    signs,
                    Coordinates {
                        latitude: signs.0 * coords.latitude,
                        longitude: signs.1 * coords.longitude,
                    },
                )
            })
            .filter(|(_, position)| {
                (distance_km(position, geo) - distance).abs() <= GEOLOCATION_DISTANCE_TOLERANCE_KM
            })
            .collect();
    let (first_signs, first_position) = matches.first()?;
    matches
        .iter()
        .all(|(_, position)| {
            distance_km(position, first_position) <= GEOLOCATION_DISTANCE_TOLERANCE_KM
        })
        .then_some(*first_signs)
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpsResult {
    pub latitude: f64,
    pub longitude: f64,
    pub latitude_ref: &'static str,
    pub longitude_ref: &'static str,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpsLocation {
    pub result: Option<GpsResult>,
    pub invalid: bool,
}

pub fn parse_gps_location(
    tags: &Map<String, Value>,
    ignore_zero_zero_lat_lon: bool,
) -> GpsLocation {
    let invalid = GpsLocation {
        result: None,
        invalid: true,
    };
    let none = GpsLocation {
        result: None,
        invalid: false,
    };
    let mut latitude = parse_single(tags.get("GPSLatitude")).ok().flatten();
    let mut longitude = parse_single(tags.get("GPSLongitude")).ok().flatten();
    if latitude.is_none() || longitude.is_none() {
        let position = parse_pair(tags.get("GPSPosition")).ok().flatten();
        if latitude.is_none() {
            latitude = position.as_ref().map(|position| position.latitude);
        }
        if longitude.is_none() {
            longitude = position.as_ref().map(|position| position.longitude);
        }
    }
    let (Some(latitude), Some(longitude)) = (latitude, longitude) else {
        return none;
    };
    if ignore_zero_zero_lat_lon && latitude == 0.0 && longitude == 0.0 {
        return invalid;
    }
    let geo = parse_pair(tags.get("GeolocationPosition")).ok().flatten();
    let lat = process_coordinate(latitude, tags.get("GPSLatitudeRef"), &LATITUDE);
    let lon = process_coordinate(longitude, tags.get("GPSLongitudeRef"), &LONGITUDE);
    if lat.is_invalid || lon.is_invalid {
        return invalid;
    }
    let distance = tags
        .get("GeolocationDistance")
        .and_then(|value| match value {
            Value::Number(number) => number.as_f64().filter(|value| value.is_finite()),
            Value::Null => None,
            other => to_float(&value_to_js_string(other)),
        });
    let signs = match (&geo, distance) {
        (Some(geo), Some(distance)) => signs_at_geolocation_distance(
            &Coordinates {
                latitude: lat.value,
                longitude: lon.value,
            },
            geo,
            distance,
        ),
        _ => None,
    };
    let flip = |processed: Processed, axis: &Axis| -> Processed {
        let value = -processed.value;
        Processed {
            value,
            reference: if value < 0.0 {
                axis.negative
            } else {
                axis.positive
            },
            is_invalid: false,
        }
    };
    let lat = if signs.is_some_and(|signs| signs.0 == -1.0) {
        flip(lat, &LATITUDE)
    } else {
        lat
    };
    let lon = if signs.is_some_and(|signs| signs.1 == -1.0) {
        flip(lon, &LONGITUDE)
    } else {
        lon
    };
    GpsLocation {
        result: Some(GpsResult {
            latitude: lat.value,
            longitude: lon.value,
            latitude_ref: lat.reference,
            longitude_ref: lon.reference,
        }),
        invalid: false,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn tags(value: Value) -> Map<String, Value> {
        match value {
            Value::Object(map) => map,
            _ => Map::new(),
        }
    }

    #[test]
    fn parses_numeric_gps() {
        let result = parse_gps_location(
            &tags(json!({"GPSLatitude": 36.02, "GPSLongitude": -78.91})),
            true,
        );
        let gps = result.result.unwrap_or_else(|| panic!("gps"));
        assert_eq!(
            (gps.latitude, gps.longitude, gps.longitude_ref),
            (36.02, -78.91, "W")
        );
    }

    #[test]
    fn applies_refs_and_zero() {
        let result = parse_gps_location(
            &tags(json!({"GPSLatitude": 36.02, "GPSLatitudeRef": "South", "GPSLongitude": 78.91})),
            true,
        );
        assert_eq!(result.result.map(|gps| gps.latitude), Some(-36.02));
        let result = parse_gps_location(&tags(json!({"GPSLatitude": 0, "GPSLongitude": 0})), true);
        assert!(result.invalid);
    }

    #[test]
    fn parses_dms_positions() {
        let coords = parse_coordinates("40 deg 26' 46.30\" N, 79 deg 58' 56.00\" W")
            .unwrap_or_else(|_| panic!("coords"));
        assert_eq!(coords.latitude, 40.446194);
        assert_eq!(coords.longitude, -79.982222);
        let coords = parse_coordinates("35.9940 -78.8987").unwrap_or_else(|_| panic!("coords"));
        assert_eq!(coords.longitude, -78.8987);
    }
}
