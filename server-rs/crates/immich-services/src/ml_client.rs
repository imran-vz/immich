use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde_json::{Map, Value, json};
use tokio::task::JoinHandle;
use url::Url;

use crate::system_config::SystemConfig;

pub mod embedded;
pub mod faces;
pub mod ocr;

const LOG_CONTEXT: &str = "MachineLearningRepository";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MlConfig {
    pub enabled: bool,
    pub urls: Vec<String>,
    pub availability_checks: bool,
    pub timeout: Duration,
    pub interval: Duration,
}

impl MlConfig {
    pub fn from_system_config(config: &SystemConfig) -> Self {
        let millis = |key: &str| Duration::from_millis(u64::try_from(config.i64(key)).unwrap_or(0));
        Self {
            enabled: config.bool("machineLearning.enabled"),
            urls: config
                .get("machineLearning.urls")
                .and_then(Value::as_array)
                .map(|urls| {
                    urls.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default(),
            availability_checks: config.bool("machineLearning.availabilityChecks.enabled"),
            timeout: millis("machineLearning.availabilityChecks.timeout"),
            interval: millis("machineLearning.availabilityChecks.interval"),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum MlError {
    #[error("Machine learning repository not been setup")]
    NotSetup,
    #[error("Machine learning request '{0}' failed for all URLs")]
    AllFailed(String),
    #[error("Machine learning response is missing '{0}'")]
    InvalidResponse(&'static str),
    #[error("Machine learning did not answer within {} seconds", .0.as_secs())]
    TimedOut(Duration),
    #[error("{0}")]
    Response(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

impl MlError {
    pub fn is_outage(&self) -> bool {
        matches!(
            self,
            MlError::AllFailed(_) | MlError::TimedOut(_) | MlError::Response(_)
        )
    }
}

impl From<MlError> for immich_core::ApiError {
    fn from(error: MlError) -> Self {
        immich_core::ApiError::internal(error)
    }
}

#[derive(Debug, Clone)]
pub enum ModelPayload {
    Text(String),
    Image(Vec<u8>),
}

#[derive(Default)]
struct State {
    config: Option<MlConfig>,
    healthy: HashMap<String, bool>,
    ticker: Option<JoinHandle<()>>,
}

pub struct MlClient {
    http: reqwest::Client,
    embedded_http: reqwest::Client,
    state: Mutex<State>,
}

impl std::fmt::Debug for MlClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MlClient").finish_non_exhaustive()
    }
}

static GLOBAL: LazyLock<Arc<MlClient>> = LazyLock::new(|| Arc::new(MlClient::new()));

fn endpoint(base: &str, path: &str) -> Option<Url> {
    Url::parse(base).ok()?.join(path).ok()
}

impl Default for MlClient {
    fn default() -> Self {
        Self::new()
    }
}

impl MlClient {
    pub fn new() -> Self {
        Self {
            http: crate::http_client::with_default_timeouts(),
            embedded_http: reqwest::Client::new(),
            state: Mutex::new(State::default()),
        }
    }

    pub fn global() -> Arc<Self> {
        GLOBAL.clone()
    }

    pub fn configured(config: &SystemConfig) -> Arc<Self> {
        let client = Self::global();
        client.setup(MlConfig::from_system_config(config));
        client
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn setup(self: &Arc<Self>, config: MlConfig) {
        let mut state = self.lock();
        if state.config.as_ref() == Some(&config) {
            return;
        }
        if let Some(ticker) = state.ticker.take() {
            ticker.abort();
        }
        state.healthy.retain(|url, _| config.urls.contains(url));
        let start = config.enabled && config.availability_checks;
        state.config = Some(config.clone());
        drop(state);

        if !start || tokio::runtime::Handle::try_current().is_err() {
            return;
        }
        let client = Arc::clone(self);
        let interval = config.interval.max(Duration::from_millis(1));
        let handle = tokio::spawn(async move {
            let mut ticker = tokio::time::interval(interval);
            loop {
                ticker.tick().await;
                client.tick(&config).await;
            }
        });
        self.lock().ticker = Some(handle);
    }

    pub fn teardown(&self) {
        if let Some(ticker) = self.lock().ticker.take() {
            ticker.abort();
        }
    }

    async fn tick(&self, config: &MlConfig) {
        let checks = config
            .urls
            .iter()
            .map(|url| self.check(url, config.timeout));
        futures::future::join_all(checks).await;
    }

    async fn check(&self, url: &str, timeout: Duration) {
        let healthy = match endpoint(url, "ping") {
            Some(target) => self
                .http
                .get(target)
                .timeout(timeout)
                .send()
                .await
                .is_ok_and(|response| response.status().is_success()),
            None => false,
        };
        self.set_healthy(url, healthy);
    }

    fn set_healthy(&self, url: &str, healthy: bool) {
        let mut state = self.lock();
        if state.healthy.get(url) != Some(&healthy) {
            let status = if healthy { "healthy" } else { "unhealthy" };
            tracing::info!(target: LOG_CONTEXT, "Machine learning server became {status} ({url}).");
        }
        state.healthy.insert(url.to_owned(), healthy);
    }

    pub fn is_healthy(&self, url: &str) -> bool {
        let state = self.lock();
        let checks_enabled = state
            .config
            .as_ref()
            .is_some_and(|config| config.availability_checks);
        if !checks_enabled {
            return true;
        }
        state.healthy.get(url).copied().unwrap_or(false)
    }

    fn ordered_urls(&self) -> Result<Vec<String>, MlError> {
        let urls = self
            .lock()
            .config
            .as_ref()
            .map(|config| config.urls.clone())
            .ok_or(MlError::NotSetup)?;
        let (healthy, unhealthy): (Vec<String>, Vec<String>) =
            urls.into_iter().partition(|url| self.is_healthy(url));
        Ok(healthy.into_iter().chain(unhealthy).collect())
    }

    fn form(payload: &ModelPayload, entries: &str) -> reqwest::multipart::Form {
        let form = reqwest::multipart::Form::new().text("entries", entries.to_owned());
        match payload {
            ModelPayload::Text(text) => form.text("text", text.clone()),
            ModelPayload::Image(bytes) => form.part(
                "image",
                reqwest::multipart::Part::bytes(bytes.clone())
                    .file_name("blob")
                    .mime_str("application/octet-stream")
                    .unwrap_or_else(|_| reqwest::multipart::Part::bytes(bytes.clone())),
            ),
        }
    }

    pub async fn predict(&self, payload: &ModelPayload, request: &Value) -> Result<Value, MlError> {
        match embedded::lease().await? {
            Some(lease) => self.predict_embedded(&lease, payload, request).await,
            None => {
                self.predict_at(&self.http, self.ordered_urls()?, payload, request)
                    .await
            }
        }
    }

    async fn predict_embedded(
        &self,
        lease: &embedded::Lease,
        payload: &ModelPayload,
        request: &Value,
    ) -> Result<Value, MlError> {
        let urls = vec![lease.url().to_owned()];
        lease
            .within_limit(self.predict_at(&self.embedded_http, urls, payload, request))
            .await?
    }

    async fn predict_at(
        &self,
        http: &reqwest::Client,
        urls: Vec<String>,
        payload: &ModelPayload,
        request: &Value,
    ) -> Result<Value, MlError> {
        let entries = request.to_string();
        for url in urls {
            let Some(target) = endpoint(&url, "predict") else {
                tracing::warn!(target: LOG_CONTEXT, "Machine learning request to \"{url}\" failed");
                self.set_healthy(&url, false);
                continue;
            };
            let result = http
                .post(target)
                .multipart(Self::form(payload, &entries))
                .send()
                .await;
            match result {
                Ok(response) if response.status().is_success() => {
                    self.set_healthy(&url, true);
                    return response
                        .json::<Value>()
                        .await
                        .map_err(|error| MlError::Response(error.to_string()));
                }
                Ok(response) => {
                    let status = response.status();
                    tracing::warn!(
                        target: LOG_CONTEXT,
                        "Machine learning request to \"{url}\" failed with status {}: {}",
                        status.as_u16(),
                        status.canonical_reason().unwrap_or_default()
                    );
                }
                Err(error) => {
                    tracing::warn!(target: LOG_CONTEXT, "Machine learning request to \"{url}\" failed: {error}");
                }
            }
            self.set_healthy(&url, false);
        }
        Err(MlError::AllFailed(entries))
    }

    pub async fn encode_text(
        &self,
        text: &str,
        model_name: &str,
        language: Option<&str>,
    ) -> Result<String, MlError> {
        let request = text_request(model_name, language);
        let response = self
            .predict(&ModelPayload::Text(text.to_owned()), &request)
            .await?;
        embedding(&response)
    }

    pub async fn encode_image(
        &self,
        image_path: &str,
        model_name: &str,
    ) -> Result<String, MlError> {
        let request = json!({ "clip": { "visual": { "modelName": model_name } } });
        let bytes = tokio::fs::read(image_path).await?;
        let response = self.predict(&ModelPayload::Image(bytes), &request).await?;
        embedding(&response)
    }

    pub async fn detect_faces(
        &self,
        image_path: &str,
        model_name: &str,
        min_score: f64,
    ) -> Result<Value, MlError> {
        let request = json!({
            "facial-recognition": {
                "detection": { "modelName": model_name, "options": { "minScore": min_score } },
                "recognition": { "modelName": model_name },
            }
        });
        let bytes = tokio::fs::read(image_path).await?;
        self.predict(&ModelPayload::Image(bytes), &request).await
    }

    pub async fn ocr(
        &self,
        image_path: &str,
        model_name: &str,
        min_detection_score: f64,
        min_recognition_score: f64,
        max_resolution: i64,
    ) -> Result<Value, MlError> {
        let request = json!({
            "ocr": {
                "detection": {
                    "modelName": model_name,
                    "options": { "minScore": min_detection_score, "maxResolution": max_resolution },
                },
                "recognition": {
                    "modelName": model_name,
                    "options": { "minScore": min_recognition_score },
                },
            }
        });
        let bytes = tokio::fs::read(image_path).await?;
        let response = self.predict(&ModelPayload::Image(bytes), &request).await?;
        response
            .get("ocr")
            .cloned()
            .ok_or(MlError::InvalidResponse("ocr"))
    }
}

pub fn text_request(model_name: &str, language: Option<&str>) -> Value {
    let mut options = Map::new();
    if let Some(language) = language {
        options.insert("language".to_owned(), Value::String(language.to_owned()));
    }
    json!({ "clip": { "textual": { "modelName": model_name, "options": options } } })
}

fn embedding(response: &Value) -> Result<String, MlError> {
    match response.get("clip") {
        Some(Value::String(text)) => Ok(text.clone()),
        Some(other) => Ok(other.to_string()),
        None => Err(MlError::InvalidResponse("clip")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    #[test]
    fn text_request_matches_node() {
        assert_eq!(
            text_request("ViT-B-32__openai", None).to_string(),
            r#"{"clip":{"textual":{"modelName":"ViT-B-32__openai","options":{}}}}"#
        );
        assert_eq!(
            text_request("m", Some("de")).to_string(),
            r#"{"clip":{"textual":{"modelName":"m","options":{"language":"de"}}}}"#
        );
    }

    #[test]
    fn endpoint_resolves_like_whatwg_url() {
        let url = |base: &str| endpoint(base, "predict").map(|url| url.to_string());
        assert_eq!(
            url("http://ml:3003").as_deref(),
            Some("http://ml:3003/predict")
        );
        assert_eq!(
            url("http://ml:3003/").as_deref(),
            Some("http://ml:3003/predict")
        );
        assert_eq!(
            url("http://ml/api/").as_deref(),
            Some("http://ml/api/predict")
        );
        assert_eq!(url("http://ml/api").as_deref(), Some("http://ml/predict"));
        assert_eq!(url("not a url"), None);
    }

    async fn mock_server(response: &'static str) -> (String, JoinHandle<Vec<u8>>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let address = listener.local_addr().expect("address");
        let handle = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.expect("accept");
            let mut received = Vec::new();
            let mut buffer = [0_u8; 4096];
            loop {
                let read = socket.read(&mut buffer).await.expect("read");
                received.extend_from_slice(&buffer[..read]);
                let text = String::from_utf8_lossy(&received).to_string();
                if let Some(end) = text.find("\r\n\r\n") {
                    let length = text[..end]
                        .lines()
                        .find_map(|line| {
                            line.to_ascii_lowercase()
                                .strip_prefix("content-length: ")
                                .and_then(|value| value.trim().parse::<usize>().ok())
                        })
                        .unwrap_or(0);
                    if received.len() >= end + 4 + length {
                        break;
                    }
                }
                if read == 0 {
                    break;
                }
            }
            socket.write_all(response.as_bytes()).await.expect("write");
            received
        });
        (format!("http://{address}"), handle)
    }

    #[tokio::test]
    async fn encode_text_sends_multipart_and_fails_over() {
        let (good, received) = mock_server(
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: 21\r\nconnection: close\r\n\r\n{\"clip\":\"[0.1,0.2]\"}\n",
        )
        .await;
        let client = Arc::new(MlClient::new());
        client.setup(MlConfig {
            enabled: true,
            urls: vec!["http://127.0.0.1:1".to_owned(), good],
            availability_checks: false,
            timeout: Duration::from_millis(100),
            interval: Duration::from_secs(30),
        });
        let embedding = client
            .encode_text("a dog", "ViT-B-32__openai", None)
            .await
            .expect("embedding");
        assert_eq!(embedding, "[0.1,0.2]");
        let request = String::from_utf8(received.await.expect("join")).expect("utf8");
        assert!(request.starts_with("POST /predict HTTP/1.1"));
        assert!(request.contains("multipart/form-data; boundary="));
        assert!(request.contains("name=\"entries\"\r\n\r\n{\"clip\":{\"textual\":{\"modelName\":\"ViT-B-32__openai\",\"options\":{}}}}"));
        assert!(request.contains("name=\"text\"\r\n\r\na dog"));
        assert!(request.find("name=\"entries\"") < request.find("name=\"text\""));
        assert!(client.is_healthy("http://127.0.0.1:1"));
    }

    #[tokio::test]
    async fn all_urls_failing_reports_request() {
        let client = Arc::new(MlClient::new());
        client.setup(MlConfig {
            enabled: true,
            urls: vec!["http://127.0.0.1:1".to_owned()],
            availability_checks: true,
            timeout: Duration::from_millis(100),
            interval: Duration::from_secs(30),
        });
        let error = client
            .encode_text("x", "m", None)
            .await
            .expect_err("must fail");
        assert_eq!(
            error.to_string(),
            r#"Machine learning request '{"clip":{"textual":{"modelName":"m","options":{}}}}' failed for all URLs"#
        );
        assert!(!client.is_healthy("http://127.0.0.1:1"));
        client.teardown();
    }

    #[test]
    fn unset_client_errors() {
        let client = MlClient::new();
        assert!(matches!(client.ordered_urls(), Err(MlError::NotSetup)));
    }
}
