use std::collections::{BTreeMap, BTreeSet};

use immich_openapi::{
    AdminConfigDto, AdminConfigFieldSourceDto, ConfigSource, IssueCode, ValidationIssue, js,
    validate_admin_config_dto,
};
use serde_json::{Map, Value};

use super::fields::{
    CONFIG_ERROR_VALUE_MAX_LENGTH, CONFIG_SECRET_KEYS, FIELDS, ResolvedField, get_path, is_empty,
    set_path, unset_deep,
};
use super::refine::uncovered_issues;

pub const LOG_TARGET: &str = "SystemConfigService";

#[derive(Debug, Clone, PartialEq)]
pub struct ConfigFile {
    pub path: String,
    pub content: Value,
}

#[derive(Debug)]
pub struct Built {
    pub value: Value,
    pub dto: Option<AdminConfigDto>,
    pub sources: Vec<Vec<AdminConfigFieldSourceDto>>,
}

fn layer_name(layer: ConfigSource) -> &'static str {
    match layer {
        ConfigSource::Default => "default",
        ConfigSource::Database => "database",
        ConfigSource::File => "file",
        ConfigSource::Env => "env",
    }
}

fn truncate(value: &str) -> String {
    let units: Vec<u16> = value.encode_utf16().collect();
    if units.len() > CONFIG_ERROR_VALUE_MAX_LENGTH {
        format!(
            "{}…",
            String::from_utf16_lossy(&units[..CONFIG_ERROR_VALUE_MAX_LENGTH])
        )
    } else {
        value.to_owned()
    }
}

fn format_value(key: &str, value: &str) -> String {
    if CONFIG_SECRET_KEYS.contains(&key) {
        return "****".to_owned();
    }
    truncate(value)
}

pub fn format_error(name: &str, key: &str, value: &str, issues: &[ValidationIssue]) -> String {
    let reasons: Vec<String> = issues
        .iter()
        .map(|issue| {
            if issue.path.is_empty() {
                issue.message.clone()
            } else {
                format!("[{}] {}", issue.path.join("."), issue.message)
            }
        })
        .collect();
    format!(
        "  {name}={}: {}",
        format_value(key, value),
        reasons.join("; ")
    )
}

fn merge_layer(
    target: &mut Value,
    sources: &mut [Vec<AdminConfigFieldSourceDto>],
    partial: &Value,
    layer: ConfigSource,
) -> Vec<String> {
    let mut unknown = partial.clone();
    for field in FIELDS.iter() {
        unset_deep(&mut unknown, field.key());
    }
    if !is_empty(&unknown) {
        let pretty = serde_json::to_string_pretty(&unknown).unwrap_or_default();
        tracing::warn!(target: LOG_TARGET, "Unknown keys found in {} config: {pretty}", layer_name(layer));
    }

    let mut errors = Vec::new();
    for (index, field) in FIELDS.iter().enumerate() {
        let Some(value) = get_path(partial, field.key()) else {
            continue;
        };
        match field.validate(value) {
            Ok(data) => {
                set_path(target, field.key(), data.clone());
                if let Some(entry) = sources.get_mut(index) {
                    entry.push(AdminConfigFieldSourceDto {
                        source: layer,
                        value: data,
                    });
                }
            }
            Err(issues) => {
                let text = serde_json::to_string(value).unwrap_or_default();
                errors.push(format_error(field.key(), field.key(), &text, &issues));
            }
        }
    }
    errors
}

fn env_candidates(value: &str) -> Vec<Value> {
    let mut candidates = vec![Value::String(value.to_owned())];
    if let Ok(parsed) = serde_json::from_str::<Value>(value) {
        candidates.push(parsed);
    }
    candidates.push(Value::Array(
        value
            .split(',')
            .map(js::trim)
            .filter(|item| !item.is_empty())
            .map(|item| Value::String(item.to_owned()))
            .collect(),
    ));
    candidates
}

fn env_issues(field: &ResolvedField, candidates: &[Value]) -> Vec<ValidationIssue> {
    let attempts: Vec<Vec<ValidationIssue>> = candidates
        .iter()
        .map(|candidate| field.validate(candidate).err().unwrap_or_default())
        .collect();
    attempts
        .iter()
        .find(|issues| {
            issues
                .iter()
                .all(|issue| !issue.path.is_empty() || issue.code != IssueCode::InvalidType)
        })
        .or_else(|| attempts.first())
        .cloned()
        .unwrap_or_default()
}

