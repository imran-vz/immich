use std::time::Duration;

use serde_json::{Map, Value};
use tokio::sync::Mutex;

use crate::client_headers::client_headers;
use crate::consts::YUCCA_WELL_KNOWN;
use crate::error::{FutoError, FutoResult};
use crate::js;

const META_CACHE_TTL_MS: i64 = 5 * 60 * 1000;
const FAILURE_CACHE_TTL_MS: i64 = 60 * 1000;
const FETCH_TIMEOUT: Duration = Duration::from_millis(8000);

#[derive(Default)]
struct Cache {
    data: Option<Value>,
    fetched_at: i64,
    last_error: Option<FutoError>,
    failed_at: i64,
}

pub struct WellKnown {
    url: std::sync::RwLock<String>,
    cache: Mutex<Cache>,
}

pub fn node_client() -> reqwest::Client {
    reqwest::Client::builder().build().unwrap_or_default()
}

pub fn node_fetch(
    client: &reqwest::Client,
    method: reqwest::Method,
    url: &str,
) -> reqwest::RequestBuilder {
    crate::cloud::client::node_default_headers()
        .into_iter()
        .fold(client.request(method, url), |request, (name, value)| {
            request.header(name, value)
        })
}

fn is_url(value: &Value) -> bool {
    value
        .as_str()
        .is_some_and(|text| url::Url::parse(text).is_ok())
}

fn strict(object: &Map<String, Value>, allowed: &[&str]) -> FutoResult<()> {
    if let Some(key) = object.keys().find(|key| !allowed.contains(&key.as_str())) {
        return Err(FutoError::Js {
            name: "ZodError".to_owned(),
            message: format!("Unrecognized key: \"{key}\""),
        });
    }
    Ok(())
}

fn zod(message: &str) -> FutoError {
    FutoError::Js {
        name: "ZodError".to_owned(),
        message: message.to_owned(),
    }
}

fn validate_config(value: &Value) -> FutoResult<()> {
    let object = value
        .as_object()
        .ok_or_else(|| zod("Invalid input: expected object"))?;
    strict(object, &["restic_pack_size_mib", "connections_math"])?;
    if let Some(size) = object.get("restic_pack_size_mib") {
        let valid = size
            .as_f64()
            .is_some_and(|size| size.fract() == 0.0 && (1.0..=128.0).contains(&size));
        if !valid {
            return Err(zod("Invalid restic_pack_size_mib"));
        }
    }
    if object
        .get("connections_math")
        .is_some_and(|math| !math.is_string())
    {
        return Err(zod("Invalid connections_math"));
    }
    Ok(())
}

fn non_empty(value: Option<&Value>) -> bool {
    value
        .and_then(Value::as_str)
        .is_some_and(|text| !text.is_empty())
}

fn validate_meta(value: &Value) -> FutoResult<()> {
    let object = value
        .as_object()
        .ok_or_else(|| zod("Invalid input: expected object"))?;
    strict(object, &["api_root", "config", "default_site", "sites"])?;
    if !object.get("api_root").is_some_and(is_url) {
        return Err(zod("Invalid URL"));
    }
    validate_config(object.get("config").unwrap_or(&Value::Null))?;
    if !non_empty(object.get("default_site")) {
        return Err(zod("Invalid default_site"));
    }
    let sites = object
        .get("sites")
        .and_then(Value::as_array)
        .filter(|sites| !sites.is_empty())
        .ok_or_else(|| zod("Invalid sites"))?;
    for site in sites {
        let site = site.as_object().ok_or_else(|| zod("Invalid site"))?;
        strict(
            site,
            &[
                "code",
                "display_name",
                "description",
                "rest_url",
                "default_cluster",
                "site_config",
                "clusters",
            ],
        )?;
        if !non_empty(site.get("code"))
            || !non_empty(site.get("display_name"))
            || !site.get("description").is_some_and(Value::is_string)
            || !site.get("rest_url").is_some_and(is_url)
            || !non_empty(site.get("default_cluster"))
        {
            return Err(zod("Invalid site"));
        }
        validate_config(site.get("site_config").unwrap_or(&Value::Null))?;
        let clusters = site
            .get("clusters")
            .and_then(Value::as_array)
            .filter(|clusters| !clusters.is_empty())
            .ok_or_else(|| zod("Invalid clusters"))?;
        for cluster in clusters {
            let cluster = cluster.as_object().ok_or_else(|| zod("Invalid cluster"))?;
            strict(cluster, &["code", "display_name", "cluster_config"])?;
            if !non_empty(cluster.get("code")) || !non_empty(cluster.get("display_name")) {
                return Err(zod("Invalid cluster"));
            }
            validate_config(cluster.get("cluster_config").unwrap_or(&Value::Null))?;
        }
        let default_cluster = site.get("default_cluster");
        if !clusters
            .iter()
            .any(|cluster| cluster.get("code") == default_cluster)
        {
            return Err(zod(&format!(
                "Site '{}' default_cluster '{}' is not declared",
                js::get_str(&Value::Object(site.clone()), "code").unwrap_or_default(),
                default_cluster.and_then(Value::as_str).unwrap_or_default()
            )));
        }
    }
    let default_site = object.get("default_site");
    if !sites.iter().any(|site| site.get("code") == default_site) {
        return Err(zod(&format!(
            "default_site '{}' is not declared",
            default_site.and_then(Value::as_str).unwrap_or_default()
        )));
    }
    Ok(())
}

