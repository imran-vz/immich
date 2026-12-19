use axum::body::Body;
use axum::response::Response;
use base64::Engine;
use bytes::Bytes;
use http::header::{
    CACHE_CONTROL, CONTENT_LENGTH, CONTENT_TYPE, ETAG, IF_MODIFIED_SINCE, IF_NONE_MATCH,
    LAST_MODIFIED, TRANSFER_ENCODING,
};
use http::{HeaderMap, HeaderValue, Method, StatusCode, Uri};
use immich_core::correlation::CorrelationId;
use immich_core::enums::ImmichHeader;
use serde::Serialize;
use sha1::{Digest, Sha1};

#[derive(Debug, Clone, Copy)]
pub struct ExpressSend;

#[derive(Debug, Clone, Copy)]
pub struct NoVary;

#[derive(Debug, Clone)]
pub struct OriginalUri(pub Uri);

pub fn etag(body: &[u8]) -> String {
    let digest = Sha1::digest(body);
    let hash = base64::engine::general_purpose::STANDARD.encode(digest);
    format!("\"{:x}-{}\"", body.len(), &hash[..27])
}

pub fn set_charset(content_type: &str) -> String {
    let mut parts = content_type.split(';');
    let mime = parts.next().unwrap_or_default().trim();
    let mut params: Vec<String> = parts
        .map(str::trim)
        .filter(|param| !param.is_empty())
        .filter(|param| {
            !param
                .split('=')
                .next()
                .is_some_and(|name| name.trim().eq_ignore_ascii_case("charset"))
        })
        .map(str::to_owned)
        .collect();
    params.push("charset=utf-8".to_owned());
    format!("{mime}; {}", params.join("; "))
}

fn joined(headers: &HeaderMap, name: http::header::HeaderName) -> Option<String> {
    let values: Vec<String> = headers
        .get_all(name)
        .iter()
        .map(|value| {
            value
                .as_bytes()
                .iter()
                .map(|&byte| char::from(byte))
                .collect()
        })
        .collect();
    let text = values.join(", ");
    (!values.is_empty() && !text.is_empty()).then_some(text)
}

fn first(headers: &HeaderMap, name: http::header::HeaderName) -> Option<String> {
    headers
        .get(name)
        .map(|value| {
            value
                .as_bytes()
                .iter()
                .map(|&byte| char::from(byte))
                .collect::<String>()
        })
        .filter(|text| !text.is_empty())
}

fn no_cache(cache_control: &str) -> bool {
    cache_control
        .split(',')
        .any(|token| token.trim_matches(|c: char| c.is_whitespace()) == "no-cache")
}

fn token_list(text: &str) -> Vec<&str> {
    let mut list = Vec::new();
    let (mut start, mut end) = (0, 0);
    for (index, byte) in text.bytes().enumerate() {
        match byte {
            b' ' => {
                if start == end {
                    start = index + 1;
                    end = index + 1;
                }
            }
            b',' => {
                list.push(text.get(start..end).unwrap_or_default());
                start = index + 1;
                end = index + 1;
            }
            _ => end = index + 1,
        }
    }
    list.push(text.get(start..end).unwrap_or_default());
    list
}

fn http_date_millis(text: &str) -> Option<i64> {
    if let Ok(time) = httpdate::parse_http_date(text) {
        let seconds = time.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
        return i64::try_from(seconds).ok().map(|seconds| seconds * 1000);
    }
    chrono::DateTime::parse_from_rfc2822(text)
        .or_else(|_| chrono::DateTime::parse_from_rfc3339(text))
        .ok()
        .map(|time| time.timestamp_millis())
}

pub fn fresh(request: &HeaderMap, response: &HeaderMap) -> bool {
    let modified_since = first(request, IF_MODIFIED_SINCE);
    let none_match = joined(request, IF_NONE_MATCH);
    if modified_since.is_none() && none_match.is_none() {
        return false;
    }
    if joined(request, CACHE_CONTROL).is_some_and(|value| no_cache(&value)) {
        return false;
    }
    if let Some(none_match) = none_match {
        if none_match == "*" {
            return true;
        }
        let Some(etag) = first(response, ETAG) else {
            return false;
        };
        return token_list(&none_match).into_iter().any(|candidate| {
            candidate == etag
                || candidate.strip_prefix("W/") == Some(etag.as_str())
                || etag.strip_prefix("W/") == Some(candidate)
        });
    }
    let last_modified = first(response, LAST_MODIFIED).and_then(|value| http_date_millis(&value));
    let since = modified_since.and_then(|value| http_date_millis(&value));
    matches!((last_modified, since), (Some(last), Some(since)) if last <= since)
}