fn decode_env(overrides: &BTreeMap<String, String>) -> (Value, Vec<String>) {
    let mut env_config = Value::Object(Map::new());
    let mut errors = Vec::new();
    let mut unknown: BTreeSet<&String> = overrides.keys().collect();
    for field in FIELDS.iter() {
        unknown.remove(&field.env_name);
        let Some(value) = overrides.get(&field.env_name) else {
            continue;
        };
        let candidates = env_candidates(value);
        match candidates
            .iter()
            .find(|candidate| field.validate(candidate).is_ok())
        {
            Some(candidate) => set_path(&mut env_config, field.key(), candidate.clone()),
            None => errors.push(format_error(
                &field.env_name,
                field.key(),
                value,
                &env_issues(field, &candidates),
            )),
        }
    }
    for variable in unknown {
        tracing::warn!(target: LOG_TARGET, "Unknown configuration environment variable: {variable}");
    }
    (env_config, errors)
}

fn normalize_external_domain(value: &mut Value) {
    let Some(Value::String(domain)) = value.pointer_mut("/server/externalDomain") else {
        return;
    };
    if domain.is_empty() {
        return;
    }
    let Ok(url) = url::Url::parse(domain) else {
        return;
    };
    let normalized = if !url.username().is_empty() && url.password().is_some_and(|p| !p.is_empty())
    {
        let host = url.host_str().unwrap_or_default();
        let port = url
            .port()
            .map(|port| format!(":{port}"))
            .unwrap_or_default();
        format!(
            "{}://{}:{}@{host}{port}",
            url.scheme(),
            url.username(),
            url.password().unwrap_or_default()
        )
    } else {
        url.origin().ascii_serialization()
    };
    *domain = normalized;
}

fn add_target_codec(value: &mut Value, accepted: &str, target: &str) {
    let Some(target) = value.pointer(&format!("/ffmpeg/{target}")).cloned() else {
        return;
    };
    if let Some(Value::Array(items)) = value.pointer_mut(&format!("/ffmpeg/{accepted}"))
        && !items.contains(&target)
    {
        items.push(target);
    }
}

pub fn ordered(value: &Value) -> Value {
    let mut out = Value::Object(Map::new());
    for field in FIELDS.iter() {
        if let Some(item) = get_path(value, field.key()) {
            set_path(&mut out, field.key(), item.clone());
        }
    }
    out
}

pub fn build(
    defaults: &Value,
    database: Option<&Value>,
    file: Option<&ConfigFile>,
    overrides: &BTreeMap<String, String>,
) -> Result<Built, String> {
    let mut raw = defaults.clone();
    let mut sources: Vec<Vec<AdminConfigFieldSourceDto>> = FIELDS
        .iter()
        .map(|field| {
            vec![AdminConfigFieldSourceDto {
                source: ConfigSource::Default,
                value: get_path(defaults, field.key())
                    .cloned()
                    .unwrap_or(Value::Null),
            }]
        })
        .collect();

    let database = database.cloned().unwrap_or(Value::Null);
    let database_errors = merge_layer(&mut raw, &mut sources, &database, ConfigSource::Database);
    if !database_errors.is_empty() {
        let mut lines = vec!["Ignoring invalid database config:".to_owned()];
        lines.extend(database_errors);
        tracing::warn!(target: LOG_TARGET, "{}", lines.join("\n"));
    }

    if let Some(file) = file {
        let file_errors = merge_layer(&mut raw, &mut sources, &file.content, ConfigSource::File);
        if !file_errors.is_empty() {
            let mut lines = vec![format!("Invalid config file {}:", file.path)];
            lines.extend(file_errors);
            return Err(lines.join("\n"));
        }
    }

    let (env_config, env_errors) = decode_env(overrides);
    if !env_errors.is_empty() {
        let mut lines = vec!["Invalid config environment variables:".to_owned()];
        lines.extend(env_errors);
        return Err(lines.join("\n"));
    }
    merge_layer(&mut raw, &mut sources, &env_config, ConfigSource::Env);

    let mut issues = match validate_admin_config_dto(&raw) {
        Ok(_) => Vec::new(),
        Err(issues) => issues,
    };
    issues.extend(uncovered_issues(&raw));
    if !issues.is_empty() {
        let mut messages = vec!["Invalid config:".to_owned()];
        messages.extend(
            issues
                .iter()
                .map(|issue| format!("  {}: {}", issue.path.join("."), issue.message)),
        );
        if file.is_some() {
            return Err(messages.join("\n"));
        }
        tracing::error!(target: LOG_TARGET, "Validation error {}", messages.join("\n"));
    }

    let mut value = ordered(&raw);
    normalize_external_domain(&mut value);
    add_target_codec(&mut value, "acceptedVideoCodecs", "targetVideoCodec");
    add_target_codec(&mut value, "acceptedAudioCodecs", "targetAudioCodec");
    let dto = serde_json::from_value(value.clone()).ok();
    Ok(Built {
        value,
        dto,
        sources,
    })
}

