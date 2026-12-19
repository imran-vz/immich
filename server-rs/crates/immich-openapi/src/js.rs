use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, Datelike, SubsecRound, Utc};
use indexmap::IndexMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct JsDate(pub DateTime<Utc>);

impl JsDate {
    pub fn now() -> Self {
        Self(Utc::now().trunc_subsecs(3))
    }

    pub fn from_utc(value: DateTime<Utc>) -> Self {
        Self(value.trunc_subsecs(3))
    }

    pub fn parse(input: &str) -> Option<Self> {
        DateTime::parse_from_rfc3339(input)
            .ok()
            .map(|value| Self::from_utc(value.with_timezone(&Utc)))
    }

    pub fn to_iso_string(&self) -> String {
        let year = self.0.year();
        let rest = self.0.format("-%m-%dT%H:%M:%S%.3fZ");
        if (0..=9999).contains(&year) {
            format!("{year:04}{rest}")
        } else if year < 0 {
            format!("-{:06}{rest}", -i64::from(year))
        } else {
            format!("+{year:06}{rest}")
        }
    }

    pub fn timestamp_millis(&self) -> i64 {
        self.0.timestamp_millis()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RawOrJsDate {
    Date(JsDate),
    Raw(String),
}

impl RawOrJsDate {
    pub fn as_text(&self) -> String {
        match self {
            Self::Date(date) => date.to_iso_string(),
            Self::Raw(text) => text.clone(),
        }
    }

    pub fn to_js_date(&self) -> Option<JsDate> {
        match self {
            Self::Date(date) => Some(*date),
            Self::Raw(text) => JsDate::parse(text),
        }
    }
}

impl From<JsDate> for RawOrJsDate {
    fn from(value: JsDate) -> Self {
        Self::Date(value)
    }
}

impl From<DateTime<Utc>> for RawOrJsDate {
    fn from(value: DateTime<Utc>) -> Self {
        Self::Date(JsDate::from_utc(value))
    }
}

impl From<String> for RawOrJsDate {
    fn from(value: String) -> Self {
        Self::Raw(value)
    }
}

impl Serialize for RawOrJsDate {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Date(date) => date.serialize(serializer),
            Self::Raw(text) => serializer.serialize_str(text),
        }
    }
}

impl<'de> Deserialize<'de> for RawOrJsDate {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Ok(match JsDate::parse(&text) {
            Some(date) if date.to_iso_string() == text => Self::Date(date),
            _ => Self::Raw(text),
        })
    }
}

impl From<DateTime<Utc>> for JsDate {
    fn from(value: DateTime<Utc>) -> Self {
        Self::from_utc(value)
    }
}

impl From<JsDate> for DateTime<Utc> {
    fn from(value: JsDate) -> Self {
        value.0
    }
}

impl fmt::Display for JsDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_iso_string())
    }
}

impl FromStr for JsDate {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s).ok_or_else(|| format!("invalid RFC 3339 date-time: {s}"))
    }
}

impl Serialize for JsDate {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_iso_string())
    }
}

impl<'de> Deserialize<'de> for JsDate {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        text.parse().map_err(serde::de::Error::custom)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct BinaryField;

impl Serialize for BinaryField {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_none()
    }
}

impl<'de> Deserialize<'de> for BinaryField {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        serde::de::IgnoredAny::deserialize(deserializer)?;
        Ok(Self)
    }
}

const MAX_EXACT_INTEGER_TEXT: f64 = 1e21;

pub fn number_to_string(value: f64) -> String {
    if value.is_nan() {
        return "NaN".to_owned();
    }
    if value.is_infinite() {
        return if value > 0.0 { "Infinity" } else { "-Infinity" }.to_owned();
    }
    if value == 0.0 {
        return "0".to_owned();
    }
    let sign = if value < 0.0 { "-" } else { "" };
    let scientific = format!("{:e}", value.abs());
    let Some((mantissa, exponent)) = scientific.split_once('e') else {
        return format!("{value}");
    };
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let Ok(exponent) = exponent.parse::<i64>() else {
        return format!("{value}");
    };
    let k = i64::try_from(digits.len()).unwrap_or(i64::MAX);
    let n = exponent + 1;
    let body = if k <= n && n <= 21 {
        let zeros = usize::try_from(n - k).unwrap_or(0);
        format!("{digits}{}", "0".repeat(zeros))
    } else if 0 < n && n <= 21 {
        let split = usize::try_from(n).unwrap_or(0);
        format!("{}.{}", &digits[..split], &digits[split..])
    } else if -6 < n && n <= 0 {
        let zeros = usize::try_from(-n).unwrap_or(0);
        format!("0.{}{digits}", "0".repeat(zeros))
    } else {
        let e = n - 1;
        let exp_sign = if e < 0 { '-' } else { '+' };
        let (first, rest) = digits.split_at(1);
        if rest.is_empty() {
            format!("{first}e{exp_sign}{}", e.abs())
        } else {
            format!("{first}.{rest}e{exp_sign}{}", e.abs())
        }
    };
    format!("{sign}{body}")
}

