use std::sync::{Arc, LazyLock};
use std::time::Instant;

use axum::body::Body;
use axum::extract::{FromRequestParts, Path, Request};
use axum::response::{IntoResponse, Response};
use http::header::SET_COOKIE;
use http::{Extensions, HeaderMap, HeaderName, HeaderValue, Method, StatusCode, Uri};
use immich_core::correlation::CorrelationId;
use immich_core::error::{ApiError, ApiResult, apply_route_failure_message};
use immich_openapi::{OperationId, OperationMeta, ResponseKind, ValidationIssue};
use immich_services::auth::{AuthRequest, AuthRoute, authenticate, require_setup_available};
use immich_services::file_response::{FileRequest, Redirect, redirect_with_status};
use immich_services::user_agent::get_user_agent_details;
use immich_services::{Auth, Ctx};
use regex::Regex;
use serde::Serialize;
use serde_json::Value;

use crate::body_parser::ParsedBody;
use crate::client_ip::ClientInfo;
use crate::express;
use crate::response_validation;

pub const REDACTED: &str = "********";
const SENSITIVE_KEYS: &[&str] = &[
    "password",
    "pincode",
    "secret",
    "token",
    "verifier",
    "licensekey",
    "activationkey",
];
const MAX_LOGGED_ARRAY: usize = 100;

static SENSITIVE_QUERY: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"([?&](?:key|slug|apiKey|sessionKey|code)=)[^&#]*").ok());

pub fn redact_url(url: &str) -> String {
    match SENSITIVE_QUERY.as_ref() {
        Some(regex) => regex
            .replace_all(url, format!("${{1}}{REDACTED}"))
            .into_owned(),
        None => url.to_owned(),
    }
}

pub fn is_sensitive_key(key: &str) -> bool {
    let lower = key.to_lowercase();
    SENSITIVE_KEYS.iter().any(|item| lower.contains(item))
}

fn redact_value(value: &Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, value)| {
                    let value = if is_sensitive_key(key) {
                        Value::String(REDACTED.to_owned())
                    } else {
                        redact_value(value)
                    };
                    (key.clone(), value)
                })
                .collect(),
        ),
        Value::Array(items) => {
            let mut out: Vec<Value> = items
                .iter()
                .take(MAX_LOGGED_ARRAY)
                .map(redact_value)
                .collect();
            if items.len() > MAX_LOGGED_ARRAY {
                out.push(Value::String(format!(
                    "...and {} more",
                    items.len() - MAX_LOGGED_ARRAY
                )));
            }
            Value::Array(out)
        }
        other => other.clone(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginDetails {
    pub client_ip: String,
    pub is_secure: bool,
    pub device_type: String,
    pub device_os: String,
    pub app_version: Option<String>,
}

#[derive(Debug)]
pub struct Req {
    pub method: Method,
    pub uri: Uri,
    pub headers: HeaderMap,
    pub extensions: Extensions,
    pub client: ClientInfo,
    pub correlation_id: Option<CorrelationId>,
    pub path: Vec<(String, String)>,
    pub query: Vec<(String, String)>,
    pub body: Option<Arc<Value>>,
    pub response_headers: HeaderMap,
    pub status: Option<StatusCode>,
}

impl Req {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|value| value.to_str().ok())
    }

    pub fn url(&self) -> &str {
        self.uri
            .path_and_query()
            .map(|value| value.as_str())
            .unwrap_or_else(|| self.uri.path())
    }

    pub fn login_details(&self) -> LoginDetails {
        let details = get_user_agent_details(&self.headers);
        LoginDetails {
            client_ip: self.client.ip.clone(),
            is_secure: self.client.is_secure(),
            device_type: details.device_type,
            device_os: details.device_os,
            app_version: details.app_version,
        }
    }

    pub fn set_header(&mut self, name: HeaderName, value: HeaderValue) {
        self.response_headers.insert(name, value);
    }

    pub fn append_cookie(&mut self, cookie: HeaderValue) {
        self.response_headers.append(SET_COOKIE, cookie);
    }

    pub fn set_status(&mut self, status: StatusCode) {
        self.status = Some(status);
    }

    fn auth_request(&self) -> AuthRequest<'_> {
        AuthRequest {
            headers: &self.headers,
            query: &self.query,
            method: &self.method,
            uri: self.uri.path(),
        }
    }
}

pub type ParseFn<T> =
    fn(&[(String, String)], &[(String, String)], Option<&Value>) -> Result<T, Vec<ValidationIssue>>;
pub type ParamsFn<T> =
    fn(&[(String, String)], &[(String, String)]) -> Result<T, Vec<ValidationIssue>>;
