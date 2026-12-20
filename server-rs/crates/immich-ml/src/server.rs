use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use axum::Router;
use axum::body::Bytes;
use axum::extract::multipart::MultipartRejection;
use axum::extract::{DefaultBodyLimit, Multipart, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use tokio::sync::Semaphore;

use crate::cache::ModelCache;
use crate::config::{Settings, names};
use crate::constants::ModelIdentity;
use crate::image::decode;
use crate::model::{ModelError, Payload, Prediction};
use crate::schemas::{InferenceEntry, parse_entries};

#[derive(Debug)]
pub enum ApiError {
    Detail(StatusCode, String),
    Missing(&'static str),
    Internal(String),
}

impl ApiError {
    fn detail(status: StatusCode, detail: impl Into<String>) -> Self {
        Self::Detail(status, detail.into())
    }
}

impl From<ModelError> for ApiError {
    fn from(error: ModelError) -> Self {
        match error {
            ModelError::Http { status, detail } => Self::Detail(
                StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
                detail,
            ),
            other => Self::Internal(other.to_string()),
        }
    }
}

fn json_response(status: StatusCode, body: String) -> Response {
    (status, [(header::CONTENT_TYPE, "application/json")], body).into_response()
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        match self {
            Self::Detail(status, detail) => json_response(
                status,
                crate::json::object(&[("detail", crate::json::string(&detail))]),
            ),
            Self::Missing(field) => json_response(
                StatusCode::UNPROCESSABLE_ENTITY,
                format!(
                    r#"{{"detail":[{{"type":"missing","loc":["body",{}],"msg":"Field required","input":null}}]}}"#,
                    crate::json::string(field)
                ),
            ),
            Self::Internal(message) => {
                tracing::error!(target: "MachineLearning", "Exception in ASGI application: {message}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
                    "Internal Server Error",
                )
                    .into_response()
            }
        }
    }
}

#[derive(Debug)]
pub struct AppState {
    pub settings: Arc<Settings>,
    pub cache: ModelCache,
    active_requests: AtomicUsize,
    last_called: Mutex<Option<Instant>>,
    workers: Arc<Semaphore>,
}

impl AppState {
    pub fn new(settings: Settings) -> Arc<Self> {
        let settings = Arc::new(settings);
        let permits = usize::try_from(settings.request_threads)
            .unwrap_or(1)
            .max(1);
        Arc::new(Self {
            cache: ModelCache::new(Arc::clone(&settings)),
            settings,
            active_requests: AtomicUsize::new(0),
            last_called: Mutex::new(None),
            workers: Arc::new(Semaphore::new(permits)),
        })
    }

    fn ttl(&self) -> Option<u64> {
        u64::try_from(self.settings.model_ttl)
            .ok()
            .filter(|&ttl| ttl > 0)
    }

    pub fn idle_for(&self) -> Option<Duration> {
        if self.active_requests.load(Ordering::SeqCst) > 0 {
            return None;
        }
        self.last_called
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .map(|instant| instant.elapsed())
    }

    async fn blocking<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> Result<T, ApiError> {
        let _permit = Arc::clone(&self.workers)
            .acquire_owned()
            .await
            .map_err(|error| ApiError::Internal(error.to_string()))?;
        tokio::task::spawn_blocking(work)
            .await
            .map_err(|error| ApiError::Internal(error.to_string()))
    }
}

struct ActiveRequest(Arc<AppState>);

impl ActiveRequest {
    fn start(state: &Arc<AppState>) -> Self {
        state.active_requests.fetch_add(1, Ordering::SeqCst);
        *state
            .last_called
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
        Self(Arc::clone(state))
    }
}

impl Drop for ActiveRequest {
    fn drop(&mut self) {
        self.0.active_requests.fetch_sub(1, Ordering::SeqCst);
    }
}

pub fn app(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/", get(root))
        .route("/ping", get(ping))
        .route("/status", get(status))
        .route("/predict", post(predict))
        .fallback(not_found)
        .method_not_allowed_fallback(method_not_allowed)
        .layer(DefaultBodyLimit::disable())
        .with_state(state)
}

async fn root() -> Response {
    json_response(StatusCode::OK, r#"{"message":"Immich ML"}"#.to_owned())
}

async fn ping() -> Response {
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        "pong",
    )
        .into_response()
}

async fn status() -> Response {
    let downloading = crate::download::in_progress();
    json_response(
        StatusCode::OK,
        serde_json::json!({ "downloading": downloading }).to_string(),
    )
}

async fn not_found() -> Response {
    ApiError::detail(StatusCode::NOT_FOUND, "Not Found").into_response()
}

async fn method_not_allowed() -> Response {
    ApiError::detail(StatusCode::METHOD_NOT_ALLOWED, "Method Not Allowed").into_response()
}

#[derive(Debug, Default)]
struct Form {
    entries: Option<String>,
    image: Option<Bytes>,
    text: Option<String>,
}

fn body_error() -> ApiError {
    ApiError::detail(
        StatusCode::BAD_REQUEST,
        "There was an error parsing the body",
    )
}

fn present(value: String) -> Option<String> {
    (!value.is_empty()).then_some(value)
}

async fn read_form(multipart: Result<Multipart, MultipartRejection>) -> Result<Form, ApiError> {
    let mut form = Form::default();
    let Ok(mut multipart) = multipart else {
        return Ok(form);
    };
    while let Some(field) = multipart.next_field().await.map_err(|_| body_error())? {
        let name = field.name().unwrap_or_default().to_owned();
        let is_file = field.file_name().is_some();
        match name.as_str() {
            "entries" => form.entries = present(field.text().await.map_err(|_| body_error())?),
            "text" => form.text = present(field.text().await.map_err(|_| body_error())?),
            "image" => {
                let bytes = field.bytes().await.map_err(|_| body_error())?;
                form.image = (is_file || !bytes.is_empty()).then_some(bytes);
            }
            _ => {
                field.bytes().await.map_err(|_| body_error())?;
            }
        }
    }
    Ok(form)
}

fn entries(raw: &str) -> Result<Vec<InferenceEntry>, ApiError> {
    let found = parse_entries(raw).map_err(|error| {
        tracing::error!(target: "MachineLearning", "Invalid request format: {error}");
        ApiError::detail(StatusCode::UNPROCESSABLE_ENTITY, "Invalid request format.")
    })?;
    if found.is_empty() {
        return Err(ApiError::detail(
            StatusCode::UNPROCESSABLE_ENTITY,
            "No model task requested.",
        ));
    }
    Ok(found)
}

async fn predict(
    State(state): State<Arc<AppState>>,
    multipart: Result<Multipart, MultipartRejection>,
) -> Response {
    let _active = ActiveRequest::start(&state);
    match handle_predict(&state, multipart).await {
        Ok(body) => json_response(StatusCode::OK, body),
        Err(error) => error.into_response(),
    }
}

async fn handle_predict(
    state: &Arc<AppState>,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<String, ApiError> {
    let form = read_form(multipart).await?;
    let raw = form.entries.ok_or(ApiError::Missing("entries"))?;
    let entries = entries(&raw)?;
    let payload = if let Some(bytes) = form.image {
        let decoded = state.blocking(move || decode(&bytes)).await?;
        let decoded = decoded.map_err(|error| ApiError::Internal(error.to_string()))?;
        if decoded.width == 0 || decoded.height == 0 {
            return Err(ApiError::detail(
                StatusCode::BAD_REQUEST,
                "Image has zero width or height",
            ));
        }
        Payload::Image(Arc::new(decoded))
    } else if let Some(text) = form.text {
        Payload::Text(text)
    } else {
        return Err(ApiError::detail(
            StatusCode::BAD_REQUEST,
            "Either image or text must be provided",
        ));
    };
    run_inference(state, payload, entries).await
}

async fn infer(
    state: &Arc<AppState>,
    entry: &InferenceEntry,
    payload: &Payload,
    dependency: Option<Prediction>,
) -> Result<Prediction, ApiError> {
    let model = state.cache.get(entry, state.ttl());
    let payload = payload.clone();
    let options = entry.options.clone();
    state
        .blocking(move || {
            model.ensure_loaded()?;
            model.predict(&payload, dependency.as_ref(), &options)
        })
        .await?
        .map_err(ApiError::from)
}

pub async fn run_inference(
    state: &Arc<AppState>,
    payload: Payload,
    entries: Vec<InferenceEntry>,
) -> Result<String, ApiError> {
    let requested: Vec<ModelIdentity> = entries.iter().map(|entry| entry.kind.identity()).collect();
    let read: HashSet<ModelIdentity> = entries
        .iter()
        .filter_map(|entry| entry.kind.depends())
        .collect();
    let mut outputs: Vec<Option<Result<Prediction, ApiError>>> =
        entries.iter().map(|_| None).collect();

    let independent = entries
        .iter()
        .enumerate()
        .filter(|(_, entry)| entry.kind.depends().is_none())
        .map(|(index, entry)| {
            let payload = &payload;
            async move { (index, infer(state, entry, payload, None).await) }
        });
    for (index, output) in futures::future::join_all(independent).await {
        outputs[index] = Some(output);
    }

    let dependent = entries
        .iter()
        .enumerate()
        .filter_map(|(index, entry)| entry.kind.depends().map(|depends| (index, entry, depends)))
        .map(|(index, entry, depends)| {
            let source = requested.iter().position(|identity| *identity == depends);
            let dependency = source
                .and_then(|source| outputs[source].as_ref())
                .map(|output| match output {
                    Ok(prediction) => Ok(prediction.clone()),
                    Err(_) => Err(()),
                });
            let payload = &payload;
            async move {
                let result = match (source, dependency) {
                    (None, _) => Err(ApiError::detail(
                        StatusCode::BAD_REQUEST,
                        format!(
                            "{} depends on output of ({}, {})",
                            entry.kind.class_name(),
                            depends.0.python_repr(),
                            depends.1.python_repr()
                        ),
                    )),
                    (Some(_), Some(Ok(prediction))) => {
                        infer(state, entry, payload, Some(prediction)).await
                    }
                    (Some(_), _) => Err(ApiError::Internal("dependency failed".to_owned())),
                };
                (index, result)
            }
        })
        .collect::<Vec<_>>();
    for (index, output) in futures::future::join_all(dependent).await {
        outputs[index] = Some(output);
    }

    let mut response: Vec<(&'static str, String)> = Vec::new();
    for (entry, output) in entries.iter().zip(outputs) {
        let output = output.ok_or_else(|| ApiError::Internal("missing output".to_owned()))??;
        let identity = entry.kind.identity();
        if read.contains(&identity) {
            continue;
        }
        let key = identity.1.value();
        let value = output.to_json();
        match response.iter_mut().find(|(existing, _)| *existing == key) {
            Some(slot) => slot.1 = value,
            None => response.push((key, value)),
        }
    }
    if let Payload::Image(image) = &payload {
        response.push(("imageHeight", image.height.to_string()));
        response.push(("imageWidth", image.width.to_string()));
    }
    Ok(crate::json::object(&response))
}

fn preload_requests(settings: &Settings) -> Vec<String> {
    let Some(preload) = &settings.preload else {
        return Vec::new();
    };
    let slot = |group: &str, field: &str, name: &str, options: &str| {
        format!(
            r#"{{"{group}":{{"{field}":{{"modelName":{},"options":{options}}}}}}}"#,
            crate::json::string(name)
        )
    };
    let ocr_options = format!(r#"{{"maxResolution":{}}}"#, preload.ocr.max_resolution);
    let mut requests = Vec::new();
    for name in names(preload.clip.textual.as_deref()) {
        requests.push(slot("clip", "textual", &name, "{}"));
    }
    for name in names(preload.clip.visual.as_deref()) {
        requests.push(slot("clip", "visual", &name, "{}"));
    }
    for name in names(preload.facial_recognition.detection.as_deref()) {
        requests.push(slot("facial-recognition", "detection", &name, "{}"));
    }
    for name in names(preload.facial_recognition.recognition.as_deref()) {
        requests.push(slot("facial-recognition", "recognition", &name, "{}"));
    }
    for name in names(preload.ocr.detection.as_deref()) {
        requests.push(slot("ocr", "detection", &name, &ocr_options));
    }
    for name in names(preload.ocr.recognition.as_deref()) {
        requests.push(slot("ocr", "recognition", &name, "{}"));
    }
    requests
}

pub async fn preload(state: &Arc<AppState>) -> anyhow::Result<()> {
    for request in preload_requests(&state.settings) {
        let entries = parse_entries(&request)
            .map_err(|error| anyhow::anyhow!("Invalid preload model: {error}"))?;
        for entry in entries {
            tracing::info!(target: "MachineLearning", "Preloading: {} '{}'", entry.kind.class_name(), entry.name);
            let model = state.cache.get(&entry, None);
            state
                .blocking(move || model.build())
                .await
                .map_err(|error| anyhow::anyhow!("{error:?}"))?
                .map_err(|error| anyhow::anyhow!("{error}"))?;
        }
    }
    Ok(())
}

async fn idle_shutdown_task(state: Arc<AppState>) {
    let Some(ttl) = state.ttl() else {
        return;
    };
    let Some(poll) = u64::try_from(state.settings.model_ttl_poll_s)
        .ok()
        .filter(|&poll| poll > 0)
    else {
        return;
    };
    let ttl = Duration::from_secs(ttl);
    loop {
        if state.idle_for().is_some_and(|idle| idle > ttl) {
            recycle(&state).await;
        }
        tokio::time::sleep(Duration::from_secs(poll)).await;
    }
}

async fn recycle(state: &Arc<AppState>) {
    tracing::info!(target: "MachineLearning", "Unloading models due to inactivity.");
    *state
        .last_called
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = None;
    state.cache.clear();
    if let Err(error) = preload(state).await {
        tracing::error!(target: "MachineLearning", "Failed to preload models: {error}");
    }
}

fn stdin_closed() -> tokio::sync::oneshot::Receiver<()> {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    std::thread::spawn(move || {
        let mut buffer = [0_u8; 64];
        let mut stdin = std::io::stdin();
        while matches!(std::io::Read::read(&mut stdin, &mut buffer), Ok(read) if read > 0) {}
        let _ = sender.send(());
    });
    receiver
}

async fn shutdown_signal(exit_on_stdin_close: bool) {
    let parent = async {
        if exit_on_stdin_close {
            let _ = stdin_closed().await;
            tracing::info!(target: "MachineLearning", "Parent process exited; shutting down.");
        } else {
            std::future::pending::<()>().await;
        }
    };
    let interrupt = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = interrupt => {}
        () = terminate => {}
        () = parent => {}
    }
}

pub fn bind_address(host: &str, port: u16) -> String {
    let host = host.trim();
    if host.contains(':') && !host.starts_with('[') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ServeOptions {
    pub exit_on_stdin_close: bool,
}

pub async fn serve(settings: Settings, options: ServeOptions) -> anyhow::Result<()> {
    let state = AppState::new(settings);
    let settings = Arc::clone(&state.settings);
    match state.ttl() {
        Some(ttl) => {
            tracing::info!(target: "MachineLearning", "Created in-memory cache with unloading after {ttl}s of inactivity.")
        }
        None => {
            tracing::info!(target: "MachineLearning", "Created in-memory cache with unloading disabled.")
        }
    }
    if settings.request_threads > 0 {
        tracing::info!(target: "MachineLearning", "Initialized request thread pool with {} threads.", settings.request_threads);
    }
    crate::session::environment().map_err(|error| anyhow::anyhow!("{error}"))?;
    preload(&state).await?;
    let address = bind_address(&settings.host, settings.port);
    let listener = tokio::net::TcpListener::bind(&address)
        .await
        .map_err(|error| anyhow::anyhow!("Failed to bind {address}: {error}"))?;
    tracing::info!(target: "MachineLearning", "Immich ML listening on {address}");
    tokio::spawn(idle_shutdown_task(Arc::clone(&state)));
    axum::serve(listener, app(Arc::clone(&state)))
        .with_graceful_shutdown(shutdown_signal(options.exit_on_stdin_close))
        .await?;
    state.cache.clear();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schemas::{ModelKind, Options};

    fn preloaded(vars: &[(&str, &str)]) -> Vec<(ModelKind, String, Options)> {
        let settings = Settings::from_vars(vars.iter().copied()).expect("settings");
        preload_requests(&settings)
            .iter()
            .flat_map(|request| parse_entries(request).expect("entries"))
            .map(|entry| (entry.kind, entry.name, entry.options))
            .collect()
    }

    #[test]
    fn preloads_clip_models() {
        let entries = preloaded(&[
            (
                "MACHINE_LEARNING_PRELOAD__CLIP__TEXTUAL",
                "ViT-B-32__openai",
            ),
            ("MACHINE_LEARNING_PRELOAD__CLIP__VISUAL", "ViT-B-32__openai"),
        ]);
        assert_eq!(
            entries,
            [
                (
                    ModelKind::OpenClipTextual,
                    "ViT-B-32__openai".to_owned(),
                    Options::Textual { language: None }
                ),
                (
                    ModelKind::OpenClipVisual,
                    "ViT-B-32__openai".to_owned(),
                    Options::Visual
                ),
            ]
        );
    }

    #[test]
    fn preloads_mclip_and_lists() {
        let entries = preloaded(&[(
            "MACHINE_LEARNING_PRELOAD__CLIP__TEXTUAL",
            "XLM-Roberta-Large-Vit-B-32, ViT-B-32__openai",
        )]);
        let kinds: Vec<ModelKind> = entries.iter().map(|entry| entry.0).collect();
        assert_eq!(kinds, [ModelKind::MClipTextual, ModelKind::OpenClipTextual]);
    }

    #[test]
    fn preloads_facial_recognition_models() {
        let entries = preloaded(&[
            (
                "MACHINE_LEARNING_PRELOAD__FACIAL_RECOGNITION__DETECTION",
                "buffalo_s",
            ),
            (
                "MACHINE_LEARNING_PRELOAD__FACIAL_RECOGNITION__RECOGNITION",
                "buffalo_s",
            ),
        ]);
        assert_eq!(
            entries,
            [
                (
                    ModelKind::FaceDetector,
                    "buffalo_s".to_owned(),
                    Options::FaceDetection { min_score: 0.7 }
                ),
                (
                    ModelKind::FaceRecognizer,
                    "buffalo_s".to_owned(),
                    Options::FaceRecognition
                ),
            ]
        );
    }

    #[test]
    fn preloads_ocr_models_at_the_configured_resolution() {
        let entries = preloaded(&[
            (
                "MACHINE_LEARNING_PRELOAD__OCR__DETECTION",
                "PP-OCRv5_mobile",
            ),
            (
                "MACHINE_LEARNING_PRELOAD__OCR__RECOGNITION",
                "PP-OCRv5_mobile",
            ),
            ("MACHINE_LEARNING_PRELOAD__OCR__MAX_RESOLUTION", "1440"),
        ]);
        assert_eq!(
            entries,
            [
                (
                    ModelKind::TextDetector,
                    "PP-OCRv5_mobile".to_owned(),
                    Options::TextDetection {
                        max_resolution: 1440,
                        min_score: 0.5
                    }
                ),
                (
                    ModelKind::TextRecognizer,
                    "PP-OCRv5_mobile".to_owned(),
                    Options::TextRecognition { min_score: 0.9 }
                ),
            ]
        );
    }

    #[test]
    fn preloads_nothing_by_default() {
        assert!(preloaded(&[]).is_empty());
    }

    #[test]
    fn brackets_ipv6_hosts() {
        assert_eq!(bind_address("[::]", 3003), "[::]:3003");
        assert_eq!(bind_address("::", 3003), "[::]:3003");
        assert_eq!(bind_address("0.0.0.0", 3003), "0.0.0.0:3003");
    }
}
