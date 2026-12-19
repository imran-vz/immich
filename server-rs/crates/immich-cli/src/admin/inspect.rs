use std::sync::LazyLock;

use immich_openapi::JsDate;
use immich_openapi::js::number_to_string;
use regex::Regex;

const DEPTH: usize = 2;
const BREAK_LENGTH: usize = 80;
const COMPACT: usize = 3;
const MIN_LINE_WIDTH: usize = 16;
const MAX_ARRAY_LENGTH: usize = 100;

static IDENTIFIER: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new("^[a-zA-Z_][a-zA-Z_0-9]*$").ok());

#[derive(Debug, Clone, PartialEq)]
pub enum JsValue {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Date(Option<JsDate>),
    Array(Vec<JsValue>),
    Object(Vec<(String, JsValue)>),
}

impl JsValue {
    pub fn string(value: impl Into<String>) -> Self {
        Self::String(value.into())
    }

    pub fn optional_string(value: Option<impl Into<String>>) -> Self {
        value.map_or(Self::Null, |value| Self::String(value.into()))
    }

    pub fn from_json(value: &serde_json::Value) -> Self {
        match value {
            serde_json::Value::Null => Self::Null,
            serde_json::Value::Bool(value) => Self::Bool(*value),
            serde_json::Value::Number(value) => Self::Number(value.as_f64().unwrap_or(f64::NAN)),
            serde_json::Value::String(value) => Self::String(value.clone()),
            serde_json::Value::Array(items) => {
                Self::Array(items.iter().map(Self::from_json).collect())
            }
            serde_json::Value::Object(map) => Self::Object(
                map.iter()
                    .map(|(key, value)| (key.clone(), Self::from_json(value)))
                    .collect(),
            ),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Style {
    String,
    Number,
    Boolean,
    Null,
    Date,
    Special,
}

impl Style {
    const fn codes(self) -> (u8, u8) {
        match self {
            Style::String => (32, 39),
            Style::Number | Style::Boolean => (33, 39),
            Style::Null => (1, 22),
            Style::Date => (35, 39),
            Style::Special => (36, 39),
        }
    }
}

struct Ctx {
    colors: bool,
    indentation: usize,
    current_depth: usize,
}

impl Ctx {
    fn stylize(&self, text: &str, style: Style) -> String {
        if !self.colors {
            return text.to_owned();
        }
        let (open, close) = style.codes();
        format!("\x1b[{open}m{text}\x1b[{close}m")
    }
}

pub fn inspect(value: &JsValue, colors: bool) -> String {
    let mut ctx = Ctx {
        colors,
        indentation: 0,
        current_depth: 0,
    };
    format_value(&mut ctx, value, 0)
}

fn format_value(ctx: &mut Ctx, value: &JsValue, recurse_times: usize) -> String {
    match value {
        JsValue::Null => ctx.stylize("null", Style::Null),
        JsValue::Bool(value) => ctx.stylize(if *value { "true" } else { "false" }, Style::Boolean),
        JsValue::Number(value) => ctx.stylize(&format_number(*value), Style::Number),
        JsValue::String(value) => format_string(ctx, value),
        JsValue::Date(Some(date)) => ctx.stylize(&date.to_iso_string(), Style::Date),
        JsValue::Date(None) => ctx.stylize("Invalid Date", Style::Date),
        JsValue::Array(items) => format_array(ctx, items, recurse_times),
        JsValue::Object(entries) => format_object(ctx, entries, recurse_times),
    }
}

fn format_number(value: f64) -> String {
    if value == 0.0 && value.is_sign_negative() {
        return "-0".to_owned();
    }
    number_to_string(value)
}

fn format_string(ctx: &Ctx, value: &str) -> String {
    let length = value.encode_utf16().count();
    if length > MIN_LINE_WIDTH && length + ctx.indentation + 4 > BREAK_LENGTH {
        let separator = format!(" +\n{}", " ".repeat(ctx.indentation + 2));
        return value
            .split_inclusive('\n')
            .map(|line| ctx.stylize(&str_escape(line), Style::String))
            .collect::<Vec<_>>()
            .join(&separator);
    }
    ctx.stylize(&str_escape(value), Style::String)
}

pub fn str_escape(value: &str) -> String {
    let (quote, escape_quote) = if value.contains('\'') {
        if !value.contains('"') {
            ('"', false)
        } else if !value.contains('`') && !value.contains("${") {
            ('`', false)
        } else {
            ('\'', true)
        }
    } else {
        ('\'', true)
    };
    let mut out = String::with_capacity(value.len() + 2);
    out.push(quote);
    for c in value.chars() {
        match c {
            '\'' if escape_quote => out.push_str("\\'"),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\u{c}' => out.push_str("\\f"),
            '\r' => out.push_str("\\r"),
            c if (c as u32) < 0x20 || (0x7f..=0x9f).contains(&(c as u32)) => {
                out.push_str(&format!("\\x{:02X}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

fn format_key(ctx: &Ctx, key: &str) -> String {
    match IDENTIFIER.as_ref() {
        Some(identifier) if identifier.is_match(key) => key.to_owned(),
        _ => ctx.stylize(&str_escape(key), Style::String),
    }
}

fn format_array(ctx: &mut Ctx, items: &[JsValue], recurse_times: usize) -> String {
    if items.is_empty() {
        return "[]".to_owned();
    }
    if recurse_times > DEPTH {
        return ctx.stylize("[Array]", Style::Special);
    }
    let recurse_times = recurse_times + 1;
    ctx.current_depth = recurse_times;
    let mut output = Vec::with_capacity(items.len().min(MAX_ARRAY_LENGTH) + 1);
    for item in items.iter().take(MAX_ARRAY_LENGTH) {
        ctx.indentation += 2;
        output.push(format_value(ctx, item, recurse_times));
        ctx.indentation -= 2;
    }
    if items.len() > MAX_ARRAY_LENGTH {
        let remaining = items.len() - MAX_ARRAY_LENGTH;
        let plural = if remaining > 1 { "s" } else { "" };
        output.push(format!("... {remaining} more item{plural}"));
    }
    reduce_to_single_string(ctx, &output, ("[", "]"), recurse_times)
}

fn format_object(ctx: &mut Ctx, entries: &[(String, JsValue)], recurse_times: usize) -> String {
    if entries.is_empty() {
        return "{}".to_owned();
    }
    if recurse_times > DEPTH {
        return ctx.stylize("[Object]", Style::Special);
    }
    let recurse_times = recurse_times + 1;
    ctx.current_depth = recurse_times;
    let mut output = Vec::with_capacity(entries.len());
    for (key, value) in entries {
        ctx.indentation += 2;
        let formatted = format_value(ctx, value, recurse_times);
        ctx.indentation -= 2;
        output.push(format!("{}: {formatted}", format_key(ctx, key)));
    }
    reduce_to_single_string(ctx, &output, ("{", "}"), recurse_times)
}

fn visible_length(ctx: &Ctx, text: &str) -> usize {
    if ctx.colors {
        strip_ansi(text).encode_utf16().count()
    } else {
        text.encode_utf16().count()
    }
}

fn strip_ansi(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' && chars.peek() == Some(&'[') {
            chars.next();
            for next in chars.by_ref() {
                if next.is_ascii_alphabetic() {
                    break;
                }
            }
            continue;
        }
        out.push(c);
    }
    out
}

fn is_below_break_length(ctx: &Ctx, output: &[String], start: usize) -> bool {
    let mut total = output.len() + start;
    if total + output.len() > BREAK_LENGTH {
        return false;
    }
    for entry in output {
        total += visible_length(ctx, entry);
        if total > BREAK_LENGTH {
            return false;
        }
    }
    true
}

fn reduce_to_single_string(
    ctx: &Ctx,
    output: &[String],
    braces: (&str, &str),
    recurse_times: usize,
) -> String {
    if ctx.current_depth.saturating_sub(recurse_times) < COMPACT {
        let start = output.len() + ctx.indentation + braces.0.len() + 10;
        if is_below_break_length(ctx, output, start) {
            let joined = output.join(", ");
            if !joined.contains('\n') {
                return format!("{} {joined} {}", braces.0, braces.1);
            }
        }
    }
    let indentation = format!("\n{}", " ".repeat(ctx.indentation));
    format!(
        "{}{indentation}  {}{indentation}{}",
        braces.0,
        output.join(&format!(",{indentation}  ")),
        braces.1
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn object(entries: Vec<(&str, JsValue)>) -> JsValue {
        JsValue::Object(
            entries
                .into_iter()
                .map(|(key, value)| (key.to_owned(), value))
                .collect(),
        )
    }

    #[test]
    fn escapes_strings_like_node() {
        assert_eq!(str_escape("it's"), "\"it's\"");
        assert_eq!(str_escape("say \"hi\""), "'say \"hi\"'");
        assert_eq!(str_escape("both ' and \""), "`both ' and \"`");
        assert_eq!(str_escape("all ' \" ` x"), "'all \\' \" ` x'");
        assert_eq!(
            str_escape("tab\there\u{1}\u{7f}\u{85}\\ é"),
            "'tab\\there\\x01\\x7F\\x85\\\\ é'"
        );
    }

    #[test]
    fn breaks_objects_like_node() {
        let short = JsValue::Array(vec![object(vec![
            ("a", JsValue::Number(1.0)),
            ("b", JsValue::string("x".repeat(51))),
        ])]);
        assert_eq!(
            inspect(&short, false),
            format!("[ {{ a: 1, b: '{}' }} ]", "x".repeat(51))
        );
        let long = JsValue::Array(vec![object(vec![
            ("a", JsValue::Number(1.0)),
            ("b", JsValue::string("x".repeat(60))),
        ])]);
        assert_eq!(
            inspect(&long, false),
            format!("[\n  {{\n    a: 1,\n    b: '{}'\n  }}\n]", "x".repeat(60))
        );
        assert_eq!(inspect(&JsValue::Array(vec![]), false), "[]");
    }

    #[test]
    fn formats_primitives_like_node() {
        let value = JsValue::Array(vec![object(vec![
            (
                "f",
                JsValue::string(
                    "line1\nline2 which is quite long and keeps going on and on and on and on and",
                ),
            ),
            ("n", JsValue::Number(-0.0)),
            ("big", JsValue::Number(1e21)),
            (
                "dt",
                JsValue::Date(JsDate::parse("2025-01-02T03:04:05.678Z")),
            ),
            ("bad", JsValue::Date(None)),
            ("nil", JsValue::Null),
        ])]);
        assert_eq!(
            inspect(&value, false),
            "[\n  {\n    f: 'line1\\n' +\n      'line2 which is quite long and keeps going on and on and on and on and',\n    n: -0,\n    big: 1e+21,\n    dt: 2025-01-02T03:04:05.678Z,\n    bad: Invalid Date,\n    nil: null\n  }\n]"
        );
    }

    #[test]
    fn limits_depth() {
        let value = JsValue::Array(vec![object(vec![(
            "l",
            object(vec![
                ("k", JsValue::string("v")),
                ("inner", object(vec![("deep", JsValue::Number(1.0))])),
            ]),
        )])]);
        assert_eq!(
            inspect(&value, false),
            "[ { l: { k: 'v', inner: [Object] } } ]"
        );
    }

    #[test]
    fn truncates_long_arrays() {
        let items = (0..102)
            .map(|index| {
                object(vec![(
                    "name",
                    JsValue::string(format!("user {index} {}", "x".repeat(70))),
                )])
            })
            .collect();
        let text = inspect(&JsValue::Array(items), false);
        assert!(text.ends_with(",\n  ... 2 more items\n]"));
    }
}