const MAX_SAFE_INTEGER: u128 = 9_007_199_254_740_991;

#[derive(Debug, Clone, Copy, Default)]
pub struct JsFormatter;

impl JsFormatter {
    fn write_integer<W: ?Sized + std::io::Write>(
        writer: &mut W,
        magnitude: u128,
        negative: bool,
        text: impl fmt::Display,
    ) -> std::io::Result<()> {
        if magnitude <= MAX_SAFE_INTEGER {
            return write!(writer, "{text}");
        }
        #[allow(clippy::cast_precision_loss)]
        let value = magnitude as f64;
        let value = if negative { -value } else { value };
        writer.write_all(number_to_string(value).as_bytes())
    }
}

impl serde_json::ser::Formatter for JsFormatter {
    fn write_f64<W: ?Sized + std::io::Write>(
        &mut self,
        writer: &mut W,
        value: f64,
    ) -> std::io::Result<()> {
        writer.write_all(number_to_string(value).as_bytes())
    }

    fn write_f32<W: ?Sized + std::io::Write>(
        &mut self,
        writer: &mut W,
        value: f32,
    ) -> std::io::Result<()> {
        let shortest = value.to_string().parse::<f64>().unwrap_or(f64::from(value));
        writer.write_all(number_to_string(shortest).as_bytes())
    }

    fn write_i64<W: ?Sized + std::io::Write>(
        &mut self,
        writer: &mut W,
        value: i64,
    ) -> std::io::Result<()> {
        Self::write_integer(writer, u128::from(value.unsigned_abs()), value < 0, value)
    }

    fn write_u64<W: ?Sized + std::io::Write>(
        &mut self,
        writer: &mut W,
        value: u64,
    ) -> std::io::Result<()> {
        Self::write_integer(writer, u128::from(value), false, value)
    }

    fn write_i128<W: ?Sized + std::io::Write>(
        &mut self,
        writer: &mut W,
        value: i128,
    ) -> std::io::Result<()> {
        Self::write_integer(writer, value.unsigned_abs(), value < 0, value)
    }

    fn write_u128<W: ?Sized + std::io::Write>(
        &mut self,
        writer: &mut W,
        value: u128,
    ) -> std::io::Result<()> {
        Self::write_integer(writer, value, false, value)
    }
}

pub fn to_json_vec<T: Serialize + ?Sized>(value: &T) -> serde_json::Result<Vec<u8>> {
    let mut out = Vec::with_capacity(128);
    let mut serializer = serde_json::Serializer::with_formatter(&mut out, JsFormatter);
    value.serialize(&mut serializer)?;
    Ok(out)
}

pub fn to_json_string<T: Serialize + ?Sized>(value: &T) -> serde_json::Result<String> {
    to_json_vec(value).map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
}

pub fn serialize_f64<S: Serializer>(value: f64, serializer: S) -> Result<S::Ok, S::Error> {
    if !value.is_finite() {
        return serializer.serialize_none();
    }
    if value.fract() == 0.0 && value.abs() < MAX_EXACT_INTEGER_TEXT {
        if value == 0.0 {
            return serializer.serialize_i64(0);
        }
        #[allow(clippy::cast_possible_truncation)]
        let integer = value as i128;
        if let Ok(small) = i64::try_from(integer) {
            return serializer.serialize_i64(small);
        }
        return serializer.serialize_i128(integer);
    }
    serializer.serialize_f64(value)
}

pub trait JsNumber {
    fn serialize_js<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error>;
}

impl JsNumber for f64 {
    fn serialize_js<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serialize_f64(*self, serializer)
    }
}

impl<T: JsNumber> JsNumber for Option<T> {
    fn serialize_js<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Some(value) => value.serialize_js(serializer),
            None => serializer.serialize_none(),
        }
    }
}

impl<T: JsNumber> JsNumber for Vec<T> {
    fn serialize_js<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.iter().map(JsNumberRef))
    }
}

impl<T: JsNumber> JsNumber for IndexMap<String, T> {
    fn serialize_js<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.iter().map(|(key, value)| (key, JsNumberRef(value))))
    }
}

