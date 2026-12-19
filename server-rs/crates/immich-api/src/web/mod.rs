use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};
use std::time::{SystemTime, UNIX_EPOCH};

use axum::body::Body;
use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::Response;
use http::header::{
    ACCEPT, ACCEPT_ENCODING, ACCEPT_RANGES, CACHE_CONTROL, CONTENT_ENCODING, CONTENT_LENGTH,
    CONTENT_RANGE, CONTENT_TYPE, ETAG, IF_NONE_MATCH, LAST_MODIFIED, RANGE, VARY,
};
use http::request::Parts;
use http::{HeaderValue, Method, StatusCode};
use immich_services::Ctx;
use immich_services::auth::{validate_shared_link_key, validate_shared_link_slug};
use tokio::io::{AsyncReadExt, AsyncSeekExt};

use crate::express;

pub const EXCLUDE_PATHS: &[&str] = &[
    "/.well-known/immich",
    "/.well-known/webauthn",
    "/custom.css",
    "/favicon.ico",
];

static MIME: LazyLock<HashMap<String, String>> =
    LazyLock::new(|| serde_json::from_str(include_str!("mrmime.json")).unwrap_or_default());

pub fn mime_lookup(name: &str) -> Option<&'static str> {
    let lower = name.trim().to_ascii_lowercase();
    let extension = match lower.rfind('.') {
        Some(index) => &lower[index + 1..],
        None => lower.as_str(),
    };
    MIME.get(extension).map(String::as_str)
}

#[derive(Debug, Clone)]
struct StaticFile {
    abs: PathBuf,
    size: u64,
    content_type: String,
    last_modified: String,
    etag: String,
    encoding: Option<&'static str>,
}

fn mtime_millis(time: SystemTime) -> u128 {
    time.duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or_default()
}

fn to_file(name: &str, abs: PathBuf, metadata: &std::fs::Metadata) -> StaticFile {
    let encoding = if name.ends_with(".br") {
        Some("br")
    } else if name.ends_with(".gz") {
        Some("gzip")
    } else {
        None
    };
    let base = if encoding.is_some() {
        &name[..name.len() - 3]
    } else {
        name
    };
    let mut content_type = mime_lookup(base).unwrap_or_default().to_owned();
    if content_type == "text/html" {
        content_type.push_str(";charset=utf-8");
    }
    let modified = metadata.modified().unwrap_or(UNIX_EPOCH);
    let size = metadata.len();
    StaticFile {
        abs,
        size,
        content_type,
        last_modified: httpdate::fmt_http_date(modified),
        etag: format!("W/\"{size}-{}\"", mtime_millis(modified)),
        encoding,
    }
}

fn is_dotfile(name: &str) -> bool {
    name.starts_with('.') || name.contains("/.")
}

fn walk(root: &Path, dir: &Path, files: &mut HashMap<String, StaticFile>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let abs = entry.path();
        let Ok(metadata) = std::fs::metadata(&abs) else {
            continue;
        };
        if metadata.is_dir() {
            walk(root, &abs, files);
            continue;
        }
        let Ok(relative) = abs.strip_prefix(root) else {
            continue;
        };
        let name = relative.to_string_lossy().replace('\\', "/");
        if !name.contains(".well-known/") && is_dotfile(&name) {
            continue;
        }
        let file = to_file(&name, abs.clone(), &metadata);
        files.insert(format!("/{name}"), file);
    }
}

