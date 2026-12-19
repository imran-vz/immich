use std::sync::Arc;

use axum::body::Body;
use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;
use http::header::{CONTENT_ENCODING, CONTENT_LENGTH, CONTENT_TYPE, TRANSFER_ENCODING};
use http::{HeaderMap, StatusCode};
use immich_core::correlation::CorrelationId;
use immich_core::enums::ImmichHeader;
use serde_json::Value;

use crate::express;
use crate::inflate::{InflateError, inflate};
use crate::urlencoded;
use crate::v8json::body_parser_json;

pub const JSON_LIMIT: usize = 10 * 1024 * 1024;
pub const FORM_LIMIT: usize = 10 * 1024 * 1024;
const COMPRESSED_READ_LIMIT: usize = 64 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct ParsedBody(pub Arc<Value>);

fn media_type(headers: &HeaderMap) -> Option<(String, Option<String>)> {
    let value = headers.get(CONTENT_TYPE)?.to_str().ok()?;
    let mut parts = value.split(';');
    let mime = parts.next()?.trim().to_ascii_lowercase();
    let charset = parts.find_map(|param| {
        let (name, value) = param.split_once('=')?;
        name.trim()
            .eq_ignore_ascii_case("charset")
            .then(|| value.trim().trim_matches('"').to_ascii_lowercase())
    });
    Some((mime, charset))
}

pub fn has_body(headers: &HeaderMap) -> bool {
    headers.contains_key(TRANSFER_ENCODING)
        || headers
            .get(CONTENT_LENGTH)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value.trim().parse::<u64>().is_ok())
}

fn error(status: StatusCode, message: &str) -> Response {
    let mut response = express::message(status, message);
    response.extensions_mut().insert(express::NoVary);
    response
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BodyError {
    pub status: StatusCode,
    pub message: String,
}

impl BodyError {
    fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }

    fn response(&self) -> Response {
        error(self.status, &self.message)
    }
}

fn too_large() -> BodyError {
    BodyError::new(StatusCode::PAYLOAD_TOO_LARGE, "request entity too large")
}

async fn read_bytes(headers: &HeaderMap, body: Body, limit: usize) -> Result<Vec<u8>, BodyError> {
    let encoding = headers
        .get(CONTENT_ENCODING)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("identity")
        .to_ascii_lowercase();
    let identity = encoding == "identity";
    if !identity && !matches!(encoding.as_str(), "deflate" | "gzip" | "br" | "zstd") {
        return Err(BodyError::new(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            format!("unsupported content encoding \"{encoding}\""),
        ));
    }
    let declared = if identity {
        headers
            .get(CONTENT_LENGTH)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.trim().parse::<usize>().ok())
    } else {
        None
    };
    if declared.is_some_and(|length| length > limit) {
        return Err(too_large());
    }
    let read_limit = if identity {
        limit
    } else {
        COMPRESSED_READ_LIMIT
    };
    let bytes = match axum::body::to_bytes(body, read_limit).await {
        Ok(bytes) => bytes,
        Err(failure) => {
            let exceeded = std::error::Error::source(&failure)
                .is_some_and(|source| source.is::<http_body_util::LengthLimitError>());
            return Err(if exceeded {
                too_large()
            } else {
                BodyError::new(StatusCode::BAD_REQUEST, "request aborted")
            });
        }
    };
    if declared.is_some_and(|length| length != bytes.len()) {
        return Err(BodyError::new(
            StatusCode::BAD_REQUEST,
            "request size did not match content length",
        ));
    }
    if identity {
        return Ok(bytes.to_vec());
    }
    inflate(&encoding, &bytes, limit).map_err(|failure| match failure {
        InflateError::TooLarge => too_large(),
        InflateError::Unsupported => BodyError::new(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            format!("unsupported content encoding \"{encoding}\""),
        ),
        InflateError::Corrupt(message) => BodyError::new(StatusCode::BAD_REQUEST, message),
    })
}

fn decode_text(bytes: &[u8], latin1: bool) -> String {
    if latin1 {
        return bytes.iter().map(|&byte| char::from(byte)).collect();
    }
    let text = String::from_utf8_lossy(bytes);
    text.strip_prefix('\u{feff}').unwrap_or(&text).to_owned()
}

async fn parse(request: &mut Request) -> Result<Option<Value>, BodyError> {
    let headers = request.headers();
    let Some((mime, charset)) = media_type(headers) else {
        return Ok(None);
    };
    if mime != "application/json" || !has_body(headers) {
        return Ok(None);
    }
    let charset = charset.unwrap_or_else(|| "utf-8".to_owned());
    if !charset.starts_with("utf-") {
        return Err(BodyError::new(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            format!("unsupported charset \"{}\"", charset.to_ascii_uppercase()),
        ));
    }
    let body = std::mem::replace(request.body_mut(), Body::empty());
    let bytes = read_bytes(request.headers(), body, JSON_LIMIT).await?;
    let text = decode_text(&bytes, false);
    if text.is_empty() {
        return Ok(Some(Value::Object(serde_json::Map::new())));
    }
    body_parser_json(&text)
        .map(Some)
        .map_err(|message| BodyError::new(StatusCode::BAD_REQUEST, message))
}

pub fn is_form(headers: &HeaderMap) -> bool {
    media_type(headers).is_some_and(|(mime, _)| mime == "application/x-www-form-urlencoded")
        && has_body(headers)
}

pub async fn parse_form(headers: &HeaderMap, body: Body) -> Result<Option<Value>, BodyError> {
    let Some((mime, charset)) = media_type(headers) else {
        return Ok(None);
    };
    if mime != "application/x-www-form-urlencoded" || !has_body(headers) {
        return Ok(None);
    }
    let charset = charset.unwrap_or_else(|| "utf-8".to_owned());
    let latin1 = match charset.as_str() {
        "utf-8" => false,
        "iso-8859-1" => true,
        other => {
            return Err(BodyError::new(
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                format!("unsupported charset \"{}\"", other.to_ascii_uppercase()),
            ));
        }
    };
    let bytes = read_bytes(headers, body, FORM_LIMIT).await?;
    let text = decode_text(&bytes, latin1);
    urlencoded::parse(&text, latin1)
        .map(Some)
        .map_err(|_| BodyError::new(StatusCode::PAYLOAD_TOO_LARGE, "too many parameters"))
}

pub async fn layer(mut request: Request, next: Next) -> Response {
    match parse(&mut request).await {
        Ok(Some(value)) => {
            request.extensions_mut().insert(ParsedBody(Arc::new(value)));
            next.run(request).await
        }
        Ok(None) => next.run(request).await,
        Err(failure) => {
            let mut response = failure.response();
            let correlation = CorrelationId::from_headers(request.headers())
                .unwrap_or_else(CorrelationId::generate);
            if let Some(value) = correlation.header_value() {
                response
                    .headers_mut()
                    .insert(ImmichHeader::CorrelationId.header_name(), value);
            }
            let method = request.method().clone();
            express::finalize(&method, request.headers(), response).await
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use http::HeaderValue;

    #[test]
    fn media_types() {
        let mut headers = HeaderMap::new();
        headers.insert(
            CONTENT_TYPE,
            HeaderValue::from_static("Application/JSON; Charset=\"UTF-8\""),
        );
        assert_eq!(
            media_type(&headers),
            Some(("application/json".to_owned(), Some("utf-8".to_owned())))
        );
        assert!(!has_body(&headers));
        headers.insert(CONTENT_LENGTH, HeaderValue::from_static("0"));
        assert!(has_body(&headers));
    }
}
