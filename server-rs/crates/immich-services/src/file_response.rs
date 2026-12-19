use std::time::{SystemTime, UNIX_EPOCH};

use axum::body::Body;
use axum::response::Response;
use http::header::{
    ACCEPT, ACCEPT_RANGES, CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_RANGE,
    CONTENT_TYPE, ETAG, IF_MATCH, IF_MODIFIED_SINCE, IF_NONE_MATCH, IF_RANGE, IF_UNMODIFIED_SINCE,
    LAST_MODIFIED, LOCATION, RANGE, VARY,
};
use http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode};
use immich_core::{ApiError, ApiResult};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use tokio::io::{AsyncReadExt, AsyncSeekExt};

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

const NOT_FOUND_BODY: &str = r#"{"message":"Not Found"}"#;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CacheControl {
    PrivateWithCache,
    PrivateWithoutCache,
    None,
}

impl CacheControl {
    fn header(self) -> Option<&'static str> {
        match self {
            CacheControl::PrivateWithCache => Some(
                "private, max-age=86400, no-transform, stale-while-revalidate=2592000, stale-if-error=2592000",
            ),
            CacheControl::PrivateWithoutCache => Some("private, no-cache, no-transform"),
            CacheControl::None => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImmichFileResponse {
    pub path: String,
    pub content_type: String,
    pub cache_control: CacheControl,
    pub file_name: Option<String>,
}

#[derive(Debug, Clone, Copy)]
pub struct FileRequest<'a> {
    pub method: &'a Method,
    pub headers: &'a HeaderMap,
}

fn header<'a>(headers: &'a HeaderMap, name: &HeaderName) -> Option<&'a str> {
    headers.get(name).and_then(|value| value.to_str().ok())
}

fn insert(headers: &mut HeaderMap, name: HeaderName, value: &str) {
    if let Ok(value) = HeaderValue::from_str(value) {
        headers.insert(name, value);
    }
}

fn parse_http_date(value: &str) -> Option<SystemTime> {
    httpdate::parse_http_date(value.trim()).ok()
}

fn seconds(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default()
}

fn js_mtime_ms(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .map(|duration| (duration.as_nanos() + 500_000) / 1_000_000)
        .ok()
        .and_then(|ms| u64::try_from(ms).ok())
        .unwrap_or_default()
}

fn parse_token_list(value: &str) -> Vec<&str> {
    let mut list = Vec::new();
    let mut start = 0;
    let mut end = 0;
    for (index, byte) in value.bytes().enumerate() {
        match byte {
            b' ' => {
                if start == end {
                    start = index + 1;
                    end = index + 1;
                }
            }
            b',' => {
                list.push(&value[start..end]);
                start = index + 1;
                end = index + 1;
            }
            _ => end = index + 1,
        }
    }
    list.push(&value[start..end]);
    list
}

fn etag_matches(candidate: &str, etag: &str) -> bool {
    candidate == etag
        || candidate.strip_prefix("W/") == Some(etag)
        || etag.strip_prefix("W/") == Some(candidate)
}

fn is_precondition_failure(request: &HeaderMap, etag: &str, modified: SystemTime) -> bool {
    if let Some(matches) = header(request, &IF_MATCH).filter(|value| !value.is_empty()) {
        return matches != "*"
            && parse_token_list(matches)
                .iter()
                .all(|candidate| !etag_matches(candidate, etag));
    }
    if let Some(since) = header(request, &IF_UNMODIFIED_SINCE).and_then(parse_http_date) {
        return seconds(modified) > seconds(since);
    }
    false
}

fn has_no_cache(value: &str) -> bool {
    value.split(',').any(|token| {
        token
            .trim_matches(|c: char| c.is_whitespace())
            .eq("no-cache")
    })
}

