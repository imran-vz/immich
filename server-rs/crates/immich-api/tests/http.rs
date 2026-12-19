mod common;

use axum::body::Body;
use axum::response::Response;
use http::{Method, Request, StatusCode};
use serde_json::{Value, json};
use tower::ServiceExt;

async fn send(app: &immich_api::App, request: Request<Body>) -> Response {
    match app.router.clone().oneshot(request).await {
        Ok(response) => response,
        Err(error) => match error {},
    }
}

fn request(method: Method, uri: &str) -> http::request::Builder {
    Request::builder().method(method).uri(uri)
}

fn build(builder: http::request::Builder, body: Body) -> Request<Body> {
    match builder.body(body) {
        Ok(request) => request,
        Err(error) => panic!("request: {error}"),
    }
}

async fn body_bytes(response: Response) -> Vec<u8> {
    match axum::body::to_bytes(response.into_body(), usize::MAX).await {
        Ok(bytes) => bytes.to_vec(),
        Err(error) => panic!("body: {error}"),
    }
}

async fn body_json(response: Response) -> Value {
    let bytes = body_bytes(response).await;
    match serde_json::from_slice(&bytes) {
        Ok(value) => value,
        Err(error) => panic!("json {}: {error}", String::from_utf8_lossy(&bytes)),
    }
}

fn header<'a>(response: &'a Response, name: &str) -> Option<&'a str> {
    response
        .headers()
        .get(name)
        .and_then(|value| value.to_str().ok())
}

fn app() -> immich_api::App {
    let ctx = common::lazy_ctx(&[("IMMICH_RS_VALIDATE_RESPONSES", "true")]);
    match immich_api::build(&ctx) {
        Ok(app) => app,
        Err(error) => panic!("build: {error}"),
    }
}

