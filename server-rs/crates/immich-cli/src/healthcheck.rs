use std::process::ExitCode;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const TIMEOUT: Duration = Duration::from_secs(2);
const PONG: &str = r#"{"res":"pong"}"#;
const CURL_COULDNT_RESOLVE_HOST: u8 = 6;
const CURL_COULDNT_CONNECT: u8 = 7;
const CURL_HTTP_RETURNED_ERROR: u8 = 22;
const CURL_RECV_ERROR: u8 = 56;
const CURL_OPERATION_TIMEDOUT: u8 = 28;

fn api_excluded(include: &str, exclude: &str) -> bool {
    (!include.is_empty() && !include.contains("api")) || exclude.contains("api")
}

fn verbose(message: &str) {
    if std::env::var("IMMICH_LOG_LEVEL").is_ok_and(|level| level == "verbose") {
        eprintln!("{message}");
    }
}

fn parse_response(raw: &[u8]) -> Result<String, u8> {
    let text = String::from_utf8_lossy(raw);
    let Some((head, body)) = text.split_once("\r\n\r\n") else {
        return Err(CURL_RECV_ERROR);
    };
    let status: u16 = head
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse().ok())
        .ok_or(CURL_RECV_ERROR)?;
    if status >= 400 {
        return Err(CURL_HTTP_RETURNED_ERROR);
    }
    let chunked = head.lines().any(|line| {
        line.to_ascii_lowercase()
            .starts_with("transfer-encoding: chunked")
    });
    if !chunked {
        return Ok(body.to_owned());
    }
    let mut out = String::new();
    let mut rest = body;
    while let Some((size, tail)) = rest.split_once("\r\n") {
        let size = usize::from_str_radix(size.trim(), 16).map_err(|_| CURL_RECV_ERROR)?;
        if size == 0 {
            break;
        }
        let chunk = tail.get(..size).ok_or(CURL_RECV_ERROR)?;
        out.push_str(chunk);
        rest = tail.get(size + 2..).unwrap_or_default();
    }
    Ok(out)
}

async fn ping(host: &str, port: &str) -> Result<String, u8> {
    let address = format!("{host}:{port}");
    let addresses: Vec<_> = tokio::net::lookup_host(&address)
        .await
        .map_err(|_| CURL_COULDNT_RESOLVE_HOST)?
        .collect();
    let mut stream = None;
    for candidate in addresses {
        if let Ok(connected) = TcpStream::connect(candidate).await {
            stream = Some(connected);
            break;
        }
    }
    let mut stream = stream.ok_or(CURL_COULDNT_CONNECT)?;
    let request = format!(
        "GET /api/server/ping HTTP/1.1\r\nHost: {address}\r\nUser-Agent: immich-healthcheck\r\nAccept: */*\r\nConnection: close\r\n\r\n"
    );
    stream
        .write_all(request.as_bytes())
        .await
        .map_err(|_| CURL_RECV_ERROR)?;
    let mut raw = Vec::new();
    stream
        .read_to_end(&mut raw)
        .await
        .map_err(|_| CURL_RECV_ERROR)?;
    parse_response(&raw)
}

pub async fn run() -> ExitCode {
    let include = std::env::var("IMMICH_WORKERS_INCLUDE").unwrap_or_default();
    let exclude = std::env::var("IMMICH_WORKERS_EXCLUDE").unwrap_or_default();
    if api_excluded(&include, &exclude) {
        println!("API worker excluded, skipping");
        return ExitCode::SUCCESS;
    }
    let host = std::env::var("IMMICH_HOST")
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "localhost".to_owned());
    let port = std::env::var("IMMICH_PORT")
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "2283".to_owned());
    let result = match tokio::time::timeout(TIMEOUT, ping(&host, &port)).await {
        Ok(result) => result,
        Err(_) => Err(CURL_OPERATION_TIMEDOUT),
    };
    match result {
        Err(code) => {
            println!("Fail: exit code is {code}");
            verbose(&format!("Healthcheck failed: exit code {code}"));
            ExitCode::FAILURE
        }
        Ok(body) if body != PONG => {
            println!("Fail: didn't reply with pong");
            verbose("Healthcheck failed: didn't reply with pong");
            ExitCode::FAILURE
        }
        Ok(_) => ExitCode::SUCCESS,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worker_exclusion_matches_script() {
        assert!(!api_excluded("", ""));
        assert!(api_excluded("microservices", ""));
        assert!(!api_excluded("api,microservices", ""));
        assert!(api_excluded("", "api"));
    }

    #[test]
    fn parses_responses() {
        assert_eq!(
            parse_response(b"HTTP/1.1 200 OK\r\nContent-Length: 14\r\n\r\n{\"res\":\"pong\"}"),
            Ok(PONG.to_owned())
        );
        assert_eq!(
            parse_response(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\ne\r\n{\"res\":\"pong\"}\r\n0\r\n\r\n"),
            Ok(PONG.to_owned())
        );
        assert_eq!(
            parse_response(b"HTTP/1.1 503 Service Unavailable\r\n\r\n"),
            Err(CURL_HTTP_RETURNED_ERROR)
        );
    }
}
