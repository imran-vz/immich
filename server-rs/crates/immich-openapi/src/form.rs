use std::collections::BTreeMap;

use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::issue::ValidationIssue;
use crate::zod::Node;

const MAX_ARRAY_INDEX: usize = 100_000;

#[derive(Debug, Clone)]
enum Key {
    Name(String),
    Index(usize),
}

impl Key {
    fn text(&self) -> String {
        match self {
            Self::Name(name) => name.clone(),
            Self::Index(index) => index.to_string(),
        }
    }
}

#[derive(Debug, Clone)]
struct Step {
    key: Key,
    append: bool,
    last: bool,
    next_array: bool,
}

#[derive(Debug, Clone)]
enum Entry {
    Text(String),
    List(BTreeMap<usize, Entry>, usize),
    Record(Vec<(String, Entry)>),
}

fn literal(key: &str) -> Vec<Step> {
    vec![Step {
        key: Key::Name(key.to_owned()),
        append: false,
        last: true,
        next_array: false,
    }]
}

fn parse_path(key: &str) -> Vec<Step> {
    let first_len = key.find('[').unwrap_or(key.len());
    if first_len == 0 {
        return literal(key);
    }
    let bytes = key.as_bytes();
    let mut steps = vec![Step {
        key: Key::Name(key[..first_len].to_owned()),
        append: false,
        last: false,
        next_array: false,
    }];
    let mut pos = first_len;
    while pos < key.len() {
        if bytes.get(pos) == Some(&b'[') && bytes.get(pos + 1) == Some(&b']') {
            pos += 2;
            if let Some(tail) = steps.last_mut() {
                tail.append = true;
            }
            if pos != key.len() {
                return literal(key);
            }
            continue;
        }
        let rest = &key[pos..];
        let Some(close) = rest
            .find(']')
            .filter(|close| *close > 1 && rest.starts_with('['))
        else {
            return literal(key);
        };
        let inner = &rest[1..close];
        pos += close + 1;
        if inner.bytes().all(|byte| byte.is_ascii_digit()) {
            let Some(index) = inner
                .parse::<usize>()
                .ok()
                .filter(|index| *index <= MAX_ARRAY_INDEX)
            else {
                return literal(key);
            };
            if let Some(tail) = steps.last_mut() {
                tail.next_array = true;
            }
            steps.push(Step {
                key: Key::Index(index),
                append: false,
                last: false,
                next_array: false,
            });
        } else {
            if let Some(tail) = steps.last_mut() {
                tail.next_array = false;
            }
            steps.push(Step {
                key: Key::Name(inner.to_owned()),
                append: false,
                last: false,
                next_array: false,
            });
        }
    }
    if let Some(tail) = steps.last_mut() {
        tail.last = true;
    }
    steps
}

fn array_index(text: &str) -> Option<usize> {
    let canonical = text == "0" || (!text.starts_with('0') && !text.is_empty());
    if canonical && text.bytes().all(|byte| byte.is_ascii_digit()) {
        text.parse::<u32>()
            .ok()
            .filter(|index| *index < u32::MAX)
            .and_then(|index| usize::try_from(index).ok())
    } else {
        None
    }
}

fn list_index(key: &Key) -> Option<usize> {
    match key {
        Key::Index(index) => Some(*index),
        Key::Name(name) => array_index(name),
    }
}

fn get<'a>(context: &'a mut Entry, key: &Key) -> Option<&'a mut Entry> {
    match context {
        Entry::Text(_) => None,
        Entry::List(items, _) => list_index(key).and_then(|index| items.get_mut(&index)),
        Entry::Record(entries) => {
            let text = key.text();
            entries
                .iter_mut()
                .find(|(name, _)| *name == text)
                .map(|(_, value)| value)
        }
    }
}

fn put(context: &mut Entry, key: &Key, value: Entry) {
    match context {
        Entry::Text(_) => {}
        Entry::List(items, len) => {
            if let Some(index) = list_index(key) {
                items.insert(index, value);
                *len = (*len).max(index + 1);
            }
        }
        Entry::Record(entries) => {
            let text = key.text();
            match entries.iter_mut().find(|(name, _)| *name == text) {
                Some(slot) => slot.1 = value,
                None => entries.push((text, value)),
            }
        }
    }
}

