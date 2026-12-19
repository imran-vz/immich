pub mod controllers;

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::Request;
use axum::middleware::{Next, from_fn, from_fn_with_state};
use axum::response::{IntoResponse, Response};
use futures::future::BoxFuture;
use http::header::{CONTENT_TYPE, SET_COOKIE};
use http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, Uri};
use immich_api::client_ip::{ClientInfo, TrustProxy};
use immich_api::compression::{self as node_compression, NodePredicate};
use immich_api::express::{self, OriginalUri};
use immich_api::helmet::{self, Helmet};
use immich_api::{body_parser, client_ip};
use immich_core::correlation::{self, CorrelationId};
use immich_core::error::{ApiError, apply_route_failure_message, route_to_error_message};
use serde_json::{Map, Value};
use tower::ServiceExt;
use tower_http::compression::CompressionLayer;
use tower_http::timeout::TimeoutLayer;

use crate::Orchestrator;
use crate::error::FutoError;
use crate::events::SOCKET_PATH;

pub const PREFIX: &str = "/api/futo-backups";

pub type GuardFn =
    Arc<dyn Fn(HeaderMap, Method, Uri) -> BoxFuture<'static, Result<(), Response>> + Send + Sync>;

pub enum Reply {
    Json(Value),
    Empty,
    Raw(Response),
}

pub type HandlerResult = Result<Reply, FutoError>;

pub struct HttpRequest {
    pub orchestrator: Orchestrator,
    pub method: Method,
    pub uri: Uri,
    pub headers: HeaderMap,
    pub client: ClientInfo,
    pub params: Vec<(String, String)>,
    pub query: Vec<(String, String)>,
    pub body: Option<Value>,
    pub status: Option<StatusCode>,
    pub response_headers: HeaderMap,
}

impl HttpRequest {
    pub fn param(&self, name: &str) -> String {
        self.params
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.clone())
            .unwrap_or_default()
    }

    pub fn query_object(&self) -> Value {
        let mut map = Map::new();
        for (key, value) in &self.query {
            match map.get_mut(key) {
                Some(Value::Array(items)) => items.push(Value::String(value.clone())),
                Some(existing) => {
                    let previous = existing.take();
                    *existing = Value::Array(vec![previous, Value::String(value.clone())]);
                }
                None => {
                    map.insert(key.clone(), Value::String(value.clone()));
                }
            }
        }
        Value::Object(map)
    }

    pub fn body(&self) -> Value {
        self.body.clone().unwrap_or(Value::Null)
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|value| value.to_str().ok())
    }

    pub fn append_cookie(&mut self, cookie: &str) {
        if let Ok(value) = HeaderValue::from_str(cookie) {
            self.response_headers.append(SET_COOKIE, value);
        }
    }

    pub fn set_header(&mut self, name: HeaderName, value: &str) {
        if let Ok(value) = HeaderValue::from_str(value) {
            self.response_headers.insert(name, value);
        }
    }

    pub fn url(&self) -> String {
        self.uri.path_and_query().map_or_else(
            || self.uri.path().to_owned(),
            |value| value.as_str().to_owned(),
        )
    }
}

pub type Handler = for<'a> fn(&'a mut HttpRequest) -> BoxFuture<'a, HandlerResult>;

pub struct Route {
    pub method: Method,
    pub path: &'static str,
    pub handler_name: &'static str,
    pub status: u16,
    pub handler: Handler,
}

pub fn route(
    method: Method,
    path: &'static str,
    handler_name: &'static str,
    handler: Handler,
) -> Route {
    let status = if method == Method::POST { 201 } else { 200 };
    Route {
        method,
        path,
        handler_name,
        status,
        handler,
    }
}

impl Route {
    pub fn status(mut self, status: u16) -> Self {
        self.status = status;
        self
    }
}

