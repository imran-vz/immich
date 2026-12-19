use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use crate::clip::{TextualEncoder, VisualEncoder};
use crate::config::{Settings, clean_name};
use crate::download::download_snapshot;
use crate::face::{FaceDetectionOutput, FaceDetector, FaceRecognizer};
use crate::image::{ImageError, RgbImage};
use crate::ocr::{TextDetectionOutput, TextDetector, TextRecognizer};
use crate::schemas::{InferenceEntry, ModelKind, Options};
use crate::session::{OrtSession, SessionError};

#[derive(Debug, Clone, thiserror::Error)]
pub enum ModelError {
    #[error("{detail}")]
    Http { status: u16, detail: String },
    #[error("{0}")]
    Io(String),
    #[error("{0}")]
    Unreadable(String),
    #[error("{0}")]
    Other(String),
}

impl ModelError {
    pub fn http(status: u16, detail: impl Into<String>) -> Self {
        Self::Http {
            status,
            detail: detail.into(),
        }
    }

    fn corrupts_load(&self) -> bool {
        matches!(self, Self::Io(_) | Self::Unreadable(_))
    }

    fn corrupts_run(&self) -> bool {
        matches!(self, Self::Unreadable(_))
    }
}

impl From<SessionError> for ModelError {
    fn from(error: SessionError) -> Self {
        match error {
            SessionError::Unreadable(message) => Self::Unreadable(message),
            other => Self::Other(other.to_string()),
        }
    }
}

impl From<ImageError> for ModelError {
    fn from(error: ImageError) -> Self {
        Self::Other(error.to_string())
    }
}

pub type ModelResult<T> = Result<T, ModelError>;

#[derive(Debug, Clone)]
pub enum Payload {
    Image(Arc<RgbImage>),
    Text(String),
}

#[derive(Debug, Clone)]
pub enum Prediction {
    Json(String),
    Faces(Arc<FaceDetectionOutput>),
    Texts(Arc<TextDetectionOutput>),
}

impl Prediction {
    pub fn to_json(&self) -> String {
        match self {
            Self::Json(json) => json.clone(),
            Self::Faces(faces) => faces.to_json(),
            Self::Texts(texts) => texts.to_json(),
        }
    }
}

#[derive(Debug)]
pub enum Loaded {
    Visual(VisualEncoder),
    Textual(Box<TextualEncoder>),
    FaceDetector(FaceDetector),
    FaceRecognizer(FaceRecognizer),
    TextDetector(TextDetector),
    TextRecognizer(TextRecognizer),
}

impl Loaded {
    fn session(&self) -> &OrtSession {
        match self {
            Self::Visual(model) => model.session(),
            Self::Textual(model) => model.session(),
            Self::FaceDetector(model) => model.session(),
            Self::FaceRecognizer(model) => model.session(),
            Self::TextDetector(model) => model.session(),
            Self::TextRecognizer(model) => model.session(),
        }
    }
}

#[derive(Debug, Default)]
struct State {
    loaded: Option<Arc<Loaded>>,
    load_attempts: u32,
}

#[derive(Debug)]
pub struct Model {
    pub kind: ModelKind,
    pub name: String,
    pub cache_dir: PathBuf,
    max_resolution: i64,
    settings: Arc<Settings>,
    state: Mutex<State>,
    load_lock: Mutex<()>,
}

fn not_a_payload() -> ModelError {
    ModelError::Other("unsupported input for this model".to_owned())
}