fn set_last(context: &mut Entry, key: &Key, append: bool, value: &str) {
    let text = Entry::Text(value.to_owned());
    match get(context, key) {
        None if append => put(context, key, Entry::List(BTreeMap::from([(0, text)]), 1)),
        None => put(context, key, text),
        Some(Entry::List(items, len)) => {
            items.insert(*len, text);
            *len += 1;
        }
        Some(record @ Entry::Record(_)) => {
            set_last(record, &Key::Name(String::new()), false, value)
        }
        Some(Entry::Text(existing)) => {
            let first = Entry::Text(std::mem::take(existing));
            put(
                context,
                key,
                Entry::List(BTreeMap::from([(0, first), (1, text)]), 2),
            );
        }
    }
}

fn descend<'a>(context: &'a mut Entry, step: &Step) -> Option<&'a mut Entry> {
    let replacement = match get(context, &step.key) {
        None if step.next_array => Some(Entry::List(BTreeMap::new(), 0)),
        None => Some(Entry::Record(Vec::new())),
        Some(Entry::Record(_)) => None,
        Some(Entry::List(_, _)) if step.next_array => None,
        Some(Entry::List(items, _)) => Some(Entry::Record(
            std::mem::take(items)
                .into_iter()
                .map(|(index, item)| (index.to_string(), item))
                .collect(),
        )),
        Some(Entry::Text(existing)) => Some(Entry::Record(vec![(
            String::new(),
            Entry::Text(std::mem::take(existing)),
        )])),
    };
    if let Some(replacement) = replacement {
        put(context, &step.key, replacement);
    }
    get(context, &step.key)
}

fn append(root: &mut Entry, key: &str, value: &str) {
    let steps = parse_path(key);
    let mut context = root;
    for step in &steps {
        if step.last {
            set_last(context, &step.key, step.append, value);
            return;
        }
        match descend(context, step) {
            Some(next) => context = next,
            None => return,
        }
    }
}

fn to_value(entry: Entry) -> Value {
    match entry {
        Entry::Text(text) => Value::String(text),
        Entry::List(mut items, len) => (0..len)
            .map(|index| items.remove(&index).map_or(Value::Null, to_value))
            .collect(),
        Entry::Record(entries) => {
            let (mut indexed, named): (Vec<_>, Vec<_>) = entries
                .into_iter()
                .partition(|(name, _)| array_index(name).is_some());
            indexed.sort_by_key(|(name, _)| array_index(name));
            let mut map = Map::new();
            for (name, value) in indexed.into_iter().chain(named) {
                map.insert(name, to_value(value));
            }
            Value::Object(map)
        }
    }
}

pub fn multipart_fields(fields: &[(String, String)]) -> Value {
    let mut root = Entry::Record(Vec::new());
    for (key, value) in fields {
        append(&mut root, key, value);
    }
    to_value(root)
}

pub fn parse_multipart<T: DeserializeOwned>(
    node: Node,
    fields: &[(String, String)],
) -> Result<T, Vec<ValidationIssue>> {
    crate::zod::parse(node, &multipart_fields(fields))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::multipart_fields;

    fn fields(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect()
    }

    #[test]
    fn repeated_keys_become_arrays() {
        let value = multipart_fields(&fields(&[("a", "1"), ("a", "2"), ("a", "3"), ("b", "x")]));
        assert_eq!(value, json!({"a": ["1", "2", "3"], "b": "x"}));
    }

    #[test]
    fn bracket_paths_nest_like_append_field() {
        let value = multipart_fields(&fields(&[
            ("list[]", "a"),
            ("obj[x]", "1"),
            ("obj[y][0]", "2"),
            ("arr[2]", "z"),
            ("[bad]", "v"),
            ("c[d", "w"),
        ]));
        assert_eq!(
            value,
            json!({
                "list": ["a"],
                "obj": {"x": "1", "y": ["2"]},
                "arr": [null, null, "z"],
                "[bad]": "v",
                "c[d": "w"
            })
        );
    }

    #[test]
    fn integer_keys_sort_first_like_js_objects() {
        let value = multipart_fields(&fields(&[("z", "1"), ("5", "2"), ("1", "3")]));
        let keys: Vec<&String> = value
            .as_object()
            .map(|map| map.keys().collect())
            .unwrap_or_default();
        assert_eq!(keys, ["1", "5", "z"]);
    }

    #[test]
    fn scalar_then_object_keeps_empty_key() {
        let value = multipart_fields(&fields(&[("a", "1"), ("a[b]", "2"), ("a", "3")]));
        assert_eq!(value, json!({"a": {"": ["1", "3"], "b": "2"}}));
    }
}