pub struct JsNumberRef<'a, T>(pub &'a T);

impl<T: JsNumber> Serialize for JsNumberRef<'_, T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.serialize_js(serializer)
    }
}

pub fn number<T: JsNumber, S: Serializer>(value: &T, serializer: S) -> Result<S::Ok, S::Error> {
    value.serialize_js(serializer)
}

pub fn double_option<'de, T, D>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    T: Deserialize<'de>,
    D: Deserializer<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

pub fn type_of(value: Option<&Value>) -> &'static str {
    match value {
        None => "undefined",
        Some(Value::Null | Value::Array(_) | Value::Object(_)) => "object",
        Some(Value::Bool(_)) => "boolean",
        Some(Value::Number(_)) => "number",
        Some(Value::String(_)) => "string",
    }
}

pub fn parsed_type(value: Option<&Value>) -> &'static str {
    match value {
        None => "undefined",
        Some(Value::Null) => "null",
        Some(Value::Array(_)) => "array",
        Some(Value::Object(_)) => "object",
        Some(Value::Bool(_)) => "boolean",
        Some(Value::Number(_)) => "number",
        Some(Value::String(_)) => "string",
    }
}

pub fn is_js_whitespace(c: char) -> bool {
    matches!(
        c,
        '\u{0009}'
            | '\u{000A}'
            | '\u{000B}'
            | '\u{000C}'
            | '\u{000D}'
            | '\u{0020}'
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

fn parse_radix(digits: &str, radix: u32) -> f64 {
    if digits.is_empty() {
        return f64::NAN;
    }
    let mut result = 0.0_f64;
    for c in digits.chars() {
        let Some(digit) = c.to_digit(radix) else {
            return f64::NAN;
        };
        result = result * f64::from(radix) + f64::from(digit);
    }
    result
}

fn is_decimal_literal(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut i = 0;
    let mut int_digits = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
        int_digits += 1;
    }
    let mut frac_digits = 0;
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
            frac_digits += 1;
        }
    }
    if int_digits + frac_digits == 0 {
        return false;
    }
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        i += 1;
        if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
            i += 1;
        }
        let start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i == start {
            return false;
        }
    }
    i == bytes.len()
}

pub fn string_to_number(input: &str) -> f64 {
    let text = input.trim_matches(is_js_whitespace);
    if text.is_empty() {
        return 0.0;
    }
    let lower_prefix = text.get(..2).map(str::to_ascii_lowercase);
    match lower_prefix.as_deref() {
        Some("0x") => return parse_radix(&text[2..], 16),
        Some("0o") => return parse_radix(&text[2..], 8),
        Some("0b") => return parse_radix(&text[2..], 2),
        _ => {}
    }
    let (sign, unsigned) = match text.as_bytes()[0] {
        b'+' => (1.0, &text[1..]),
        b'-' => (-1.0, &text[1..]),
        _ => (1.0, text),
    };
    if unsigned == "Infinity" {
        return sign * f64::INFINITY;
    }
    if !is_decimal_literal(unsigned) {
        return f64::NAN;
    }
    unsigned
        .parse::<f64>()
        .map_or(f64::NAN, |value| sign * value)
}

pub fn value_to_number(value: Option<&Value>) -> f64 {
    match value {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(flag)) => {
            if *flag {
                1.0
            } else {
                0.0
            }
        }
        Some(Value::Number(number)) => number.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(text)) => string_to_number(text),
        Some(Value::Array(items)) => string_to_number(&array_to_string(items)),
        Some(Value::Object(_)) => f64::NAN,
    }
}

fn array_to_string(items: &[Value]) -> String {
    items
        .iter()
        .map(|item| match item {
            Value::Null => String::new(),
            Value::String(text) => text.clone(),
            Value::Bool(flag) => flag.to_string(),
            Value::Number(number) => number.as_f64().map_or_else(String::new, number_to_string),
            Value::Array(inner) => array_to_string(inner),
            Value::Object(_) => "[object Object]".to_owned(),
        })
        .collect::<Vec<_>>()
        .join(",")
}

pub fn number_value(value: f64) -> Value {
    if value.fract() == 0.0 && value.abs() < 9_007_199_254_740_992.0 {
        #[allow(clippy::cast_possible_truncation)]
        let integer = value as i64;
        return Value::from(integer);
    }
    serde_json::Number::from_f64(value).map_or(Value::Null, Value::Number)
}

pub fn trim(text: &str) -> &str {
    text.trim_matches(is_js_whitespace)
}
