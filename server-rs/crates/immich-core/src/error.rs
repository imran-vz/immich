use std::borrow::Cow;
use std::sync::Arc;
use std::task::{Context, Poll};

use axum::body::Body;
use axum::response::{IntoResponse, Response};
use futures::future::BoxFuture;
use http::{HeaderValue, Request, StatusCode, header};
use immich_openapi::ValidationIssue;
use serde::Serialize;
use tower_layer::Layer;
use tower_service::Service;

pub type ApiResult<T> = Result<T, ApiError>;

pub const INTERNAL_SERVER_ERROR_MESSAGE: &str = "Internal server error";
pub const VALIDATION_FAILED_MESSAGE: &str = "Validation failed";

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("{status}: {message}")]
    Http {
        status: StatusCode,
        message: Cow<'static, str>,
    },
    #[error("Validation failed")]
    Validation(Vec<ValidationIssue>),
    #[error(transparent)]
    Internal(anyhow::Error),
    #[error("Not implemented: {0}")]
    NotImplemented(&'static str),
}

impl ApiError {
    pub fn http(status: StatusCode, message: impl Into<Cow<'static, str>>) -> Self {
        ApiError::Http {
            status,
            message: message.into(),
        }
    }

    pub fn status(status: StatusCode) -> Self {
        ApiError::Http {
            status,
            message: Cow::Borrowed(default_message(status)),
        }
    }

    pub fn bad_request(message: impl Into<Cow<'static, str>>) -> Self {
        Self::http(StatusCode::BAD_REQUEST, message)
    }

    pub fn unauthorized(message: impl Into<Cow<'static, str>>) -> Self {
        Self::http(StatusCode::UNAUTHORIZED, message)
    }

    pub fn forbidden(message: impl Into<Cow<'static, str>>) -> Self {
        Self::http(StatusCode::FORBIDDEN, message)
    }

    pub fn not_found(message: impl Into<Cow<'static, str>>) -> Self {
        Self::http(StatusCode::NOT_FOUND, message)
    }

    pub fn conflict(message: impl Into<Cow<'static, str>>) -> Self {
        Self::http(StatusCode::CONFLICT, message)
    }

    pub fn validation(issues: Vec<ValidationIssue>) -> Self {
        ApiError::Validation(issues)
    }

    pub fn internal(error: impl Into<anyhow::Error>) -> Self {
        ApiError::Internal(error.into())
    }

    pub fn status_code(&self) -> StatusCode {
        match self {
            ApiError::Http { status, .. } => *status,
            ApiError::Validation(_) => StatusCode::BAD_REQUEST,
            ApiError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
            ApiError::NotImplemented(_) => StatusCode::NOT_IMPLEMENTED,
        }
    }
}

pub fn default_message(status: StatusCode) -> &'static str {
    match status.as_u16() {
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        406 => "Not Acceptable",
        408 => "Request Timeout",
        409 => "Conflict",
        410 => "Gone",
        412 => "Precondition Failed",
        413 => "Payload Too Large",
        415 => "Unsupported Media Type",
        418 => "I'm a teapot",
        421 => "Misdirected",
        422 => "Unprocessable Entity",
        500 => "Internal Server Error",
        501 => "Not Implemented",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        504 => "Gateway Timeout",
        505 => "HTTP Version Not Supported",
        _ => status.canonical_reason().unwrap_or("Unknown Error"),
    }
}

pub fn route_to_error_message(method_name: &str) -> String {
    let mut message = String::from("Failed to ");
    let mut in_upper_run = false;
    for c in method_name.chars() {
        if c.is_ascii_uppercase() {
            if !in_upper_run {
                message.push(' ');
            }
            message.push(c.to_ascii_lowercase());
            in_upper_run = true;
        } else {
            message.push(c);
            in_upper_run = false;
        }
    }
    message
}

#[derive(Serialize)]
struct MessageBody<'a> {
    message: &'a str,
}

