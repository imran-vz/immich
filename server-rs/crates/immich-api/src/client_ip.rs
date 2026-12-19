use std::net::{IpAddr, Ipv6Addr, SocketAddr};
use std::sync::Arc;

use axum::extract::{ConnectInfo, Request};
use axum::middleware::Next;
use axum::response::Response;
use http::HeaderMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Subnet {
    network: IpAddr,
    prefix: u8,
}

impl Subnet {
    fn parse(value: &str) -> Option<Self> {
        let (address, prefix) = match value.split_once('/') {
            Some((address, prefix)) => (address, Some(prefix)),
            None => (value, None),
        };
        let network: IpAddr = address.trim().parse().ok()?;
        let max = if network.is_ipv4() { 32 } else { 128 };
        let prefix = match prefix {
            None => max,
            Some(prefix) => match prefix.trim().parse::<u8>() {
                Ok(bits) => bits,
                Err(_) => {
                    let mask: IpAddr = prefix.trim().parse().ok()?;
                    mask_to_prefix(mask)?
                }
            },
        };
        if prefix > max {
            return None;
        }
        Some(Self { network, prefix })
    }

    fn contains(&self, address: IpAddr) -> bool {
        let address = match (self.network, address) {
            (IpAddr::V4(_), IpAddr::V6(v6)) => match v6.to_ipv4_mapped() {
                Some(v4) => IpAddr::V4(v4),
                None => return false,
            },
            (_, address) => address,
        };
        match (self.network, address) {
            (IpAddr::V4(network), IpAddr::V4(address)) => {
                prefix_match(&network.octets(), &address.octets(), self.prefix)
            }
            (IpAddr::V6(network), IpAddr::V6(address)) => {
                prefix_match(&network.octets(), &address.octets(), self.prefix)
            }
            _ => false,
        }
    }
}

fn mask_to_prefix(mask: IpAddr) -> Option<u8> {
    let bits: u32 = match mask {
        IpAddr::V4(mask) => u32::from(mask),
        IpAddr::V6(_) => return None,
    };
    let ones = bits.leading_ones();
    if bits.checked_shl(ones).unwrap_or(0) != 0 {
        return None;
    }
    u8::try_from(ones).ok()
}

fn prefix_match(network: &[u8], address: &[u8], prefix: u8) -> bool {
    let full = usize::from(prefix / 8);
    let rest = prefix % 8;
    if network[..full] != address[..full] {
        return false;
    }
    if rest == 0 {
        return true;
    }
    let mask = 0xffu8 << (8 - rest);
    network[full] & mask == address[full] & mask
}

fn named(name: &str) -> Option<Vec<&'static str>> {
    match name {
        "loopback" => Some(vec!["127.0.0.1/8", "::1/128"]),
        "linklocal" => Some(vec!["169.254.0.0/16", "fe80::/10"]),
        "uniquelocal" => Some(vec![
            "10.0.0.0/8",
            "172.16.0.0/12",
            "192.168.0.0/16",
            "fc00::/7",
        ]),
        _ => None,
    }
}

#[derive(Debug, Clone, Default)]
pub struct TrustProxy {
    subnets: Vec<Subnet>,
}

impl TrustProxy {
    pub fn new(values: &[String]) -> Self {
        let mut subnets = Vec::new();
        for value in std::iter::once("loopback").chain(values.iter().map(String::as_str)) {
            let value = value.trim();
            match named(value) {
                Some(list) => subnets.extend(list.into_iter().filter_map(Subnet::parse)),
                None => {
                    if let Some(subnet) = Subnet::parse(value) {
                        subnets.push(subnet);
                    } else {
                        tracing::warn!(target: "Bootstrap", "Ignoring invalid trusted proxy: {value}");
                    }
                }
            }
        }
        Self { subnets }
    }