#[tokio::test]
async fn ping_matches_express() {
    let app = app();
    let response = send(
        &app,
        build(request(Method::GET, "/api/server/ping"), Body::empty()),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        header(&response, "content-type"),
        Some("application/json; charset=utf-8")
    );
    assert_eq!(
        header(&response, "etag"),
        Some("\"e-X79OU2IZYkDmLU4ZK9k3d4mHVbI\"")
    );
    assert_eq!(header(&response, "x-frame-options"), Some("SAMEORIGIN"));
    assert_eq!(header(&response, "vary"), Some("Accept-Encoding"));
    assert!(header(&response, "x-correlation-id").is_some());
    assert!(header(&response, "x-immich-rs-response-invalid").is_none());
    assert_eq!(body_bytes(response).await, br#"{"res":"pong"}"#);

    let cached = send(
        &app,
        build(
            request(Method::GET, "/api/server/ping")
                .header("if-none-match", "\"e-X79OU2IZYkDmLU4ZK9k3d4mHVbI\""),
            Body::empty(),
        ),
    )
    .await;
    assert_eq!(cached.status(), StatusCode::NOT_MODIFIED);
    assert!(body_bytes(cached).await.is_empty());
}

#[tokio::test]
async fn routes_are_case_insensitive_with_optional_trailing_slash() {
    let app = app();
    let response = send(
        &app,
        build(request(Method::GET, "/api/SERVER/Ping/"), Body::empty()),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let response = send(
        &app,
        build(request(Method::GET, "/api//server/ping"), Body::empty()),
    )
    .await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn version_is_static() {
    let app = app();
    let response = send(
        &app,
        build(request(Method::GET, "/api/server/version"), Body::empty()),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = body_json(response).await;
    assert_eq!(body["featureLevel"], json!(5));
    assert!(body["major"].is_i64());
}

#[tokio::test]
async fn unknown_api_routes_use_the_nest_404() {
    let app = app();
    let response = send(
        &app,
        build(request(Method::POST, "/api/xyz?a=1"), Body::empty()),
    )
    .await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert!(header(&response, "x-correlation-id").is_some());
    assert_eq!(
        body_json(response).await,
        json!({"message": "Cannot POST /api/xyz?a=1"})
    );

    let response = send(
        &app,
        build(request(Method::PUT, "/api/server/ping"), Body::empty()),
    )
    .await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert!(header(&response, "allow").is_none());
    assert_eq!(
        body_json(response).await,
        json!({"message": "Cannot PUT /api/server/ping"})
    );
}

#[tokio::test]
async fn unknown_web_routes_use_the_finalhandler_404() {
    let app = app();
    let response = send(&app, build(request(Method::POST, "/photos"), Body::empty())).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(
        header(&response, "content-security-policy"),
        Some("default-src 'none'")
    );
    assert_eq!(header(&response, "x-frame-options"), Some("SAMEORIGIN"));
    assert_eq!(body_bytes(response).await.len(), 146);
}

#[tokio::test]
async fn authentication_runs_before_validation() {
    let app = app();
    for (method, uri) in [
        (Method::GET, "/api/users/me"),
        (Method::GET, "/api/assets/not-a-uuid"),
        (Method::PUT, "/api/users/me"),
        (Method::PUT, "/api/assets/not-a-uuid"),
    ] {
        let response = send(&app, build(request(method.clone(), uri), Body::empty())).await;
        assert_eq!(
            response.status(),
            StatusCode::UNAUTHORIZED,
            "{method} {uri}"
        );
        assert_eq!(
            body_json(response).await,
            json!({"message": "Authentication required"})
        );
    }
}

#[tokio::test]
async fn body_parser_errors_use_v8_messages() {
    let app = app();
    let response = send(
        &app,
        build(
            request(Method::POST, "/api/auth/login")
                .header("content-type", "application/json")
                .header("content-length", "9"),
            Body::from("{\"email\":"),
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert!(header(&response, "vary").is_none());
    assert_eq!(
        body_json(response).await,
        json!({"message": "Unexpected end of JSON input"})
    );
}

#[tokio::test]
async fn public_routes_validate_bodies() {
    let app = app();
    let response = send(
        &app,
        build(request(Method::POST, "/api/auth/login"), Body::empty()),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = body_json(response).await;
    assert_eq!(body["message"], json!("Validation failed"));
    assert_eq!(
        body["errors"][0]["message"],
        json!("Invalid input: expected object, received undefined")
    );
}

#[tokio::test]
async fn socket_io_rejects_polling() {
    let app = app();
    let response = send(
        &app,
        build(
            request(Method::GET, "/api/socket.io/?EIO=4&transport=polling"),
            Body::empty(),
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        body_json(response).await,
        json!({"code": 0, "message": "Transport unknown"})
    );
}

#[tokio::test]
async fn app_routes() {
    let app = app();
    let response = send(
        &app,
        build(request(Method::GET, "/.well-known/immich"), Body::empty()),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(header(&response, "x-correlation-id").is_none());
    assert_eq!(
        body_json(response).await,
        json!({"api": {"endpoint": "/api"}})
    );

    let response = send(
        &app,
        build(request(Method::GET, "/custom.css"), Body::empty()),
    )
    .await;
    assert_eq!(
        header(&response, "content-type"),
        Some("text/css; charset=utf-8")
    );
    assert_eq!(
        header(&response, "etag"),
        Some("\"0-2jmj7l5rSw0yVb/vlWAYkK/YBwk\"")
    );

    let response = send(
        &app,
        build(request(Method::GET, "/.well-known/webauthn"), Body::empty()),
    )
    .await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn authenticated_operations_with_a_real_session() {
    let Some(scratch) = common::Scratch::create().await else {
        return;
    };
    let app = match immich_api::build(&scratch.ctx) {
        Ok(app) => app,
        Err(error) => panic!("build: {error}"),
    };
    let bearer = format!("Bearer {}", scratch.token);

    let response = send(
        &app,
        build(
            request(Method::GET, "/api/plugins").header("authorization", &bearer),
            Body::empty(),
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(body_json(response).await.is_array());

    let response = send(
        &app,
        build(
            request(Method::GET, "/api/assets/not-a-uuid").header("authorization", &bearer),
            Body::empty(),
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        body_json(response).await,
        json!({"message": "Validation failed", "errors": [{"code": "invalid_format", "path": ["id"], "message": "Invalid UUID", "format": "uuid"}]})
    );

    let response = send(
        &app,
        build(
            request(Method::GET, "/api/users/me").header("cookie", "immich_access_token=nope"),
            Body::empty(),
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        body_json(response).await,
        json!({"message": "Invalid user token"})
    );

    drop(app);
    scratch.drop_database().await;
}
