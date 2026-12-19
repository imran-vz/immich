use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::{Request, State};
use axum::middleware::{Next, from_fn_with_state};
use axum::response::Response;
use http::header::{CACHE_CONTROL, VARY};
use http::request::Parts;
use http::{HeaderValue, Method, StatusCode};
use immich_services::Ctx;
use immich_services::file_response::{FileRequest, redirect_with_status};
use tower_service::Service;

use crate::express;
use crate::web::{self, EXCLUDE_PATHS, Web, WebState};

const MAINTENANCE_PATH: &str = "/maintenance";

#[derive(Clone, Copy)]
struct NotStatic;

#[derive(Clone)]
pub struct MaintenanceWeb {
    statics: Router,
    index: Arc<String>,
}

async fn not_static() -> Response {
    let mut response = Response::new(Body::empty());
    response.extensions_mut().insert(NotStatic);
    response
}

fn probe_method() -> Method {
    Method::from_bytes(b"STATIC").unwrap_or(Method::OPTIONS)
}

impl MaintenanceWeb {
    pub fn new(ctx: &Ctx) -> Self {
        let paths = &ctx.env.resource_paths.web;
        let web = Arc::new(Web::new(&paths.root, &paths.index_html));
        let statics = Router::new().fallback(not_static).layer(from_fn_with_state(
            WebState {
                web,
                ctx: ctx.clone(),
            },
            web::layer,
        ));
        let index = std::fs::read_to_string(&paths.index_html).unwrap_or_default();
        Self {
            statics,
            index: Arc::new(index),
        }
    }

    async fn serve_static(&self, request: &Parts) -> Option<Response> {
        let mut probe = Request::new(Body::empty());
        *probe.method_mut() = probe_method();
        *probe.uri_mut() = request.uri.clone();
        *probe.headers_mut() = request.headers.clone();
        let mut statics = self.statics.clone();
        let response = match statics.call(probe).await {
            Ok(response) => response,
            Err(infallible) => match infallible {},
        };
        if response.extensions().get::<NotStatic>().is_some() {
            return None;
        }
        if request.method == Method::HEAD {
            let (parts, _) = response.into_parts();
            return Some(Response::from_parts(parts, Body::empty()));
        }
        Some(response)
    }

    async fn ssr(&self, request: &Parts) -> Option<Response> {
        let url = request
            .uri
            .path_and_query()
            .map(|value| value.as_str())
            .unwrap_or_else(|| request.uri.path());
        if url.starts_with("/api")
            || request.method != Method::GET
            || EXCLUDE_PATHS.iter().any(|path| url.starts_with(path))
        {
            return None;
        }

        if !url.starts_with(MAINTENANCE_PATH) {
            let params = form_urlencoded::Serializer::new(String::new())
                .append_pair("continue", request.uri.path())
                .finish();
            let file_request = FileRequest {
                method: &request.method,
                headers: &request.headers,
            };
            let mut response = redirect_with_status(
                file_request,
                StatusCode::FOUND,
                &format!("{MAINTENANCE_PATH}?{params}"),
            );
            response
                .headers_mut()
                .insert(VARY, HeaderValue::from_static("Accept"));
            response.extensions_mut().insert(express::NoVary);
            return Some(response);
        }

        let mut response = express::text(StatusCode::OK, "text/html", self.index.to_string());
        response
            .headers_mut()
            .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
        response.extensions_mut().insert(express::NoVary);
        Some(express::finalize(&request.method, &request.headers, response).await)
    }
}

pub async fn layer(State(web): State<MaintenanceWeb>, request: Request, next: Next) -> Response {
    let (parts, body) = request.into_parts();
    if let Some(response) = web.serve_static(&parts).await {
        return response;
    }
    if let Some(response) = web.ssr(&parts).await {
        return response;
    }
    next.run(Request::from_parts(parts, body)).await
}