pub type HeaderParamsFn<T> = fn(
    &[(String, String)],
    &[(String, String)],
    &[(String, String)],
) -> Result<T, Vec<ValidationIssue>>;

pub struct Call {
    pub meta: &'static OperationMeta,
    pub req: Req,
    error_message: std::borrow::Cow<'static, str>,
    raw_body: std::sync::Mutex<Option<Body>>,
    start: Instant,
    intercepted: bool,
}

impl Call {
    pub async fn new(operation: OperationId, request: Request) -> Self {
        let (mut parts, body) = request.into_parts();
        let path = match Path::<Vec<(String, String)>>::from_request_parts(&mut parts, &()).await {
            Ok(Path(values)) => values,
            Err(_) => Vec::new(),
        };
        let uri = parts
            .extensions
            .get::<express::OriginalUri>()
            .map(|original| original.0.clone())
            .unwrap_or_else(|| parts.uri.clone());
        let query = crate::query::parse_query(uri.query());
        let client = parts
            .extensions
            .get::<ClientInfo>()
            .cloned()
            .unwrap_or_default();
        let correlation_id = parts.extensions.get::<CorrelationId>().cloned();
        let parsed = parts
            .extensions
            .get::<ParsedBody>()
            .map(|parsed| parsed.0.clone());
        let meta = operation.meta();
        Self {
            meta,
            error_message: std::borrow::Cow::Borrowed(meta.error_message),
            req: Req {
                method: parts.method,
                uri,
                headers: parts.headers,
                extensions: parts.extensions,
                client,
                correlation_id,
                path,
                query,
                body: parsed,
                response_headers: HeaderMap::new(),
                status: None,
            },
            raw_body: std::sync::Mutex::new(Some(body)),
            start: Instant::now(),
            intercepted: false,
        }
    }

    pub fn with_handler_name(mut self, handler: &str) -> Self {
        self.error_message =
            std::borrow::Cow::Owned(immich_core::error::route_to_error_message(handler));
        self
    }

    pub fn correlation_id(&self) -> Option<CorrelationId> {
        self.req.correlation_id.clone()
    }

    async fn setup_check(&self, ctx: &Ctx) -> ApiResult<()> {
        if self.meta.auth.setup {
            require_setup_available(ctx).await?;
        }
        Ok(())
    }

    pub async fn authenticate(&mut self, ctx: &Ctx) -> ApiResult<Auth> {
        self.setup_check(ctx).await?;
        let route = AuthRoute::from_meta(&self.meta.auth);
        let auth = authenticate(ctx, &self.req.auth_request(), &route).await?;
        self.intercepted = true;
        self.start = Instant::now();
        crate::route_headers::apply(self.meta.operation_id, &mut self.req.response_headers);
        Ok(auth)
    }

    pub async fn public(&mut self, ctx: &Ctx) -> ApiResult<()> {
        self.setup_check(ctx).await?;
        self.intercepted = true;
        self.start = Instant::now();
        crate::route_headers::apply(self.meta.operation_id, &mut self.req.response_headers);
        Ok(())
    }

    pub fn body(&self) -> Option<&Value> {
        self.req.body.as_deref()
    }

    pub fn parse<T>(&self, parse: ParseFn<T>) -> ApiResult<T> {
        parse(&self.req.path, &self.req.query, self.body()).map_err(ApiError::validation)
    }

    pub fn params<T>(&self, parse: ParamsFn<T>) -> ApiResult<T> {
        parse(&self.req.path, &self.req.query).map_err(ApiError::validation)
    }

    pub fn params_with_headers<T>(&self, parse: HeaderParamsFn<T>) -> ApiResult<T> {
        let headers: Vec<(String, String)> = self
            .req
            .headers
            .iter()
            .map(|(name, value)| {
                let text = value
                    .as_bytes()
                    .iter()
                    .map(|&byte| char::from(byte))
                    .collect();
                (name.as_str().to_owned(), text)
            })
            .collect();
        parse(&self.req.path, &self.req.query, &headers).map_err(ApiError::validation)
    }

    pub fn cross_origin_resource(&mut self, auth: &Auth) {
        if let Some((name, value)) = immich_services::asset_media::serve::cross_origin_header(auth)
        {
            self.req.response_headers.insert(name, value);
        }
    }

    pub async fn form_body(&mut self) -> ApiResult<()> {
        if !crate::body_parser::is_form(&self.req.headers) {
            return Ok(());
        }
        let body = self.take_body();
        match crate::body_parser::parse_form(&self.req.headers, body).await {
            Ok(Some(value)) => {
                self.req.body = Some(Arc::new(value));
                Ok(())
            }
            Ok(None) => Ok(()),
            Err(failure) => Err(ApiError::http(failure.status, failure.message)),
        }
    }

