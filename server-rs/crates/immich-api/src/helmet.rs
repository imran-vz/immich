use std::path::Path;
use std::sync::Arc;

use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::Response;
use http::{HeaderMap, HeaderName, HeaderValue};
use immich_core::env::{Env, HelmetFile};
use serde_json::{Map, Value};

const EMBEDDED_HELMET: &str = include_str!("../../../../server/helmet.json");
const DOCKER_HELMET: &str = "/usr/src/app/server/helmet.json";

#[derive(Debug, thiserror::Error)]
pub enum HelmetError {
    #[error("Failed to read helmet file: {0}")]
    Read(String),
    #[error("Failed to read CSP manifest: {0}")]
    Manifest(String),
    #[error("invalid helmet option: {0}")]
    Invalid(String),
}

#[derive(Debug, Clone, Default)]
pub struct Helmet {
    headers: Vec<(HeaderName, HeaderValue)>,
    enabled: bool,
}

fn default_directives() -> Vec<(String, Vec<String>)> {
    [
        ("default-src", vec!["'self'"]),
        ("base-uri", vec!["'self'"]),
        ("font-src", vec!["'self'", "https:", "data:"]),
        ("form-action", vec!["'self'"]),
        ("frame-ancestors", vec!["'self'"]),
        ("img-src", vec!["'self'", "data:"]),
        ("object-src", vec!["'none'"]),
        ("script-src", vec!["'self'"]),
        ("script-src-attr", vec!["'none'"]),
        ("style-src", vec!["'self'", "https:", "'unsafe-inline'"]),
        ("upgrade-insecure-requests", vec![]),
    ]
    .into_iter()
    .map(|(name, values)| {
        (
            name.to_owned(),
            values.into_iter().map(str::to_owned).collect(),
        )
    })
    .collect()
}

