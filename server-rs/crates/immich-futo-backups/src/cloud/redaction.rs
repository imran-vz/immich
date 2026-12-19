use hmac::{KeyInit, Mac};
use serde_json::{Map, Value};

use crate::js;

const PATH_FIELDS: &[&str] = &[
    "item",
    "current_files",
    "path",
    "paths",
    "name",
    "target",
    "excludes",
];
const MAX_EXTENSION_LENGTH: usize = 8;

type HmacSha256 = hmac::Hmac<sha2::Sha256>;

fn is_absolute(text: &str) -> bool {
    let bytes = text.as_bytes();
    text.starts_with('/')
        || (bytes.len() >= 3
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b':'
            && bytes[2] == b'\\')
}

fn extname(path: &str) -> String {
    let base = path.rsplit('/').next().unwrap_or(path);
    if base == "." || base == ".." {
        return String::new();
    }
    match base.rfind('.') {
        Some(0) | None => String::new(),
        Some(index) => base[index..].to_owned(),
    }
}

pub struct PathRedactor {
    key: Vec<u8>,
}

impl PathRedactor {
    pub fn new(key: Vec<u8>) -> Self {
        Self { key }
    }

    pub fn random() -> Self {
        Self::new(rand::random::<[u8; 32]>().to_vec())
    }

    fn placeholder(&self, path: &str) -> String {
        let digest = match HmacSha256::new_from_slice(&self.key) {
            Ok(mut mac) => {
                mac.update(path.as_bytes());
                hex::encode(mac.finalize().into_bytes())
            }
            Err(_) => String::new(),
        };
        let digest: String = digest.chars().take(12).collect();
        let trimmed = path.trim_end_matches(['"', '\'', '/', '\\']);
        let extension = extname(trimmed);
        let extension = if extension.chars().count() <= MAX_EXTENSION_LENGTH {
            extension
        } else {
            String::new()
        };
        format!("<path:{digest}{extension}>")
    }

    pub fn redact_text(&self, text: &str) -> String {
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        let mut output = String::with_capacity(text.len());
        let mut index = 0;
        while index < chars.len() {
            let (offset, character) = chars[index];
            let preceded = index == 0 || {
                let previous = chars[index - 1].1;
                previous.is_whitespace() || matches!(previous, '"' | '\'' | '(' | '=' | '[')
            };
            let starts_path = character == '/'
                || (character.is_ascii_alphabetic()
                    && chars.get(index + 1).is_some_and(|(_, next)| *next == ':')
                    && chars.get(index + 2).is_some_and(|(_, next)| *next == '\\'));
            if preceded && starts_path {
                let rest = &text[offset..];
                let end = rest.rfind(": ").unwrap_or(rest.len());
                let matched = &rest[..end];
                output.push_str(&self.placeholder(matched));
                let end_offset = offset + end;
                while index < chars.len() && chars[index].0 < end_offset {
                    index += 1;
                }
                continue;
            }
            output.push(character);
            index += 1;
        }
        output
    }

    pub fn redact_value(&self, value: &Value, is_path: bool) -> Value {
        match value {
            Value::String(text) => {
                if is_path || is_absolute(text) {
                    Value::String(self.placeholder(text))
                } else {
                    Value::String(self.redact_text(text))
                }
            }
            Value::Array(items) => Value::Array(
                items
                    .iter()
                    .map(|item| self.redact_value(item, is_path))
                    .collect(),
            ),
            Value::Object(object) => {
                let mut output = Map::new();
                for (field, item) in object {
                    output.insert(
                        field.clone(),
                        self.redact_value(item, PATH_FIELDS.contains(&field.as_str())),
                    );
                }
                Value::Object(output)
            }
            other => other.clone(),
        }
    }

    pub fn redact(&self, line: &str) -> String {
        if line.starts_with('{') || line.starts_with('[') {
            match serde_json::from_str::<Value>(line) {
                Ok(value) => js::stringify(&self.redact_value(&value, false)),
                Err(_) => self.redact_text(line),
            }
        } else {
            self.redact_text(line)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn redactor() -> PathRedactor {
        PathRedactor::new(vec![1u8; 32])
    }

    #[test]
    fn redacts_embedded_paths_up_to_the_last_colon_space() {
        let redactor = redactor();
        let output = redactor.redact_text("open /data/photos/a.jpg: permission denied");
        assert!(output.starts_with("open <path:"));
        assert!(output.ends_with(".jpg>: permission denied"));
        let output = redactor.redact_text("nothing here");
        assert_eq!(output, "nothing here");
        let output = redactor.redact_text("x=/a/b");
        assert!(output.starts_with("x=<path:"));
        assert!(!redactor.redact_text("a/b").contains("<path:"));
    }

    #[test]
    fn redacts_json_fields() {
        let redactor = redactor();
        let output = redactor.redact(r#"{"message_type":"status","current_files":["relative.txt"],"item":"x","count":1,"error":{"message":"lstat /a/b: no such file"}}"#);
        let value: Value = serde_json::from_str(&output).unwrap_or_default();
        assert!(
            value["current_files"][0]
                .as_str()
                .is_some_and(|text| text.starts_with("<path:") && text.ends_with(".txt>"))
        );
        assert!(
            value["item"]
                .as_str()
                .is_some_and(|text| text.starts_with("<path:"))
        );
        assert_eq!(value["count"], 1);
        assert_eq!(value["message_type"], "status");
        assert!(value["error"]["message"].as_str().is_some_and(|text| {
            text.starts_with("lstat <path:") && text.ends_with(": no such file")
        }));
    }

    #[test]
    fn computes_extensions_like_node() {
        assert_eq!(extname("/a/b.tar.gz"), ".gz");
        assert_eq!(extname("/a/.hidden"), "");
        assert_eq!(extname("/a/b"), "");
        assert_eq!(extname("/a/b."), ".");
    }
}
