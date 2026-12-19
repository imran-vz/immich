use std::collections::HashMap;
use std::path::PathBuf;

use serde_json::Value;

#[derive(Debug, thiserror::Error)]
#[error("Invalid setting {name}: {message}")]
pub struct SettingsError {
    pub name: String,
    pub message: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClipPreload {
    pub textual: Option<String>,
    pub visual: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FacePreload {
    pub recognition: Option<String>,
    pub detection: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OcrPreload {
    pub recognition: Option<String>,
    pub detection: Option<String>,
    pub max_resolution: i64,
}

impl Default for OcrPreload {
    fn default() -> Self {
        Self {
            recognition: None,
            detection: None,
            max_resolution: 736,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Preload {
    pub clip: ClipPreload,
    pub facial_recognition: FacePreload,
    pub ocr: OcrPreload,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaxBatchSize {
    pub facial_recognition: usize,
    pub ocr: usize,
}

impl Default for MaxBatchSize {
    fn default() -> Self {
        Self {
            facial_recognition: 4,
            ocr: 6,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub cache_folder: PathBuf,
    pub model_ttl: i64,
    pub model_ttl_poll_s: i64,
    pub workers: i64,
    pub worker_timeout: i64,
    pub http_keepalive_timeout_s: i64,
    pub test_full: bool,
    pub test_provider: Option<String>,
    pub request_threads: i64,
    pub model_inter_op_threads: i64,
    pub model_intra_op_threads: i64,
    pub model_arena: bool,
    pub ann: bool,
    pub rknn: bool,
    pub preload: Option<Preload>,
    pub max_batch_size: MaxBatchSize,
    pub model_organization: String,
    pub model_revision: String,
    pub device_id: String,
    pub host: String,
    pub port: u16,
    pub log_level: String,
    pub no_color: bool,
    pub hf_endpoint: String,
}

impl Settings {
    pub fn legacy_models(&self) -> bool {
        self.model_revision == "main"
    }

    pub fn from_process() -> Result<Self, SettingsError> {
        Self::from_vars(std::env::vars())
    }

    pub fn from_vars<I, K, V>(vars: I) -> Result<Self, SettingsError>
    where
        I: IntoIterator<Item = (K, V)>,
        K: AsRef<str>,
        V: AsRef<str>,
    {
        let vars: HashMap<String, String> = vars
            .into_iter()
            .map(|(key, value)| (key.as_ref().to_ascii_uppercase(), value.as_ref().to_owned()))
            .collect();
        let reader = Reader { vars: &vars };
        let cpus = std::thread::available_parallelism().map_or(4, |count| count.get() as i64);
        let home = vars
            .get("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/root"));
        let worker_timeout = if vars.get("DEVICE").map(String::as_str) == Some("rocm") {
            900
        } else {
            300
        };
        let organization = reader
            .string("MACHINE_LEARNING_MODEL_ORGANIZATION")
            .unwrap_or_else(|| "immich-app".to_owned());
        if organization != "immich-app" && organization != "immich-testing" {
            return Err(SettingsError {
                name: "MACHINE_LEARNING_MODEL_ORGANIZATION".to_owned(),
                message: "Input should be 'immich-app' or 'immich-testing'".to_owned(),
            });
        }
        let port = reader.int("IMMICH_PORT")?.unwrap_or(3003);
        Ok(Self {
            cache_folder: reader
                .string("MACHINE_LEARNING_CACHE_FOLDER")
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join(".cache").join("immich_ml")),
            model_ttl: reader.int("MACHINE_LEARNING_MODEL_TTL")?.unwrap_or(300),
            model_ttl_poll_s: reader
                .int("MACHINE_LEARNING_MODEL_TTL_POLL_S")?
                .unwrap_or(10),
            workers: reader.int("MACHINE_LEARNING_WORKERS")?.unwrap_or(1),
            worker_timeout: reader
                .int("MACHINE_LEARNING_WORKER_TIMEOUT")?
                .unwrap_or(worker_timeout),
            http_keepalive_timeout_s: reader
                .int("MACHINE_LEARNING_HTTP_KEEPALIVE_TIMEOUT_S")?
                .unwrap_or(2),
            test_full: reader.bool("MACHINE_LEARNING_TEST_FULL")?.unwrap_or(false),
            test_provider: reader.string("MACHINE_LEARNING_TEST_PROVIDER"),
            request_threads: reader
                .int("MACHINE_LEARNING_REQUEST_THREADS")?
                .unwrap_or(cpus),
            model_inter_op_threads: reader
                .int("MACHINE_LEARNING_MODEL_INTER_OP_THREADS")?
                .unwrap_or(0),
            model_intra_op_threads: reader
                .int("MACHINE_LEARNING_MODEL_INTRA_OP_THREADS")?
                .unwrap_or(0),
            model_arena: reader.bool("MACHINE_LEARNING_MODEL_ARENA")?.unwrap_or(true),
            ann: reader.bool("MACHINE_LEARNING_ANN")?.unwrap_or(true),
            rknn: reader.bool("MACHINE_LEARNING_RKNN")?.unwrap_or(true),
            preload: reader.preload()?,
            max_batch_size: reader.max_batch_size()?,
            model_organization: organization,
            model_revision: reader
                .string("MACHINE_LEARNING_MODEL_REVISION")
                .unwrap_or_else(|| "v2".to_owned()),
            device_id: reader
                .string("MACHINE_LEARNING_DEVICE_ID")
                .unwrap_or_else(|| "0".to_owned()),
            host: reader
                .string("IMMICH_HOST")
                .unwrap_or_else(|| "[::]".to_owned()),
            port: u16::try_from(port).map_err(|_| SettingsError {
                name: "IMMICH_PORT".to_owned(),
                message: "Input should be a valid port".to_owned(),
            })?,
            log_level: reader
                .string("IMMICH_LOG_LEVEL")
                .unwrap_or_else(|| "info".to_owned()),
            no_color: reader.bool("NO_COLOR")?.unwrap_or(false),
            hf_endpoint: reader
                .string("HF_ENDPOINT")
                .unwrap_or_else(|| "https://huggingface.co".to_owned())
                .trim_end_matches('/')
                .to_owned(),
        })
    }
}

struct Reader<'a> {
    vars: &'a HashMap<String, String>,
}

fn invalid(name: &str, message: &str) -> SettingsError {
    SettingsError {
        name: name.to_owned(),
        message: message.to_owned(),
    }
}

pub fn parse_bool(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "t" | "yes" | "y" | "on" => Some(true),
        "0" | "false" | "f" | "no" | "n" | "off" => Some(false),
        _ => None,
    }
}

fn parse_int(value: &str) -> Option<i64> {
    let trimmed = value.trim();
    if let Ok(parsed) = trimmed.parse::<i64>() {
        return Some(parsed);
    }
    let float = trimmed.parse::<f64>().ok()?;
    (float.fract() == 0.0 && float.is_finite()).then_some(float as i64)
}

fn json_int(value: &Value) -> Option<i64> {
    match value {
        Value::Number(number) => number.as_i64().or_else(|| {
            number
                .as_f64()
                .filter(|f| f.fract() == 0.0)
                .map(|f| f as i64)
        }),
        Value::String(text) => parse_int(text),
        Value::Bool(flag) => Some(i64::from(*flag)),
        _ => None,
    }
}

fn json_string(value: &Value) -> Option<Option<String>> {
    match value {
        Value::Null => Some(None),
        Value::String(text) => Some(Some(text.clone())),
        _ => None,
    }
}

impl Reader<'_> {
    fn string(&self, name: &str) -> Option<String> {
        self.vars.get(name).cloned()
    }

    fn int(&self, name: &str) -> Result<Option<i64>, SettingsError> {
        self.vars
            .get(name)
            .map(|value| {
                parse_int(value).ok_or_else(|| invalid(name, "Input should be a valid integer"))
            })
            .transpose()
    }

    fn bool(&self, name: &str) -> Result<Option<bool>, SettingsError> {
        self.vars
            .get(name)
            .map(|value| {
                parse_bool(value).ok_or_else(|| invalid(name, "Input should be a valid boolean"))
            })
            .transpose()
    }

    fn json(&self, name: &str) -> Result<Option<serde_json::Map<String, Value>>, SettingsError> {
        let Some(raw) = self.vars.get(name) else {
            return Ok(None);
        };
        match serde_json::from_str::<Value>(raw) {
            Ok(Value::Object(map)) => Ok(Some(map)),
            Ok(Value::Null) => Ok(None),
            _ => Err(invalid(name, "Input should be a valid dictionary")),
        }
    }

    fn nested(&self, prefix: &str) -> Vec<(String, String)> {
        let prefix = format!("{prefix}__");
        let mut found: Vec<(String, String)> = self
            .vars
            .iter()
            .filter_map(|(key, value)| {
                key.strip_prefix(&prefix)
                    .map(|rest| (rest.to_ascii_lowercase(), value.clone()))
            })
            .collect();
        found.sort();
        found
    }

    fn preload(&self) -> Result<Option<Preload>, SettingsError> {
        let name = "MACHINE_LEARNING_PRELOAD";
        let base = self.json(name)?;
        let nested = self.nested(name);
        if base.is_none() && nested.is_empty() {
            return Ok(None);
        }
        let mut preload = Preload::default();
        if let Some(map) = base {
            apply_preload_json(&mut preload, &map)
                .ok_or_else(|| invalid(name, "Input should be a valid dictionary"))?;
        }
        for (key, value) in nested {
            let target = match key.as_str() {
                "clip__textual" => &mut preload.clip.textual,
                "clip__visual" => &mut preload.clip.visual,
                "facial_recognition__detection" => &mut preload.facial_recognition.detection,
                "facial_recognition__recognition" => &mut preload.facial_recognition.recognition,
                "ocr__detection" => &mut preload.ocr.detection,
                "ocr__recognition" => &mut preload.ocr.recognition,
                "ocr__max_resolution" => {
                    preload.ocr.max_resolution = parse_int(&value)
                        .ok_or_else(|| invalid(name, "Input should be a valid integer"))?;
                    continue;
                }
                _ => continue,
            };
            *target = Some(value);
        }
        Ok(Some(preload))
    }

    fn max_batch_size(&self) -> Result<MaxBatchSize, SettingsError> {
        let name = "MACHINE_LEARNING_MAX_BATCH_SIZE";
        let mut sizes = MaxBatchSize::default();
        let mut set = |key: &str, value: i64| -> Result<(), SettingsError> {
            let size = usize::try_from(value)
                .map_err(|_| invalid(name, "Input should be a valid integer"))?;
            match key {
                "facial_recognition" => sizes.facial_recognition = size,
                "ocr" => sizes.ocr = size,
                _ => {}
            }
            Ok(())
        };
        if let Some(map) = self.json(name)? {
            for (key, value) in &map {
                let parsed = json_int(value)
                    .ok_or_else(|| invalid(name, "Input should be a valid integer"))?;
                set(key, parsed)?;
            }
        }
        for (key, value) in self.nested(name) {
            let parsed = parse_int(&value)
                .ok_or_else(|| invalid(name, "Input should be a valid integer"))?;
            set(&key, parsed)?;
        }
        Ok(sizes)
    }
}

fn apply_preload_json(preload: &mut Preload, map: &serde_json::Map<String, Value>) -> Option<()> {
    for (key, value) in map {
        let Value::Object(inner) = value else {
            return None;
        };
        for (field, value) in inner {
            match (key.as_str(), field.as_str()) {
                ("clip", "textual") => preload.clip.textual = json_string(value)?,
                ("clip", "visual") => preload.clip.visual = json_string(value)?,
                ("facial_recognition", "detection") => {
                    preload.facial_recognition.detection = json_string(value)?;
                }
                ("facial_recognition", "recognition") => {
                    preload.facial_recognition.recognition = json_string(value)?;
                }
                ("ocr", "detection") => preload.ocr.detection = json_string(value)?,
                ("ocr", "recognition") => preload.ocr.recognition = json_string(value)?,
                ("ocr", "max_resolution") => preload.ocr.max_resolution = json_int(value)?,
                _ => {}
            }
        }
    }
    Some(())
}

pub fn clean_name(model_name: &str) -> String {
    let last = model_name.rsplit('/').next().unwrap_or(model_name);
    last.chars()
        .filter(|&c| c != '.')
        .map(|c| match c {
            ':' | '\\' | '/' => '_',
            other => other,
        })
        .collect()
}

pub fn names(setting: Option<&str>) -> Vec<String> {
    setting.map_or_else(Vec::new, |value| {
        value
            .split(',')
            .map(|name| name.trim().to_owned())
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(vars: &[(&str, &str)]) -> Settings {
        Settings::from_vars(vars.iter().copied()).expect("settings")
    }

    #[test]
    fn defaults_match_python() {
        let value = settings(&[("HOME", "/home/u")]);
        assert_eq!(
            value.cache_folder,
            PathBuf::from("/home/u/.cache/immich_ml")
        );
        assert_eq!(value.model_ttl, 300);
        assert_eq!(value.model_ttl_poll_s, 10);
        assert_eq!(value.worker_timeout, 300);
        assert_eq!(value.model_revision, "v2");
        assert_eq!(value.model_organization, "immich-app");
        assert_eq!(value.max_batch_size, MaxBatchSize::default());
        assert_eq!(value.port, 3003);
        assert_eq!(value.host, "[::]");
        assert!(value.preload.is_none());
        assert!(!value.legacy_models());
    }

    #[test]
    fn sets_rocm_default_worker_timeout() {
        assert_eq!(settings(&[("DEVICE", "rocm")]).worker_timeout, 900);
        assert_eq!(
            settings(&[
                ("DEVICE", "rocm"),
                ("MACHINE_LEARNING_WORKER_TIMEOUT", "120")
            ])
            .worker_timeout,
            120
        );
    }

    #[test]
    fn reads_nested_preload_and_batch_sizes() {
        let value = settings(&[
            (
                "MACHINE_LEARNING_PRELOAD__CLIP__TEXTUAL",
                "ViT-B-32__openai",
            ),
            ("MACHINE_LEARNING_PRELOAD__CLIP__VISUAL", "ViT-B-32__openai"),
            (
                "machine_learning_preload__facial_recognition__detection",
                "buffalo_s",
            ),
            ("MACHINE_LEARNING_PRELOAD__OCR__MAX_RESOLUTION", "1088"),
            ("MACHINE_LEARNING_MAX_BATCH_SIZE__FACIAL_RECOGNITION", "2"),
        ]);
        let preload = value.preload.expect("preload");
        assert_eq!(preload.clip.textual.as_deref(), Some("ViT-B-32__openai"));
        assert_eq!(preload.clip.visual.as_deref(), Some("ViT-B-32__openai"));
        assert_eq!(
            preload.facial_recognition.detection.as_deref(),
            Some("buffalo_s")
        );
        assert_eq!(preload.ocr.max_resolution, 1088);
        assert_eq!(value.max_batch_size.facial_recognition, 2);
        assert_eq!(value.max_batch_size.ocr, 6);
    }

    #[test]
    fn reads_preload_json() {
        let value = settings(&[(
            "MACHINE_LEARNING_PRELOAD",
            r#"{"clip": {"textual": "a"}, "ocr": {"max_resolution": 1440}}"#,
        )]);
        let preload = value.preload.expect("preload");
        assert_eq!(preload.clip.textual.as_deref(), Some("a"));
        assert_eq!(preload.ocr.max_resolution, 1440);
    }

    #[test]
    fn rejects_invalid_values() {
        assert!(Settings::from_vars([("MACHINE_LEARNING_MODEL_TTL", "x")]).is_err());
        assert!(Settings::from_vars([("MACHINE_LEARNING_MODEL_ARENA", "maybe")]).is_err());
        assert!(Settings::from_vars([("MACHINE_LEARNING_MODEL_ORGANIZATION", "other")]).is_err());
    }

    #[test]
    fn cleans_names_like_python() {
        assert_eq!(
            clean_name("immich-app/ViT-B-32__openai"),
            "ViT-B-32__openai"
        );
        assert_eq!(clean_name("a:b\\c.d"), "a_b_cd");
        assert_eq!(names(Some("a, b ,c")), vec!["a", "b", "c"]);
    }
}
