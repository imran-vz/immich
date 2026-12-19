use http::HeaderMap;
use immich_core::enums::ImmichCookie;
use percent_encoding::percent_decode_str;

const SAFE_METHODS: &[&str] = &["GET", "HEAD", "OPTIONS"];

pub fn header_value(headers: &HeaderMap, name: &str) -> Option<String> {
    let values: Vec<&str> = headers
        .get_all(name)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .collect();
    let joined = match name {
        "cookie" => values.join("; "),
        "authorization" | "host" | "user-agent" | "origin" => {
            values.first().copied().unwrap_or_default().to_owned()
        }
        _ => values.join(", "),
    };
    if joined.is_empty() {
        None
    } else {
        Some(joined)
    }
}

pub fn query_value(query: &[(String, String)], name: &str) -> Option<String> {
    query
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.clone())
        .filter(|value| !value.is_empty())
}

pub fn bearer_token(headers: &HeaderMap) -> Option<String> {
    let authorization = header_value(headers, "authorization").unwrap_or_default();
    let mut parts = authorization.split(' ');
    let kind = parts.next().unwrap_or_default();
    let token = parts.next();
    if kind.eq_ignore_ascii_case("bearer") {
        token.filter(|token| !token.is_empty()).map(str::to_owned)
    } else {
        None
    }
}

fn decode_cookie_value(value: &str) -> String {
    if !value.contains('%') {
        return value.to_owned();
    }
    match percent_decode_str(value).decode_utf8() {
        Ok(decoded) => decoded.into_owned(),
        Err(_) => value.to_owned(),
    }
}

pub fn parse_cookies(header: &str) -> Vec<(String, String)> {
    let mut cookies: Vec<(String, String)> = Vec::new();
    for pair in header.split(';') {
        let Some((name, value)) = pair.split_once('=') else {
            continue;
        };
        let name = name.trim();
        if name.is_empty() || cookies.iter().any(|(existing, _)| existing == name) {
            continue;
        }
        let mut value = value.trim();
        if value.len() >= 2 && value.starts_with('"') && value.ends_with('"') {
            value = &value[1..value.len() - 1];
        }
        cookies.push((name.to_owned(), decode_cookie_value(value)));
    }
    cookies
}

pub fn cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
    let header = header_value(headers, "cookie")?;
    parse_cookies(&header)
        .into_iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value)
        .filter(|value| !value.is_empty())
}

pub fn cookie_token(headers: &HeaderMap) -> Option<String> {
    cookie_value(headers, ImmichCookie::AccessToken.as_str())
}

fn origin_host(origin: &str) -> Option<String> {
    let url = url::Url::parse(origin).ok()?;
    let host = url.host_str().unwrap_or_default().to_owned();
    Some(match url.port() {
        Some(port) => format!("{host}:{port}"),
        None => host,
    })
}

pub fn is_cross_origin_request(headers: &HeaderMap, method: Option<&str>) -> bool {
    let is_websocket = header_value(headers, "upgrade")
        .is_some_and(|value| value.eq_ignore_ascii_case("websocket"));
    if let Some(method) = method
        && SAFE_METHODS.contains(&method)
        && !is_websocket
    {
        return false;
    }

    if let Some(site) = header_value(headers, "sec-fetch-site") {
        return site != "same-origin" && site != "none";
    }

    let Some(origin) = header_value(headers, "origin") else {
        return false;
    };
    match origin_host(&origin) {
        Some(host) => Some(host) != header_value(headers, "host"),
        None => true,
    }
}

fn base64_value(c: u8) -> Option<u8> {
    match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' | b'-' => Some(62),
        b'/' | b'_' => Some(63),
        _ => None,
    }
}