pub fn mark(mut response: Response) -> Response {
    response.extensions_mut().insert(ExpressSend);
    response
}

pub fn text(status: StatusCode, content_type: &'static str, body: impl Into<Bytes>) -> Response {
    let mut response = Response::new(Body::from(body.into()));
    *response.status_mut() = status;
    response
        .headers_mut()
        .insert(CONTENT_TYPE, HeaderValue::from_static(content_type));
    mark(response)
}

pub fn json(status: StatusCode, value: &impl Serialize) -> Response {
    let body = immich_openapi::js::to_json_vec(value)
        .unwrap_or_else(|_| br#"{"message":"Internal server error"}"#.to_vec());
    text(status, "application/json", body)
}

pub fn no_body(status: StatusCode) -> Response {
    let body = Body::from_stream(futures::stream::empty::<
        Result<Bytes, std::convert::Infallible>,
    >());
    let mut response = Response::new(body);
    *response.status_mut() = status;
    response
}

#[derive(Serialize)]
struct Message<'a> {
    message: &'a str,
}

pub fn message(status: StatusCode, message: &str) -> Response {
    json(status, &Message { message })
}

pub async fn finalize(method: &Method, request: &HeaderMap, response: Response) -> Response {
    if response.extensions().get::<ExpressSend>().is_none() {
        return response;
    }
    let (mut parts, body) = response.into_parts();
    let bytes = axum::body::to_bytes(body, usize::MAX)
        .await
        .unwrap_or_default();
    let content_type = parts
        .headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(set_charset);
    if let Some(content_type) = content_type
        && let Ok(value) = HeaderValue::from_str(&content_type)
    {
        parts.headers.insert(CONTENT_TYPE, value);
    }
    if !parts.headers.contains_key(ETAG)
        && let Ok(value) = HeaderValue::from_str(&etag(&bytes))
    {
        parts.headers.insert(ETAG, value);
    }
    let status = parts.status.as_u16();
    let cacheable = (200..300).contains(&status) || status == 304;
    if (method == Method::GET || method == Method::HEAD)
        && cacheable
        && fresh(request, &parts.headers)
    {
        parts.status = StatusCode::NOT_MODIFIED;
    }
    let body = if parts.status == StatusCode::NO_CONTENT || parts.status == StatusCode::NOT_MODIFIED
    {
        parts.headers.remove(CONTENT_TYPE);
        parts.headers.remove(CONTENT_LENGTH);
        parts.headers.remove(TRANSFER_ENCODING);
        Body::empty()
    } else if parts.status == StatusCode::RESET_CONTENT {
        parts
            .headers
            .insert(CONTENT_LENGTH, HeaderValue::from_static("0"));
        parts.headers.remove(TRANSFER_ENCODING);
        Body::empty()
    } else {
        parts
            .headers
            .insert(CONTENT_LENGTH, HeaderValue::from(bytes.len()));
        Body::from(bytes)
    };
    parts.extensions.remove::<ExpressSend>();
    Response::from_parts(parts, body)
}

pub fn is_nest_path(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    let trimmed = lower.strip_suffix('/').unwrap_or(&lower);
    trimmed == "/api" || lower.starts_with("/api/") || crate::web::EXCLUDE_PATHS.contains(&trimmed)
}

pub fn nest_not_found(method: &Method, uri: &Uri, correlation: Option<&CorrelationId>) -> Response {
    let url = uri
        .path_and_query()
        .map(|value| value.as_str().to_owned())
        .unwrap_or_else(|| uri.path().to_owned());
    let mut response = message(
        StatusCode::NOT_FOUND,
        &format!("Cannot {} {url}", method.as_str()),
    );
    let id = correlation.cloned().unwrap_or_else(CorrelationId::generate);
    if let Some(value) = id.header_value() {
        response
            .headers_mut()
            .insert(ImmichHeader::CorrelationId.header_name(), value);
    }
    response
}

fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

fn encode_url(path: &str) -> String {
    let bytes = path.as_bytes();
    let mut out = String::with_capacity(path.len());
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        let allowed =
            matches!(byte, 0x21 | 0x23..=0x3B | 0x3D | 0x3F..=0x5F | 0x61..=0x7A | 0x7C | 0x7E);
        let valid_escape = byte == b'%'
            && bytes.get(index + 1).is_some_and(u8::is_ascii_hexdigit)
            && bytes.get(index + 2).is_some_and(u8::is_ascii_hexdigit);
        if (allowed && byte != b'%') || valid_escape {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
        index += 1;
    }
    out
}

