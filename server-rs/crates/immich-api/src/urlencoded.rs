use serde_json::{Map, Value};

pub const PARAMETER_LIMIT: usize = 1000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TooManyParameters;

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn percent_byte(bytes: &[u8], at: usize) -> Option<u8> {
    let high = hex(*bytes.get(at + 1)?)?;
    let low = hex(*bytes.get(at + 2)?)?;
    Some(high << 4 | low)
}

fn decode_component(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'%' {
            out.push(percent_byte(bytes, at)?);
            at += 3;
        } else {
            out.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn unescape_latin1(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'%'
            && let Some(byte) = percent_byte(bytes, at)
        {
            out.push(char::from(byte));
            at += 3;
            continue;
        }
        let Some(ch) = text.get(at..).and_then(|rest| rest.chars().next()) else {
            break;
        };
        out.push(ch);
        at += ch.len_utf8();
    }
    out
}

fn decode(text: &str, latin1: bool) -> String {
    let spaced = text.replace('+', " ");
    if !text.contains('%') {
        return spaced;
    }
    if latin1 {
        return unescape_latin1(&spaced);
    }
    decode_component(&spaced).unwrap_or(spaced)
}

fn array_index(key: &str) -> Option<u32> {
    let canonical = key == "0" || (!key.is_empty() && !key.starts_with('0'));
    if !canonical || !key.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    key.parse::<u32>().ok().filter(|index| *index < u32::MAX)
}

fn js_key_order(entries: Vec<(String, Value)>) -> Map<String, Value> {
    let (mut indexed, named): (Vec<_>, Vec<_>) = entries
        .into_iter()
        .partition(|(key, _)| array_index(key).is_some());
    indexed.sort_by_key(|(key, _)| array_index(key));
    indexed.into_iter().chain(named).collect()
}

fn combine(existing: Value, next: Value) -> Value {
    let mut items = match existing {
        Value::Array(items) => items,
        other => vec![other],
    };
    match next {
        Value::Array(more) => items.extend(more),
        other => items.push(other),
    }
    Value::Array(items)
}

fn insert(entries: &mut Vec<(String, Value)>, key: String, value: Value) {
    match entries.iter_mut().find(|(name, _)| *name == key) {
        Some(slot) => {
            let existing = std::mem::take(&mut slot.1);
            slot.1 = combine(existing, value);
        }
        None => entries.push((key, value)),
    }
}

fn place(key: &str, value: Value, array_limit: usize) -> Vec<(String, Value)> {
    if key == "[]" {
        let items = match value {
            Value::Array(items) => items,
            other => vec![other],
        };
        return items
            .into_iter()
            .enumerate()
            .map(|(index, item)| (index.to_string(), item))
            .collect();
    }
    let bracketed = key.len() >= 2 && key.starts_with('[') && key.ends_with(']');
    let clean = if bracketed {
        &key[1..key.len() - 1]
    } else {
        key
    };
    if bracketed
        && let Some(index) = array_index(clean)
        && usize::try_from(index).is_ok_and(|index| index < array_limit)
    {
        return vec![(index.to_string(), value)];
    }
    if clean == "__proto__" {
        return Vec::new();
    }
    vec![(clean.to_owned(), value)]
}

pub fn parse(body: &str, latin1: bool) -> Result<Value, TooManyParameters> {
    if body.is_empty() {
        return Ok(Value::Object(Map::new()));
    }
    let count = body.matches('&').count() + 1;
    if count > PARAMETER_LIMIT {
        return Err(TooManyParameters);
    }
    let clean = body
        .replace("%5B", "[")
        .replace("%5b", "[")
        .replace("%5D", "]")
        .replace("%5d", "]");
    let mut values: Vec<(String, Value)> = Vec::new();
    for part in clean.split('&') {
        let position = match part.find("]=") {
            Some(index) => Some(index + 1),
            None => part.find('='),
        };
        let (key, value) = match position {
            None => (decode(part, latin1), String::new()),
            Some(index) => (
                decode(&part[..index], latin1),
                decode(&part[index + 1..], latin1),
            ),
        };
        insert(&mut values, key, Value::String(value));
    }
    let mut merged: Vec<(String, Value)> = Vec::new();
    for (key, value) in js_key_order(values) {
        if key.is_empty() {
            continue;
        }
        for (name, item) in place(&key, value, count) {
            insert(&mut merged, name, item);
        }
    }
    Ok(Value::Object(js_key_order(merged)))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{TooManyParameters, parse};

    #[test]
    fn parses_like_body_parser_simple_mode() {
        assert_eq!(
            parse("a=1&b=x+y&a=2&c&d=%E2%9C%93&e=%E2", false),
            Ok(json!({"a": ["1", "2"], "b": "x y", "c": "", "d": "\u{2713}", "e": "%E2"}))
        );
        assert_eq!(
            parse("x[y]=1&[z]=2&[0]=3&[]=4&%5Bw%5D=5", false),
            Ok(json!({"0": ["3", "4"], "x[y]": "1", "z": "2", "w": "5"}))
        );
        assert_eq!(parse("", false), Ok(json!({})));
        assert_eq!(parse("=1&__proto__=2", false), Ok(json!({})));
        assert_eq!(parse("t=%E9", true), Ok(json!({"t": "\u{e9}"})));
        assert_eq!(parse(&"a=1&".repeat(1000), false), Err(TooManyParameters));
    }
}
