use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

use crate::codegen::load_spec;

struct Route {
    method: String,
    segments: Vec<Option<String>>,
    literals: usize,
    operation_id: String,
}

struct Shared {
    upstream: String,
    out: PathBuf,
    routes: Vec<Route>,
    counter: AtomicU64,
}

struct Head {
    raw: Vec<u8>,
    first_line: String,
    headers: Vec<(String, String)>,
}

impl Head {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }
}

fn routes(root: &Path) -> Result<Vec<Route>> {
    let spec = load_spec(&root.join("../open-api/immich-openapi-specs.json"))?;
    let mut out = Vec::new();
    let paths = spec
        .raw
        .get("paths")
        .and_then(Value::as_object)
        .context("spec has no paths")?;
    for (path, item) in paths {
        let Some(item) = item.as_object() else {
            continue;
        };
        for (method, operation) in item {
            let Some(operation_id) = operation.get("operationId").and_then(Value::as_str) else {
                continue;
            };
            let segments: Vec<Option<String>> = format!("/api{path}")
                .split('/')
                .skip(1)
                .map(|segment| (!segment.starts_with('{')).then(|| segment.to_ascii_lowercase()))
                .collect();
            out.push(Route {
                method: method.to_ascii_uppercase(),
                literals: segments.iter().filter(|segment| segment.is_some()).count(),
                segments,
                operation_id: operation_id.to_owned(),
            });
        }
    }
    Ok(out)
}

fn operation_id<'a>(routes: &'a [Route], method: &str, target: &str) -> Option<&'a str> {
    let path = target.split(['?', '#']).next().unwrap_or_default();
    let path = path
        .strip_suffix('/')
        .filter(|rest| !rest.is_empty())
        .unwrap_or(path);
    let segments: Vec<String> = path
        .split('/')
        .skip(1)
        .map(str::to_ascii_lowercase)
        .collect();
    routes
        .iter()
        .filter(|route| route.method == method && route.segments.len() == segments.len())
        .filter(|route| {
            route
                .segments
                .iter()
                .zip(&segments)
                .all(|(expected, actual)| match expected {
                    Some(literal) => literal == actual,
                    None => !actual.is_empty(),
                })
        })
        .max_by_key(|route| route.literals)
        .map(|route| route.operation_id.as_str())
}

fn read_head(reader: &mut impl BufRead) -> Result<Option<Head>> {
    let mut raw = Vec::new();
    let mut lines = Vec::new();
    loop {
        let mut line = Vec::new();
        let read = reader.read_until(b'\n', &mut line)?;
        if read == 0 {
            if raw.is_empty() {
                return Ok(None);
            }
            bail!("connection closed inside a message head");
        }
        raw.extend_from_slice(&line);
        let text = String::from_utf8_lossy(&line).trim_end().to_owned();
        if text.is_empty() {
            if lines.is_empty() {
                raw.clear();
                continue;
            }
            break;
        }
        lines.push(text);
    }
    let first_line = lines.remove(0);
    let headers = lines
        .iter()
        .filter_map(|line| line.split_once(':'))
        .map(|(key, value)| (key.trim().to_owned(), value.trim().to_owned()))
        .collect();
    Ok(Some(Head {
        raw,
        first_line,
        headers,
    }))
}

fn read_chunked(reader: &mut impl BufRead, raw: &mut Vec<u8>) -> Result<Vec<u8>> {
    let mut decoded = Vec::new();
    loop {
        let mut line = Vec::new();
        reader.read_until(b'\n', &mut line)?;
        raw.extend_from_slice(&line);
        let size_text = String::from_utf8_lossy(&line);
        let size_text = size_text.split(';').next().unwrap_or_default().trim();
        let size = usize::from_str_radix(size_text, 16).unwrap_or(0);
        if size == 0 {
            loop {
                let mut trailer = Vec::new();
                let read = reader.read_until(b'\n', &mut trailer)?;
                raw.extend_from_slice(&trailer);
                if read == 0 || trailer == b"\r\n" || trailer == b"\n" {
                    return Ok(decoded);
                }
            }
        }
        let mut chunk = vec![0; size + 2];
        reader.read_exact(&mut chunk)?;
        raw.extend_from_slice(&chunk);
        decoded.extend_from_slice(&chunk[..size]);
    }
}

fn read_body(reader: &mut impl BufRead, head: &Head) -> Result<(Vec<u8>, Vec<u8>)> {
    if head
        .header("transfer-encoding")
        .is_some_and(|value| value.to_ascii_lowercase().contains("chunked"))
    {
        let mut raw = Vec::new();
        let decoded = read_chunked(reader, &mut raw)?;
        return Ok((raw, decoded));
    }
    let length = head
        .header("content-length")
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(0);
    let mut body = vec![0; length];
    reader.read_exact(&mut body)?;
    Ok((body.clone(), body))
}

fn rewrite_request_head(head: &Head) -> Vec<u8> {
    let mut out = format!("{}\r\n", head.first_line);
    for (key, value) in &head.headers {
        if key.eq_ignore_ascii_case("accept-encoding") || key.eq_ignore_ascii_case("connection") {
            continue;
        }
        out.push_str(&format!("{key}: {value}\r\n"));
    }
    out.push_str("connection: close\r\n\r\n");
    out.into_bytes()
}

