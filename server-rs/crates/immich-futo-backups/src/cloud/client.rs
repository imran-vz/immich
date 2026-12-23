use std::time::Duration;

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use serde_json::Value;

use crate::client_headers::client_headers;
use crate::enums::CookieName;
use crate::error::{FutoError, FutoResult, UpstreamError};
use crate::restic::AbortSignal;

const URI_COMPONENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'!')
    .remove(b'~')
    .remove(b'*')
    .remove(b'\'')
    .remove(b'(')
    .remove(b')');

const SUCCESS_CODES: [u16; 4] = [200, 201, 202, 204];

pub fn encode_uri_component(text: &str) -> String {
    utf8_percent_encode(text, URI_COMPONENT).to_string()
}

pub fn join_url(base: &str, path: &str) -> String {
    let parts: Vec<&str> = [base, path]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect();
    let count = parts.len();
    parts
        .into_iter()
        .enumerate()
        .map(|(index, part)| {
            let part = if index == 0 {
                part
            } else {
                part.trim_start_matches('/')
            };
            if index == count - 1 {
                part
            } else {
                part.trim_end_matches('/')
            }
        })
        .collect::<Vec<_>>()
        .join("/")
}

pub fn query(pairs: &[(&str, Option<String>)]) -> String {
    let joined = pairs
        .iter()
        .filter_map(|(key, value)| {
            value.as_ref().map(|value| {
                format!(
                    "{}={}",
                    encode_uri_component(key),
                    encode_uri_component(value)
                )
            })
        })
        .collect::<Vec<_>>()
        .join("&");
    if joined.is_empty() {
        String::new()
    } else {
        format!("?{joined}")
    }
}

#[derive(Clone, Default)]
pub struct ApiOptions {
    pub base_url: String,
    pub access_token: Option<String>,
    pub timeout: Option<Duration>,
    pub signal: Option<AbortSignal>,
}