pub fn html_document(message: &str) -> String {
    let body = escape_html(message)
        .replace('\n', "<br>")
        .replace("  ", " &nbsp;");
    format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<title>Error</title>\n</head>\n<body>\n<pre>{body}</pre>\n</body>\n</html>\n"
    )
}

pub fn express_not_found(method: &Method, uri: &Uri) -> Response {
    let message = format!("Cannot {} {}", method.as_str(), encode_url(uri.path()));
    let body = html_document(&message);
    let mut response = Response::new(Body::from(body.clone()));
    *response.status_mut() = StatusCode::NOT_FOUND;
    let headers = response.headers_mut();
    headers.insert(
        "content-security-policy",
        HeaderValue::from_static("default-src 'none'"),
    );
    headers.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        CONTENT_TYPE,
        HeaderValue::from_static("text/html; charset=utf-8"),
    );
    headers.insert(CONTENT_LENGTH, HeaderValue::from(body.len()));
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn etags_match_express() {
        assert_eq!(
            etag(br#"{"res":"pong"}"#),
            "\"e-X79OU2IZYkDmLU4ZK9k3d4mHVbI\""
        );
        assert_eq!(etag(b""), "\"0-2jmj7l5rSw0yVb/vlWAYkK/YBwk\"");
        assert_eq!(
            etag(br#"{"message":"Cannot GET /api/xyz"}"#),
            "\"21-WsHr0D+nScTqAskb0nQdEbHoI64\""
        );
    }

    #[test]
    fn charset() {
        assert_eq!(
            set_charset("application/json"),
            "application/json; charset=utf-8"
        );
        assert_eq!(
            set_charset("text/html; charset=latin1"),
            "text/html; charset=utf-8"
        );
        assert_eq!(set_charset("text/css"), "text/css; charset=utf-8");
    }

    #[test]
    fn freshness() {
        let mut request = HeaderMap::new();
        let mut response = HeaderMap::new();
        response.insert(ETAG, HeaderValue::from_static("\"e-abc\""));
        assert!(!fresh(&request, &response));
        request.insert(
            IF_NONE_MATCH,
            HeaderValue::from_static("\"x\", W/\"e-abc\""),
        );
        assert!(fresh(&request, &response));
        request.insert(CACHE_CONTROL, HeaderValue::from_static("no-cache"));
        assert!(!fresh(&request, &response));
        request.insert(CACHE_CONTROL, HeaderValue::from_static("NO-CACHE"));
        assert!(fresh(&request, &response));
    }

    #[test]
    fn freshness_matches_fresh_2() {
        let mut response = HeaderMap::new();
        response.insert(ETAG, HeaderValue::from_static("\"e-abc\""));
        response.insert(
            LAST_MODIFIED,
            HeaderValue::from_static("Tue, 01 Dec 2026 00:00:00 GMT"),
        );
        let request = |pairs: &[(http::header::HeaderName, &'static str)]| {
            let mut headers = HeaderMap::new();
            for (name, value) in pairs {
                headers.append(name.clone(), HeaderValue::from_static(value));
            }
            headers
        };
        assert!(fresh(&request(&[(IF_NONE_MATCH, "*")]), &HeaderMap::new()));
        assert!(!fresh(&request(&[(IF_NONE_MATCH, "")]), &response));
        assert!(fresh(
            &request(&[(IF_NONE_MATCH, "\"x\""), (IF_NONE_MATCH, "\"e-abc\"")]),
            &response
        ));
        assert!(!fresh(
            &request(&[
                (IF_NONE_MATCH, "\"x\""),
                (IF_MODIFIED_SINCE, "Wed, 02 Dec 2026 00:00:00 GMT")
            ]),
            &response
        ));
        assert!(fresh(
            &request(&[(IF_MODIFIED_SINCE, "Wed, 02 Dec 2026 00:00:00 GMT")]),
            &response
        ));
        assert!(!fresh(
            &request(&[(IF_MODIFIED_SINCE, "Mon, 30 Nov 2026 00:00:00 GMT")]),
            &response
        ));
        assert!(!fresh(
            &request(&[
                (IF_NONE_MATCH, "\"e-abc\""),
                (CACHE_CONTROL, "max-age=0, no-cache")
            ]),
            &response
        ));
    }

    #[test]
    fn finalhandler_document_length() {
        assert_eq!(html_document("Cannot POST /photos").len(), 146);
        assert_eq!(encode_url("/a b/%41/%zz"), "/a%20b/%41/%25zz");
    }
}