fn is_fresh(request: &HeaderMap, etag: &str, modified: SystemTime) -> bool {
    let modified_since = header(request, &IF_MODIFIED_SINCE).filter(|value| !value.is_empty());
    let none_match = header(request, &IF_NONE_MATCH).filter(|value| !value.is_empty());
    if modified_since.is_none() && none_match.is_none() {
        return false;
    }
    if header(request, &CACHE_CONTROL).is_some_and(has_no_cache) {
        return false;
    }
    if let Some(none_match) = none_match {
        if none_match == "*" {
            return true;
        }
        return parse_token_list(none_match)
            .iter()
            .any(|candidate| etag_matches(candidate, etag));
    }
    match modified_since.and_then(parse_http_date) {
        Some(since) => seconds(modified) <= seconds(since),
        None => false,
    }
}

fn is_range_fresh(request: &HeaderMap, etag: &str, modified: SystemTime) -> bool {
    let Some(if_range) = header(request, &IF_RANGE).filter(|value| !value.is_empty()) else {
        return true;
    };
    if if_range.contains('"') {
        return if_range.contains(etag);
    }
    parse_http_date(if_range).is_some_and(|since| seconds(modified) <= seconds(since))
}

fn parse_position(value: &str) -> Option<i128> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    Some(value.parse::<i128>().unwrap_or(i128::MAX))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeResult {
    Malformed,
    Unsatisfiable,
    Ranges(u64, u64, usize),
}

pub fn parse_range(size: u64, value: &str) -> RangeResult {
    let Some(index) = value.find('=') else {
        return RangeResult::Malformed;
    };
    let size = i128::from(size);
    let mut ranges: Vec<(i128, i128)> = Vec::new();
    for part in value[index + 1..].split(',') {
        let Some(dash) = part.find('-') else {
            return RangeResult::Malformed;
        };
        let start_text = part[..dash].trim();
        let end_text = part[dash + 1..].trim();
        let mut start = parse_position(start_text);
        let mut end = parse_position(end_text);
        if start_text.is_empty() {
            start = end.map(|suffix| size - suffix);
            end = Some(size - 1);
        } else if end_text.is_empty() {
            end = Some(size - 1);
        }
        let (Some(start), Some(end)) = (start, end) else {
            return RangeResult::Malformed;
        };
        let end = end.min(size - 1);
        if start > end || start < 0 {
            continue;
        }
        ranges.push((start, end));
    }
    if ranges.is_empty() {
        return RangeResult::Unsatisfiable;
    }
    ranges.sort_by_key(|range| range.0);
    let mut combined: Vec<(i128, i128)> = Vec::new();
    for range in ranges {
        match combined.last_mut() {
            Some(last) if range.0 <= last.1 + 1 => last.1 = last.1.max(range.1),
            _ => combined.push(range),
        }
    }
    let (start, end) = combined[0];
    RangeResult::Ranges(
        u64::try_from(start).unwrap_or_default(),
        u64::try_from(end).unwrap_or_default(),
        combined.len(),
    )
}

fn is_bytes_range(value: &str) -> bool {
    value.trim_start_matches(' ').starts_with("bytes=")
}

fn express_content_type(value: &str) -> String {
    let has_charset = value
        .split(';')
        .skip(1)
        .any(|param| param.trim().to_ascii_lowercase().starts_with("charset="));
    let mime = value.split(';').next().unwrap_or_default().trim();
    if !has_charset && mime.to_ascii_lowercase().starts_with("text/") {
        format!("{value}; charset=utf-8")
    } else {
        value.to_owned()
    }
}

pub fn content_disposition(file_name: &str) -> String {
    format!(
        "inline; filename*=UTF-8''{}",
        utf8_percent_encode(file_name, URI_COMPONENT)
    )
}

fn error_response(mut headers: HeaderMap) -> Response {
    headers.insert(
        CONTENT_TYPE,
        HeaderValue::from_static("application/json; charset=utf-8"),
    );
    headers.insert(CONTENT_LENGTH, HeaderValue::from(NOT_FOUND_BODY.len()));
    let mut response = Response::new(Body::from(NOT_FOUND_BODY));
    *response.status_mut() = StatusCode::NOT_FOUND;
    *response.headers_mut() = headers;
    response
}

fn remove_content_header_fields(headers: &mut HeaderMap) {
    for name in [
        "content-encoding",
        "content-language",
        "content-length",
        "content-range",
        "content-type",
    ] {
        headers.remove(name);
    }
}