async fn fetch_json(url: &str) -> FutoResult<Value> {
    let client = node_client();
    let mut request = node_fetch(&client, reqwest::Method::GET, url).timeout(FETCH_TIMEOUT);
    for (name, value) in client_headers() {
        request = request.header(name, value);
    }
    let response = request.send().await.map_err(|error| FutoError::Js {
        name: "TypeError".to_owned(),
        message: format!("fetch failed: {error}"),
    })?;
    if !response.status().is_success() {
        return Err(FutoError::error(format!(
            "GET {url} failed with HTTP {}",
            response.status().as_u16()
        )));
    }
    let bytes = response
        .bytes()
        .await
        .map_err(|error| FutoError::error(error.to_string()))?;
    Ok(serde_json::from_slice(&bytes)?)
}

pub fn evaluate_connections_math(expression: &str, cores: f64) -> FutoResult<f64> {
    #[derive(Clone, PartialEq)]
    enum Token {
        Number(f64),
        Ident(String),
        Symbol(char),
    }
    let chars: Vec<char> = expression.chars().collect();
    let mut tokens = Vec::new();
    let mut index = 0;
    while index < chars.len() {
        let character = chars[index];
        if character.is_whitespace() {
            index += 1;
        } else if character.is_ascii_digit() {
            let start = index;
            while index < chars.len() && chars[index].is_ascii_digit() {
                index += 1;
            }
            let text: String = chars[start..index].iter().collect();
            tokens.push(Token::Number(text.parse::<f64>().unwrap_or(f64::NAN)));
        } else if character.is_ascii_lowercase() {
            let start = index;
            while index < chars.len() && chars[index].is_ascii_lowercase() {
                index += 1;
            }
            tokens.push(Token::Ident(chars[start..index].iter().collect()));
        } else if "+-*/(),".contains(character) {
            tokens.push(Token::Symbol(character));
            index += 1;
        } else {
            return Err(FutoError::error(format!(
                "Unexpected character '{character}' in connections_math expression"
            )));
        }
    }

    struct Parser {
        tokens: Vec<Token>,
        position: usize,
        cores: f64,
    }

    impl Parser {
        fn next(&mut self) -> FutoResult<Token> {
            let token =
                self.tokens.get(self.position).cloned().ok_or_else(|| {
                    FutoError::error("Unexpected end of connections_math expression")
                })?;
            self.position += 1;
            Ok(token)
        }

        fn peek(&self, symbol: char) -> bool {
            self.tokens.get(self.position) == Some(&Token::Symbol(symbol))
        }

        fn expect(&mut self, symbol: char) -> FutoResult<()> {
            if self.next()? != Token::Symbol(symbol) {
                return Err(FutoError::error(format!(
                    "Expected '{symbol}' in connections_math expression"
                )));
            }
            Ok(())
        }

        fn expr(&mut self) -> FutoResult<f64> {
            let mut value = self.term()?;
            while self.peek('+') || self.peek('-') {
                let op = self.next()?;
                let right = self.term()?;
                value = if op == Token::Symbol('+') {
                    value + right
                } else {
                    value - right
                };
            }
            Ok(value)
        }

        fn term(&mut self) -> FutoResult<f64> {
            let mut value = self.factor()?;
            while self.peek('*') || self.peek('/') {
                let op = self.next()?;
                let right = self.factor()?;
                value = if op == Token::Symbol('*') {
                    value * right
                } else {
                    value / right
                };
            }
            Ok(value)
        }

        fn factor(&mut self) -> FutoResult<f64> {
            match self.next()? {
                Token::Number(number) => Ok(number),
                Token::Ident(name) if name == "cores" => Ok(self.cores),
                Token::Ident(name) if name == "min" || name == "max" => {
                    self.expect('(')?;
                    let left = self.expr()?;
                    self.expect(',')?;
                    let right = self.expr()?;
                    self.expect(')')?;
                    Ok(if name == "min" {
                        left.min(right)
                    } else {
                        left.max(right)
                    })
                }
                Token::Ident(name) => Err(FutoError::error(format!(
                    "Unknown identifier '{name}' in connections_math expression"
                ))),
                Token::Symbol('(') => {
                    let value = self.expr()?;
                    self.expect(')')?;
                    Ok(value)
                }
                Token::Symbol(symbol) => Err(FutoError::error(format!(
                    "Unexpected token '{symbol}' in connections_math expression"
                ))),
            }
        }
    }

    let mut parser = Parser {
        tokens,
        position: 0,
        cores,
    };
    let value = parser.expr()?;
    if parser.position < parser.tokens.len() {
        return Err(FutoError::error(
            "Unexpected trailing tokens in connections_math expression",
        ));
    }
    if !value.is_finite() {
        return Err(FutoError::type_error(
            "connections_math expression did not evaluate to a finite number",
        ));
    }
    Ok(value)
}