impl ApiOptions {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            ..Self::default()
        }
    }

    pub fn with_token(base_url: impl Into<String>, token: &str) -> Self {
        Self {
            base_url: base_url.into(),
            access_token: Some(token.to_owned()),
            ..Self::default()
        }
    }

    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    pub fn signal(mut self, signal: Option<AbortSignal>) -> Self {
        self.signal = signal;
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PreparedRequest {
    pub method: reqwest::Method,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Json,
    Text,
}

fn insert(headers: &mut Vec<(String, String)>, name: &str, value: String) {
    let name = name.to_ascii_lowercase();
    if let Some(existing) = headers.iter_mut().find(|(existing, _)| *existing == name) {
        existing.1 = value;
    } else {
        headers.push((name, value));
    }
}

pub fn node_default_headers() -> Vec<(String, String)> {
    match crate::client_headers::fetch_user_agent() {
        Some(user_agent) => vec![
            ("accept".to_owned(), "*/*".to_owned()),
            ("accept-language".to_owned(), "*".to_owned()),
            ("user-agent".to_owned(), user_agent),
            ("accept-encoding".to_owned(), "gzip, deflate".to_owned()),
        ],
        None => vec![
            ("accept".to_owned(), "*/*".to_owned()),
            ("accept-language".to_owned(), "*".to_owned()),
            ("sec-fetch-mode".to_owned(), "cors".to_owned()),
            ("user-agent".to_owned(), "node".to_owned()),
            ("accept-encoding".to_owned(), "gzip, deflate".to_owned()),
        ],
    }
}

pub fn prepare(
    options: &ApiOptions,
    method: reqwest::Method,
    path: &str,
    body: Option<&Value>,
    kind: Kind,
) -> PreparedRequest {
    let mut headers = node_default_headers();
    for (name, value) in client_headers() {
        insert(&mut headers, name, value);
    }
    if kind == Kind::Json {
        insert(&mut headers, "accept", "application/json".to_owned());
    }
    if let Some(token) = &options.access_token {
        insert(
            &mut headers,
            "cookie",
            format!("{}={token}", CookieName::YuccaAccessToken.as_str()),
        );
    }
    if body.is_some() {
        insert(&mut headers, "content-type", "application/json".to_owned());
    }
    let body = body
        .filter(|body| !body.is_null())
        .map(crate::js::stringify);
    PreparedRequest {
        method,
        url: join_url(&options.base_url, path),
        headers,
        body,
    }
}

pub fn fetch_failed() -> FutoError {
    FutoError::Js {
        name: "TypeError".to_owned(),
        message: "fetch failed".to_owned(),
    }
}

pub fn timeout_error() -> FutoError {
    FutoError::Js {
        name: "TimeoutError".to_owned(),
        message: "The operation was aborted due to timeout".to_owned(),
    }
}

pub fn client() -> reqwest::Client {
    reqwest::Client::builder().build().unwrap_or_default()
}

pub fn header_map(headers: &[(String, String)]) -> HeaderMap {
    let mut map = HeaderMap::new();
    for (name, value) in headers {
        if let (Ok(name), Ok(value)) = (
            HeaderName::from_bytes(name.as_bytes()),
            HeaderValue::from_str(value),
        ) {
            map.insert(name, value);
        }
    }
    map
}

pub struct RawResponse {
    pub status: u16,
    pub content_type: Option<String>,
    pub text: String,
}

pub async fn send_raw(
    http: &reqwest::Client,
    request: reqwest::RequestBuilder,
    timeout: Option<Duration>,
    signal: Option<&AbortSignal>,
) -> FutoResult<RawResponse> {
    let _ = http;
    let work = async {
        let response = request.send().await.map_err(|_| fetch_failed())?;
        let status = response.status().as_u16();
        let content_type = response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        let text = response.text().await.unwrap_or_default();
        Ok(RawResponse {
            status,
            content_type,
            text,
        })
    };
    let timed = async {
        match timeout {
            Some(timeout) => tokio::time::timeout(timeout, work)
                .await
                .unwrap_or_else(|_| Err(timeout_error())),
            None => work.await,
        }
    };
    match signal {
        Some(signal) => {
            tokio::select! {
                result = timed => result,
                () = signal.cancelled() => Err(signal.reason()),
            }
        }
        None => timed.await,
    }
}

pub async fn execute(
    prepared: PreparedRequest,
    options: &ApiOptions,
    kind: Kind,
) -> FutoResult<Value> {
    let http = client();
    let mut request = http
        .request(prepared.method.clone(), &prepared.url)
        .headers(header_map(&prepared.headers));
    if let Some(body) = prepared.body {
        request = request.body(body);
    }
    let response = send_raw(&http, request, options.timeout, options.signal.as_ref()).await?;
    let is_json = kind == Kind::Json
        && response
            .content_type
            .as_deref()
            .is_some_and(|content_type| content_type.contains("json"));
    let data = if is_json {
        if response.text.is_empty() {
            Value::Null
        } else {
            serde_json::from_str(&response.text)?
        }
    } else {
        Value::String(response.text)
    };
    if SUCCESS_CODES.contains(&response.status) {
        return Ok(data);
    }
    Err(FutoError::Upstream(Box::new(UpstreamError {
        status: response.status,
        message: format!("Error: {}", response.status),
        data,
    })))
}

async fn call(
    options: &ApiOptions,
    method: reqwest::Method,
    path: &str,
    body: Option<&Value>,
    kind: Kind,
) -> FutoResult<Value> {
    let prepared = prepare(options, method, path, body, kind);
    execute(prepared, options, kind).await
}

use reqwest::Method;

pub async fn get_auth(options: &ApiOptions) -> FutoResult<Value> {
    call(options, Method::GET, "/api/auth", None, Kind::Json).await
}

pub async fn oidc_device_authorize(options: &ApiOptions) -> FutoResult<Value> {
    call(
        options,
        Method::POST,
        "/api/auth/oidc/device/authorize",
        None,
        Kind::Json,
    )
    .await
}

pub async fn oidc_device_token(body: &Value, options: &ApiOptions) -> FutoResult<Value> {
    call(
        options,
        Method::POST,
        "/api/auth/oidc/device/token",
        Some(body),
        Kind::Json,
    )
    .await
}

pub async fn oidc_device_identity(body: &Value, options: &ApiOptions) -> FutoResult<Value> {
    call(
        options,
        Method::POST,
        "/api/auth/oidc/device/identity/token",
        Some(body),
        Kind::Json,
    )
    .await
}

pub async fn create_ticket(body: &Value, options: &ApiOptions) -> FutoResult<Value> {
    call(
        options,
        Method::POST,
        "/api/auth/ticket",
        Some(body),
        Kind::Json,
    )
    .await
}

pub async fn get_billing(options: &ApiOptions) -> FutoResult<Value> {
    call(options, Method::GET, "/api/billing", None, Kind::Json).await
}

pub async fn get_billing_pricing(options: &ApiOptions) -> FutoResult<Value> {
    call(
        options,
        Method::GET,
        "/api/billing/pricing",
        None,
        Kind::Json,
    )
    .await
}

pub async fn get_billing_countries(options: &ApiOptions) -> FutoResult<Value> {
    call(
        options,
        Method::GET,
        "/api/billing/countries",
        None,
        Kind::Json,
    )
    .await
}

pub async fn start_billing_checkout(body: &Value, options: &ApiOptions) -> FutoResult<Value> {
    call(
        options,
        Method::POST,
        "/api/billing/checkout",
        Some(body),
        Kind::Json,
    )
    .await
}

pub async fn create_billing_subscription(body: &Value, options: &ApiOptions) -> FutoResult<Value> {
    call(
        options,
        Method::POST,
        "/api/billing/subscription",
        Some(body),
        Kind::Json,
    )
    .await
}

pub async fn confirm_billing_subscription(body: &Value, options: &ApiOptions) -> FutoResult<Value> {
    call(
        options,
        Method::POST,
        "/api/billing/subscription/confirm",
        Some(body),
        Kind::Json,
    )
    .await
}

pub async fn start_billing_payment_method(options: &ApiOptions) -> FutoResult<Value> {
    call(
        options,
        Method::POST,
        "/api/billing/payment-method/start",
        None,
        Kind::Json,
    )
    .await
}

pub async fn replace_billing_payment_method(
    body: &Value,
    options: &ApiOptions,
) -> FutoResult<Value> {
    call(
        options,
        Method::POST,
        "/api/billing/payment-method/replace",
        Some(body),
        Kind::Json,
    )
    .await
}

pub async fn finish_billing_payment_method(
    body: &Value,
    options: &ApiOptions,
) -> FutoResult<Value> {
    call(
        options,
        Method::POST,
        "/api/billing/payment-method/finish",
        Some(body),
        Kind::Json,
    )
    .await
}

pub async fn list_connections(options: &ApiOptions) -> FutoResult<Value> {
    call(options, Method::GET, "/api/connections", None, Kind::Json).await
}

pub async fn adopt_repositories(id: &str, body: &Value, options: &ApiOptions) -> FutoResult<Value> {
    let path = format!("/api/connections/{}/adopt", encode_uri_component(id));
    call(options, Method::POST, &path, Some(body), Kind::Text).await
}

pub async fn submit_metric_backup_start(
    repository_id: &str,
    options: &ApiOptions,
) -> FutoResult<Value> {
    let path = format!(
        "/api/metrics/submit/{}/backup/start",
        encode_uri_component(repository_id)
    );
    call(options, Method::POST, &path, None, Kind::Text).await
}

pub async fn submit_metric_backup_end(
    repository_id: &str,
    body: &Value,
    options: &ApiOptions,
) -> FutoResult<Value> {
    let path = format!(
        "/api/metrics/submit/{}/backup/end",
        encode_uri_component(repository_id)
    );
    call(options, Method::POST, &path, Some(body), Kind::Text).await
}

pub async fn submit_metric_repository_size(
    repository_id: &str,
    body: &Value,
    options: &ApiOptions,
) -> FutoResult<Value> {
    let path = format!(
        "/api/metrics/submit/{}/size",
        encode_uri_component(repository_id)
    );
    call(options, Method::PATCH, &path, Some(body), Kind::Text).await
}

pub async fn submit_structured_log(body: &Value, options: &ApiOptions) -> FutoResult<Value> {
    call(
        options,
        Method::POST,
        "/api/metrics/submit/log",
        Some(body),
        Kind::Text,
    )
    .await
}

pub async fn create_repository(body: &Value, options: &ApiOptions) -> FutoResult<Value> {
    call(
        options,
        Method::POST,
        "/api/repository",
        Some(body),
        Kind::Json,
    )
    .await
}

pub async fn get_repositories(options: &ApiOptions) -> FutoResult<Value> {
    call(options, Method::GET, "/api/repository", None, Kind::Json).await
}

pub async fn get_repository(id: &str, options: &ApiOptions) -> FutoResult<Value> {
    let path = format!("/api/repository/{}", encode_uri_component(id));
    call(options, Method::GET, &path, None, Kind::Json).await
}

pub async fn update_repository(id: &str, body: &Value, options: &ApiOptions) -> FutoResult<Value> {
    let path = format!("/api/repository/{}", encode_uri_component(id));
    call(options, Method::PATCH, &path, Some(body), Kind::Json).await
}

pub async fn update_repository_schedule(
    id: &str,
    body: &Value,
    options: &ApiOptions,
) -> FutoResult<Value> {
    let path = format!("/api/repository/{}/schedule", encode_uri_component(id));
    call(options, Method::PUT, &path, Some(body), Kind::Text).await
}

pub async fn create_restic_url(id: &str, options: &ApiOptions) -> FutoResult<Value> {
    let path = format!("/api/repository/{}/restic", encode_uri_component(id));
    call(options, Method::POST, &path, None, Kind::Json).await
}

pub async fn create_support_log_session(body: &Value, options: &ApiOptions) -> FutoResult<Value> {
    call(
        options,
        Method::POST,
        "/api/support-logs/sessions",
        Some(body),
        Kind::Json,
    )
    .await
}

pub async fn refresh_support_log_session_token(
    id: &str,
    options: &ApiOptions,
) -> FutoResult<Value> {
    let path = format!(
        "/api/support-logs/sessions/{}/token",
        encode_uri_component(id)
    );
    call(options, Method::POST, &path, None, Kind::Json).await
}

pub async fn list_announcements(app: Option<String>, options: &ApiOptions) -> FutoResult<Value> {
    let path = format!("/api/announcements{}", query(&[("app", app)]));
    call(options, Method::GET, &path, None, Kind::Json).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn joins_urls_like_oazapfts() {
        assert_eq!(
            join_url("https://a.test/", "/api/auth"),
            "https://a.test/api/auth"
        );
        assert_eq!(
            join_url("https://a.test", "/api/auth"),
            "https://a.test/api/auth"
        );
        assert_eq!(join_url("", "/api/auth"), "/api/auth");
    }

    #[test]
    fn encodes_like_encode_uri_component() {
        assert_eq!(
            encode_uri_component("a b/c?d=e&f'(g)*!~"),
            "a%20b%2Fc%3Fd%3De%26f'(g)*!~"
        );
        assert_eq!(
            query(&[("app", Some("immich".to_owned())), ("x", None)]),
            "?app=immich"
        );
        assert_eq!(query(&[("app", None)]), "");
    }

    #[test]
    fn prepares_json_requests() {
        let options = ApiOptions::with_token("https://cloud.test", "tok");
        let prepared = prepare(
            &options,
            Method::POST,
            "/api/repository",
            Some(&json!({"name":"x","worm":false})),
            Kind::Json,
        );
        assert_eq!(prepared.url, "https://cloud.test/api/repository");
        assert_eq!(
            prepared.body.as_deref(),
            Some("{\"name\":\"x\",\"worm\":false}")
        );
        let find = |name: &str| {
            prepared
                .headers
                .iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.clone())
        };
        assert_eq!(find("accept").as_deref(), Some("application/json"));
        assert_eq!(find("content-type").as_deref(), Some("application/json"));
        assert_eq!(find("cookie").as_deref(), Some("yucca-access-token=tok"));
        assert_eq!(
            find("x-sdk-version").as_deref(),
            Some(crate::consts::SDK_VERSION)
        );
    }

    #[test]
    fn prepares_text_requests_without_body() {
        let options = ApiOptions::with_token("https://cloud.test", "tok");
        let prepared = prepare(
            &options,
            Method::POST,
            "/api/metrics/submit/r%2F1/backup/start",
            None,
            Kind::Text,
        );
        let find = |name: &str| {
            prepared
                .headers
                .iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.clone())
        };
        assert_eq!(find("accept").as_deref(), Some("*/*"));
        assert_eq!(find("content-type"), None);
        assert_eq!(prepared.body, None);
    }
}