#[derive(Serialize)]
struct ValidationBody<'a> {
    message: &'a str,
    errors: &'a [ValidationIssue],
}

#[derive(Debug, Clone)]
pub struct InternalErrorInfo(pub Arc<anyhow::Error>);

fn json_bytes(body: &impl Serialize) -> Vec<u8> {
    immich_openapi::js::to_json_vec(body)
        .unwrap_or_else(|_| br#"{"message":"Internal server error"}"#.to_vec())
}

pub fn json_response(status: StatusCode, body: &impl Serialize) -> Response {
    let mut response = Response::new(Body::from(json_bytes(body)));
    *response.status_mut() = status;
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    response
}

pub fn message_response(status: StatusCode, message: &str) -> Response {
    json_response(status, &MessageBody { message })
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        match self {
            ApiError::Http { status, message } => {
                tracing::debug!(target: "GlobalExceptionFilter", "HttpException({}): {}", status.as_u16(), message);
                message_response(status, &message)
            }
            ApiError::Validation(issues) => {
                tracing::debug!(target: "GlobalExceptionFilter", "HttpException(400): {} issue(s)", issues.len());
                json_response(
                    StatusCode::BAD_REQUEST,
                    &ValidationBody {
                        message: VALIDATION_FAILED_MESSAGE,
                        errors: &issues,
                    },
                )
            }
            ApiError::NotImplemented(op) => message_response(
                StatusCode::NOT_IMPLEMENTED,
                &format!("Not implemented: {op}"),
            ),
            ApiError::Internal(error) => {
                tracing::error!(target: "ErrorInterceptor", "Unknown error: {error:#}\n{error:?}");
                let mut response = message_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    INTERNAL_SERVER_ERROR_MESSAGE,
                );
                response
                    .extensions_mut()
                    .insert(InternalErrorInfo(Arc::new(error)));
                response
            }
        }
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        ApiError::Internal(error.into())
    }
}

impl From<std::io::Error> for ApiError {
    fn from(error: std::io::Error) -> Self {
        ApiError::Internal(error.into())
    }
}

impl From<anyhow::Error> for ApiError {
    fn from(error: anyhow::Error) -> Self {
        ApiError::Internal(error)
    }
}

pub fn apply_route_failure_message(mut response: Response, message: &str) -> Response {
    if response.extensions().get::<InternalErrorInfo>().is_none() {
        return response;
    }
    *response.body_mut() = Body::from(json_bytes(&MessageBody { message }));
    let headers = response.headers_mut();
    headers.remove(header::CONTENT_LENGTH);
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    response
}

#[derive(Debug, Clone)]
pub struct RouteFailureLayer {
    message: Arc<str>,
}

impl RouteFailureLayer {
    pub fn new(message: impl Into<Arc<str>>) -> Self {
        Self {
            message: message.into(),
        }
    }

    pub fn for_handler(method_name: &str) -> Self {
        Self::new(route_to_error_message(method_name))
    }
}

impl<S> Layer<S> for RouteFailureLayer {
    type Service = RouteFailureService<S>;