fn normalize_segments(path: &str) -> Vec<String> {
    path.split('/')
        .filter(|segment| !segment.is_empty())
        .map(str::to_owned)
        .collect()
}

fn match_route(template: &str, path: &str) -> Option<Vec<(String, String)>> {
    let template_segments = normalize_segments(template);
    let trimmed = path.strip_suffix('/').unwrap_or(path);
    let path_segments: Vec<&str> = trimmed.split('/').skip(1).collect();
    if template_segments.len() != path_segments.len() {
        return None;
    }
    let mut params = Vec::new();
    for (expected, actual) in template_segments.iter().zip(path_segments) {
        if let Some(name) = expected.strip_prefix(':') {
            if actual.is_empty() {
                return None;
            }
            let decoded = percent_encoding::percent_decode_str(actual)
                .decode_utf8_lossy()
                .into_owned();
            params.push((name.to_owned(), decoded));
        } else if !expected.eq_ignore_ascii_case(actual) {
            return None;
        }
    }
    Some(params)
}

pub fn routes() -> Vec<Route> {
    controllers::all()
}

#[derive(Clone)]
struct Dispatch {
    orchestrator: Orchestrator,
    routes: Arc<Vec<Route>>,
    guard: GuardFn,
}

fn engine_error(message: &str) -> Response {
    let body = serde_json::json!({ "code": 0, "message": message }).to_string();
    let mut response = Response::new(Body::from(body));
    *response.status_mut() = StatusCode::BAD_REQUEST;
    let headers = response.headers_mut();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    response
}

async fn transport_guard(request: Request, next: Next) -> Response {
    let path = request.uri().path();
    if path == SOCKET_PATH || path.starts_with(&format!("{SOCKET_PATH}/")) {
        let query = immich_api::query::parse_query(request.uri().query());
        let transport = query
            .iter()
            .find(|(name, _)| name == "transport")
            .map(|(_, value)| value.as_str());
        if transport != Some("websocket") {
            return engine_error("Transport unknown");
        }
    }
    next.run(request).await
}

fn error_response(error: &FutoError, handler_name: &str) -> Response {
    match error {
        FutoError::Http(http_error) => {
            let status = StatusCode::from_u16(http_error.status)
                .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
            let body = error
                .response_body()
                .unwrap_or_else(|| serde_json::json!({ "message": http_error.message }));
            express::json(status, &body)
        }
        _ => {
            tracing::error!(target: "ErrorInterceptor", "Unknown error: {error}");
            let response = ApiError::internal(anyhow::anyhow!(error.to_string())).into_response();
            express::mark(apply_route_failure_message(
                response,
                &route_to_error_message(handler_name),
            ))
        }
    }
}