    pub fn trusts(&self, address: &str) -> bool {
        match address.parse::<IpAddr>() {
            Ok(address) => self.subnets.iter().any(|subnet| subnet.contains(address)),
            Err(_) => false,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClientInfo {
    pub ip: String,
    pub protocol: String,
    pub host: Option<String>,
}

impl ClientInfo {
    pub fn is_secure(&self) -> bool {
        self.protocol == "https"
    }
}

pub fn format_socket_ip(address: IpAddr) -> String {
    match address {
        IpAddr::V4(v4) => format!("::ffff:{v4}"),
        IpAddr::V6(v6) => v6.to_string(),
    }
}

fn first_header(headers: &HeaderMap, name: &str) -> Option<String> {
    let values: Vec<&str> = headers
        .get_all(name)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .collect();
    let joined = values.join(", ");
    if joined.is_empty() {
        None
    } else {
        Some(joined)
    }
}

pub fn resolve(trust: &TrustProxy, socket_ip: &str, headers: &HeaderMap) -> ClientInfo {
    let forwarded: Vec<String> = first_header(headers, "x-forwarded-for")
        .map(|value| {
            value
                .split(',')
                .map(|item| item.trim().to_owned())
                .rev()
                .collect()
        })
        .unwrap_or_default();
    let mut addresses = Vec::with_capacity(forwarded.len() + 1);
    addresses.push(socket_ip.to_owned());
    addresses.extend(forwarded);
    let mut ip = addresses.last().cloned().unwrap_or_default();
    for address in &addresses[..addresses.len() - 1] {
        if !trust.trusts(address) {
            ip = address.clone();
            break;
        }
    }

    let trusted_socket = trust.trusts(socket_ip);
    let protocol = if trusted_socket {
        first_header(headers, "x-forwarded-proto")
            .map(|value| {
                value
                    .split(',')
                    .next()
                    .unwrap_or_default()
                    .trim()
                    .to_owned()
            })
            .unwrap_or_else(|| "http".to_owned())
    } else {
        "http".to_owned()
    };
    let forwarded_host = first_header(headers, "x-forwarded-host")
        .filter(|_| trusted_socket)
        .map(|value| {
            value
                .split(',')
                .next()
                .unwrap_or_default()
                .trim_end()
                .to_owned()
        });
    let host = forwarded_host
        .or_else(|| first_header(headers, "host"))
        .filter(|value| !value.is_empty());

    ClientInfo { ip, protocol, host }
}

pub async fn layer(
    axum::extract::State(trust): axum::extract::State<Arc<TrustProxy>>,
    mut request: Request,
    next: Next,
) -> Response {
    let socket = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|info| info.0.ip())
        .unwrap_or(IpAddr::V6(Ipv6Addr::LOCALHOST));
    let socket_ip = format_socket_ip(socket);
    let info = resolve(&trust, &socket_ip, request.headers());
    request.extensions_mut().insert(info);
    next.run(request).await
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
    fn subnets() {
        let trust = TrustProxy::new(&[
            "uniquelocal".into(),
            "203.0.113.7".into(),
            "198.51.100.0/255.255.255.0".into(),
        ]);
        assert!(trust.trusts("127.0.0.1"));
        assert!(trust.trusts("::ffff:127.0.0.1"));
        assert!(trust.trusts("::1"));
        assert!(trust.trusts("10.1.2.3"));
        assert!(trust.trusts("172.31.0.1"));
        assert!(!trust.trusts("172.32.0.1"));
        assert!(trust.trusts("203.0.113.7"));
        assert!(trust.trusts("198.51.100.200"));
        assert!(!trust.trusts("8.8.8.8"));
        assert!(!trust.trusts("garbage"));
    }

    #[test]
    fn resolves_forwarded_chain() {
        let trust = TrustProxy::new(&["uniquelocal".into()]);
        let info = resolve(
            &trust,
            "::ffff:10.0.0.2",
            &headers(&[
                ("x-forwarded-for", "8.8.8.8, 1.1.1.1, 10.0.0.5"),
                ("x-forwarded-proto", "https, http"),
                ("x-forwarded-host", "photos.example.com"),
                ("host", "internal:2283"),
            ]),
        );
        assert_eq!(info.ip, "1.1.1.1");
        assert_eq!(info.protocol, "https");
        assert_eq!(info.host.as_deref(), Some("photos.example.com"));

        let untrusted = resolve(
            &trust,
            "::ffff:8.8.4.4",
            &headers(&[
                ("x-forwarded-for", "1.1.1.1"),
                ("x-forwarded-proto", "https"),
                ("host", "h"),
            ]),
        );
        assert_eq!(untrusted.ip, "::ffff:8.8.4.4");
        assert_eq!(untrusted.protocol, "http");
        assert_eq!(untrusted.host.as_deref(), Some("h"));
    }
}