    fn layer(&self, inner: S) -> Self::Service {
        RouteFailureService {
            inner,
            message: self.message.clone(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct RouteFailureService<S> {
    inner: S,
    message: Arc<str>,
}

impl<S, B> Service<Request<B>> for RouteFailureService<S>
where
    S: Service<Request<B>, Response = Response> + Send + 'static,
    S::Future: Send + 'static,
{
    type Response = Response;
    type Error = S::Error;
    type Future = BoxFuture<'static, Result<Response, S::Error>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, request: Request<B>) -> Self::Future {
        let message = self.message.clone();
        let future = self.inner.call(request);
        Box::pin(async move {
            let response = future.await?;
            Ok(apply_route_failure_message(response, &message))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use immich_openapi::IssueCode;
    use tower::{ServiceBuilder, ServiceExt};

    async fn body_json(response: Response) -> serde_json::Value {
        let bytes = match axum::body::to_bytes(response.into_body(), usize::MAX).await {
            Ok(bytes) => bytes,
            Err(error) => panic!("body error: {error}"),
        };
        match serde_json::from_slice(&bytes) {
            Ok(value) => value,
            Err(error) => panic!("json error: {error}"),
        }
    }

    #[test]
    fn route_names_become_failure_messages() {
        assert_eq!(
            route_to_error_message("getAssetInfo"),
            "Failed to get asset info"
        );
        assert_eq!(route_to_error_message("getMyUser"), "Failed to get my user");
        assert_eq!(
            route_to_error_message("getAPIKeys"),
            "Failed to get apikeys"
        );
        assert_eq!(route_to_error_message("ping"), "Failed to ping");
    }

    #[tokio::test]
    async fn http_errors_render_message_only() {
        let response = ApiError::bad_request("Invalid thing").into_response();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_eq!(
            response
                .headers()
                .get(header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok()),
            Some("application/json")
        );
        assert_eq!(
            body_json(response).await,
            serde_json::json!({ "message": "Invalid thing" })
        );

        let response = ApiError::status(StatusCode::UNAUTHORIZED).into_response();
        assert_eq!(
            body_json(response).await,
            serde_json::json!({ "message": "Unauthorized" })
        );
        let response = ApiError::status(StatusCode::INTERNAL_SERVER_ERROR).into_response();
        assert_eq!(
            body_json(response).await,
            serde_json::json!({ "message": "Internal Server Error" })
        );
    }

    #[tokio::test]
    async fn validation_errors_render_issues() {
        let issue =
            ValidationIssue::new(IssueCode::InvalidFormat, vec!["id".into()], "Invalid UUID");
        let response = ApiError::validation(vec![issue]).into_response();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_eq!(
            body_json(response).await,
            serde_json::json!({
                "message": "Validation failed",
                "errors": [{ "code": "invalid_format", "path": ["id"], "message": "Invalid UUID" }]
            })
        );
    }

    #[tokio::test]
    async fn not_implemented_renders_operation() {
        let response = ApiError::NotImplemented("getAssetInfo").into_response();
        assert_eq!(response.status(), StatusCode::NOT_IMPLEMENTED);
        assert_eq!(
            body_json(response).await,
            serde_json::json!({ "message": "Not implemented: getAssetInfo" })
        );
    }

    #[tokio::test]
    async fn internal_errors_default_and_route_message() {
        let response = ApiError::from(std::io::Error::other("disk on fire")).into_response();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        assert!(response.extensions().get::<InternalErrorInfo>().is_some());
        assert_eq!(
            body_json(response).await,
            serde_json::json!({ "message": "Internal server error" })
        );

        let service = ServiceBuilder::new()
            .layer(RouteFailureLayer::for_handler("getAssetInfo"))
            .service_fn(|_request: Request<Body>| async {
                Ok::<_, std::convert::Infallible>(
                    ApiError::internal(anyhow::anyhow!("boom")).into_response(),
                )
            });
        let response = match service.oneshot(Request::new(Body::empty())).await {
            Ok(response) => response,
            Err(error) => match error {},
        };
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(
            body_json(response).await,
            serde_json::json!({ "message": "Failed to get asset info" })
        );

        let service = ServiceBuilder::new()
            .layer(RouteFailureLayer::for_handler("getAssetInfo"))
            .service_fn(|_request: Request<Body>| async {
                Ok::<_, std::convert::Infallible>(
                    ApiError::not_found("Asset not found").into_response(),
                )
            });
        let response = match service.oneshot(Request::new(Body::empty())).await {
            Ok(response) => response,
            Err(error) => match error {},
        };
        assert_eq!(
            body_json(response).await,
            serde_json::json!({ "message": "Asset not found" })
        );
    }
}
