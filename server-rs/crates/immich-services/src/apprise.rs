use std::time::Duration;

use base64::Engine;
use immich_core::error::{ApiError, ApiResult};
use immich_openapi::AdminConfigAppriseDto;
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use serde::Serialize;
use serde_json::{Map, Value};

const LOG_TARGET: &str = "AppriseRepository";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppriseOptions {
    pub url: String,
    pub config_id: String,
    pub username: String,
    pub password: String,
    pub timeout: i64,
}

impl From<&AdminConfigAppriseDto> for AppriseOptions {
    fn from(dto: &AdminConfigAppriseDto) -> Self {
        Self {
            url: dto.url.clone(),
            config_id: dto.config_id.clone(),
            username: dto.username.clone(),
            password: dto.password.clone(),
            timeout: dto.timeout,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct AppriseRequest<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    urls: Option<&'a [String]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tag: Option<&'a str>,
    title: &'a str,
    body: &'a str,
    #[serde(rename = "type")]
    kind: &'a str,
    format: &'a str,
}

fn component(value: &str) -> String {
    const COMPONENT: &percent_encoding::AsciiSet = &NON_ALPHANUMERIC
        .remove(b'-')
        .remove(b'_')
        .remove(b'.')
        .remove(b'!')
        .remove(b'~')
        .remove(b'*')
        .remove(b'\'')
        .remove(b'(')
        .remove(b')');
    utf8_percent_encode(value, COMPONENT).to_string()
}

fn fail(route: &str, message: String) -> ApiError {
    tracing::error!(target: LOG_TARGET, "Apprise {route} request failed: {message}");
    ApiError::bad_request(message)
}

fn failures(details: Option<&Value>) -> Vec<String> {
    details
        .and_then(Value::as_array)
        .map(|lines| {
            lines
                .iter()
                .filter_map(Value::as_array)
                .filter(|line| {
                    line.first()
                        .and_then(Value::as_str)
                        .is_some_and(|level| level == "ERROR" || level == "WARNING")
                })
                .map(|line| match line.get(2) {
                    Some(Value::String(text)) => text.clone(),
                    Some(Value::Null) => "null".to_owned(),
                    Some(other) => other.to_string(),
                    None => "undefined".to_owned(),
                })
                .collect()
        })
        .unwrap_or_default()
}

fn error_message(
    status: u16,
    status_text: &str,
    body: &Map<String, Value>,
    retry_after: Option<&str>,
) -> String {
    let reason = match body.get("error") {
        Some(Value::String(error)) if !error.is_empty() => error.as_str(),
        _ => status_text,
    };
    if (300..400).contains(&status) {
        return "Unexpected redirect, check the URL".to_owned();
    }
    match status {
        400 => return format!("Request rejected: {reason}"),
        401 => return "Wrong username or password".to_owned(),
        403 => return format!("Access denied: {reason}"),
        404 => return "No configuration found for this config ID".to_owned(),
        417 => return format!("Server problem: {reason}"),
        424 => {
            let failures = failures(body.get("details"));
            let suffix = if failures.is_empty() {
                String::new()
            } else {
                format!(": {}", failures.join("; "))
            };
            return format!("Some services failed{suffix}");
        }
        _ => {}
    }
    if status >= 500 {
        let suffix = retry_after
            .filter(|value| !value.is_empty())
            .map(|value| format!(", retry after {value}s"))
            .unwrap_or_default();
        return format!("Server error ({status}){suffix}");
    }
    format!("Unexpected response ({status}): {reason}")
}

const FETCH_BAD_PORTS: &[u16] = &[
    1, 7, 9, 11, 13, 15, 17, 19, 20, 21, 22, 23, 25, 37, 42, 43, 53, 69, 77, 79, 87, 95, 101, 102,
    103, 104, 109, 110, 111, 113, 115, 117, 119, 123, 135, 137, 139, 143, 161, 179, 389, 427, 465,
    512, 513, 514, 515, 526, 530, 531, 532, 540, 548, 554, 556, 563, 587, 601, 636, 989, 990, 993,
    995, 1719, 1720, 1723, 2049, 3659, 4045, 4190, 5060, 5061, 6000, 6566, 6665, 6666, 6667, 6668,
    6669, 6679, 6697, 10080,
];

fn is_blocked_port(url: &url::Url) -> bool {
    url.port_or_known_default()
        .is_some_and(|port| FETCH_BAD_PORTS.contains(&port))
}

fn connect_code(error: &reqwest::Error) -> Option<&'static str> {
    let mut source: Option<&dyn std::error::Error> = Some(error);
    while let Some(inner) = source {
        if let Some(io) = inner.downcast_ref::<std::io::Error>() {
            use std::io::ErrorKind;
            match io.kind() {
                ErrorKind::ConnectionRefused => return Some("ECONNREFUSED"),
                ErrorKind::ConnectionReset => return Some("ECONNRESET"),
                ErrorKind::HostUnreachable => return Some("EHOSTUNREACH"),
                ErrorKind::NetworkUnreachable => return Some("ENETUNREACH"),
                _ => {}
            }
        }
        let text = inner.to_string();
        if text.contains("dns error") || text.contains("failed to lookup address") {
            return Some("ENOTFOUND");
        }
        source = inner.source();
    }
    None
}

async fn request(
    options: &AppriseOptions,
    route: &str,
    payload: Option<AppriseRequest<'_>>,
) -> ApiResult<Map<String, Value>> {
    if options.url.is_empty() {
        return Err(ApiError::bad_request("URL is required"));
    }
    let base = if options.url.ends_with('/') {
        options.url.clone()
    } else {
        format!("{}/", options.url)
    };
    let host = url::Url::parse(&options.url)
        .ok()
        .and_then(|url| {
            url.host_str().map(|host| match url.port() {
                Some(port) => format!("{host}:{port}"),
                None => host.to_owned(),
            })
        })
        .unwrap_or_else(|| "the Apprise server".to_owned());
    let cannot_connect = |code: Option<&str>| {
        fail(
            route,
            format!(
                "Cannot connect to {host}{}",
                code.map(|code| format!(" ({code})")).unwrap_or_default()
            ),
        )
    };
    let target = url::Url::parse(&base)
        .and_then(|base| base.join(route))
        .map_err(|_| cannot_connect(None))?;
    if is_blocked_port(&target) {
        return Err(cannot_connect(None));
    }

    let timeout = Duration::from_millis(u64::try_from(options.timeout.max(0)).unwrap_or(0) * 1000);
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(timeout)
        .build()
        .map_err(ApiError::internal)?;
    let mut builder = match &payload {
        Some(payload) => client.post(target).json(payload),
        None => client.get(target),
    }
    .header("Accept", "application/json");
    if !options.config_id.is_empty() {
        builder = builder.header("X-Apprise-Config-ID", options.config_id.clone());
    }
    if !options.username.is_empty() || !options.password.is_empty() {
        let credentials = base64::engine::general_purpose::STANDARD
            .encode(format!("{}:{}", options.username, options.password));
        builder = builder.header("Authorization", format!("Basic {credentials}"));
    }

    let response = match builder.send().await {
        Ok(response) => response,
        Err(error) if error.is_timeout() => {
            return Err(fail(
                route,
                format!("No response within {}s", options.timeout),
            ));
        }
        Err(error) => return Err(cannot_connect(connect_code(&error))),
    };
    let status = response.status();
    let retry_after = response
        .headers()
        .get("retry-after")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let text = match response.text().await {
        Ok(text) => text,
        Err(error) if error.is_timeout() => {
            return Err(fail(
                route,
                format!("No response within {}s", options.timeout),
            ));
        }
        Err(error) => return Err(cannot_connect(connect_code(&error))),
    };
    let body = match serde_json::from_str::<Value>(&text) {
        Ok(Value::Object(map)) => map,
        _ => Map::new(),
    };
    if !status.is_success() {
        return Err(fail(
            route,
            error_message(
                status.as_u16(),
                status.canonical_reason().unwrap_or_default(),
                &body,
                retry_after.as_deref(),
            ),
        ));
    }
    tracing::debug!(target: LOG_TARGET, "Apprise {route} request succeeded with status {}", status.as_u16());
    Ok(body)
}

pub async fn verify(options: &AppriseOptions) -> ApiResult<()> {
    let response = request(options, "status", None).await?;
    if response.get("stateless_enabled") == Some(&Value::Bool(false)) {
        return Err(fail(
            "status",
            "Stateless notifications are turned off on the Apprise server".to_owned(),
        ));
    }
    if response.get("privilege").and_then(Value::as_str) != Some("user") {
        return Ok(());
    }
    let auth = request(options, "auth", None).await?;
    if let Some(access) = auth.get("access").and_then(Value::as_str)
        && !access.is_empty()
        && access != "user"
    {
        return Err(fail(
            "auth",
            format!("Stateless notifications are not allowed for this login (access: {access})"),
        ));
    }
    Ok(())
}

pub async fn notify(
    options: &AppriseOptions,
    title: &str,
    body: &str,
    urls: &[String],
    kind: &str,
) -> ApiResult<()> {
    request(
        options,
        "notify",
        Some(AppriseRequest {
            urls: Some(urls),
            tag: None,
            title,
            body,
            kind,
            format: "text",
        }),
    )
    .await?;
    Ok(())
}

pub async fn notify_tag(
    options: &AppriseOptions,
    title: &str,
    body: &str,
    tag: &str,
    kind: &str,
) -> ApiResult<()> {
    request(
        options,
        &format!("notify/{}", component(&options.config_id)),
        Some(AppriseRequest {
            urls: None,
            tag: Some(tag),
            title,
            body,
            kind,
            format: "text",
        }),
    )
    .await?;
    Ok(())
}

pub async fn get_tags(options: &AppriseOptions) -> ApiResult<Vec<String>> {
    let response = request(
        options,
        &format!("json/urls/{}?privacy=1", component(&options.config_id)),
        None,
    )
    .await?;
    Ok(match response.get("tags") {
        Some(Value::Array(tags)) => tags
            .iter()
            .map(|tag| match tag {
                Value::String(text) => text.clone(),
                Value::Null => "null".to_owned(),
                other => other.to_string(),
            })
            .collect(),
        _ => Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_messages_match_node() {
        let empty = Map::new();
        assert_eq!(
            error_message(302, "Found", &empty, None),
            "Unexpected redirect, check the URL"
        );
        assert_eq!(
            error_message(401, "Unauthorized", &empty, None),
            "Wrong username or password"
        );
        assert_eq!(
            error_message(503, "Service Unavailable", &empty, Some("30")),
            "Server error (503), retry after 30s"
        );
        let mut body = Map::new();
        body.insert(
            "details".to_owned(),
            serde_json::json!([
                ["ERROR", "t", "bad url"],
                ["INFO", "t", "ok"],
                ["WARNING", "t", "slow"]
            ]),
        );
        assert_eq!(
            error_message(424, "Failed Dependency", &body, None),
            "Some services failed: bad url; slow"
        );
        body.insert("error".to_owned(), Value::String("nope".to_owned()));
        assert_eq!(
            error_message(400, "Bad Request", &body, None),
            "Request rejected: nope"
        );
        assert_eq!(component("a b/c"), "a%20b%2Fc");
    }
}