pub fn is_valid_connections_math(expression: &str) -> bool {
    evaluate_connections_math(expression, 1.0).is_ok()
}

#[derive(Debug)]
pub enum TopologyError {
    Unknown(String),
    Other(FutoError),
}

impl WellKnown {
    pub fn new(url: Option<String>) -> Self {
        Self {
            url: std::sync::RwLock::new(url.unwrap_or_else(|| YUCCA_WELL_KNOWN.to_owned())),
            cache: Mutex::new(Cache::default()),
        }
    }

    pub async fn configure(&self, url: Option<String>) {
        if let Ok(mut current) = self.url.write() {
            *current = url.unwrap_or_else(|| YUCCA_WELL_KNOWN.to_owned());
        }
        *self.cache.lock().await = Cache::default();
    }

    fn url(&self) -> String {
        self.url
            .read()
            .map(|url| url.clone())
            .unwrap_or_else(|_| YUCCA_WELL_KNOWN.to_owned())
    }

    pub async fn get(&self) -> FutoResult<Value> {
        let mut cache = self.cache.lock().await;
        let now = js::now_ms();
        let fresh = now - cache.fetched_at < META_CACHE_TTL_MS;
        let failed_recently =
            cache.last_error.is_some() && now - cache.failed_at < FAILURE_CACHE_TTL_MS;
        if let Some(data) = &cache.data
            && (fresh || failed_recently)
        {
            return Ok(data.clone());
        }
        if cache.data.is_none()
            && failed_recently
            && let Some(error) = &cache.last_error
        {
            return Err(error.clone());
        }
        let result = async {
            let pointer = fetch_json(&self.url()).await?;
            let object = pointer
                .as_object()
                .ok_or_else(|| zod("Invalid input: expected object"))?;
            strict(object, &["meta_url"])?;
            let meta_url = object
                .get("meta_url")
                .filter(|value| is_url(value))
                .and_then(Value::as_str)
                .ok_or_else(|| zod("Invalid URL"))?
                .to_owned();
            let meta = fetch_json(&meta_url).await?;
            validate_meta(&meta)?;
            Ok::<Value, FutoError>(meta)
        }
        .await;
        match result {
            Ok(meta) => {
                cache.data = Some(meta.clone());
                cache.fetched_at = js::now_ms();
                cache.last_error = None;
                Ok(meta)
            }
            Err(error) => {
                cache.last_error = Some(error.clone());
                cache.failed_at = js::now_ms();
                match &cache.data {
                    Some(data) => Ok(data.clone()),
                    None => Err(error),
                }
            }
        }
    }