#[derive(Debug, Default)]
pub struct Web {
    files: HashMap<String, StaticFile>,
    index: Option<String>,
    enabled: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OpenGraphTags {
    pub title: String,
    pub description: String,
    pub image_url: Option<String>,
}

fn escape_attr(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn render(index: &str, meta: &OpenGraphTags) -> String {
    let title = escape_attr(&meta.title);
    let description = escape_attr(&meta.description);
    let image = meta
        .image_url
        .as_deref()
        .filter(|url| !url.is_empty())
        .map(|url| {
            format!(
                "<meta property=\"og:image\" content=\"{}\" />",
                escape_attr(url)
            )
        })
        .unwrap_or_default();
    let tags = format!(
        "\n    <meta name=\"description\" content=\"{description}\" />\n\n    <!-- Facebook Meta Tags -->\n    <meta property=\"og:type\" content=\"website\" />\n    <meta property=\"og:title\" content=\"{title}\" />\n    <meta property=\"og:description\" content=\"{description}\" />\n    {image}"
    );
    index.replacen("<!-- metadata:tags -->", &tags, 1)
}

pub async fn shared_link_metadata(
    ctx: &Ctx,
    auth: &immich_services::Auth,
    default_domain: Option<&str>,
) -> immich_core::error::ApiResult<Option<OpenGraphTags>> {
    let tags = immich_services::shared_link::get_metadata_tags(ctx, auth, default_domain).await?;
    Ok(tags.map(|tags| OpenGraphTags {
        title: tags.title,
        description: tags.description,
        image_url: tags.image_url,
    }))
}

fn decode_uri(path: &str) -> String {
    const RESERVED: &[u8] = b";/?:@&=+$,#";
    let bytes = path.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let hex = bytes.get(index + 1..index + 3);
            let value = hex
                .and_then(|hex| std::str::from_utf8(hex).ok())
                .and_then(|hex| u8::from_str_radix(hex, 16).ok());
            match value {
                Some(value) if RESERVED.contains(&value) => {
                    out.extend_from_slice(&bytes[index..index + 3]);
                }
                Some(value) => out.push(value),
                None => return path.to_owned(),
            }
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| path.to_owned())
}

fn parse_int_prefix(text: &str) -> Option<u64> {
    let trimmed = text.trim_start();
    let digits: String = trimmed.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok().filter(|value: &u64| *value > 0)
}

pub fn accepts_html(accept: Option<&str>) -> bool {
    let Some(accept) = accept.filter(|value| !value.is_empty()) else {
        return true;
    };
    accept.split(',').any(|range| {
        let mut parts = range.split(';');
        let media = parts.next().unwrap_or_default().trim().to_ascii_lowercase();
        let mut quality = 1.0f64;
        let mut extra_params = false;
        for param in parts {
            let Some((name, value)) = param.split_once('=') else {
                continue;
            };
            let name = name.trim().to_ascii_lowercase();
            let value = value.trim().trim_matches('"');
            if name == "q" {
                quality = value.parse().unwrap_or(0.0);
            } else if value != "*" {
                extra_params = true;
            }
        }
        let Some((kind, subtype)) = media.split_once('/') else {
            return false;
        };
        quality > 0.0
            && !extra_params
            && (kind == "*" || kind == "text")
            && (subtype == "*" || subtype == "html")
    })
}

impl Web {
    pub fn new(root: &str, index_html: &str) -> Self {
        let root_path = Path::new(root);
        let enabled = root_path.exists();
        let mut files = HashMap::new();
        if enabled {
            let root = std::fs::canonicalize(root_path).unwrap_or_else(|_| root_path.to_path_buf());
            walk(&root, &root, &mut files);
        }
        let index = match std::fs::read_to_string(index_html) {
            Ok(index) => Some(index),
            Err(_) => {
                tracing::warn!(target: "ApiService", "Unable to open {index_html}, skipping SSR.");
                None
            }
        };
        Self {
            files,
            index,
            enabled,
        }
    }

    fn lookup(&self, pathname: &str, extensions: &[&str]) -> Option<&StaticFile> {
        let uri = pathname.strip_suffix('/').unwrap_or(pathname);
        for extension in extensions {
            let suffix = if extension.is_empty() {
                String::new()
            } else {
                format!(".{extension}")
            };
            if !uri.is_empty()
                && let Some(file) = self.files.get(&format!("{uri}{suffix}"))
            {
                return Some(file);
            }
            if let Some(file) = self.files.get(&format!("{uri}/index{suffix}")) {
                return Some(file);
            }
        }
        None
    }

