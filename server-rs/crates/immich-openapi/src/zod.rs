use std::sync::LazyLock;

use regex::Regex;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::issue::{IssueCode, ValidationIssue};
use crate::js;

pub const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

#[derive(Debug, Clone, Copy)]
pub enum Message {
    Default,
    Fixed(&'static str),
    Typeof(&'static str),
}

impl Message {
    fn render(self, input: Option<&Value>, default: impl FnOnce() -> String) -> String {
        match self {
            Message::Default => default(),
            Message::Fixed(text) => text.to_owned(),
            Message::Typeof(prefix) => format!("{prefix}{}", js::type_of(input)),
        }
    }
}

pub struct Pattern {
    pub source: &'static str,
    pub flags: &'static str,
    pub regex: LazyLock<Option<Regex>>,
}

impl Pattern {
    pub fn is_match(&self, text: &str) -> bool {
        self.regex.as_ref().is_none_or(|regex| regex.is_match(text))
    }

    pub fn compiles(&self) -> bool {
        self.regex.is_some()
    }

    pub fn js_literal(&self) -> String {
        format!("/{}/{}", self.source, self.flags)
    }
}

pub fn js_regex_source(source: &str) -> String {
    let mut out = String::with_capacity(source.len() + 16);
    let mut chars = source.chars().peekable();
    let mut in_class = false;
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                let Some(next) = chars.next() else {
                    out.push('\\');
                    break;
                };
                match (next, in_class) {
                    ('d', true) => out.push_str("0-9"),
                    ('d', false) => out.push_str("[0-9]"),
                    ('w', true) => out.push_str("A-Za-z0-9_"),
                    ('w', false) => out.push_str("[A-Za-z0-9_]"),
                    ('D', false) => out.push_str("[^0-9]"),
                    ('W', false) => out.push_str("[^A-Za-z0-9_]"),
                    (other, _) => {
                        out.push('\\');
                        out.push(other);
                    }
                }
            }
            '[' if !in_class => {
                in_class = true;
                out.push('[');
                if chars.peek() == Some(&'^') {
                    out.push('^');
                    chars.next();
                }
                if chars.peek() == Some(&']') {
                    out.push_str("\\]");
                    chars.next();
                }
            }
            '[' if in_class => out.push_str("\\["),
            ']' if in_class => {
                in_class = false;
                out.push(']');
            }
            other => out.push(other),
        }
    }
    out
}