    pub async fn get_base_url(&self) -> FutoResult<String> {
        let meta = self.get().await?;
        let api_root = js::get_str(&meta, "api_root").unwrap_or_default();
        let trimmed = api_root
            .strip_suffix("/api/")
            .or_else(|| api_root.strip_suffix("/api"))
            .unwrap_or(api_root);
        Ok(trimmed.to_owned())
    }

    pub async fn get_sites(&self) -> FutoResult<Value> {
        let meta = self.get().await?;
        Ok(meta
            .get("sites")
            .cloned()
            .unwrap_or(Value::Array(Vec::new())))
    }

    pub async fn get_config(
        &self,
        site_code: Option<&str>,
        cluster_code: Option<&str>,
    ) -> Result<Value, TopologyError> {
        let meta = self.get().await.map_err(TopologyError::Other)?;
        let mut config = meta
            .get("config")
            .cloned()
            .unwrap_or_else(|| Value::Object(Map::new()));
        let Some(site_code) = site_code.filter(|code| !code.is_empty()) else {
            if let Some(cluster_code) = cluster_code.filter(|code| !code.is_empty()) {
                return Err(TopologyError::Unknown(format!(
                    "Cluster '{cluster_code}' was provided without a site"
                )));
            }
            return Ok(config);
        };
        let site = meta
            .get("sites")
            .and_then(Value::as_array)
            .and_then(|sites| {
                sites
                    .iter()
                    .find(|site| js::get_str(site, "code") == Some(site_code))
            })
            .ok_or_else(|| TopologyError::Unknown(format!("Unknown site '{site_code}'")))?;
        js::spread(&mut config, site.get("site_config").unwrap_or(&Value::Null));
        let Some(cluster_code) = cluster_code.filter(|code| !code.is_empty()) else {
            return Ok(config);
        };
        let cluster = site
            .get("clusters")
            .and_then(Value::as_array)
            .and_then(|clusters| {
                clusters
                    .iter()
                    .find(|cluster| js::get_str(cluster, "code") == Some(cluster_code))
            })
            .ok_or_else(|| {
                TopologyError::Unknown(format!(
                    "Unknown cluster '{cluster_code}' for site '{site_code}'"
                ))
            })?;
        js::spread(
            &mut config,
            cluster.get("cluster_config").unwrap_or(&Value::Null),
        );
        Ok(config)
    }

    pub async fn get_connections(
        &self,
        cores: usize,
        site_code: Option<&str>,
        cluster_code: Option<&str>,
    ) -> FutoResult<Option<i64>> {
        match self.get_config(site_code, cluster_code).await {
            Ok(config) => {
                let Some(math) =
                    js::get_str(&config, "connections_math").filter(|math| !math.is_empty())
                else {
                    return Ok(None);
                };
                #[allow(clippy::cast_precision_loss)]
                let cores = cores as f64;
                match evaluate_connections_math(math, cores) {
                    #[allow(clippy::cast_possible_truncation)]
                    Ok(value) => Ok(Some((value.floor().max(1.0)) as i64)),
                    Err(_) => Ok(None),
                }
            }
            Err(TopologyError::Unknown(message)) => Err(FutoError::error(message)),
            Err(TopologyError::Other(_)) => Ok(None),
        }
    }

    pub async fn get_pack_size_mib(
        &self,
        site_code: Option<&str>,
        cluster_code: Option<&str>,
    ) -> FutoResult<Option<f64>> {
        match self.get_config(site_code, cluster_code).await {
            Ok(config) => Ok(js::get_f64(&config, "restic_pack_size_mib")),
            Err(TopologyError::Unknown(message)) => Err(FutoError::error(message)),
            Err(TopologyError::Other(_)) => Ok(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_connections_math() {
        assert_eq!(
            evaluate_connections_math("min(cores * 2, 16)", 4.0).ok(),
            Some(8.0)
        );
        assert_eq!(
            evaluate_connections_math("max(4, cores / 2) + 1", 2.0).ok(),
            Some(5.0)
        );
        assert!(evaluate_connections_math("cores / 0", 4.0).is_err());
        assert!(evaluate_connections_math("x", 4.0).is_err());
    }
}