pub async fn send_file(request: FileRequest<'_>, file: ImmichFileResponse) -> ApiResult<Response> {
    let metadata = match tokio::fs::metadata(&file.path).await {
        Ok(metadata) if metadata.is_file() => metadata,
        _ => return Err(ApiError::status(StatusCode::NOT_FOUND)),
    };
    if tokio::fs::File::open(&file.path).await.is_err() {
        return Err(ApiError::status(StatusCode::NOT_FOUND));
    }

    let mut headers = HeaderMap::new();
    if let Some(cache_control) = file.cache_control.header() {
        insert(&mut headers, CACHE_CONTROL, cache_control);
    }
    insert(
        &mut headers,
        CONTENT_TYPE,
        &express_content_type(&file.content_type),
    );
    if let Some(name) = &file.file_name {
        insert(
            &mut headers,
            CONTENT_DISPOSITION,
            &content_disposition(name),
        );
    }

    let size = metadata.len();
    let mtime_ms = js_mtime_ms(metadata.modified().unwrap_or(UNIX_EPOCH));
    let modified = UNIX_EPOCH + std::time::Duration::from_millis(mtime_ms);
    let etag = format!("W/\"{size:x}-{mtime_ms:x}\"");

    headers.insert(ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    if !headers.contains_key(CACHE_CONTROL) {
        headers.insert(CACHE_CONTROL, HeaderValue::from_static("public, max-age=0"));
    }
    insert(
        &mut headers,
        LAST_MODIFIED,
        &httpdate::fmt_http_date(modified),
    );
    insert(&mut headers, ETAG, &etag);

    let conditional = [
        IF_MATCH,
        IF_UNMODIFIED_SINCE,
        IF_NONE_MATCH,
        IF_MODIFIED_SINCE,
    ]
    .iter()
    .any(|name| {
        request
            .headers
            .get(name)
            .is_some_and(|value| !value.is_empty())
    });
    if conditional {
        if is_precondition_failure(request.headers, &etag, modified) {
            return Ok(error_response(headers));
        }
        if is_fresh(request.headers, &etag, modified) {
            remove_content_header_fields(&mut headers);
            let mut response = Response::new(Body::empty());
            *response.status_mut() = StatusCode::NOT_MODIFIED;
            *response.headers_mut() = headers;
            return Ok(response);
        }
    }

    let mut status = StatusCode::OK;
    let mut start = 0u64;
    let mut length = size;
    if let Some(range) = header(request.headers, &RANGE)
        && is_bytes_range(range)
    {
        let parsed = if is_range_fresh(request.headers, &etag, modified) {
            parse_range(size, range)
        } else {
            RangeResult::Malformed
        };
        match parsed {
            RangeResult::Unsatisfiable => {
                insert(&mut headers, CONTENT_RANGE, &format!("bytes */{size}"));
                return Ok(error_response(headers));
            }
            RangeResult::Ranges(first, last, 1) => {
                status = StatusCode::PARTIAL_CONTENT;
                insert(
                    &mut headers,
                    CONTENT_RANGE,
                    &format!("bytes {first}-{last}/{size}"),
                );
                start = first;
                length = last - first + 1;
            }
            _ => {}
        }
    }
    headers.insert(CONTENT_LENGTH, HeaderValue::from(length));

    let body = if request.method == Method::HEAD {
        Body::empty()
    } else {
        let mut handle = tokio::fs::File::open(&file.path)
            .await
            .map_err(|_| ApiError::status(StatusCode::NOT_FOUND))?;
        if start > 0 {
            handle.seek(std::io::SeekFrom::Start(start)).await?;
        }
        Body::from_stream(tokio_util::io::ReaderStream::new(handle.take(length)))
    };

    let mut response = Response::new(body);
    *response.status_mut() = status;
    *response.headers_mut() = headers;
    Ok(response)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RedirectFormat {
    Text,
    Html,
}

struct AcceptSpec {
    kind: String,
    subtype: String,
    params: Vec<(String, String)>,
    q: f64,
    index: usize,
}

fn split_quoted(value: &str, separator: char) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut quoted = false;
    let mut start = 0;
    for (index, c) in value.char_indices() {
        if c == '"' {
            quoted = !quoted;
        } else if c == separator && !quoted {
            parts.push(&value[start..index]);
            start = index + 1;
        }
    }
    parts.push(&value[start..]);
    parts
}

fn parse_accept(accept: &str) -> Vec<AcceptSpec> {
    let mut specs = Vec::new();
    for (index, entry) in split_quoted(accept, ',').into_iter().enumerate() {
        let mut segments = split_quoted(entry, ';').into_iter();
        let media = segments.next().unwrap_or_default().trim();
        let Some((kind, subtype)) = media.split_once('/') else {
            continue;
        };
        if kind.is_empty()
            || subtype.is_empty()
            || kind.contains(char::is_whitespace)
            || subtype.contains(char::is_whitespace)
        {
            continue;
        }
        let mut q = 1.0;
        let mut params = Vec::new();
        for segment in segments {
            let (key, value) = match segment.split_once('=') {
                Some((key, value)) => (key.trim().to_ascii_lowercase(), value.trim()),
                None => (segment.trim().to_ascii_lowercase(), ""),
            };
            let value = value
                .strip_prefix('"')
                .and_then(|value| value.strip_suffix('"'))
                .unwrap_or(value);
            if key == "q" {
                q = value.parse::<f64>().unwrap_or(f64::NAN);
                break;
            }
            params.push((key, value.to_owned()));
        }
        specs.push(AcceptSpec {
            kind: kind.to_owned(),
            subtype: subtype.to_owned(),
            params,
            q,
            index,
        });
    }
    specs
}

#[derive(Debug, Clone, Copy)]
struct Priority {
    i: usize,
    o: i64,
    q: f64,
    s: u8,
}

fn specify(kind: &str, subtype: &str, spec: &AcceptSpec, index: usize) -> Option<Priority> {
    let mut s = 0;
    if spec.kind.eq_ignore_ascii_case(kind) {
        s |= 4;
    } else if spec.kind != "*" {
        return None;
    }
    if spec.subtype.eq_ignore_ascii_case(subtype) {
        s |= 2;
    } else if spec.subtype != "*" {
        return None;
    }
    if !spec.params.is_empty() {
        if spec
            .params
            .iter()
            .all(|(_, value)| value == "*" || value.is_empty())
        {
            s |= 1;
        } else {
            return None;
        }
    }
    Some(Priority {
        i: index,
        o: i64::try_from(spec.index).unwrap_or(i64::MAX),
        q: spec.q,
        s,
    })
}

fn priority_for(kind: &str, subtype: &str, specs: &[AcceptSpec], index: usize) -> Priority {
    let mut priority = Priority {
        i: index,
        o: -1,
        q: 0.0,
        s: 0,
    };
    for spec in specs {
        let Some(candidate) = specify(kind, subtype, spec, index) else {
            continue;
        };
        let by_s = i16::from(priority.s) - i16::from(candidate.s);
        let better = if by_s != 0 {
            by_s < 0
        } else if priority.q != candidate.q {
            priority.q - candidate.q < 0.0
        } else {
            priority.o - candidate.o < 0
        };
        if better {
            priority = candidate;
        }
    }
    priority
}

fn redirect_format(accept: Option<&str>) -> Option<RedirectFormat> {
    let Some(accept) = accept.filter(|value| !value.is_empty()) else {
        return Some(RedirectFormat::Text);
    };
    let specs = parse_accept(accept);
    let mut priorities: Vec<(Priority, RedirectFormat)> = [
        ("text", "plain", RedirectFormat::Text),
        ("text", "html", RedirectFormat::Html),
    ]
    .iter()
    .enumerate()
    .map(|(index, (kind, subtype, format))| (priority_for(kind, subtype, &specs, index), *format))
    .filter(|(priority, _)| priority.q > 0.0)
    .collect();
    priorities.sort_by(|(a, _), (b, _)| {
        b.q.partial_cmp(&a.q)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(b.s.cmp(&a.s))
            .then(a.o.cmp(&b.o))
            .then(a.i.cmp(&b.i))
    });
    priorities.first().map(|(_, format)| *format)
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

pub fn encode_url(url: &str) -> String {
    let bytes = url.as_bytes();
    let mut out = String::with_capacity(url.len());
    for (index, byte) in bytes.iter().copied().enumerate() {
        let allowed =
            matches!(byte, 0x21 | 0x23..=0x3B | 0x3D | 0x3F..=0x5F | 0x61..=0x7A | 0x7C | 0x7E);
        let valid_escape = byte != b'%'
            || (bytes.get(index + 1).is_some_and(u8::is_ascii_hexdigit)
                && bytes.get(index + 2).is_some_and(u8::is_ascii_hexdigit));
        if allowed && valid_escape {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Redirect {
    pub status: StatusCode,
    pub url: String,
}

pub fn redirect(request: FileRequest<'_>, url: &str) -> Response {
    redirect_with_status(request, StatusCode::FOUND, url)
}

pub fn redirect_with_status(request: FileRequest<'_>, status: StatusCode, url: &str) -> Response {
    let message = status.canonical_reason().unwrap_or_default();
    let location = encode_url(url);
    let format = redirect_format(header(request.headers, &ACCEPT));
    let (content_type, body) = match format {
        Some(RedirectFormat::Text) => (
            Some("text/plain; charset=utf-8"),
            format!("{message}. Redirecting to {location}"),
        ),
        Some(RedirectFormat::Html) => (
            Some("text/html; charset=utf-8"),
            format!(
                "<!DOCTYPE html><head><title>{message}</title></head><body><p>{message}. Redirecting to {}</p></body>",
                escape_html(&location)
            ),
        ),
        None => (None, String::new()),
    };
    let mut headers = HeaderMap::new();
    insert(&mut headers, LOCATION, &location);
    match content_type {
        Some(content_type) => {
            headers.insert(VARY, HeaderValue::from_static("Accept, Accept-Encoding"));
            headers.insert(CONTENT_TYPE, HeaderValue::from_static(content_type));
        }
        None => {
            headers.insert(VARY, HeaderValue::from_static("Accept"));
        }
    }
    headers.insert(CONTENT_LENGTH, HeaderValue::from(body.len()));
    let body = if request.method == Method::HEAD {
        Body::empty()
    } else {
        Body::from(body)
    };
    let mut response = Response::new(body);
    *response.status_mut() = status;
    *response.headers_mut() = headers;
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges() {
        assert_eq!(parse_range(100, "bytes=0-9"), RangeResult::Ranges(0, 9, 1));
        assert_eq!(
            parse_range(100, "bytes=-10"),
            RangeResult::Ranges(90, 99, 1)
        );
        assert_eq!(
            parse_range(100, "bytes=90-"),
            RangeResult::Ranges(90, 99, 1)
        );
        assert_eq!(
            parse_range(100, "bytes=90-500"),
            RangeResult::Ranges(90, 99, 1)
        );
        assert_eq!(
            parse_range(100, "bytes=200-300"),
            RangeResult::Unsatisfiable
        );
        assert_eq!(parse_range(100, "bytes=-500"), RangeResult::Unsatisfiable);
        assert_eq!(
            parse_range(100, "bytes=0-1,5-6"),
            RangeResult::Ranges(0, 1, 2)
        );
        assert_eq!(
            parse_range(100, "bytes=0-5,3-9"),
            RangeResult::Ranges(0, 9, 1)
        );
        assert_eq!(
            parse_range(100, "bytes= 1 - 2 "),
            RangeResult::Ranges(1, 2, 1)
        );
        assert_eq!(parse_range(100, "bytes"), RangeResult::Malformed);
        assert_eq!(parse_range(100, "bytes=abc"), RangeResult::Malformed);
        assert_eq!(parse_range(100, "bytes=a-b"), RangeResult::Malformed);
        assert_eq!(parse_range(100, "bytes=-"), RangeResult::Malformed);
        assert_eq!(parse_range(100, "bytes=0-1,x-2"), RangeResult::Malformed);
        assert_eq!(parse_range(100, "bytes=+1-2"), RangeResult::Malformed);
        assert!(is_bytes_range("  bytes=0-1"));
        assert!(!is_bytes_range("\tbytes=0-1"));
        assert!(!is_bytes_range("items=0-1"));
    }

    #[test]
    fn freshness() {
        let modified = UNIX_EPOCH + std::time::Duration::from_secs(1_000_000);
        let etag = "W/\"9ee-1a28adc3940\"";
        let mut headers = HeaderMap::new();
        headers.insert(
            IF_NONE_MATCH,
            HeaderValue::from_static("W/\"9ee-1a28adc3940\""),
        );
        assert!(is_fresh(&headers, etag, modified));
        headers.insert(
            IF_MODIFIED_SINCE,
            HeaderValue::from_static("Thu, 01 Jan 1970 00:00:00 GMT"),
        );
        assert!(is_fresh(&headers, etag, modified));
        headers.insert(IF_NONE_MATCH, HeaderValue::from_static("\"other\""));
        assert!(!is_fresh(&headers, etag, modified));
        headers.insert(CACHE_CONTROL, HeaderValue::from_static("NO-CACHE"));
        headers.insert(IF_NONE_MATCH, HeaderValue::from_static("*"));
        assert!(is_fresh(&headers, etag, modified));
        headers.insert(
            CACHE_CONTROL,
            HeaderValue::from_static("max-age=0, no-cache"),
        );
        assert!(!is_fresh(&headers, etag, modified));

        let mut headers = HeaderMap::new();
        headers.insert(
            IF_MODIFIED_SINCE,
            HeaderValue::from_static("Mon, 12 Jan 1970 13:46:40 GMT"),
        );
        assert!(is_fresh(&headers, etag, modified));
        headers.insert(
            IF_MODIFIED_SINCE,
            HeaderValue::from_static("Mon, 12 Jan 1970 13:46:39 GMT"),
        );
        assert!(!is_fresh(&headers, etag, modified));

        let mut headers = HeaderMap::new();
        headers.insert(IF_MATCH, HeaderValue::from_static("\"nope\""));
        assert!(is_precondition_failure(&headers, etag, modified));
        headers.insert(
            IF_MATCH,
            HeaderValue::from_static("\"a\", \"9ee-1a28adc3940\""),
        );
        assert!(!is_precondition_failure(&headers, etag, modified));
    }

    #[test]
    fn mtime_rounding() {
        let time = UNIX_EPOCH + std::time::Duration::from_nanos(1_797_628_281_666_771_602);
        assert_eq!(js_mtime_ms(time), 1_797_628_281_667);
        let time = UNIX_EPOCH + std::time::Duration::from_nanos(1_797_628_281_666_471_602);
        assert_eq!(js_mtime_ms(time), 1_797_628_281_666);
    }

    #[test]
    fn token_lists() {
        assert_eq!(parse_token_list("a, b ,c"), vec!["a", "b", "c"]);
        assert_eq!(parse_token_list(" a"), vec!["a"]);
    }

    #[test]
    fn redirect_negotiation() {
        assert_eq!(redirect_format(None), Some(RedirectFormat::Text));
        assert_eq!(redirect_format(Some("*/*")), Some(RedirectFormat::Text));
        assert_eq!(
            redirect_format(Some(
                "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8"
            )),
            Some(RedirectFormat::Html)
        );
        assert_eq!(redirect_format(Some("application/json")), None);
        assert_eq!(
            redirect_format(Some("text/*;q=0.5, text/html")),
            Some(RedirectFormat::Html)
        );
    }

    #[test]
    fn urls() {
        assert_eq!(encode_url("original?key=a+b%20c"), "original?key=a+b%20c");
        assert_eq!(encode_url("a b%zz\""), "a%20b%25zz%22");
        assert_eq!(
            content_disposition("IMG 1 (ü).jpg"),
            "inline; filename*=UTF-8''IMG%201%20(%C3%BC).jpg"
        );
        assert_eq!(
            express_content_type("text/plain"),
            "text/plain; charset=utf-8"
        );
        assert_eq!(express_content_type("image/jpeg"), "image/jpeg");
    }
}