fn pipe(mut from: TcpStream, mut to: TcpStream) {
    let _ = std::io::copy(&mut from, &mut to);
    let _ = to.shutdown(std::net::Shutdown::Write);
}

fn record(shared: &Shared, method: &str, target: &str, status: u16, body: &[u8]) -> Result<()> {
    let Ok(parsed) = serde_json::from_slice::<Value>(body) else {
        return Ok(());
    };
    let operation = operation_id(&shared.routes, method, target);
    let index = shared.counter.fetch_add(1, Ordering::SeqCst);
    let name = format!("{index:06}-{}.json", operation.unwrap_or("unknown"));
    let record = json!({
        "operationId": operation,
        "method": method,
        "path": target,
        "status": status,
        "body": parsed,
    });
    fs::write(shared.out.join(name), serde_json::to_vec(&record)?)?;
    Ok(())
}

fn handle(client: TcpStream, shared: &Shared) -> Result<()> {
    let mut reader = BufReader::new(client.try_clone()?);
    let mut client_writer = client;
    let Some(head) = read_head(&mut reader)? else {
        return Ok(());
    };
    let mut parts = head.first_line.split_whitespace();
    let method = parts.next().unwrap_or_default().to_owned();
    let target = parts.next().unwrap_or_default().to_owned();
    let mut upstream = TcpStream::connect(&shared.upstream)
        .with_context(|| format!("connecting to {}", shared.upstream))?;
    if head.header("upgrade").is_some() {
        upstream.write_all(&head.raw)?;
        let buffered = reader.buffer().to_vec();
        upstream.write_all(&buffered)?;
        let upstream_reader = upstream.try_clone()?;
        let client_reader = reader.into_inner();
        let back = thread::spawn(move || pipe(upstream_reader, client_writer));
        pipe(client_reader, upstream);
        let _ = back.join();
        return Ok(());
    }
    let (raw_body, _) = read_body(&mut reader, &head)?;
    upstream.write_all(&rewrite_request_head(&head))?;
    upstream.write_all(&raw_body)?;
    let mut response_reader = BufReader::new(upstream);
    let Some(response_head) = read_head(&mut response_reader)? else {
        return Ok(());
    };
    let mut rest = Vec::new();
    response_reader.read_to_end(&mut rest)?;
    client_writer.write_all(&response_head.raw)?;
    client_writer.write_all(&rest)?;
    client_writer.flush()?;
    let status: u16 = response_head
        .first_line
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse().ok())
        .unwrap_or(0);
    let is_json = response_head
        .header("content-type")
        .is_some_and(|value| value.contains("json"));
    if (200..300).contains(&status) && is_json && method != "HEAD" {
        let decoded = if response_head
            .header("transfer-encoding")
            .is_some_and(|value| value.to_ascii_lowercase().contains("chunked"))
        {
            let mut raw = Vec::new();
            read_chunked(&mut BufReader::new(rest.as_slice()), &mut raw)?
        } else {
            rest
        };
        record(shared, &method, &target, status, &decoded)?;
    }
    Ok(())
}

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|arg| arg == name)
        .and_then(|index| args.get(index + 1))
        .cloned()
}

pub fn run(root: &Path, args: &[String]) -> Result<()> {
    let usage = "usage: cargo xtask record-proxy --listen <addr> --upstream <addr> --out <dir>";
    let listen = flag(args, "--listen").context(usage)?;
    let upstream = flag(args, "--upstream").context(usage)?;
    let out = PathBuf::from(flag(args, "--out").context(usage)?);
    fs::create_dir_all(&out)?;
    let start = fs::read_dir(&out)?.count() as u64;
    let shared = Arc::new(Shared {
        upstream,
        out,
        routes: routes(root)?,
        counter: AtomicU64::new(start),
    });
    let listener = TcpListener::bind(&listen).with_context(|| format!("binding {listen}"))?;
    eprintln!(
        "record-proxy: {listen} -> {} recording into {}",
        shared.upstream,
        shared.out.display()
    );
    for stream in listener.incoming() {
        let Ok(stream) = stream else {
            continue;
        };
        let shared = Arc::clone(&shared);
        thread::spawn(move || {
            if let Err(error) = handle(stream, &shared) {
                eprintln!("record-proxy: {error:#}");
            }
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_operation_ids() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .map(PathBuf::from)
            .unwrap_or_default();
        let routes = routes(&root).expect("routes");
        assert_eq!(
            operation_id(&routes, "GET", "/api/assets/statistics?isFavorite=true"),
            Some("getAssetStatistics")
        );
        assert_eq!(
            operation_id(
                &routes,
                "GET",
                "/api/assets/0b05ba82-897c-4eca-8103-d7f76ed62333"
            ),
            Some("getAssetInfo")
        );
        assert_eq!(operation_id(&routes, "GET", "/api/nope"), None);
    }

    #[test]
    fn decodes_chunked_bodies() {
        let mut raw = Vec::new();
        let decoded = read_chunked(
            &mut BufReader::new(&b"3\r\nabc\r\n2\r\nde\r\n0\r\n\r\n"[..]),
            &mut raw,
        )
        .expect("chunked");
        assert_eq!(decoded, b"abcde");
        assert_eq!(raw.len(), 20);
    }
}