async fn dispatch(dispatch: axum::extract::State<Dispatch>, request: Request) -> Response {
    let (parts, _body) = request.into_parts();
    let uri = parts
        .extensions
        .get::<OriginalUri>()
        .map(|original| original.0.clone())
        .unwrap_or_else(|| parts.uri.clone());
    let path = uri.path().to_owned();
    let api_relative = path.get(4..).unwrap_or_default().to_owned();
    let method = parts.method.clone();
    let lookup_method = if method == Method::HEAD {
        Method::GET
    } else {
        method.clone()
    };
    let found = dispatch
        .routes
        .iter()
        .enumerate()
        .find_map(|(index, route)| {
            (route.method == lookup_method)
                .then(|| match_route(route.path, &api_relative).map(|params| (index, params)))
                .flatten()
        });
    let Some((index, params)) = found else {
        let correlation = parts.extensions.get::<CorrelationId>().cloned();
        let response = express::nest_not_found(&method, &uri, correlation.as_ref());
        return express::finalize(&method, &parts.headers, response).await;
    };
    let route = &dispatch.routes[index];
    if let Err(response) =
        (dispatch.guard)(parts.headers.clone(), method.clone(), uri.clone()).await
    {
        return express::finalize(&method, &parts.headers, response).await;
    }
    let mut request = HttpRequest {
        orchestrator: dispatch.orchestrator.clone(),
        method: method.clone(),
        query: immich_api::query::parse_query(uri.query()),
        uri,
        headers: parts.headers.clone(),
        client: parts
            .extensions
            .get::<ClientInfo>()
            .cloned()
            .unwrap_or_default(),
        params,
        body: parts
            .extensions
            .get::<body_parser::ParsedBody>()
            .map(|parsed| parsed.0.as_ref().clone()),
        status: None,
        response_headers: HeaderMap::new(),
    };
    let result = (route.handler)(&mut request).await;
    let status = request
        .status
        .unwrap_or_else(|| StatusCode::from_u16(route.status).unwrap_or(StatusCode::OK));
    let mut response = match result {
        Ok(Reply::Json(value)) if !value.is_null() => express::json(status, &value),
        Ok(Reply::Json(_) | Reply::Empty) => express::no_body(status),
        Ok(Reply::Raw(response)) => response,
        Err(error) => {
            if error.status().is_none_or(|status| status >= 500) {
                dispatch
                    .orchestrator
                    .submit_request_error(&method, &request.url(), &error);
            }
            error_response(&error, route.handler_name)
        }
    };
    let headers = response.headers_mut();
    let mut current = None;
    for (name, value) in std::mem::take(&mut request.response_headers) {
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
    express::finalize(&method, &parts.headers, response).await
}

pub fn is_futo_path(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower == PREFIX || lower.starts_with(&format!("{PREFIX}/"))
}

pub fn build_stack(
    orchestrator: &Orchestrator,
    ctx: &immich_services::Ctx,
    guard: GuardFn,
) -> anyhow::Result<Router> {
    let env = &ctx.env;
    let helmet = Arc::new(Helmet::from_env(env)?);
    let trust = Arc::new(TrustProxy::new(&env.trusted_proxies));
    let state = Dispatch {
        orchestrator: orchestrator.clone(),
        routes: Arc::new(routes()),
        guard,
    };
    let inner = Router::new()
        .fallback(dispatch)
        .with_state(state)
        .layer(correlation::layer());
    let router = Router::new()
        .fallback_service(inner)
        .layer(CompressionLayer::new().compress_when(NodePredicate))
        .layer(from_fn(node_compression::vary_layer))
        .layer(from_fn(body_parser::layer))
        .layer(from_fn_with_state(trust, client_ip::layer))
        .layer(from_fn_with_state(helmet, helmet::layer))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            immich_api::app::REQUEST_TIMEOUT,
        ))
        .layer(orchestrator.socket_layer())
        .layer(from_fn(transport_guard));
    Ok(router)
}

pub fn wrap(base: Router, futo: Router) -> Router {
    Router::new().fallback(move |request: Request| {
        let base = base.clone();
        let futo = futo.clone();
        async move {
            let target = if is_futo_path(request.uri().path()) {
                futo
            } else {
                base
            };
            match target.oneshot(request).await {
                Ok(response) => response,
                Err(never) => match never {},
            }
        }
    })
}

pub fn api_guard(ctx: immich_services::Ctx) -> GuardFn {
    use immich_openapi::Permission;
    use immich_services::auth::{AuthRequest, AuthRoute, authenticate};
    Arc::new(move |headers: HeaderMap, method: Method, uri: Uri| {
        let ctx = ctx.clone();
        Box::pin(async move {
            let route = AuthRoute {
                admin: true,
                shared_link: false,
                permission: Some(Permission::All),
            };
            let query = immich_api::query::parse_query(uri.query());
            let request = AuthRequest {
                headers: &headers,
                query: &query,
                method: &method,
                uri: uri.path(),
            };
            match authenticate(&ctx, &request, &route).await {
                Ok(_) => Ok(()),
                Err(error) => Err(express::mark(error.into_response())),
            }
        })
    })
}
