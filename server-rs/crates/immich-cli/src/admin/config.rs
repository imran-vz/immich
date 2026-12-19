use immich_core::enums::SystemMetadataKey;
use immich_core::env::Env;
use serde_json::{Map, Value};
use sqlx::PgPool;

use super::db;

pub const DEFAULT_EXTERNAL_DOMAIN: &str = "https://my.immich.app";

#[derive(Debug, Clone, Copy)]
pub struct BooleanField {
    pub path: [&'static str; 2],
    pub env_name: &'static str,
    pub default: bool,
}

pub const PASSWORD_LOGIN_ENABLED: BooleanField = BooleanField {
    path: ["passwordLogin", "enabled"],
    env_name: "IMMICH_CONFIG_PASSWORD_LOGIN_ENABLED",
    default: true,
};

pub const OAUTH_ENABLED: BooleanField = BooleanField {
    path: ["oauth", "enabled"],
    env_name: "IMMICH_CONFIG_OAUTH_ENABLED",
    default: false,
};

const EXTERNAL_DOMAIN_PATH: [&str; 2] = ["server", "externalDomain"];
const EXTERNAL_DOMAIN_ENV: &str = "IMMICH_CONFIG_SERVER_EXTERNAL_DOMAIN";

fn lookup<'a>(value: &'a Value, path: &[&str]) -> Option<&'a Value> {
    path.iter()
        .try_fold(value, |current, segment| current.as_object()?.get(*segment))
}

async fn stored_partial(pool: &PgPool) -> Result<Value, sqlx::Error> {
    Ok(
        db::get_system_metadata(pool, SystemMetadataKey::SystemConfig.as_str())
            .await?
            .filter(Value::is_object)
            .unwrap_or_else(|| Value::Object(Map::new())),
    )
}

fn file_config(env: &Env) -> anyhow::Result<Option<Value>> {
    let Some(path) = env.config_file.as_deref().filter(|path| !path.is_empty()) else {
        return Ok(None);
    };
    let text = std::fs::read_to_string(path)
        .map_err(|error| anyhow::anyhow!("Unable to load configuration file: {path}: {error}"))?;
    let value: Value = serde_json::from_str(&text)
        .map_err(|error| anyhow::anyhow!("Unable to load configuration file: {path}: {error}"))?;
    Ok(Some(value))
}

fn is_locked(env: &Env, file: Option<&Value>, path: &[&str], env_name: &str) -> bool {
    env.config_overrides.contains_key(env_name)
        || file.is_some_and(|file| lookup(file, path).is_some())
}

pub fn apply_boolean(partial: &mut Value, field: BooleanField, value: bool) {
    let [section, key] = field.path;
    let Some(root) = partial.as_object_mut() else {
        return;
    };
    if value == field.default {
        let now_empty = match root.get_mut(section).and_then(Value::as_object_mut) {
            Some(object) => {
                object.shift_remove(key);
                object.is_empty()
            }
            None => false,
        };
        if now_empty {
            root.shift_remove(section);
        }
        return;
    }
    let entry = root
        .entry(section)
        .or_insert_with(|| Value::Object(Map::new()));
    if !entry.is_object() {
        *entry = Value::Object(Map::new());
    }
    if let Some(object) = entry.as_object_mut() {
        object.insert(key.to_owned(), Value::Bool(value));
    }
}

pub async fn set_boolean(
    pool: &PgPool,
    env: &Env,
    field: BooleanField,
    value: bool,
) -> anyhow::Result<()> {
    let file = file_config(env)?;
    let mut partial = stored_partial(pool).await?;
    if !is_locked(env, file.as_ref(), &field.path, field.env_name) {
        apply_boolean(&mut partial, field, value);
    }
    db::set_system_metadata(pool, SystemMetadataKey::SystemConfig.as_str(), &partial).await?;
    Ok(())
}

pub fn normalize_external_domain(domain: &str) -> anyhow::Result<String> {
    if domain.is_empty() {
        return Ok(String::new());
    }
    let url = url::Url::parse(domain).map_err(|_| anyhow::anyhow!("Invalid URL"))?;
    match url.password() {
        Some(password) if !url.username().is_empty() => {
            let host = url.host_str().unwrap_or_default();
            let port = url
                .port()
                .map(|port| format!(":{port}"))
                .unwrap_or_default();
            Ok(format!(
                "{}://{}:{password}@{host}{port}",
                url.scheme(),
                url.username()
            ))
        }
        _ => Ok(url.origin().ascii_serialization()),
    }
}

pub async fn external_domain(pool: &PgPool, env: &Env) -> anyhow::Result<String> {
    let mut domain = String::new();
    let partial = stored_partial(pool).await?;
    if let Some(value) = lookup(&partial, &EXTERNAL_DOMAIN_PATH).and_then(Value::as_str) {
        domain = value.to_owned();
    }
    if let Some(file) = file_config(env)?
        && let Some(value) = lookup(&file, &EXTERNAL_DOMAIN_PATH).and_then(Value::as_str)
    {
        domain = value.to_owned();
    }
    if let Some(value) = env.config_overrides.get(EXTERNAL_DOMAIN_ENV) {
        domain = value.clone();
    }
    let domain = normalize_external_domain(&domain)?;
    if domain.is_empty() {
        return Ok(DEFAULT_EXTERNAL_DOMAIN.to_owned());
    }
    Ok(domain)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn patches_like_update_config() {
        let mut partial = json!({ "oauth": { "enabled": true, "issuerUrl": "x" }, "passwordLogin": { "enabled": false } });
        apply_boolean(&mut partial, PASSWORD_LOGIN_ENABLED, true);
        assert_eq!(
            partial,
            json!({ "oauth": { "enabled": true, "issuerUrl": "x" } })
        );
        apply_boolean(&mut partial, OAUTH_ENABLED, false);
        assert_eq!(partial, json!({ "oauth": { "issuerUrl": "x" } }));
        apply_boolean(&mut partial, PASSWORD_LOGIN_ENABLED, false);
        apply_boolean(&mut partial, OAUTH_ENABLED, true);
        assert_eq!(
            partial,
            json!({ "oauth": { "issuerUrl": "x", "enabled": true }, "passwordLogin": { "enabled": false } })
        );
        let mut empty = json!({});
        apply_boolean(&mut empty, OAUTH_ENABLED, false);
        assert_eq!(empty, json!({}));
    }

    #[test]
    fn normalizes_external_domain_like_url() {
        assert_eq!(
            normalize_external_domain("https://photos.example.com/some/path").ok(),
            Some("https://photos.example.com".to_owned())
        );
        assert_eq!(
            normalize_external_domain("https://photos.example.com:443").ok(),
            Some("https://photos.example.com".to_owned())
        );
        assert_eq!(
            normalize_external_domain("http://a:b@host:8080/x").ok(),
            Some("http://a:b@host:8080".to_owned())
        );
        assert_eq!(normalize_external_domain("").ok(), Some(String::new()));
    }
}