pub fn parse_file(text: &str) -> Result<Value, String> {
    if text.trim().is_empty() {
        return Ok(Value::Null);
    }
    let parsed = serde_yaml::from_str::<serde_yaml::Value>(text)
        .map_err(|error| format!("YAMLException: {error}"))?;
    serde_json::to_value(parsed).map_err(|error| format!("YAMLException: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn defaults() -> Value {
        super::super::defaults().as_ref().clone()
    }

    fn overrides(items: &[(&str, &str)]) -> BTreeMap<String, String> {
        items
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect()
    }

    fn file(content: Value) -> ConfigFile {
        ConfigFile {
            path: "immich-config.json".to_owned(),
            content,
        }
    }

    #[test]
    fn defaults_round_trip() {
        let built = build(&defaults(), None, None, &BTreeMap::new());
        let built = built.ok();
        assert!(built.as_ref().is_some_and(|built| built.dto.is_some()));
        assert_eq!(built.map(|built| built.value), Some(ordered(&defaults())));
    }

    #[test]
    fn layers_database_file_env() {
        let database = json!({ "ffmpeg": { "crf": 25 }, "trash": { "days": 10 } });
        let file = file(json!({ "ffmpeg": { "crf": 30, "threads": "42", "twoPass": "false" } }));
        let env = overrides(&[
            ("IMMICH_CONFIG_FFMPEG_CRF", "35"),
            ("IMMICH_CONFIG_TRASH_ENABLED", "false"),
            ("IMMICH_CONFIG_FFMPEG_ACCEPTED_VIDEO_CODECS", "h264, hevc,"),
            ("IMMICH_CONFIG_MACHINE_LEARNING_URLS", "http://ml:3003"),
            ("IMMICH_CONFIG_OAUTH_CLIENT_ID", "\"123\""),
        ]);
        let built = build(&defaults(), Some(&database), Some(&file), &env);
        let Ok(built) = built else {
            panic!("{built:?}");
        };
        let value = &built.value;
        assert_eq!(value.pointer("/ffmpeg/crf"), Some(&json!(35)));
        assert_eq!(value.pointer("/ffmpeg/threads"), Some(&json!(42)));
        assert_eq!(value.pointer("/ffmpeg/twoPass"), Some(&json!(false)));
        assert_eq!(value.pointer("/trash/days"), Some(&json!(10)));
        assert_eq!(value.pointer("/trash/enabled"), Some(&json!(false)));
        assert_eq!(
            value.pointer("/ffmpeg/acceptedVideoCodecs"),
            Some(&json!(["h264", "hevc"]))
        );
        assert_eq!(
            value.pointer("/machineLearning/urls"),
            Some(&json!(["http://ml:3003"]))
        );
        assert_eq!(value.pointer("/oauth/clientId"), Some(&json!("\"123\"")));
        let crf = FIELDS
            .iter()
            .position(|field| field.key() == "ffmpeg.crf")
            .and_then(|index| built.sources.get(index))
            .map(|sources| {
                sources
                    .iter()
                    .map(|source| (source.source, source.value.clone()))
                    .collect::<Vec<_>>()
            });
        assert_eq!(
            crf,
            Some(vec![
                (ConfigSource::Default, json!(23)),
                (ConfigSource::Database, json!(25)),
                (ConfigSource::File, json!(30)),
                (ConfigSource::Env, json!(35)),
            ])
        );
    }

    #[test]
    fn env_errors() {
        for (variable, value, reason) in [
            (
                "IMMICH_CONFIG_USER_DELETE_DELAY",
                "0",
                "Too small: expected number to be >=1",
            ),
            (
                "IMMICH_CONFIG_FFMPEG_CRF",
                "99",
                "Too big: expected number to be <=51",
            ),
            (
                "IMMICH_CONFIG_FFMPEG_CRF",
                "abc",
                "Invalid input: expected number, received NaN",
            ),
            (
                "IMMICH_CONFIG_FFMPEG_ACCEPTED_VIDEO_CODECS",
                "h264,nope",
                "[1] Invalid option: expected one of \"h264\"|\"hevc\"|\"vp9\"|\"av1\"",
            ),
            (
                "IMMICH_CONFIG_TRASH_ENABLED",
                "yes",
                "Invalid input: expected boolean, received string",
            ),
        ] {
            let result = build(&defaults(), None, None, &overrides(&[(variable, value)]));
            assert_eq!(
                result.err(),
                Some(format!(
                    "Invalid config environment variables:\n  {variable}={value}: {reason}"
                ))
            );
        }
    }

    #[test]
    fn invalid_database_values_are_dropped() {
        let database = json!({ "user": { "deleteDelay": 0 }, "trash": { "days": 10 } });
        let built = build(&defaults(), Some(&database), None, &BTreeMap::new()).ok();
        let value = built.map(|built| built.value);
        assert_eq!(
            value
                .as_ref()
                .and_then(|value| value.pointer("/user/deleteDelay")),
            Some(&json!(7))
        );
        assert_eq!(
            value
                .as_ref()
                .and_then(|value| value.pointer("/trash/days")),
            Some(&json!(10))
        );
    }

    #[test]
    fn file_errors() {
        let cases = [
            (
                json!({ "ffmpeg": { "crf": 99 } }),
                "Invalid config file immich-config.json:\n  ffmpeg.crf=99: Too big: expected number to be <=51".to_owned(),
            ),
            (
                json!({ "notifications": { "smtp": { "transport": { "password": 5 } } } }),
                "Invalid config file immich-config.json:\n  notifications.smtp.transport.password=****: Invalid input: expected string, received number".to_owned(),
            ),
            (
                json!({ "ffmpeg": { "crf": "x".repeat(200) } }),
                format!(
                    "Invalid config file immich-config.json:\n  ffmpeg.crf=\"{}…: Invalid input: expected number, received NaN",
                    "x".repeat(99)
                ),
            ),
            (
                json!({ "passkey": { "domain": "https://immich.example", "additionalDomains": ["https://immich.example"] } }),
                "Invalid config:\n  passkey: The passkey domain is always allowed and must not be listed as an additional domain".to_owned(),
            ),
            (
                json!({ "oauth": { "issuerUrl": "accounts.google.com" } }),
                "Invalid config file immich-config.json:\n  oauth.issuerUrl=\"accounts.google.com\": Issuer URL must be an empty string or a valid URL".to_owned(),
            ),
            (
                json!({ "library": { "scan": { "cronExpression": "foo" } } }),
                "Invalid config file immich-config.json:\n  library.scan.cronExpression=\"foo\": Invalid cron expression. Unknown alias: foo".to_owned(),
            ),
            (
                json!({ "oauth": { "enabled": "invalid" } }),
                "Invalid config file immich-config.json:\n  oauth.enabled=\"invalid\": Invalid input: expected boolean, received string".to_owned(),
            ),
        ];
        for (content, expected) in cases {
            let result = build(&defaults(), None, Some(&file(content)), &BTreeMap::new());
            assert_eq!(result.err(), Some(expected));
        }
    }

    #[test]
    fn external_domain_and_codecs() {
        for (input, expected) in [
            ("https://demo.immich.app/", "https://demo.immich.app"),
            ("https://demo.immich.app:42", "https://demo.immich.app:42"),
            (
                "https://user:password@example.com:123",
                "https://user:password@example.com:123",
            ),
        ] {
            let file = file(json!({
                "server": { "externalDomain": input },
                "ffmpeg": { "targetVideoCodec": "hevc", "acceptedVideoCodecs": ["h264"] }
            }));
            let value = build(&defaults(), None, Some(&file), &BTreeMap::new())
                .ok()
                .map(|built| built.value);
            assert_eq!(
                value
                    .as_ref()
                    .and_then(|value| value.pointer("/server/externalDomain")),
                Some(&json!(expected))
            );
            assert_eq!(
                value
                    .as_ref()
                    .and_then(|value| value.pointer("/ffmpeg/acceptedVideoCodecs")),
                Some(&json!(["h264", "hevc"]))
            );
        }
    }

    #[test]
    fn every_env_variable_round_trips() {
        let defaults = defaults();
        let env: BTreeMap<String, String> = FIELDS
            .iter()
            .map(|field| {
                let value = get_path(&defaults, field.key())
                    .cloned()
                    .unwrap_or(Value::Null);
                let serialized = match &value {
                    Value::Array(_) | Value::Null => value.to_string(),
                    Value::String(text) => text.clone(),
                    other => other.to_string(),
                };
                (field.env_name.clone(), serialized)
            })
            .collect();
        let built = build(&defaults, None, None, &env);
        assert_eq!(
            built.map(|built| built.value).ok(),
            Some(ordered(&defaults))
        );
    }

    #[test]
    fn yaml_files() {
        let parsed = parse_file("ffmpeg:\n  crf: 30\noauth:\n  autoLaunch: true\n");
        assert_eq!(
            parsed,
            Ok(json!({ "ffmpeg": { "crf": 30 }, "oauth": { "autoLaunch": true } }))
        );
        assert_eq!(parse_file("  \n"), Ok(Value::Null));
        assert!(parse_file("{ \"a\": 1, \"a\": 2 }").is_err());
    }
}
