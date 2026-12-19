use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;
use http::header::{CACHE_CONTROL, CONTENT_TYPE, VARY};
use http::{HeaderMap, HeaderValue};
use http_body::Body as HttpBody;
use tower_http::compression::Predicate;

use crate::express::NoVary;

pub const THRESHOLD: u64 = 1024;

pub fn is_compressible(content_type: &str) -> bool {
    let mime = content_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    if mime.starts_with("text/")
        || mime.ends_with("+json")
        || mime.ends_with("+text")
        || mime.ends_with("+xml")
    {
        return true;
    }
    matches!(
        mime.as_str(),
        "application/json"
            | "application/javascript"
            | "application/x-javascript"
            | "application/xml"
            | "application/x-www-form-urlencoded"
            | "application/vnd.apple.mpegurl"
            | "application/x-mpegurl"
            | "application/jsonl"
            | "application/x-ndjson"
            | "application/wasm"
            | "image/svg+xml"
            | "image/x-icon"
            | "image/bmp"
            | "font/ttf"
            | "font/otf"
    )
}

fn no_transform(headers: &HeaderMap) -> bool {
    headers
        .get(CACHE_CONTROL)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| {
            value
                .split(',')
                .any(|token| token.trim().eq_ignore_ascii_case("no-transform"))
        })
}

fn compressible_response(headers: &HeaderMap) -> bool {
    headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(is_compressible)
        && !no_transform(headers)
}

#[derive(Debug, Clone, Copy, Default)]
pub struct NodePredicate;

impl Predicate for NodePredicate {
    fn should_compress<B>(&self, response: &http::Response<B>) -> bool
    where
        B: HttpBody,
    {
        if response.extensions().get::<NoVary>().is_some()
            || !compressible_response(response.headers())
        {
            return false;
        }
        match response.body().size_hint().exact() {
            Some(size) => size >= THRESHOLD,
            None => true,
        }
    }
}

fn vary_tokens(header: &str) -> Vec<String> {
    header
        .split(',')
        .map(|token| token.trim_matches(' ').to_ascii_lowercase())
        .filter(|token| !token.is_empty())
        .collect()
}

pub fn vary_append(header: &str, field: &str) -> String {
    if header == "*" {
        return header.to_owned();
    }
    let existing = vary_tokens(header);
    if field == "*" || existing.iter().any(|token| token == "*") {
        return "*".to_owned();
    }
    if existing.contains(&field.to_ascii_lowercase()) {
        header.to_owned()
    } else if header.is_empty() {
        field.to_owned()
    } else {
        format!("{header}, {field}")
    }
}

pub async fn vary_layer(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    let values: Vec<String> = response
        .headers()
        .get_all(VARY)
        .iter()
        .filter(|value| value.as_bytes() != b"accept-encoding")
        .map(|value| {
            value
                .as_bytes()
                .iter()
                .map(|&byte| char::from(byte))
                .collect()
        })
        .collect();
    let tower_added = response
        .headers()
        .get_all(VARY)
        .iter()
        .any(|value| value.as_bytes() == b"accept-encoding");
    let header = values.join(", ");
    let should_vary = response.extensions().get::<NoVary>().is_none()
        && compressible_response(response.headers());
    let merged = if should_vary || tower_added {
        vary_append(&header, "Accept-Encoding")
    } else {
        header
    };
    let unchanged = values.len() == 1 && !tower_added && values.first() == Some(&merged);
    if unchanged || (values.is_empty() && merged.is_empty()) {
        return response;
    }
    if let Ok(value) = HeaderValue::from_str(&merged) {
        response.headers_mut().insert(VARY, value);
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vary_appends_like_the_vary_package() {
        assert_eq!(vary_append("", "Accept-Encoding"), "Accept-Encoding");
        assert_eq!(
            vary_append("Accept", "Accept-Encoding"),
            "Accept, Accept-Encoding"
        );
        assert_eq!(
            vary_append("Accept, accept-encoding", "Accept-Encoding"),
            "Accept, accept-encoding"
        );
        assert_eq!(vary_append("*", "Accept-Encoding"), "*");
        assert_eq!(vary_append("Accept, *", "Accept-Encoding"), "*");
    }

    #[test]
    fn compressible_types() {
        assert!(is_compressible("application/json; charset=utf-8"));
        assert!(is_compressible("text/html"));
        assert!(is_compressible("text/css; charset=utf-8"));
        assert!(!is_compressible("image/jpeg"));
        assert!(!is_compressible("application/octet-stream"));
    }
}
