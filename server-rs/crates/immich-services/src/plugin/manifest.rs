use std::collections::HashSet;
use std::sync::LazyLock;

use immich_openapi::{WorkflowTrigger, WorkflowType};
use regex::Regex;
use serde_json::{Map, Value};

static PLUGIN_NAME: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9-]+[a-z0-9]$").ok());
static SEMVER: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r"^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-((?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\.(?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*))*))?(?:\+([0-9a-zA-Z-]+(?:\.[0-9a-zA-Z-]+)*))?$",
    )
    .ok()
});

const JSON_SCHEMA_TYPES: &[&str] = &["string", "number", "integer", "boolean", "object"];

#[derive(Debug, Clone, PartialEq)]
pub struct ManifestMethod {
    pub name: String,
    pub title: String,
    pub description: String,
    pub types: Vec<String>,
    pub host_functions: bool,
    pub allowed_hosts: Vec<String>,
    pub schema: Option<Value>,
    pub ui_hints: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PluginManifest {
    pub name: String,
    pub version: String,
    pub title: String,
    pub description: String,
    pub wasm_path: String,
    pub author: String,
    pub methods: Vec<ManifestMethod>,
    pub templates: Value,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    pub path: Vec<String>,
    pub message: String,
}

impl Issue {
    pub fn render(issues: &[Issue]) -> String {
        issues
            .iter()
            .map(|issue| format!("  - [{}] {}", issue.path.join("."), issue.message))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

struct Parser {
    issues: Vec<Issue>,
    path: Vec<String>,
}

fn type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

impl Parser {
    fn issue(&mut self, key: Option<&str>, message: impl Into<String>) {
        let mut path = self.path.clone();
        if let Some(key) = key {
            path.push(key.to_owned());
        }
        self.issues.push(Issue {
            path,
            message: message.into(),
        });
    }

    fn nested<T>(&mut self, key: impl Into<String>, f: impl FnOnce(&mut Self) -> T) -> T {
        self.path.push(key.into());
        let result = f(self);
        self.path.pop();
        result
    }

    fn expected(&mut self, key: Option<&str>, expected: &str, value: Option<&Value>) {
        let received = value.map_or("undefined", type_name);
        self.issue(
            key,
            format!("Invalid input: expected {expected}, received {received}"),
        );
    }

    fn string(&mut self, object: &Map<String, Value>, key: &str, min: bool) -> Option<String> {
        match object.get(key) {
            Some(Value::String(value)) => {
                if min && value.is_empty() {
                    self.issue(
                        Some(key),
                        "Too small: expected string to have >=1 characters",
                    );
                    return None;
                }
                Some(value.clone())
            }
            other => {
                self.expected(Some(key), "string", other);
                None
            }
        }
    }

    fn optional_string(&mut self, object: &Map<String, Value>, key: &str) -> Option<String> {
        match object.get(key) {
            None => None,
            Some(Value::String(value)) => Some(value.clone()),
            other => {
                self.expected(Some(key), "string", other);
                None
            }
        }
    }

    fn optional_bool(&mut self, object: &Map<String, Value>, key: &str) -> Option<bool> {
        match object.get(key) {
            None => None,
            Some(Value::Bool(value)) => Some(*value),
            other => {
                self.expected(Some(key), "boolean", other);
                None
            }
        }
    }

    fn optional_number(&mut self, object: &Map<String, Value>, key: &str) -> Option<Value> {
        match object.get(key) {
            None => None,
            Some(value @ Value::Number(_)) => Some(value.clone()),
            other => {
                self.expected(Some(key), "number", other);
                None
            }
        }
    }

    fn optional_strings(&mut self, object: &Map<String, Value>, key: &str) -> Option<Vec<String>> {
        match object.get(key) {
            None => None,
            Some(Value::Array(items)) => {
                let mut result = Vec::with_capacity(items.len());
                for (index, item) in items.iter().enumerate() {
                    match item {
                        Value::String(value) => result.push(value.clone()),
                        other => {
                            self.nested(key, |parser| {
                                parser.expected(Some(&index.to_string()), "string", Some(other));
                            });
                        }
                    }
                }
                Some(result)
            }
            other => {
                self.expected(Some(key), "array", other);
                None
            }
        }
    }

    fn json_schema(&mut self, value: &Value, top_level: bool) -> Option<Value> {
        let Value::Object(object) = value else {
            self.expected(None, "object", Some(value));
            return None;
        };
        let mut output = Map::new();
        match object.get("type") {
            None => {
                output.insert("type".into(), Value::String("object".into()));
            }
            Some(Value::String(kind)) if JSON_SCHEMA_TYPES.contains(&kind.as_str()) => {
                output.insert("type".into(), Value::String(kind.clone()));
            }
            Some(_) => {
                self.issue(
                    Some("type"),
                    "Invalid option: expected one of \"string\"|\"number\"|\"integer\"|\"boolean\"|\"object\"",
                );
            }
        }
        for key in ["title", "description"] {
            let value = if top_level {
                self.optional_string(object, key)
            } else {
                self.string(object, key, false)
            };
            if let Some(value) = value {
                output.insert(key.into(), Value::String(value));
            }
        }
        if let Some(default) = object.get("default") {
            output.insert("default".into(), default.clone());
        }
        if let Some(values) = self.optional_strings(object, "enum") {
            output.insert(
                "enum".into(),
                Value::Array(values.into_iter().map(Value::String).collect()),
            );
        }
        for key in ["minimum", "maximum", "precision"] {
            if let Some(value) = self.optional_number(object, key) {
                output.insert(key.into(), value);
            }
        }
        if let Some(array) = self.optional_bool(object, "array") {
            output.insert("array".into(), Value::Bool(array));
        }
        if let Some(values) = self.optional_strings(object, "required") {
            output.insert(
                "required".into(),
                Value::Array(values.into_iter().map(Value::String).collect()),
            );
        }
        match object.get("uiHint") {
            None => {}
            Some(Value::Object(hint)) => {
                let mut parsed = Map::new();
                self.nested("uiHint", |parser| {
                    if let Some(kind) = parser.optional_string(hint, "type") {
                        parsed.insert("type".into(), Value::String(kind));
                    }
                    match hint.get("order") {
                        None => {}
                        Some(Value::Number(order)) if order.is_i64() || order.is_u64() => {
                            parsed.insert("order".into(), Value::Number(order.clone()));
                        }
                        Some(Value::Number(_)) => {
                            parser.issue(
                                Some("order"),
                                "Invalid input: expected int, received number",
                            );
                        }
                        other => parser.expected(Some("order"), "number", other),
                    }
                });
                output.insert("uiHint".into(), Value::Object(parsed));
            }
            other => self.expected(Some("uiHint"), "object", other),
        }
        match object.get("properties") {
            None => {}
            Some(Value::Object(properties)) => {
                let mut parsed = Map::new();
                self.nested("properties", |parser| {
                    for (key, property) in properties {
                        if let Some(value) =
                            parser.nested(key.clone(), |parser| parser.json_schema(property, false))
                        {
                            parsed.insert(key.clone(), value);
                        }
                    }
                });
                output.insert("properties".into(), Value::Object(parsed));
            }
            other => self.expected(Some("properties"), "record", other),
        }
        Some(Value::Object(output))
    }

    fn method(&mut self, value: &Value) -> Option<ManifestMethod> {
        let Value::Object(object) = value else {
            self.expected(None, "object", Some(value));
            return None;
        };
        let name = self.string(object, "name", true);
        let title = self.string(object, "title", true);
        let description = self.string(object, "description", true);
        let types = match object.get("types") {
            Some(Value::Array(items)) => {
                let mut types = Vec::with_capacity(items.len());
                self.nested("types", |parser| {
                    for (index, item) in items.iter().enumerate() {
                        match item
                            .as_str()
                            .and_then(|item| item.parse::<WorkflowType>().ok())
                        {
                            Some(kind) => types.push(kind.as_str().to_owned()),
                            None => parser.issue(
                                Some(&index.to_string()),
                                "Invalid option: expected one of \"AssetV1\"",
                            ),
                        }
                    }
                });
                if items.is_empty() {
                    self.issue(Some("types"), "Too small: expected array to have >=1 items");
                }
                Some(types)
            }
            other => {
                self.expected(Some("types"), "array", other);
                None
            }
        };
        let host_functions = self.optional_bool(object, "hostFunctions").unwrap_or(false);
        let allowed_hosts = self
            .optional_strings(object, "allowedHosts")
            .unwrap_or_default();
        let schema = match object.get("schema") {
            None | Some(Value::Null) => None,
            Some(schema) => self
                .nested("schema", |parser| parser.json_schema(schema, true))
                .filter(|schema| schema.as_object().is_none_or(|object| !object.is_empty())),
        };
        let ui_hints = self.optional_strings(object, "uiHints");
        Some(ManifestMethod {
            name: name?,
            title: title?,
            description: description?,
            types: types?,
            host_functions,
            allowed_hosts,
            schema,
            ui_hints,
        })
    }

    fn template_step(&mut self, value: &Value) -> Option<Value> {
        let Value::Object(object) = value else {
            self.expected(None, "object", Some(value));
            return None;
        };
        let mut output = Map::new();
        if let Some(method) = self.string(object, "method", true) {
            output.insert("method".into(), Value::String(method));
        }
        match object.get("config") {
            None => {}
            Some(value @ (Value::Null | Value::Object(_))) => {
                output.insert("config".into(), value.clone());
            }
            other => self.expected(Some("config"), "record", other),
        }
        if let Some(enabled) = self.optional_bool(object, "enabled") {
            output.insert("enabled".into(), Value::Bool(enabled));
        }
        Some(Value::Object(output))
    }

    fn template(&mut self, value: &Value) -> Option<(String, Value)> {
        let Value::Object(object) = value else {
            self.expected(None, "object", Some(value));
            return None;
        };
        let mut output = Map::new();
        let name = self.string(object, "name", true);
        for (key, value) in [
            ("name", name.clone()),
            ("title", self.string(object, "title", true)),
            ("description", self.string(object, "description", true)),
        ] {
            if let Some(value) = value {
                output.insert(key.into(), Value::String(value));
            }
        }
        match object
            .get("trigger")
            .and_then(Value::as_str)
            .and_then(|trigger| trigger.parse::<WorkflowTrigger>().ok())
        {
            Some(trigger) => {
                output.insert("trigger".into(), Value::String(trigger.as_str().to_owned()));
            }
            None => self.issue(
                Some("trigger"),
                "Invalid option: expected one of \"AssetCreate\"|\"AssetMetadataExtraction\"|\"AssetOcrExtraction\"|\"AssetTagged\"",
            ),
        }
        match object.get("steps") {
            Some(Value::Array(steps)) => {
                let mut parsed = Vec::with_capacity(steps.len());
                self.nested("steps", |parser| {
                    for (index, step) in steps.iter().enumerate() {
                        if let Some(step) =
                            parser.nested(index.to_string(), |parser| parser.template_step(step))
                        {
                            parsed.push(step);
                        }
                    }
                });
                output.insert("steps".into(), Value::Array(parsed));
            }
            other => self.expected(Some("steps"), "array", other),
        }
        let ui_hints = self.optional_strings(object, "uiHints").unwrap_or_default();
        output.insert(
            "uiHints".into(),
            Value::Array(ui_hints.into_iter().map(Value::String).collect()),
        );
        Some((name?, Value::Object(output)))
    }
}

pub fn parse(value: &Value) -> Result<PluginManifest, Vec<Issue>> {
    let mut parser = Parser {
        issues: Vec::new(),
        path: Vec::new(),
    };
    let Value::Object(object) = value else {
        parser.expected(None, "object", Some(value));
        return Err(parser.issues);
    };

    let name = parser.string(object, "name", true);
    if let Some(name) = &name
        && !PLUGIN_NAME
            .as_ref()
            .is_some_and(|regex| regex.is_match(name))
    {
        parser.issue(
            Some("name"),
            "Plugin name must contain only lowercase letters, numbers, and hyphens, and cannot end with a hyphen",
        );
    }
    let version = parser.string(object, "version", false);
    if let Some(version) = &version
        && !SEMVER.as_ref().is_some_and(|regex| regex.is_match(version))
    {
        parser.issue(Some("version"), "Invalid string: must match pattern");
    }
    let title = parser.string(object, "title", true);
    let description = parser.string(object, "description", true);
    let wasm_path = parser.string(object, "wasmPath", true);
    let author = parser.string(object, "author", true);

    let methods = match object.get("methods") {
        None => Vec::new(),
        Some(Value::Array(items)) => parser.nested("methods", |parser| {
            items
                .iter()
                .enumerate()
                .filter_map(|(index, item)| {
                    parser.nested(index.to_string(), |parser| parser.method(item))
                })
                .collect()
        }),
        other => {
            parser.expected(Some("methods"), "array", other);
            Vec::new()
        }
    };

    let templates = match object.get("templates") {
        None => Vec::new(),
        Some(Value::Array(items)) => parser.nested("templates", |parser| {
            items
                .iter()
                .enumerate()
                .filter_map(|(index, item)| {
                    parser.nested(index.to_string(), |parser| parser.template(item))
                })
                .collect()
        }),
        other => {
            parser.expected(Some("templates"), "array", other);
            Vec::new()
        }
    };
    let unique: HashSet<&str> = templates.iter().map(|(name, _)| name.as_str()).collect();
    if unique.len() != templates.len() {
        parser.issue(
            Some("templates"),
            "Template names must be unique within the manifest",
        );
    }

    if !parser.issues.is_empty() {
        return Err(parser.issues);
    }
    match (name, version, title, description, wasm_path, author) {
        (
            Some(name),
            Some(version),
            Some(title),
            Some(description),
            Some(wasm_path),
            Some(author),
        ) => Ok(PluginManifest {
            name,
            version,
            title,
            description,
            wasm_path,
            author,
            methods,
            templates: Value::Array(
                templates
                    .into_iter()
                    .map(|(_, template)| template)
                    .collect(),
            ),
        }),
        _ => Err(parser.issues),
    }
}