    async fn serve_static(&self, request: &Parts) -> Option<Response> {
        if !self.enabled {
            return None;
        }
        let accept_encoding = request
            .headers
            .get(ACCEPT_ENCODING)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default();
        let mut extensions = Vec::with_capacity(3);
        let lower = accept_encoding.to_ascii_lowercase();
        if lower.contains("br") {
            extensions.push("br");
        }
        if accept_encoding.contains("gzip") {
            extensions.push("gz");
        }
        extensions.push("");
        let raw = request.uri.path();
        let pathname = if raw.contains('%') {
            decode_uri(raw)
        } else {
            raw.to_owned()
        };
        let file = self.lookup(&pathname, &extensions)?;

        let if_none_match = request
            .headers
            .get(IF_NONE_MATCH)
            .and_then(|value| value.to_str().ok());
        if if_none_match == Some(file.etag.as_str()) {
            let mut response = Response::new(Body::empty());
            *response.status_mut() = StatusCode::NOT_MODIFIED;
            return Some(response);
        }

        let mut response = Response::new(Body::empty());
        let headers = response.headers_mut();
        headers.insert(VARY, HeaderValue::from_static("Accept-Encoding"));
        if pathname.starts_with("/_app/immutable") {
            headers.insert(
                CACHE_CONTROL,
                HeaderValue::from_static("public,max-age=31536000,immutable"),
            );
        }
        headers.insert(CONTENT_LENGTH, HeaderValue::from(file.size));
        if let Ok(value) = HeaderValue::from_str(&file.content_type) {
            headers.insert(CONTENT_TYPE, value);
        }
        if let Ok(value) = HeaderValue::from_str(&file.last_modified) {
            headers.insert(LAST_MODIFIED, value);
        }
        if let Some(encoding) = file.encoding {
            headers.insert(CONTENT_ENCODING, HeaderValue::from_static(encoding));
        }
        if let Ok(value) = HeaderValue::from_str(&file.etag) {
            headers.insert(ETAG, value);
        }

        let mut start = 0u64;
        let mut length = file.size;
        if let Some(range) = request
            .headers
            .get(RANGE)
            .and_then(|value| value.to_str().ok())
        {
            let spec = range.replacen("bytes=", "", 1);
            let mut bounds = spec.split('-');
            let first = bounds.next().unwrap_or_default();
            let second = bounds.next().unwrap_or_default();
            let mut end = parse_int_prefix(second).unwrap_or(file.size.saturating_sub(1));
            start = parse_int_prefix(first).unwrap_or(0);
            if end >= file.size {
                end = file.size.saturating_sub(1);
            }
            if start >= file.size {
                let mut response = Response::new(Body::empty());
                *response.status_mut() = StatusCode::RANGE_NOT_SATISFIABLE;
                response
                    .headers_mut()
                    .insert(VARY, HeaderValue::from_static("Accept-Encoding"));
                if let Ok(value) = HeaderValue::from_str(&format!("bytes */{}", file.size)) {
                    response.headers_mut().insert(CONTENT_RANGE, value);
                }
                return Some(response);
            }
            length = (end + 1).saturating_sub(start);
            *response.status_mut() = StatusCode::PARTIAL_CONTENT;
            let headers = response.headers_mut();
            if let Ok(value) = HeaderValue::from_str(&format!("bytes {start}-{end}/{}", file.size))
            {
                headers.insert(CONTENT_RANGE, value);
            }
            headers.insert(CONTENT_LENGTH, HeaderValue::from(length));
            headers.insert(ACCEPT_RANGES, HeaderValue::from_static("bytes"));
        }

        if request.method != Method::HEAD {
            match tokio::fs::File::open(&file.abs).await {
                Ok(mut handle) => {
                    if start > 0 && handle.seek(std::io::SeekFrom::Start(start)).await.is_err() {
                        return None;
                    }
                    let stream = tokio_util::io::ReaderStream::new(handle.take(length));
                    *response.body_mut() = Body::from_stream(stream);
                }
                Err(_) => return None,
            }
        }
        Some(response)
    }

