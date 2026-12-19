use serde_json::{Map, Value};

use crate::config::clean_name;
use crate::constants::{ModelIdentity, ModelSource, ModelTask, ModelType, get_model_source};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModelKind {
    OpenClipVisual,
    OpenClipTextual,
    MClipTextual,
    FaceDetector,
    FaceRecognizer,
    TextDetector,
    TextRecognizer,
}

impl ModelKind {
    pub fn class_name(self) -> &'static str {
        match self {
            Self::OpenClipVisual => "OpenClipVisualEncoder",
            Self::OpenClipTextual => "OpenClipTextualEncoder",
            Self::MClipTextual => "MClipTextualEncoder",
            Self::FaceDetector => "FaceDetector",
            Self::FaceRecognizer => "FaceRecognizer",
            Self::TextDetector => "TextDetector",
            Self::TextRecognizer => "TextRecognizer",
        }
    }

    pub fn identity(self) -> ModelIdentity {
        match self {
            Self::OpenClipVisual => (ModelType::Visual, ModelTask::Search),
            Self::OpenClipTextual | Self::MClipTextual => (ModelType::Textual, ModelTask::Search),
            Self::FaceDetector => (ModelType::Detection, ModelTask::FacialRecognition),
            Self::FaceRecognizer => (ModelType::Recognition, ModelTask::FacialRecognition),
            Self::TextDetector => (ModelType::Detection, ModelTask::Ocr),
            Self::TextRecognizer => (ModelType::Recognition, ModelTask::Ocr),
        }
    }

    pub fn depends(self) -> Option<ModelIdentity> {
        match self {
            Self::FaceRecognizer => Some((ModelType::Detection, ModelTask::FacialRecognition)),
            Self::TextRecognizer => Some((ModelType::Detection, ModelTask::Ocr)),
            _ => None,
        }
    }

    pub fn sources(self) -> &'static [ModelSource] {
        match self {
            Self::OpenClipVisual => &[ModelSource::Openclip, ModelSource::Mclip],
            Self::OpenClipTextual => &[ModelSource::Openclip],
            Self::MClipTextual => &[ModelSource::Mclip],
            Self::FaceDetector | Self::FaceRecognizer => &[ModelSource::Insightface],
            Self::TextDetector | Self::TextRecognizer => &[ModelSource::Paddle],
        }
    }

    pub fn threads(self) -> usize {
        match self {
            Self::OpenClipTextual | Self::MClipTextual => 4,
            _ => 2,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Options {
    Visual,
    Textual { language: Option<String> },
    FaceDetection { min_score: f64 },
    FaceRecognition,
    TextDetection { max_resolution: i64, min_score: f64 },
    TextRecognition { min_score: f64 },
}

impl Options {
    pub fn default_for(kind: ModelKind) -> Self {
        match kind {
            ModelKind::OpenClipVisual => Self::Visual,
            ModelKind::OpenClipTextual | ModelKind::MClipTextual => {
                Self::Textual { language: None }
            }
            ModelKind::FaceDetector => Self::FaceDetection { min_score: 0.7 },
            ModelKind::FaceRecognizer => Self::FaceRecognition,
            ModelKind::TextDetector => Self::TextDetection {
                max_resolution: 736,
                min_score: 0.5,
            },
            ModelKind::TextRecognizer => Self::TextRecognition { min_score: 0.9 },
        }
    }
}

pub fn canvas_size(max_resolution: i64) -> i64 {
    (max_resolution as f64 / 32.0).ceil() as i64 * 32
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ModelKey {
    pub kind: ModelKind,
    pub name: String,
    pub graph: Option<i64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InferenceEntry {
    pub kind: ModelKind,
    pub name: String,
    pub options: Options,
}

impl InferenceEntry {
    pub fn new(kind: ModelKind, name: &str, options: Options) -> Result<Self, String> {
        match get_model_source(name) {
            Some(source) if kind.sources().contains(&source) => Ok(Self {
                kind,
                name: name.to_owned(),
                options,
            }),
            _ => Err(format!(
                "'{name}' is not a model {} runs",
                kind.class_name()
            )),
        }
    }

    pub fn key(&self) -> ModelKey {
        let graph = match self.options {
            Options::TextDetection { max_resolution, .. } => Some(canvas_size(max_resolution)),
            _ => None,
        };
        ModelKey {
            kind: self.kind,
            name: clean_name(&self.name),
            graph,
        }
    }
}

fn textual_kind(name: &str) -> ModelKind {
    if get_model_source(name) == Some(ModelSource::Mclip) {
        ModelKind::MClipTextual
    } else {
        ModelKind::OpenClipTextual
    }
}

type Invalid = String;

fn object<'a>(value: &'a Value, location: &str) -> Result<&'a Map<String, Value>, Invalid> {
    value
        .as_object()
        .ok_or_else(|| format!("{location}: Input should be an object"))
}

fn forbid_extra(map: &Map<String, Value>, allowed: &[&str], location: &str) -> Result<(), Invalid> {
    match map.keys().find(|key| !allowed.contains(&key.as_str())) {
        Some(key) => Err(format!("{location}.{key}: Extra inputs are not permitted")),
        None => Ok(()),
    }
}

fn lax_float(value: &Value, location: &str) -> Result<f64, Invalid> {
    let parsed = match value {
        Value::Number(number) => number.as_f64(),
        Value::Bool(flag) => Some(f64::from(u8::from(*flag))),
        Value::String(text) => {
            let trimmed = text.trim();
            match trimmed.to_ascii_lowercase().as_str() {
                "inf" | "+inf" | "infinity" | "+infinity" => Some(f64::INFINITY),
                "-inf" | "-infinity" => Some(f64::NEG_INFINITY),
                "nan" | "+nan" | "-nan" => Some(f64::NAN),
                _ => trimmed.parse::<f64>().ok(),
            }
        }
        _ => None,
    };
    parsed.ok_or_else(|| format!("{location}: Input should be a valid number"))
}

fn lax_int(value: &Value, location: &str) -> Result<i64, Invalid> {
    let parsed = match value {
        Value::Number(number) => number.as_i64().or_else(|| {
            number
                .as_f64()
                .filter(|f| f.fract() == 0.0 && f.is_finite())
                .map(|f| f as i64)
        }),
        Value::Bool(flag) => Some(i64::from(*flag)),
        Value::String(text) => text.trim().parse::<i64>().ok(),
        _ => None,
    };
    parsed.ok_or_else(|| format!("{location}: Input should be a valid integer"))
}

fn parse_options(
    kind: ModelKind,
    value: Option<&Value>,
    location: &str,
) -> Result<Options, Invalid> {
    let mut options = Options::default_for(kind);
    let Some(value) = value else {
        return Ok(options);
    };
    let map = object(value, location)?;
    match &mut options {
        Options::Visual | Options::FaceRecognition => {}
        Options::Textual { language } => {
            if let Some(value) = map.get("language") {
                *language = match value {
                    Value::Null => None,
                    Value::String(text) => Some(text.clone()),
                    _ => {
                        return Err(format!(
                            "{location}.language: Input should be a valid string"
                        ));
                    }
                };
            }
        }
        Options::FaceDetection { min_score } | Options::TextRecognition { min_score } => {
            if let Some(value) = map.get("minScore") {
                *min_score = lax_float(value, location)?;
            }
        }
        Options::TextDetection {
            max_resolution,
            min_score,
        } => {
            if let Some(value) = map.get("maxResolution") {
                *max_resolution = lax_int(value, location)?;
            }
            if let Some(value) = map.get("minScore") {
                *min_score = lax_float(value, location)?;
            }
        }
    }
    Ok(options)
}

fn parse_slot(
    value: &Value,
    kind: impl Fn(&str) -> ModelKind,
    location: &str,
) -> Result<Option<InferenceEntry>, Invalid> {
    if value.is_null() {
        return Ok(None);
    }
    let map = object(value, location)?;
    forbid_extra(map, &["modelName", "options"], location)?;
    let name = match map.get("modelName") {
        Some(Value::String(name)) => name.clone(),
        Some(_) => {
            return Err(format!(
                "{location}.modelName: Input should be a valid string"
            ));
        }
        None => return Err(format!("{location}.modelName: Field required")),
    };
    let kind = kind(&name);
    let options = parse_options(kind, map.get("options"), &format!("{location}.options"))?;
    InferenceEntry::new(kind, &name, options).map(Some)
}

fn parse_group(
    request: &Map<String, Value>,
    group: &str,
    first: (&str, &dyn Fn(&str) -> ModelKind),
    second: (&str, &dyn Fn(&str) -> ModelKind),
) -> Result<[Option<InferenceEntry>; 2], Invalid> {
    let Some(value) = request.get(group) else {
        return Ok([None, None]);
    };
    let map = object(value, group)?;
    forbid_extra(map, &[first.0, second.0], group)?;
    let slot = |(field, kind): (&str, &dyn Fn(&str) -> ModelKind)| -> Result<Option<InferenceEntry>, Invalid> {
        match map.get(field) {
            Some(value) => parse_slot(value, kind, &format!("{group}.{field}")),
            None => Ok(None),
        }
    };
    Ok([slot(first)?, slot(second)?])
}

pub fn parse_entries(raw: &str) -> Result<Vec<InferenceEntry>, Invalid> {
    let value: Value = serde_json::from_str(raw).map_err(|error| error.to_string())?;
    let request = object(&value, "request")?;
    forbid_extra(request, &["clip", "facial-recognition", "ocr"], "request")?;
    let [visual, textual] = parse_group(
        request,
        "clip",
        ("visual", &|_| ModelKind::OpenClipVisual),
        ("textual", &textual_kind),
    )?;
    let [face_detection, face_recognition] = parse_group(
        request,
        "facial-recognition",
        ("detection", &|_| ModelKind::FaceDetector),
        ("recognition", &|_| ModelKind::FaceRecognizer),
    )?;
    let [text_detection, text_recognition] = parse_group(
        request,
        "ocr",
        ("detection", &|_| ModelKind::TextDetector),
        ("recognition", &|_| ModelKind::TextRecognizer),
    )?;
    Ok([
        visual,
        textual,
        face_detection,
        face_recognition,
        text_detection,
        text_recognition,
    ]
    .into_iter()
    .flatten()
    .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_each_entrys_options_as_its_model_takes_them() {
        let request = r#"{
            "ocr": {
                "detection": {"modelName": "PP-OCRv5_mobile", "options": {"minScore": 0.3, "cache_dir": "/tmp"}},
                "recognition": {"modelName": "PP-OCRv5_mobile"}
            },
            "clip": {"textual": {"modelName": "ViT-B-32__openai", "options": {"language": "de"}}},
            "facial-recognition": {"recognition": {"modelName": "buffalo_l"}}
        }"#;
        let entries = parse_entries(request).expect("entries");
        let options: Vec<Options> = entries.into_iter().map(|entry| entry.options).collect();
        assert_eq!(
            options,
            vec![
                Options::Textual {
                    language: Some("de".to_owned())
                },
                Options::FaceRecognition,
                Options::TextDetection {
                    max_resolution: 736,
                    min_score: 0.3
                },
                Options::TextRecognition { min_score: 0.9 },
            ]
        );
    }

    #[test]
    fn refuses_what_a_model_cannot_take() {
        for request in [
            r#"{"ocr": {"detection": {"modelName": "PP-OCRv5_mobile", "options": {"minScore": "high"}}}}"#,
            r#"{"clip": {"visual": {"modelName": "buffalo_l"}}}"#,
            r#"{"facial_recognition": {"recognition": {"modelName": "buffalo_l"}}}"#,
            r#"{"clip": {"visaul": {"modelName": "ViT-B-32__openai"}}}"#,
            r#"{"clip": {"visual": {"modelName": "ViT-B-32__openai", "option": {}}}}"#,
            r#"{"clip": {"textual": {"modelName": "test_model_name"}}}"#,
            r#"{"clip": null}"#,
            "[]",
            "xx",
        ] {
            assert!(parse_entries(request).is_err(), "{request}");
        }
        assert_eq!(parse_entries("{}").expect("empty"), vec![]);
    }

    #[test]
    fn picks_mclip_for_mclip_names() {
        let entries = parse_entries(
            r#"{"clip": {"textual": {"modelName": "XLM-Roberta-Large-Vit-B-32", "options": {}}}}"#,
        )
        .expect("entries");
        assert_eq!(entries[0].kind, ModelKind::MClipTextual);
    }

    #[test]
    fn keys_text_detectors_on_their_canvas() {
        let key = |resolution: i64| {
            InferenceEntry::new(
                ModelKind::TextDetector,
                "PP-OCRv5_mobile",
                Options::TextDetection {
                    max_resolution: resolution,
                    min_score: 0.5,
                },
            )
            .expect("entry")
            .key()
        };
        assert_eq!(key(736), key(721));
        assert_ne!(key(736), key(1088));
        let bare = InferenceEntry::new(
            ModelKind::OpenClipTextual,
            "ViT-B-32__openai",
            Options::Visual,
        )
        .expect("entry")
        .key();
        let prefixed = InferenceEntry::new(
            ModelKind::OpenClipTextual,
            "immich-app/ViT-B-32__openai",
            Options::Visual,
        )
        .expect("entry")
        .key();
        assert_eq!(bare, prefixed);
    }

    #[test]
    fn coerces_numbers_like_pydantic() {
        let entries = parse_entries(
            r#"{"ocr": {"detection": {"modelName": "PP-OCRv5_mobile", "options": {"minScore": "0.4", "maxResolution": 1088.0}}}}"#,
        )
        .expect("entries");
        assert_eq!(
            entries[0].options,
            Options::TextDetection {
                max_resolution: 1088,
                min_score: 0.4
            }
        );
    }
}