pub fn decode_base64_lenient(input: &str) -> Vec<u8> {
    let mut values = Vec::with_capacity(input.len());
    for c in input.bytes() {
        if c == b'=' {
            break;
        }
        if let Some(value) = base64_value(c) {
            values.push(value);
        }
    }
    let mut out = Vec::with_capacity(values.len() * 3 / 4);
    for chunk in values.chunks(4) {
        let a = u32::from(chunk[0]);
        let b = chunk.get(1).copied().map(u32::from);
        let c = chunk.get(2).copied().map(u32::from);
        let d = chunk.get(3).copied().map(u32::from);
        let Some(b) = b else {
            break;
        };
        out.push(((a << 2) | (b >> 4)) as u8);
        let Some(c) = c else {
            break;
        };
        out.push((((b & 0x0f) << 4) | (c >> 2)) as u8);
        let Some(d) = d else {
            break;
        };
        out.push((((c & 0x03) << 6) | d) as u8);
    }
    out
}

pub fn decode_hex_lenient(input: &str) -> Vec<u8> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for pair in bytes.as_chunks::<2>().0 {
        let high = (pair[0] as char).to_digit(16);
        let low = (pair[1] as char).to_digit(16);
        match (high, low) {
            (Some(high), Some(low)) => out.push(((high << 4) | low) as u8),
            _ => break,
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use http::HeaderValue;

    fn headers(items: &[(&'static str, &'static str)]) -> HeaderMap {
        let mut map = HeaderMap::new();
        for (name, value) in items {
            map.append(*name, HeaderValue::from_static(value));
        }
        map
    }

    #[test]
    fn bearer_tokens() {
        assert_eq!(
            bearer_token(&headers(&[("authorization", "Bearer abc")])).as_deref(),
            Some("abc")
        );
        assert_eq!(
            bearer_token(&headers(&[("authorization", "bearer abc def")])).as_deref(),
            Some("abc")
        );
        assert_eq!(
            bearer_token(&headers(&[("authorization", "Basic abc")])),
            None
        );
        assert_eq!(bearer_token(&headers(&[("authorization", "Bearer")])), None);
        assert_eq!(bearer_token(&headers(&[])), None);
    }

    #[test]
    fn cookies() {
        let map = headers(&[
            ("cookie", "a=1; immich_access_token=tok%20en"),
            ("cookie", "immich_access_token=second"),
        ]);
        assert_eq!(cookie_token(&map).as_deref(), Some("tok en"));
        assert_eq!(
            parse_cookies(r#"x="quoted"; bad; y=%zz"#),
            vec![
                ("x".to_owned(), "quoted".to_owned()),
                ("y".to_owned(), "%zz".to_owned())
            ]
        );
    }

    #[test]
    fn cross_origin() {
        assert!(!is_cross_origin_request(
            &headers(&[("origin", "http://evil")]),
            Some("GET")
        ));
        assert!(is_cross_origin_request(
            &headers(&[("origin", "http://evil"), ("host", "localhost")]),
            Some("POST")
        ));
        assert!(!is_cross_origin_request(
            &headers(&[
                ("origin", "http://localhost:2283"),
                ("host", "localhost:2283")
            ]),
            Some("POST")
        ));
        assert!(!is_cross_origin_request(
            &headers(&[
                ("origin", "https://example.com:443"),
                ("host", "example.com")
            ]),
            Some("DELETE")
        ));
        assert!(is_cross_origin_request(
            &headers(&[("sec-fetch-site", "cross-site")]),
            Some("POST")
        ));
        assert!(!is_cross_origin_request(
            &headers(&[("sec-fetch-site", "same-origin"), ("origin", "http://evil")]),
            Some("POST")
        ));
        assert!(is_cross_origin_request(
            &headers(&[("upgrade", "websocket"), ("origin", "null"), ("host", "x")]),
            Some("GET")
        ));
        assert!(!is_cross_origin_request(&headers(&[]), Some("POST")));
    }

    #[test]
    fn lenient_decoders() {
        assert_eq!(decode_base64_lenient("aGVsbG8"), b"hello".to_vec());
        assert_eq!(decode_base64_lenient("aGVs bG8="), b"hello".to_vec());
        assert_eq!(decode_hex_lenient("0a0bzz0c"), vec![0x0a, 0x0b]);
        assert_eq!(decode_hex_lenient("0a0"), vec![0x0a]);
    }
}