pub fn compile_js_regex(source: &str) -> Option<Regex> {
    Regex::new(&js_regex_source(source)).ok()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StringFormat {
    None,
    Uuid,
    DateTime,
    Date,
    Email,
    Url,
    Base64Url,
    Other(&'static str),
}

pub struct StringNode {
    pub format: StringFormat,
    pub pattern: Option<&'static Pattern>,
    pub min_length: Option<u64>,
    pub max_length: Option<u64>,
    pub type_message: Message,
    pub format_message: Message,
}

pub struct NumberNode {
    pub integer: bool,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    pub exclusive_minimum: Option<f64>,
    pub exclusive_maximum: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Literal {
    Str(&'static str),
    Int(i64),
}

impl Literal {
    fn matches(self, value: &Value) -> bool {
        match (self, value) {
            (Literal::Str(expected), Value::String(actual)) => expected == actual,
            (Literal::Int(expected), Value::Number(actual)) => {
                #[allow(clippy::cast_precision_loss)]
                let expected = expected as f64;
                actual.as_f64() == Some(expected)
            }
            _ => false,
        }
    }

    fn stringify(self) -> String {
        match self {
            Literal::Str(text) => format!("\"{text}\""),
            Literal::Int(number) => number.to_string(),
        }
    }
}

pub struct ArrayNode {
    pub items: Node,
    pub min_items: Option<u64>,
    pub max_items: Option<u64>,
}

#[derive(Clone, Copy)]
pub enum Unknown {
    Strip,
    Reject,
    Keep(&'static Node),
}

pub type FieldCheck = fn(Option<&Value>, &[String], &mut Vec<ValidationIssue>);

pub type ObjectRefine = fn(&mut Value, &[String], &mut Vec<ValidationIssue>);

pub struct Field {
    pub name: &'static str,
    pub node: Node,
    pub optional: bool,
    pub default: Option<&'static str>,
    pub check: Option<FieldCheck>,
}

pub struct ObjectNode {
    pub name: &'static str,
    pub fields: &'static [Field],
    pub unknown: Unknown,
    pub refine: Option<ObjectRefine>,
}

#[derive(Clone, Copy)]
pub enum Node {
    Any,
    Binary,
    Boolean,
    String(&'static StringNode),
    Number(&'static NumberNode),
    Enum(&'static [Literal]),
    Array(&'static ArrayNode),
    Object(&'static ObjectNode),
    Record(&'static Node),
    Union(&'static UnionNode),
    Nullable(&'static Node),
    Ref(&'static Node),
    CoerceNumber(&'static NumberNode),
    StringBool,
    LooseBool,
    CommaSplit(&'static ArrayNode),
    JsonParsed(&'static Node),
}

pub struct UnionNode {
    pub options: &'static [Node],
    pub message: Option<&'static str>,
}

struct Collected {
    issue: ValidationIssue,
    proceed: bool,
}

#[derive(Default)]
pub struct Issues {
    items: Vec<Collected>,
}

impl Issues {
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn aborted(&self) -> bool {
        self.items.iter().any(|item| !item.proceed)
    }

    pub fn push(&mut self, issue: ValidationIssue, proceed: bool) {
        self.items.push(Collected { issue, proceed });
    }

    pub fn into_vec(self) -> Vec<ValidationIssue> {
        self.items.into_iter().map(|item| item.issue).collect()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn aborted_since(&self, start: usize) -> bool {
        self.items
            .get(start..)
            .is_some_and(|items| items.iter().any(|item| !item.proceed))
    }

    fn issues_since(&self, start: usize) -> Vec<ValidationIssue> {
        self.items
            .get(start..)
            .map(|items| items.iter().map(|item| item.issue.clone()).collect())
            .unwrap_or_default()
    }

    fn append(&mut self, other: Issues) {
        self.items.extend(other.items);
    }
}

fn invalid_type(
    path: &[String],
    expected: &str,
    input: Option<&Value>,
    message: Message,
) -> ValidationIssue {
    let text = message.render(input, || {
        format!(
            "Invalid input: expected {expected}, received {}",
            js::parsed_type(input)
        )
    });
    ValidationIssue::new(IssueCode::InvalidType, path.to_vec(), text)
}

pub fn too_small(
    path: &[String],
    origin: &str,
    minimum: f64,
    inclusive: bool,
    exact: bool,
) -> ValidationIssue {
    let adjective = if exact {
        "exactly "
    } else if inclusive {
        ">="
    } else {
        ">"
    };
    let bound = js::number_to_string(minimum);
    let message = match origin {
        "string" => format!("Too small: expected string to have {adjective}{bound} characters"),
        "array" => format!("Too small: expected array to have {adjective}{bound} items"),
        _ => format!("Too small: expected {origin} to be {adjective}{bound}"),
    };
    let mut issue = ValidationIssue::new(IssueCode::TooSmall, path.to_vec(), message);
    issue.minimum = Some(minimum);
    issue.inclusive = Some(inclusive);
    if exact {
        issue.exact = Some(true);
    }
    issue
}

pub fn too_big(
    path: &[String],
    origin: &str,
    maximum: f64,
    inclusive: bool,
    exact: bool,
) -> ValidationIssue {
    let adjective = if exact {
        "exactly "
    } else if inclusive {
        "<="
    } else {
        "<"
    };
    let bound = js::number_to_string(maximum);
    let message = match origin {
        "string" => format!("Too big: expected string to have {adjective}{bound} characters"),
        "array" => format!("Too big: expected array to have {adjective}{bound} items"),
        _ => format!("Too big: expected {origin} to be {adjective}{bound}"),
    };
    let mut issue = ValidationIssue::new(IssueCode::TooBig, path.to_vec(), message);
    issue.maximum = Some(maximum);
    issue.inclusive = Some(inclusive);
    if exact {
        issue.exact = Some(true);
    }
    issue
}

pub fn invalid_value_message(values: &[Literal]) -> String {
    if let [single] = values {
        return format!("Invalid input: expected {}", single.stringify());
    }
    let joined = values
        .iter()
        .map(|value| value.stringify())
        .collect::<Vec<_>>()
        .join("|");
    format!("Invalid option: expected one of {joined}")
}

pub fn custom_issue(path: &[String], message: impl Into<String>) -> ValidationIssue {
    ValidationIssue::new(IssueCode::Custom, path.to_vec(), message)
}

pub fn url_like(text: &str) -> bool {
    let Some((scheme, _)) = text.split_once(':') else {
        return false;
    };
    let mut chars = scheme.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
}

fn utf16_len(text: &str) -> u64 {
    u64::try_from(text.encode_utf16().count()).unwrap_or(u64::MAX)
}

fn code_point_len(text: &str) -> u64 {
    u64::try_from(text.chars().count()).unwrap_or(u64::MAX)
}

fn check_string(
    node: &StringNode,
    input: Option<&Value>,
    path: &[String],
    issues: &mut Issues,
) -> Option<Value> {
    let Some(Value::String(text)) = input else {
        issues.push(
            invalid_type(path, "string", input, node.type_message),
            false,
        );
        return None;
    };
    let exact = node.min_length.is_some() && node.min_length == node.max_length;
    if let Some(min) = node.min_length
        && utf16_len(text) < min
    {
        #[allow(clippy::cast_precision_loss)]
        issues.push(too_small(path, "string", min as f64, true, exact), true);
    }
    if let Some(max) = node.max_length
        && utf16_len(text) > max
        && code_point_len(text) > max
    {
        #[allow(clippy::cast_precision_loss)]
        issues.push(too_big(path, "string", max as f64, true, exact), true);
    }
    let valid = match node.format {
        StringFormat::Url => {
            url_like(text) && node.pattern.is_none_or(|pattern| pattern.is_match(text))
        }
        _ => node.pattern.is_none_or(|pattern| pattern.is_match(text)),
    };
    if !valid {
        let (format, default) = match node.format {
            StringFormat::Uuid => (Some("uuid"), "Invalid UUID".to_owned()),
            StringFormat::DateTime => (Some("datetime"), "Invalid ISO datetime".to_owned()),
            StringFormat::Date => (Some("date"), "Invalid ISO date".to_owned()),
            StringFormat::Email => (Some("email"), "Invalid email address".to_owned()),
            StringFormat::Url => (Some("url"), "Invalid URL".to_owned()),
            StringFormat::Base64Url => (None, "Invalid base64url-encoded string".to_owned()),
            StringFormat::Other(name) => (None, format!("Invalid {name}")),
            StringFormat::None => (
                Some("regex"),
                format!(
                    "Invalid string: must match pattern {}",
                    node.pattern.map(Pattern::js_literal).unwrap_or_default()
                ),
            ),
        };
        let message = node.format_message.render(input, || default);
        let mut issue = ValidationIssue::new(IssueCode::InvalidFormat, path.to_vec(), message);
        issue.format = format.map(str::to_owned);
        issues.push(issue, true);
    }
    Some(Value::String(text.clone()))
}

fn check_number_value(
    node: &NumberNode,
    value: f64,
    path: &[String],
    issues: &mut Issues,
) -> Option<Value> {
    if node.integer {
        if value.fract() != 0.0 {
            let issue = ValidationIssue::new(
                IssueCode::InvalidType,
                path.to_vec(),
                "Invalid input: expected int, received number",
            );
            issues.push(issue, false);
            return None;
        }
        if value > MAX_SAFE_INTEGER {
            issues.push(too_big(path, "int", MAX_SAFE_INTEGER, true, false), true);
        } else if value < -MAX_SAFE_INTEGER {
            issues.push(too_small(path, "int", -MAX_SAFE_INTEGER, true, false), true);
        }
    }
    let is_safe_bound = |bound: f64| node.integer && bound.abs() == MAX_SAFE_INTEGER;
    if let Some(min) = node.minimum
        && !is_safe_bound(min)
        && value < min
    {
        issues.push(too_small(path, "number", min, true, false), true);
    }
    if let Some(min) = node.exclusive_minimum
        && value <= min
    {
        issues.push(too_small(path, "number", min, false, false), true);
    }
    if let Some(max) = node.maximum
        && !is_safe_bound(max)
        && value > max
    {
        issues.push(too_big(path, "number", max, true, false), true);
    }
    if let Some(max) = node.exclusive_maximum
        && value >= max
    {
        issues.push(too_big(path, "number", max, false, false), true);
    }
    Some(js::number_value(value))
}

fn number_received(value: f64) -> &'static str {
    if value.is_nan() { "NaN" } else { "number" }
}

fn check_number(
    node: &NumberNode,
    input: Option<&Value>,
    path: &[String],
    issues: &mut Issues,
) -> Option<Value> {
    let Some(Value::Number(number)) = input else {
        issues.push(invalid_type(path, "number", input, Message::Default), false);
        return None;
    };
    let value = number.as_f64().unwrap_or(f64::NAN);
    check_number_value(node, value, path, issues)
}

fn coerce_number(
    node: &NumberNode,
    input: Option<&Value>,
    path: &[String],
    issues: &mut Issues,
) -> Option<Value> {
    let value = js::value_to_number(input);
    if !value.is_finite() {
        let message = format!(
            "Invalid input: expected number, received {}",
            number_received(value)
        );
        issues.push(
            ValidationIssue::new(IssueCode::InvalidType, path.to_vec(), message),
            false,
        );
        return None;
    }
    check_number_value(node, value, path, issues)
}

fn check_array(
    node: &ArrayNode,
    input: Option<&Value>,
    path: &mut Vec<String>,
    issues: &mut Issues,
) -> Option<Value> {
    let Some(Value::Array(items)) = input else {
        issues.push(invalid_type(path, "array", input, Message::Default), false);
        return None;
    };
    let mut output = Vec::with_capacity(items.len());
    for (index, item) in items.iter().enumerate() {
        path.push(index.to_string());
        if let Some(value) = run(node.items, Some(item), path, issues) {
            output.push(value);
        }
        path.pop();
    }
    let exact = node.min_items.is_some() && node.min_items == node.max_items;
    let length = u64::try_from(items.len()).unwrap_or(u64::MAX);
    if let Some(min) = node.min_items
        && length < min
    {
        #[allow(clippy::cast_precision_loss)]
        issues.push(too_small(path, "array", min as f64, true, exact), true);
    }
    if let Some(max) = node.max_items
        && length > max
    {
        #[allow(clippy::cast_precision_loss)]
        issues.push(too_big(path, "array", max as f64, true, exact), true);
    }
    Some(Value::Array(output))
}

fn check_object(
    node: &ObjectNode,
    input: Option<&Value>,
    path: &mut Vec<String>,
    issues: &mut Issues,
) -> Option<Value> {
    let Some(Value::Object(map)) = input else {
        issues.push(invalid_type(path, "object", input, Message::Default), false);
        return None;
    };
    let start = issues.len();
    let mut output = Map::new();
    for field in node.fields {
        let value = map.get(field.name);
        path.push(field.name.to_owned());
        let field_start = issues.len();
        match value {
            None if field.default.is_some() => {
                if let Some(default) = field
                    .default
                    .and_then(|text| serde_json::from_str::<Value>(text).ok())
                {
                    output.insert(field.name.to_owned(), default);
                }
            }
            None if field.optional => {}
            None if matches!(field.node, Node::Any) => {
                let issue = ValidationIssue::new(
                    IssueCode::InvalidType,
                    path.clone(),
                    "Invalid input: expected nonoptional, received undefined",
                );
                issues.push(issue, false);
            }
            _ => {
                if let Some(result) = run(field.node, value, path, issues) {
                    output.insert(field.name.to_owned(), result);
                }
            }
        }
        if let Some(check) = field.check
            && !issues.aborted_since(field_start)
        {
            let mut found = Vec::new();
            check(output.get(field.name), path, &mut found);
            for issue in found {
                issues.push(issue, true);
            }
        }
        path.pop();
    }
    let is_known = |key: &str| node.fields.iter().any(|field| field.name == key);
    match node.unknown {
        Unknown::Strip => {}
        Unknown::Reject => {
            let unknown: Vec<&String> = map.keys().filter(|key| !is_known(key)).collect();
            if !unknown.is_empty() {
                let plural = if unknown.len() > 1 { "s" } else { "" };
                let keys = unknown
                    .iter()
                    .map(|key| format!("\"{key}\""))
                    .collect::<Vec<_>>()
                    .join(", ");
                let issue = ValidationIssue::new(
                    IssueCode::UnrecognizedKeys,
                    path.clone(),
                    format!("Unrecognized key{plural}: {keys}"),
                );
                issues.push(issue, false);
            }
        }
        Unknown::Keep(extra) => {
            for (key, value) in map {
                if is_known(key) {
                    continue;
                }
                path.push(key.clone());
                if let Some(result) = run(*extra, Some(value), path, issues) {
                    output.insert(key.clone(), result);
                }
                path.pop();
            }
        }
    }
    let mut output = Value::Object(output);
    if let Some(refine) = node.refine
        && !issues.aborted_since(start)
    {
        let mut found = issues.issues_since(start);
        let prior = found.len();
        refine(&mut output, path, &mut found);
        for issue in found.into_iter().skip(prior) {
            issues.push(issue, true);
        }
    }
    Some(output)
}

fn json_parsed(
    inner: Node,
    input: Option<&Value>,
    path: &mut Vec<String>,
    issues: &mut Issues,
) -> Option<Value> {
    let Some(Value::String(text)) = input else {
        return run(inner, input, path, issues);
    };
    match serde_json::from_str::<Value>(text) {
        Ok(parsed) => run(inner, Some(&parsed), path, issues),
        Err(_) => {
            issues.push(
                custom_issue(path, "Invalid input: expected JSON string, received string"),
                false,
            );
            None
        }
    }
}

fn check_record(
    node: Node,
    input: Option<&Value>,
    path: &mut Vec<String>,
    issues: &mut Issues,
) -> Option<Value> {
    let Some(Value::Object(map)) = input else {
        issues.push(invalid_type(path, "record", input, Message::Default), false);
        return None;
    };
    let mut output = Map::new();
    for (key, value) in map {
        path.push(key.clone());
        if let Some(result) = run(node, Some(value), path, issues) {
            output.insert(key.clone(), result);
        }
        path.pop();
    }
    Some(Value::Object(output))
}

fn check_union(
    union: &UnionNode,
    input: Option<&Value>,
    path: &mut Vec<String>,
    issues: &mut Issues,
) -> Option<Value> {
    let mut results = Vec::with_capacity(union.options.len());
    for option in union.options {
        let mut branch = Issues::default();
        let output = run(*option, input, path, &mut branch);
        if branch.is_empty() {
            return output;
        }
        results.push((branch, output));
    }
    let mut non_aborted: Vec<usize> = Vec::new();
    for (index, (branch, _)) in results.iter().enumerate() {
        if !branch.aborted() {
            non_aborted.push(index);
        }
    }
    if let [index] = non_aborted[..] {
        let (branch, output) = results.swap_remove(index);
        issues.append(branch);
        return output;
    }
    let message = union.message.unwrap_or("Invalid input");
    issues.push(
        ValidationIssue::new(IssueCode::InvalidUnion, path.clone(), message),
        false,
    );
    None
}

fn check_string_bool(input: Option<&Value>, path: &[String], issues: &mut Issues) -> Option<Value> {
    let Some(Value::String(text)) = input else {
        issues.push(invalid_type(path, "string", input, Message::Default), false);
        return None;
    };
    match text.as_str() {
        "true" => Some(Value::Bool(true)),
        "false" => Some(Value::Bool(false)),
        _ => {
            let values = [Literal::Str("true"), Literal::Str("false")];
            let issue = ValidationIssue::new(
                IssueCode::InvalidValue,
                path.to_vec(),
                invalid_value_message(&values),
            );
            issues.push(issue, false);
            None
        }
    }
}

pub fn run(
    node: Node,
    input: Option<&Value>,
    path: &mut Vec<String>,
    issues: &mut Issues,
) -> Option<Value> {
    match node {
        Node::Any => input.cloned(),
        Node::Binary => None,
        Node::Boolean => match input {
            Some(Value::Bool(flag)) => Some(Value::Bool(*flag)),
            _ => {
                issues.push(
                    invalid_type(path, "boolean", input, Message::Default),
                    false,
                );
                None
            }
        },
        Node::String(spec) => check_string(spec, input, path, issues),
        Node::Number(spec) => check_number(spec, input, path, issues),
        Node::CoerceNumber(spec) => coerce_number(spec, input, path, issues),
        Node::Enum(values) => match input {
            Some(value) if values.iter().any(|literal| literal.matches(value)) => {
                Some(value.clone())
            }
            _ => {
                let issue = ValidationIssue::new(
                    IssueCode::InvalidValue,
                    path.clone(),
                    invalid_value_message(values),
                );
                issues.push(issue, false);
                None
            }
        },
        Node::Array(spec) => check_array(spec, input, path, issues),
        Node::CommaSplit(spec) => match input {
            Some(Value::String(text)) => {
                let parts = Value::Array(
                    text.split(',')
                        .map(|part| Value::String(part.to_owned()))
                        .collect(),
                );
                check_array(spec, Some(&parts), path, issues)
            }
            _ => check_array(spec, input, path, issues),
        },
        Node::Object(spec) => check_object(spec, input, path, issues),
        Node::Record(values) => check_record(*values, input, path, issues),
        Node::Union(options) => check_union(options, input, path, issues),
        Node::Nullable(inner) => match input {
            Some(Value::Null) => Some(Value::Null),
            _ => run(*inner, input, path, issues),
        },
        Node::Ref(inner) => run(*inner, input, path, issues),
        Node::StringBool => check_string_bool(input, path, issues),
        Node::LooseBool => match input {
            Some(Value::String(text)) if text == "true" => Some(Value::Bool(true)),
            Some(Value::String(text)) if text == "false" => Some(Value::Bool(false)),
            _ => run(Node::Boolean, input, path, issues),
        },
        Node::JsonParsed(inner) => json_parsed(*inner, input, path, issues),
    }
}

pub fn validate(node: Node, input: &Value) -> Result<Value, Vec<ValidationIssue>> {
    validate_opt(node, Some(input))
}

pub fn validate_opt(node: Node, input: Option<&Value>) -> Result<Value, Vec<ValidationIssue>> {
    let mut issues = Issues::default();
    let mut path = Vec::new();
    let output = run(node, input, &mut path, &mut issues);
    if !issues.is_empty() {
        return Err(issues.into_vec());
    }
    Ok(output.unwrap_or(Value::Null))
}

pub fn parse_opt<T: DeserializeOwned>(
    node: Node,
    input: Option<&Value>,
) -> Result<T, Vec<ValidationIssue>> {
    deserialize(validate_opt(node, input)?)
}

pub fn deserialize<T: DeserializeOwned>(value: Value) -> Result<T, Vec<ValidationIssue>> {
    serde_json::from_value(value).map_err(|error| vec![custom_issue(&[], error.to_string())])
}

pub fn parse<T: DeserializeOwned>(node: Node, input: &Value) -> Result<T, Vec<ValidationIssue>> {
    deserialize(validate(node, input)?)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamSource {
    Path,
    Query,
    Headers,
}

pub struct ParamsSpec {
    pub path: Option<&'static ObjectNode>,
    pub query: Option<&'static ObjectNode>,
    pub headers: Option<&'static ObjectNode>,
    pub passthrough: &'static [&'static str],
    pub order: &'static [ParamSource],
}

pub fn query_object(pairs: &[(String, String)]) -> Map<String, Value> {
    let mut map = Map::new();
    for (key, value) in pairs {
        let next = Value::String(value.clone());
        match map.get_mut(key) {
            None => {
                map.insert(key.clone(), next);
            }
            Some(Value::Array(items)) => items.push(next),
            Some(existing) => {
                let first = existing.take();
                *existing = Value::Array(vec![first, next]);
            }
        }
    }
    map
}

pub fn path_object(pairs: &[(String, String)]) -> Map<String, Value> {
    pairs
        .iter()
        .map(|(key, value)| (key.clone(), Value::String(value.clone())))
        .collect()
}

pub fn header_object(pairs: &[(String, String)]) -> Map<String, Value> {
    let mut map = Map::new();
    for (key, value) in pairs {
        let key = key.to_ascii_lowercase();
        match map.get_mut(&key) {
            Some(Value::String(existing)) => {
                existing.push_str(", ");
                existing.push_str(value);
            }
            _ => {
                map.insert(key, Value::String(value.clone()));
            }
        }
    }
    map
}

pub fn parse_params(
    spec: &ParamsSpec,
    path: &[(String, String)],
    query: &[(String, String)],
) -> Result<Value, Vec<ValidationIssue>> {
    parse_params_with_headers(spec, path, query, &[])
}

pub fn parse_params_with_headers(
    spec: &ParamsSpec,
    path: &[(String, String)],
    query: &[(String, String)],
    headers: &[(String, String)],
) -> Result<Value, Vec<ValidationIssue>> {
    let path_input = Value::Object(path_object(path));
    let query_input = Value::Object(query_object(query));
    let header_input = Value::Object(header_object(headers));
    let mut merged = Map::new();
    for source in spec.order {
        let (node, input) = match source {
            ParamSource::Path => (spec.path, &path_input),
            ParamSource::Query => (spec.query, &query_input),
            ParamSource::Headers => (spec.headers, &header_input),
        };
        let Some(node) = node else {
            continue;
        };
        if let Value::Object(map) = validate(Node::Object(node), input)? {
            merged.extend(map);
        }
    }
    for key in spec.passthrough {
        let raw = query
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.clone());
        if let Some(value) = raw {
            merged.insert((*key).to_owned(), Value::String(value));
        }
    }
    Ok(Value::Object(merged))
}
