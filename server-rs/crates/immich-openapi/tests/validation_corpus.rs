use std::str::FromStr;

use immich_openapi::{OperationId, ValidationIssue, validate_request};
use serde_json::Value;

const CORPUS: &str = include_str!("data/validation_corpus.json");

fn pairs(value: Option<&Value>) -> Vec<(String, String)> {
    match value {
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(|item| {
                let pair = item.as_array()?;
                Some((
                    pair.first()?.as_str()?.to_owned(),
                    pair.get(1)?.as_str()?.to_owned(),
                ))
            })
            .collect(),
        Some(Value::Object(map)) => map
            .iter()
            .map(|(key, value)| {
                (
                    key.clone(),
                    value
                        .as_str()
                        .map_or_else(|| value.to_string(), str::to_owned),
                )
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn matches(expected: &Value, actual: &ValidationIssue) -> bool {
    let path: Vec<String> = expected
        .get("path")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    let message = expected
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let contains = expected.get("messageMatch").and_then(Value::as_str) == Some("contains");
    path == actual.path
        && if contains {
            actual.message.contains(message)
        } else {
            actual.message == message
        }
}

struct Outcome {
    source: String,
    detail: String,
}

fn check_case(case: &Value) -> Result<bool, Outcome> {
    let source = case
        .get("source")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let body_kind = case
        .get("bodyKind")
        .and_then(Value::as_str)
        .unwrap_or("none");
    if matches!(body_kind, "multipart" | "raw") {
        return Ok(false);
    }
    let Some(name) = case
        .get("operationId")
        .and_then(Value::as_str)
        .or_else(|| case.get("aliasOf").and_then(Value::as_str))
    else {
        return Err(Outcome {
            source,
            detail: "no operation".to_owned(),
        });
    };
    let operation = OperationId::from_str(name).map_err(|error| Outcome {
        source: source.clone(),
        detail: error.to_string(),
    })?;
    let has_header_params = operation
        .meta()
        .params
        .iter()
        .any(|param| param.location == immich_openapi::Input::Headers);
    if has_header_params {
        return Ok(false);
    }
    let path = pairs(case.get("pathParams"));
    let query = pairs(case.get("query"));
    let body = match body_kind {
        "none" => None,
        _ => case.get("body").filter(|value| !value.is_null()),
    };
    let accepts_body = !matches!(
        operation.meta().request_body,
        immich_openapi::RequestBody::None
    );
    let body = if accepts_body { body } else { None };
    let result = validate_request(operation, &path, &query, body);
    let expect = case
        .get("expect")
        .and_then(Value::as_str)
        .unwrap_or_default();
    match (expect, result) {
        ("valid", Ok(())) => Ok(true),
        ("valid", Err(issues)) => Err(Outcome {
            source,
            detail: format!(
                "expected valid, got {}",
                serde_json::to_string(&issues).unwrap_or_default()
            ),
        }),
        ("invalid", Ok(())) => Err(Outcome {
            source,
            detail: "expected invalid, got valid".to_owned(),
        }),
        ("invalid", Err(issues)) => {
            let Some(expected) = case.get("errors").and_then(Value::as_array) else {
                return Ok(true);
            };
            let missing: Vec<&Value> = expected
                .iter()
                .filter(|item| !issues.iter().any(|issue| matches(item, issue)))
                .collect();
            if missing.is_empty() {
                Ok(true)
            } else {
                Err(Outcome {
                    source,
                    detail: format!(
                        "missing {} in {}",
                        serde_json::to_string(&missing).unwrap_or_default(),
                        serde_json::to_string(&issues).unwrap_or_default()
                    ),
                })
            }
        }
        (other, _) => Err(Outcome {
            source,
            detail: format!("unknown expectation {other}"),
        }),
    }
}

#[test]
fn validation_corpus_matches_node() {
    let corpus: Value = serde_json::from_str(CORPUS).expect("corpus parses");
    let cases = corpus
        .get("cases")
        .and_then(Value::as_array)
        .expect("cases");
    let mut failures = Vec::new();
    let mut checked = 0;
    let mut skipped = 0;
    for case in cases {
        match check_case(case) {
            Ok(true) => checked += 1,
            Ok(false) => skipped += 1,
            Err(outcome) => failures.push(outcome),
        }
    }
    for failure in &failures {
        eprintln!("{}: {}", failure.source, failure.detail);
    }
    eprintln!(
        "checked {checked}, skipped {skipped}, failed {}",
        failures.len()
    );
    assert!(
        failures.is_empty(),
        "{} corpus cases failed",
        failures.len()
    );
}