fn dashify(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 4);
    for c in name.chars() {
        if c.is_ascii_uppercase() {
            out.push('-');
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

fn string_list(value: &Value) -> Option<Vec<String>> {
    match value {
        Value::String(text) => Some(vec![text.clone()]),
        Value::Array(items) => items
            .iter()
            .map(|item| item.as_str().map(str::to_owned))
            .collect(),
        _ => None,
    }
}

fn csp_value(options: &Map<String, Value>) -> Result<String, HelmetError> {
    let use_defaults = options
        .get("useDefaults")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let mut result = if use_defaults {
        default_directives()
    } else {
        Vec::new()
    };
    if let Some(Value::Object(directives)) = options.get("directives") {
        for (raw_name, raw_value) in directives {
            let name = dashify(raw_name);
            if raw_value.is_null() {
                if name == "default-src" {
                    return Err(HelmetError::Invalid(
                        "Content-Security-Policy needs a default-src".into(),
                    ));
                }
                result.retain(|(existing, _)| existing != &name);
                continue;
            }
            let values = string_list(raw_value).ok_or_else(|| {
                HelmetError::Invalid(format!("invalid directive value for {name}"))
            })?;
            match result.iter_mut().find(|(existing, _)| existing == &name) {
                Some((_, existing)) => *existing = values,
                None => result.push((name, values)),
            }
        }
    }
    if !result.iter().any(|(name, _)| name == "default-src") {
        return Err(HelmetError::Invalid(
            "Content-Security-Policy needs a default-src".into(),
        ));
    }
    Ok(result
        .iter()
        .map(|(name, values)| {
            if values.is_empty() {
                name.clone()
            } else {
                format!("{name} {}", values.join(" "))
            }
        })
        .collect::<Vec<_>>()
        .join(";"))
}

fn option(options: &Map<String, Value>, name: &str) -> Option<Map<String, Value>> {
    match options.get(name) {
        Some(Value::Bool(false)) => None,
        Some(Value::Object(map)) => Some(map.clone()),
        _ => Some(Map::new()),
    }
}

fn string_option(map: &Map<String, Value>, key: &str, default: &str) -> String {
    map.get(key)
        .and_then(Value::as_str)
        .unwrap_or(default)
        .to_owned()
}

fn header_list(options: &Map<String, Value>) -> Result<Vec<(String, String)>, HelmetError> {
    let mut headers = Vec::new();
    if let Some(csp) = option(options, "contentSecurityPolicy") {
        let name = if csp.get("reportOnly").and_then(Value::as_bool) == Some(true) {
            "Content-Security-Policy-Report-Only"
        } else {
            "Content-Security-Policy"
        };
        headers.push((name.to_owned(), csp_value(&csp)?));
    }
    match options.get("crossOriginEmbedderPolicy") {
        None | Some(Value::Bool(false)) => {}
        Some(Value::Object(map)) => headers.push((
            "Cross-Origin-Embedder-Policy".into(),
            string_option(map, "policy", "require-corp"),
        )),
        Some(_) => headers.push(("Cross-Origin-Embedder-Policy".into(), "require-corp".into())),
    }
    if let Some(map) = option(options, "crossOriginOpenerPolicy") {
        headers.push((
            "Cross-Origin-Opener-Policy".into(),
            string_option(&map, "policy", "same-origin"),
        ));
    }
    if let Some(map) = option(options, "crossOriginResourcePolicy") {
        headers.push((
            "Cross-Origin-Resource-Policy".into(),
            string_option(&map, "policy", "same-origin"),
        ));
    }
    if option(options, "originAgentCluster").is_some() {
        headers.push(("Origin-Agent-Cluster".into(), "?1".into()));
    }
    if let Some(map) = option(options, "referrerPolicy") {
        let policy = map
            .get("policy")
            .and_then(string_list)
            .unwrap_or_else(|| vec!["no-referrer".into()]);
        headers.push(("Referrer-Policy".into(), policy.join(",")));
    }
    let hsts_key = if options.contains_key("strictTransportSecurity") {
        "strictTransportSecurity"
    } else {
        "hsts"
    };
    if let Some(map) = option(options, hsts_key) {
        let max_age = map
            .get("maxAge")
            .and_then(Value::as_f64)
            .unwrap_or(31_536_000.0)
            .floor() as i64;
        let mut directives = vec![format!("max-age={max_age}")];
        if map
            .get("includeSubDomains")
            .and_then(Value::as_bool)
            .unwrap_or(true)
        {
            directives.push("includeSubDomains".into());
        }
        if map.get("preload").and_then(Value::as_bool) == Some(true) {
            directives.push("preload".into());
        }
        headers.push(("Strict-Transport-Security".into(), directives.join("; ")));
    }
    let nosniff_key = if options.contains_key("xContentTypeOptions") {
        "xContentTypeOptions"
    } else {
        "noSniff"
    };
    if option(options, nosniff_key).is_some() {
        headers.push(("X-Content-Type-Options".into(), "nosniff".into()));
    }
    let dns_key = if options.contains_key("xDnsPrefetchControl") {
        "xDnsPrefetchControl"
    } else {
        "dnsPrefetchControl"
    };
    if let Some(map) = option(options, dns_key) {
        let allow = map.get("allow").and_then(Value::as_bool) == Some(true);
        headers.push((
            "X-DNS-Prefetch-Control".into(),
            if allow { "on" } else { "off" }.into(),
        ));
    }
    let download_key = if options.contains_key("xDownloadOptions") {
        "xDownloadOptions"
    } else {
        "ieNoOpen"
    };
    if option(options, download_key).is_some() {
        headers.push(("X-Download-Options".into(), "noopen".into()));
    }
    let frame_key = if options.contains_key("xFrameOptions") {
        "xFrameOptions"
    } else {
        "frameguard"
    };
    if let Some(map) = option(options, frame_key) {
        let action = string_option(&map, "action", "sameorigin").to_ascii_uppercase();
        let value = match action.as_str() {
            "DENY" => "DENY",
            _ => "SAMEORIGIN",
        };
        headers.push(("X-Frame-Options".into(), value.into()));
    }
    let policies_key = if options.contains_key("xPermittedCrossDomainPolicies") {
        "xPermittedCrossDomainPolicies"
    } else {
        "permittedCrossDomainPolicies"
    };
    if let Some(map) = option(options, policies_key) {
        headers.push((
            "X-Permitted-Cross-Domain-Policies".into(),
            string_option(&map, "permittedPolicies", "none"),
        ));
    }
    let xss_key = if options.contains_key("xXssProtection") {
        "xXssProtection"
    } else {
        "xssFilter"
    };
    if option(options, xss_key).is_some() {
        headers.push(("X-XSS-Protection".into(), "0".into()));
    }
    Ok(headers)
}

pub fn apply_csp_hashes(config: &mut Value, manifest: &Map<String, Value>) {
    let Some(Value::Object(directives)) = config.pointer_mut("/contentSecurityPolicy/directives")
    else {
        return;
    };
    for (directive, hashes) in manifest {
        let Some(Value::Array(sources)) = directives.get_mut(directive) else {
            continue;
        };
        if sources
            .iter()
            .any(|source| source.as_str() == Some("'unsafe-inline'"))
        {
            continue;
        }
        if let Value::Array(hashes) = hashes {
            sources.extend(hashes.iter().cloned());
        }
    }
}

fn read_config(env: &Env) -> Result<Option<Value>, HelmetError> {
    let text = match &env.helmet_file {
        HelmetFile::Disabled => return Ok(None),
        HelmetFile::Default => {
            std::fs::read_to_string(DOCKER_HELMET).unwrap_or_else(|_| EMBEDDED_HELMET.to_owned())
        }
        HelmetFile::Path(path) => {
            std::fs::read_to_string(path).map_err(|_| HelmetError::Read(path.clone()))?
        }
    };
    let source = match &env.helmet_file {
        HelmetFile::Path(path) => path.clone(),
        _ => DOCKER_HELMET.to_owned(),
    };
    let mut config: Value = serde_json::from_str(&text).map_err(|_| HelmetError::Read(source))?;

    let has_directives = config
        .pointer("/contentSecurityPolicy/directives")
        .is_some_and(Value::is_object);
    let web_root = Path::new(&env.resource_paths.web.root);
    let manifest_file = web_root.join(".csp.json");
    if has_directives && web_root.join("index.html").exists() && manifest_file.exists() {
        let manifest: Value = std::fs::read_to_string(&manifest_file)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .ok_or_else(|| HelmetError::Manifest(manifest_file.display().to_string()))?;
        if let Value::Object(manifest) = manifest {
            apply_csp_hashes(&mut config, &manifest);
        }
    }
    Ok(Some(config))
}

impl Helmet {
    pub fn from_env(env: &Env) -> Result<Self, HelmetError> {
        match read_config(env)? {
            Some(config) => Self::from_config(&config),
            None => Ok(Self::default()),
        }
    }

    pub fn from_config(config: &Value) -> Result<Self, HelmetError> {
        let empty = Map::new();
        let options = config.as_object().unwrap_or(&empty);
        let headers = header_list(options)?
            .into_iter()
            .filter_map(|(name, value)| {
                Some((
                    HeaderName::from_bytes(name.to_ascii_lowercase().as_bytes()).ok()?,
                    HeaderValue::from_str(&value).ok()?,
                ))
            })
            .collect();
        Ok(Self {
            headers,
            enabled: true,
        })
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn headers(&self) -> &[(HeaderName, HeaderValue)] {
        &self.headers
    }

    pub fn apply(&self, response: &mut Response) {
        let headers = response.headers_mut();
        if !self.enabled {
            if !headers.contains_key("x-powered-by") {
                headers.insert("x-powered-by", HeaderValue::from_static("Express"));
            }
            return;
        }
        let mut merged = HeaderMap::with_capacity(headers.len() + self.headers.len());
        for (name, value) in &self.headers {
            if !headers.contains_key(name) {
                merged.insert(name.clone(), value.clone());
            } else {
                for value in headers.get_all(name) {
                    merged.append(name.clone(), value.clone());
                }
            }
        }
        let mut current = None;
        for (name, value) in std::mem::take(headers) {
            if let Some(name) = name {
                current = Some(name);
            }
            if let Some(name) = &current
                && !self.headers.iter().any(|(helmet, _)| helmet == name)
            {
                merged.append(name.clone(), value);
            }
        }
        *headers = merged;
    }
}

pub async fn layer(State(helmet): State<Arc<Helmet>>, request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    helmet.apply(&mut response);
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header(helmet: &Helmet, name: &str) -> Option<String> {
        helmet
            .headers()
            .iter()
            .find(|(key, _)| key.as_str() == name)
            .and_then(|(_, value)| value.to_str().ok())
            .map(str::to_owned)
    }

    #[test]
    fn immich_helmet_json() {
        let mut config: Value = match serde_json::from_str(EMBEDDED_HELMET) {
            Ok(config) => config,
            Err(error) => panic!("{error}"),
        };
        let manifest = serde_json::json!({ "script-src": ["'sha256-a'"], "style-src": ["'sha256-b'"], "style-src-attr": ["'sha256-c'"] });
        if let Value::Object(manifest) = manifest {
            apply_csp_hashes(&mut config, &manifest);
        }
        let helmet = match Helmet::from_config(&config) {
            Ok(helmet) => helmet,
            Err(error) => panic!("{error}"),
        };
        assert_eq!(
            header(&helmet, "content-security-policy").as_deref(),
            Some(
                "default-src 'self';base-uri 'self';font-src 'self' https: data:;form-action 'self';frame-ancestors 'self';img-src 'self' data: blob:;object-src 'none';script-src 'self' 'wasm-unsafe-eval' https://www.gstatic.com 'sha256-a';script-src-attr 'none';style-src 'self' 'sha256-b';style-src-attr 'unsafe-inline';media-src 'self' data: blob:;connect-src 'self' blob: https://pay.futo.org https://static.immich.cloud https://tiles.immich.cloud;worker-src 'self' blob:;frame-src 'self'"
            )
        );
        assert_eq!(
            header(&helmet, "strict-transport-security").as_deref(),
            Some("max-age=31536000")
        );
        assert_eq!(
            header(&helmet, "referrer-policy").as_deref(),
            Some("same-origin")
        );
        let names: Vec<&str> = helmet
            .headers()
            .iter()
            .map(|(name, _)| name.as_str())
            .collect();
        assert_eq!(
            names,
            vec![
                "content-security-policy",
                "cross-origin-opener-policy",
                "cross-origin-resource-policy",
                "origin-agent-cluster",
                "referrer-policy",
                "strict-transport-security",
                "x-content-type-options",
                "x-dns-prefetch-control",
                "x-download-options",
                "x-frame-options",
                "x-permitted-cross-domain-policies",
                "x-xss-protection",
            ]
        );
    }
}