    pub fn take_body(&mut self) -> Body {
        match self.raw_body.get_mut() {
            Ok(body) => body.take(),
            Err(poisoned) => poisoned.into_inner().take(),
        }
        .unwrap_or_else(Body::empty)
    }

    fn status(&self) -> StatusCode {
        self.req.status.unwrap_or_else(|| {
            StatusCode::from_u16(self.meta.success_status).unwrap_or(StatusCode::OK)
        })
    }

    pub fn json<T: Serialize>(&mut self, ctx: &Ctx, output: &T) -> ApiResult<Response> {
        let body = immich_openapi::js::to_json_vec(output).map_err(ApiError::internal)?;
        if body == b"null" {
            return self.empty();
        }
        if ctx.env.rs.validate_responses
            && let ResponseKind::Json { schema, array } = self.meta.response
        {
            let value = serde_json::to_value(output).map_err(ApiError::internal)?;
            response_validation::check(
                self.meta.operation_id,
                schema,
                array,
                &value,
                &mut self.req.response_headers,
            );
        }
        Ok(express::text(self.status(), "application/json", body))
    }

    pub fn empty(&mut self) -> ApiResult<Response> {
        Ok(express::no_body(self.status()))
    }

    pub fn raw(&mut self, response: Response) -> ApiResult<Response> {
        Ok(response)
    }

    pub fn redirect(&mut self, redirect: Redirect) -> ApiResult<Response> {
        let request = FileRequest {
            method: &self.req.method,
            headers: &self.req.headers,
        };
        Ok(redirect_with_status(
            request,
            redirect.status,
            &redirect.url,
        ))
    }

    pub async fn finish(mut self, result: ApiResult<Response>) -> Response {
        let ok = result.is_ok();
        let mut response = match result {
            Ok(response) => response,
            Err(error) => {
                let response =
                    apply_route_failure_message(error.into_response(), &self.error_message);
                express::mark(response)
            }
        };
        let headers = response.headers_mut();
        let mut current = None;
        for (name, value) in std::mem::take(&mut self.req.response_headers) {
            if let Some(name) = name {
                if name != SET_COOKIE {
                    headers.remove(&name);
                }
                current = Some(name);
            }
            if let Some(name) = &current {
                headers.append(name.clone(), value);
            }
        }
        if self.intercepted {
            let status = if ok {
                response.status().as_u16()
            } else {
                self.meta.success_status
            };
            let duration = self.start.elapsed().as_secs_f64() * 1000.0;
            tracing::debug!(
                target: "LoggingInterceptor",
                "{} {} {} {:.2}ms {}",
                self.req.method,
                redact_url(self.req.url()),
                status,
                duration,
                self.req.client.ip
            );
            if let Some(body) = &self.req.body
                && body.as_object().is_none_or(|map| !map.is_empty())
                && !matches!(body.as_ref(), Value::Array(items) if items.is_empty())
            {
                let redacted = redact_value(body);
                tracing::trace!(target: "LoggingInterceptor", "{}", redacted);
            }
        }
        express::finalize(&self.req.method, &self.req.headers, response).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn redacts_urls() {
        assert_eq!(
            redact_url("/api/assets?key=abc&apiKey=x&size=1&code=y#z"),
            "/api/assets?key=********&apiKey=********&size=1&code=********#z"
        );
        assert_eq!(redact_url("/api/server/ping"), "/api/server/ping");
    }

    #[test]
    fn redacts_bodies() {
        let items: Vec<u32> = (0..102).collect();
        let value = redact_value(
            &json!({"email": "a", "password": "b", "nested": {"pinCode": "1"}, "ids": items}),
        );
        assert_eq!(value["password"], "********");
        assert_eq!(value["nested"]["pinCode"], "********");
        assert_eq!(value["ids"].as_array().map(Vec::len), Some(101));
        assert_eq!(value["ids"][100], "...and 2 more");
    }
}

#[cfg(test)]
mod send_check {
    use super::*;
    fn is_send<T: Send>(_: T) {}
    #[allow(dead_code)]
    fn check(ctx: Ctx, request: Request, mut call: Call) {
        is_send(Call::new(OperationId::PingServer, request));
        is_send(call.public(&ctx));
        is_send(call.authenticate(&ctx));
        is_send(call.finish(Ok(Response::new(Body::empty()))));
        is_send(immich_services::auth::validate_session(
            &ctx,
            "x",
            &HeaderMap::new(),
            true,
        ));
    }
}
