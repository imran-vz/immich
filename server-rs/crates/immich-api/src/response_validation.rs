use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, LazyLock, Mutex};

use http::{HeaderMap, HeaderName, HeaderValue};
use jsonschema::Validator;
use serde::Deserialize;
use serde_json::{Map, Value, json};

pub const INVALID_HEADER: HeaderName = HeaderName::from_static("x-immich-rs-response-invalid");
const MAX_REPORTED: usize = 10;

const SPEC: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../open-api/immich-openapi-specs.json"
));

const OVERRIDES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../immich-openapi/overrides.toml"
));

#[derive(Debug, Default, Deserialize)]
struct Overrides {
    #[serde(default)]
    response_schemas: BTreeMap<String, BTreeMap<String, SchemaPatch>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct SchemaPatch {
    #[serde(default)]
    unset: Vec<String>,
    #[serde(default)]
    properties: Map<String, Value>,
}

fn unset(target: &mut Value, pointer: &str) {
    let Some((parent, key)) = pointer.rsplit_once('/') else {
        return;
    };
    if let Some(Value::Object(map)) = target.pointer_mut(parent) {
        map.remove(key);
    }
}

fn apply_overrides(schemas: &mut Value) {
    let overrides: Overrides = match toml::from_str(OVERRIDES) {
        Ok(overrides) => overrides,
        Err(error) => {
            tracing::error!(target: "ResponseValidation", "Unable to read overrides.toml: {error}");
            return;
        }
    };
    for (name, patches) in overrides.response_schemas {
        for (pointer, patch) in patches {
            let Some(target) = schemas.pointer_mut(&format!("/{name}{pointer}")) else {
                tracing::error!(target: "ResponseValidation", "Unknown response schema override {name}{pointer}");
                continue;
            };
            for path in &patch.unset {
                unset(target, path);
            }
            if patch.properties.is_empty() {
                continue;
            }
            if let Value::Object(map) = target {
                let properties = map
                    .entry("properties")
                    .or_insert_with(|| Value::Object(Map::new()));
                if let Value::Object(properties) = properties {
                    properties.extend(patch.properties);
                }
            }
        }
    }
}

fn close_objects(value: &mut Value) {
    match value {
        Value::Object(map) => {
            if map.contains_key("properties") && !map.contains_key("additionalProperties") {
                map.insert("additionalProperties".to_owned(), Value::Bool(false));
            }
            for child in map.values_mut() {
                close_objects(child);
            }
        }
        Value::Array(items) => items.iter_mut().for_each(close_objects),
        _ => {}
    }
}

static COMPONENTS: LazyLock<Value> = LazyLock::new(|| {
    let spec: Value = serde_json::from_str(SPEC).unwrap_or(Value::Null);
    let mut schemas = spec
        .pointer("/components/schemas")
        .cloned()
        .unwrap_or_else(|| Value::Object(Map::new()));
    apply_overrides(&mut schemas);
    close_objects(&mut schemas);
    json!({ "schemas": schemas })
});

type Cache = Mutex<HashMap<(String, bool), Option<Arc<Validator>>>>;

static VALIDATORS: LazyLock<Cache> = LazyLock::new(|| Mutex::new(HashMap::new()));

fn target(schema: &str) -> Value {
    if COMPONENTS.pointer(&format!("/schemas/{schema}")).is_some() {
        json!({ "$ref": format!("#/components/schemas/{schema}") })
    } else {
        json!({ "type": schema })
    }
}

fn build(schema: &str, array: bool) -> Option<Arc<Validator>> {
    let item = target(schema);
    let mut root = if array {
        json!({ "type": "array", "items": item })
    } else {
        item
    };
    if let Value::Object(map) = &mut root {
        map.insert(
            "$schema".to_owned(),
            Value::String("https://json-schema.org/draft/2020-12/schema".to_owned()),
        );
        map.insert("components".to_owned(), COMPONENTS.clone());
    }
    match jsonschema::validator_for(&root) {
        Ok(validator) => Some(Arc::new(validator)),
        Err(error) => {
            tracing::error!(target: "ResponseValidation", "Unable to compile schema {schema}: {error}");
            None
        }
    }
}

fn validator(schema: &str, array: bool) -> Option<Arc<Validator>> {
    let key = (schema.to_owned(), array);
    let mut cache = match VALIDATORS.lock() {
        Ok(cache) => cache,
        Err(poisoned) => poisoned.into_inner(),
    };
    cache
        .entry(key)
        .or_insert_with(|| build(schema, array))
        .clone()
}

pub fn problems(schema: &str, array: bool, value: &Value) -> Vec<String> {
    let Some(validator) = validator(schema, array) else {
        return Vec::new();
    };
    validator
        .iter_errors(value)
        .take(MAX_REPORTED)
        .map(|error| format!("{}: {error}", error.instance_path()))
        .collect()
}

pub fn check(
    operation_id: &str,
    schema: &str,
    array: bool,
    value: &Value,
    headers: &mut HeaderMap,
) {
    let problems = problems(schema, array, value);
    if problems.is_empty() {
        return;
    }
    tracing::error!(
        target: "ResponseValidation",
        "Response for {operation_id} does not match {schema}{}: {}",
        if array { "[]" } else { "" },
        problems.join("; ")
    );
    headers.insert(INVALID_HEADER, HeaderValue::from_static("1"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_against_closed_schemas() {
        assert!(problems("ServerPingResponse", false, &json!({"res": "pong"})).is_empty());
        assert!(
            !problems(
                "ServerPingResponse",
                false,
                &json!({"res": "pong", "extra": 1})
            )
            .is_empty()
        );
        assert!(!problems("ServerPingResponse", false, &json!({})).is_empty());
        assert!(problems("string", true, &json!(["a", "b"])).is_empty());
        assert!(!problems("string", true, &json!([1])).is_empty());
        assert!(
            problems(
                "ServerVersionResponseDto",
                false,
                &json!({"major": 4, "minor": 0, "patch": 0, "prerelease": 0, "featureLevel": 5})
            )
            .is_empty()
        );
    }

    #[test]
    fn integrity_report_accepts_node_row_fields() {
        let item = json!({
            "id": "01a28cca-151f-7292-bac6-3655d2405861",
            "type": "untracked_file",
            "path": "/data/upload/x/stray.jpg",
            "assetId": null,
            "fileAssetId": null,
            "createdAt": "2026-12-19T05:33:03.642Z"
        });
        assert_eq!(
            problems(
                "IntegrityReportResponseDto",
                false,
                &json!({ "items": [item] })
            ),
            Vec::<String>::new()
        );
        let linked = json!({
            "id": "01a28cca-151f-7292-bac6-3655d2405861",
            "type": "missing_file",
            "path": "/data/upload/a.jpg",
            "assetId": "6f0c2c4e-5b1a-4f0e-9a43-6f1e0a2b3c4d",
            "fileAssetId": null,
            "createdAt": "2026-12-19T05:33:03.642Z"
        });
        assert!(
            problems(
                "IntegrityReportResponseDto",
                false,
                &json!({ "items": [linked] })
            )
            .is_empty()
        );
        let extra =
            json!({ "items": [{ "id": "x", "type": "untracked_file", "path": "/a", "other": 1 }] });
        assert!(!problems("IntegrityReportResponseDto", false, &extra).is_empty());
        let wrong = json!({ "items": [{ "id": "x", "type": "untracked_file", "path": "/a", "createdAt": 5 }] });
        assert!(!problems("IntegrityReportResponseDto", false, &wrong).is_empty());
    }
}