    async fn ssr(&self, ctx: &Ctx, request: &Parts) -> Option<Response> {
        let url = request
            .uri
            .path_and_query()
            .map(|value| value.as_str())
            .unwrap_or_else(|| request.uri.path());
        let method = &request.method;
        if url.starts_with("/api")
            || (method != Method::GET && method != Method::HEAD)
            || EXCLUDE_PATHS.iter().any(|path| url.starts_with(path))
        {
            return None;
        }

        let accept = request
            .headers
            .get(ACCEPT)
            .and_then(|value| value.to_str().ok());
        if !accepts_html(accept) {
            let mut response = express::message(
                StatusCode::NOT_ACCEPTABLE,
                &format!(
                    "The route {} was requested as {}, but only returns text/html",
                    request.uri.path(),
                    accept.unwrap_or_default()
                ),
            );
            response.extensions_mut().insert(express::NoVary);
            return Some(express::finalize(method, &request.headers, response).await);
        }

        let index = self.index.clone().unwrap_or_default();
        let mut status = StatusCode::OK;
        let mut html = index.clone();
        let client = request.extensions.get::<crate::client_ip::ClientInfo>();
        let default_domain = client.and_then(|client| {
            client
                .host
                .as_ref()
                .map(|host| format!("{}://{host}", client.protocol))
        });

        let mut auth = None;
        if let Some(key) = url.strip_prefix("/share/").filter(|key| !key.is_empty()) {
            match validate_shared_link_key(ctx, key).await {
                Ok(found) => auth = Some(found),
                Err(_) => status = StatusCode::NOT_FOUND,
            }
        }
        if let Some(slug) = url.strip_prefix("/s/").filter(|slug| !slug.is_empty()) {
            match validate_shared_link_slug(ctx, slug).await {
                Ok(found) => auth = Some(found),
                Err(_) => status = StatusCode::NOT_FOUND,
            }
        }
        if let Some(auth) = auth {
            match shared_link_metadata(ctx, &auth, default_domain.as_deref()).await {
                Ok(Some(meta)) => html = render(&index, &meta),
                Ok(None) => {}
                Err(_) => status = StatusCode::NOT_FOUND,
            }
        }

        let mut response = express::text(status, "text/html", html);
        response
            .headers_mut()
            .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
        response.extensions_mut().insert(express::NoVary);
        Some(express::finalize(method, &request.headers, response).await)
    }
}

#[derive(Clone)]
pub struct WebState {
    pub web: Arc<Web>,
    pub ctx: Ctx,
}

pub async fn layer(State(state): State<WebState>, request: Request, next: Next) -> Response {
    let (parts, body) = request.into_parts();
    if let Some(response) = state.web.serve_static(&parts).await {
        return response;
    }
    if let Some(mut response) = state.web.ssr(&state.ctx, &parts).await {
        if parts.method == Method::HEAD {
            *response.body_mut() = Body::empty();
        }
        return response;
    }
    next.run(Request::from_parts(parts, body)).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mime_table() {
        assert_eq!(mime_lookup("robots.txt"), Some("text/plain"));
        assert_eq!(mime_lookup("a/b/app.JS"), Some("text/javascript"));
        assert_eq!(mime_lookup("favicon.ico"), None);
        assert_eq!(mime_lookup("manifest.json"), Some("application/json"));
    }

    #[test]
    fn accept_negotiation() {
        assert!(accepts_html(None));
        assert!(accepts_html(Some("")));
        assert!(accepts_html(Some("*/*")));
        assert!(accepts_html(Some("text/html,application/xhtml+xml")));
        assert!(accepts_html(Some("text/*;q=0.5")));
        assert!(!accepts_html(Some("application/json")));
        assert!(!accepts_html(Some("text/html;q=0")));
        assert!(!accepts_html(Some("image/png")));
    }

    #[test]
    fn decodes_like_decode_uri() {
        assert_eq!(decode_uri("/a%20b"), "/a b");
        assert_eq!(decode_uri("/a%2Fb"), "/a%2Fb");
        assert_eq!(decode_uri("/a%zz"), "/a%zz");
    }

    #[test]
    fn renders_open_graph_tags() {
        let html = render(
            "<head><!-- metadata:tags --></head>",
            &OpenGraphTags {
                title: "A & B".into(),
                description: "<desc>".into(),
                image_url: None,
            },
        );
        assert!(html.contains("<meta property=\"og:title\" content=\"A &amp; B\" />"));
        assert!(html.contains("content=\"&lt;desc&gt;\""));
    }
}