impl Model {
    pub fn create(entry: &InferenceEntry, settings: Arc<Settings>) -> Self {
        let name = clean_name(&entry.name);
        let (_, task) = entry.kind.identity();
        let mut cache_dir = settings.cache_folder.join(task.value()).join(&name);
        if !settings.legacy_models() {
            cache_dir = cache_dir.join(&settings.model_revision);
        }
        let max_resolution = match entry.options {
            Options::TextDetection { max_resolution, .. } => max_resolution,
            _ => 736,
        };
        Self {
            kind: entry.kind,
            name,
            cache_dir,
            max_resolution,
            settings,
            state: Mutex::new(State::default()),
            load_lock: Mutex::new(()),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn loaded(&self) -> bool {
        self.lock().loaded.is_some()
    }

    pub fn load_attempts(&self) -> u32 {
        self.lock().load_attempts
    }

    pub fn model_type(&self) -> &'static str {
        self.kind.identity().0.value()
    }

    pub fn model_dir(&self) -> PathBuf {
        self.cache_dir.join(self.model_type())
    }

    pub fn model_path(&self) -> PathBuf {
        self.model_dir().join("model.onnx")
    }

    pub fn cached(&self) -> bool {
        self.model_path().is_file()
    }

    fn download(&self) -> ModelResult<()> {
        if self.cached() {
            return Ok(());
        }
        tracing::info!(
            target: "MachineLearning",
            "Downloading {} model '{}' to {}. This may take a while.",
            self.model_type(),
            self.name,
            self.model_dir().display()
        );
        download_snapshot(&self.settings, &self.name, &self.cache_dir)
            .map_err(|error| ModelError::Io(error.to_string()))?;
        if !self.cached() {
            return Err(ModelError::Io(format!(
                "Model file not found: {}",
                self.model_path().display()
            )));
        }
        Ok(())
    }

    fn open(&self) -> ModelResult<Loaded> {
        let model_dir = self.model_dir();
        let settings = &self.settings;
        let threads = self.kind.threads();
        Ok(match self.kind {
            ModelKind::OpenClipVisual => {
                Loaded::Visual(VisualEncoder::load(&model_dir, settings, threads)?)
            }
            ModelKind::OpenClipTextual | ModelKind::MClipTextual => {
                Loaded::Textual(Box::new(TextualEncoder::load(
                    &self.name,
                    &self.cache_dir,
                    &model_dir,
                    self.kind == ModelKind::MClipTextual,
                    settings,
                    threads,
                )?))
            }
            ModelKind::FaceDetector => {
                Loaded::FaceDetector(FaceDetector::load(&model_dir, settings, threads)?)
            }
            ModelKind::FaceRecognizer => {
                Loaded::FaceRecognizer(FaceRecognizer::load(&model_dir, settings, threads)?)
            }
            ModelKind::TextDetector => Loaded::TextDetector(TextDetector::load(
                &model_dir,
                settings,
                threads,
                self.max_resolution,
            )?),
            ModelKind::TextRecognizer => {
                Loaded::TextRecognizer(TextRecognizer::load(&model_dir, settings, threads)?)
            }
        })
    }

    pub fn load(&self) -> ModelResult<Arc<Loaded>> {
        let _guard = self
            .load_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let attempts = {
            let mut state = self.lock();
            if let Some(loaded) = &state.loaded {
                return Ok(Arc::clone(loaded));
            }
            state.load_attempts += 1;
            state.load_attempts
        };
        self.download()?;
        let verb = if attempts > 1 {
            format!("Attempt #{attempts} to load")
        } else {
            "Loading".to_owned()
        };
        tracing::info!(target: "MachineLearning", "{verb} {} model '{}' to memory", self.model_type(), self.name);
        let loaded = Arc::new(self.open()?);
        self.lock().loaded = Some(Arc::clone(&loaded));
        Ok(loaded)
    }

    pub fn unload(&self) {
        let _guard = self
            .load_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        self.lock().loaded = None;
    }

    pub fn clear_cache(&self) {
        let dir = &self.cache_dir;
        if !dir.exists() {
            tracing::warn!(
                target: "MachineLearning",
                "Attempted to clear cache for model '{}', but cache directory does not exist",
                self.name
            );
            return;
        }
        let removed = if dir.is_dir() {
            tracing::info!(target: "MachineLearning", "Cleared cache directory for model '{}'.", self.name);
            std::fs::remove_dir_all(dir)
        } else {
            tracing::warn!(
                target: "MachineLearning",
                "Encountered file instead of directory at cache path for '{}'. Removing file and replacing with a directory.",
                self.name
            );
            std::fs::remove_file(dir)
        };
        if let Err(error) = removed.and_then(|()| std::fs::create_dir_all(dir)) {
            tracing::warn!(target: "MachineLearning", "Failed to clear cache for model '{}': {error}", self.name);
        }
    }

    fn guarded<T>(&self, run: &dyn Fn() -> ModelResult<T>) -> ModelResult<T> {
        let state = self.lock();
        if state.loaded.is_none() && state.load_attempts > 1 {
            return Err(ModelError::http(
                500,
                format!("Failed to load model '{}'", self.name),
            ));
        }
        drop(state);
        run()
    }

    fn attempt<T>(
        &self,
        run: &dyn Fn() -> ModelResult<T>,
        corrupt: fn(&ModelError) -> bool,
    ) -> ModelResult<T> {
        match self.guarded(run) {
            Err(error) if corrupt(&error) => {
                tracing::warn!(
                    target: "MachineLearning",
                    "Failed to load {} model '{}', clearing cache: {error}",
                    self.model_type(),
                    self.name
                );
                self.unload();
                self.clear_cache();
                self.guarded(run)
            }
            other => other,
        }
    }

    pub fn ensure_loaded(&self) -> ModelResult<Arc<Loaded>> {
        if let Some(loaded) = self.lock().loaded.clone() {
            return Ok(loaded);
        }
        self.attempt(&|| self.load(), ModelError::corrupts_load)
    }

    pub fn build(&self) -> ModelResult<()> {
        let loaded = self.ensure_loaded()?;
        let policy = match self.kind {
            ModelKind::FaceDetector => FaceDetector::policy(),
            ModelKind::FaceRecognizer => FaceRecognizer::policy(&self.settings),
            ModelKind::TextDetector => TextDetector::policy(self.max_resolution),
            ModelKind::TextRecognizer => TextRecognizer::policy(&self.settings),
            _ => crate::session::ShapePolicy::default(),
        };
        loaded.session().warm(&policy).map_err(ModelError::from)
    }

    pub fn predict(
        &self,
        payload: &Payload,
        dependency: Option<&Prediction>,
        options: &Options,
    ) -> ModelResult<Prediction> {
        self.attempt(
            &|| {
                let loaded = self.load()?;
                run(&loaded, payload, dependency, options)
            },
            ModelError::corrupts_run,
        )
    }
}

fn run(
    loaded: &Loaded,
    payload: &Payload,
    dependency: Option<&Prediction>,
    options: &Options,
) -> ModelResult<Prediction> {
    match (loaded, payload) {
        (Loaded::Visual(model), Payload::Image(image)) => {
            Ok(Prediction::Json(model.predict(image)?))
        }
        (Loaded::Textual(model), Payload::Text(text)) => {
            let language = match options {
                Options::Textual { language } => language.as_deref(),
                _ => None,
            };
            Ok(Prediction::Json(model.predict(text, language)?))
        }
        (Loaded::FaceDetector(model), Payload::Image(image)) => {
            let min_score = match options {
                Options::FaceDetection { min_score } => *min_score,
                _ => 0.7,
            };
            Ok(Prediction::Faces(Arc::new(
                model.predict(image, min_score)?,
            )))
        }
        (Loaded::FaceRecognizer(model), Payload::Image(image)) => match dependency {
            Some(Prediction::Faces(faces)) => Ok(Prediction::Json(model.predict(image, faces)?)),
            _ => Err(not_a_payload()),
        },
        (Loaded::TextDetector(model), Payload::Image(image)) => {
            let (max_resolution, min_score) = match options {
                Options::TextDetection {
                    max_resolution,
                    min_score,
                } => (*max_resolution, *min_score),
                _ => (736, 0.5),
            };
            Ok(Prediction::Texts(Arc::new(model.predict(
                image,
                max_resolution,
                min_score,
            )?)))
        }
        (Loaded::TextRecognizer(model), Payload::Image(image)) => match dependency {
            Some(Prediction::Texts(texts)) => {
                let min_score = match options {
                    Options::TextRecognition { min_score } => *min_score,
                    _ => 0.9,
                };
                Ok(Prediction::Json(model.predict(image, texts, min_score)?))
            }
            _ => Err(not_a_payload()),
        },
        _ => Err(not_a_payload()),
    }
}
