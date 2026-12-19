use std::collections::HashMap;
use std::path::Path;
use std::sync::{Mutex, OnceLock, PoisonError};

use ort::environment::Environment;
use ort::ep;
use ort::session::Session;
use ort::session::builder::AutoDevicePolicy;
use ort::value::{DynValue, Tensor, TensorElementType, ValueType};

use crate::config::Settings;

#[derive(Debug, thiserror::Error)]
pub enum SessionError {
    #[error("{0}")]
    Ort(String),
    #[error("{0}")]
    Unreadable(String),
    #[error("Unexpected model output: {0}")]
    Output(String),
}

impl From<ort::Error> for SessionError {
    fn from(error: ort::Error) -> Self {
        Self::Ort(error.to_string())
    }
}

impl From<ort::Error<ort::session::builder::SessionBuilder>> for SessionError {
    fn from(error: ort::Error<ort::session::builder::SessionBuilder>) -> Self {
        Self::Ort(error.to_string())
    }
}

static ENVIRONMENT: OnceLock<Result<Environment, String>> = OnceLock::new();
static COMMIT: Mutex<()> = Mutex::new(());

#[cfg(target_os = "macos")]
fn build_environment() -> Result<Environment, String> {
    ort::init()
        .with_name("immich-ml")
        .with_telemetry(false)
        .build()
        .map_err(|error| error.to_string())
}

#[cfg(not(target_os = "macos"))]
fn build_environment() -> Result<Environment, String> {
    let path = std::env::var("ORT_DYLIB_PATH")
        .ok()
        .filter(|path| !path.is_empty())
        .unwrap_or_else(|| "libonnxruntime.so".to_owned());
    ort::init_from(&path)
        .map_err(|error| format!("Failed to load ONNX Runtime from {path}: {error}"))?
        .with_name("immich-ml")
        .with_telemetry(false)
        .build()
        .map_err(|error| error.to_string())
}

pub fn environment() -> Result<&'static Environment, SessionError> {
    ENVIRONMENT
        .get_or_init(build_environment)
        .as_ref()
        .map_err(|error| SessionError::Ort(error.clone()))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub name: String,
    pub element: Option<TensorElementType>,
    pub shape: Vec<i64>,
    pub symbols: Vec<String>,
}

impl Node {
    fn from_outlet(name: &str, dtype: &ValueType) -> Self {
        match dtype {
            ValueType::Tensor {
                ty,
                shape,
                dimension_symbols,
            } => Self {
                name: name.to_owned(),
                element: Some(*ty),
                shape: shape.iter().copied().collect(),
                symbols: dimension_symbols.iter().cloned().collect(),
            },
            _ => Self {
                name: name.to_owned(),
                element: None,
                shape: Vec::new(),
                symbols: Vec::new(),
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum OutputData {
    F32(Vec<f32>),
    I32(Vec<i32>),
    I64(Vec<i64>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Output {
    pub name: String,
    pub shape: Vec<usize>,
    pub data: OutputData,
}

impl Output {
    pub fn floats(&self) -> Result<&[f32], SessionError> {
        match &self.data {
            OutputData::F32(values) => Ok(values),
            _ => Err(SessionError::Output(format!("{} is not float", self.name))),
        }
    }

    pub fn integers(&self) -> Vec<i64> {
        match &self.data {
            OutputData::F32(values) => values.iter().map(|value| *value as i64).collect(),
            OutputData::I32(values) => values.iter().map(|value| i64::from(*value)).collect(),
            OutputData::I64(values) => values.clone(),
        }
    }
}

pub enum Input {
    U8(Vec<usize>, Vec<u8>),
    F32(Vec<usize>, Vec<f32>),
    I32(Vec<usize>, Vec<i32>),
    I64(Vec<usize>, Vec<i64>),
}

impl Input {
    fn value(self) -> Result<DynValue, SessionError> {
        let shape = |dims: Vec<usize>| dims.into_iter().map(|dim| dim as i64).collect::<Vec<i64>>();
        Ok(match self {
            Self::U8(dims, data) => Tensor::from_array((shape(dims), data))?.into_dyn(),
            Self::F32(dims, data) => Tensor::from_array((shape(dims), data))?.into_dyn(),
            Self::I32(dims, data) => Tensor::from_array((shape(dims), data))?.into_dyn(),
            Self::I64(dims, data) => Tensor::from_array((shape(dims), data))?.into_dyn(),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Shape {
    pub batch: usize,
    pub height: Option<usize>,
    pub width: Option<usize>,
}

impl Shape {
    pub fn batch(batch: usize) -> Self {
        Self {
            batch,
            height: None,
            width: None,
        }
    }

    pub fn pins(&self) -> Vec<(&'static str, usize)> {
        let mut pins = vec![("batch", self.batch)];
        if let Some(height) = self.height {
            pins.push(("height", height));
        }
        if let Some(width) = self.width {
            pins.push(("width", width));
        }
        pins
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShapePolicy {
    pub dims: Vec<Shape>,
}

impl Default for ShapePolicy {
    fn default() -> Self {
        Self {
            dims: vec![Shape::batch(1)],
        }
    }
}

impl ShapePolicy {
    pub fn pinned(&self) -> Shape {
        let first = self
            .dims
            .first()
            .copied()
            .unwrap_or_else(|| Shape::batch(1));
        Shape {
            batch: 1,
            height: first
                .height
                .filter(|height| self.dims.iter().all(|shape| shape.height == Some(*height))),
            width: first
                .width
                .filter(|width| self.dims.iter().all(|shape| shape.width == Some(*width))),
        }
    }

    pub fn overrides(&self, shape: &Shape) -> Vec<(String, usize)> {
        let order: Vec<&'static str> = self
            .dims
            .first()
            .map(|first| first.pins().into_iter().map(|(name, _)| name).collect())
            .unwrap_or_else(|| vec!["batch"]);
        let mut named = Vec::new();
        for (dimension, size) in shape.pins() {
            let position = order
                .iter()
                .position(|name| *name == dimension)
                .unwrap_or(0);
            named.push((dimension.to_owned(), size));
            named.push((format!("DynamicDimension.{position}"), size));
            named.push((if position == 0 { "None" } else { "?" }.to_owned(), size));
        }
        named
    }
}

pub fn batches(maximum: usize) -> Vec<usize> {
    if maximum > 1 {
        vec![1, maximum]
    } else {
        vec![1]
    }
}

pub fn runs(total: usize, batches: &[usize]) -> Vec<usize> {
    let mut runs = Vec::new();
    let mut left = total;
    while left > 0 {
        let size = batches
            .iter()
            .copied()
            .filter(|size| *size <= left)
            .max()
            .unwrap_or(1);
        runs.push(size);
        left -= size;
    }
    runs
}

pub fn disabled_optimizers() -> Vec<&'static str> {
    if cfg!(target_arch = "aarch64") {
        vec!["ConvAddActivationFusion"]
    } else {
        Vec::new()
    }
}

pub struct OrtSession {
    session: Mutex<Session>,
    pub inputs: Vec<Node>,
    pub outputs: Vec<Node>,
    metadata: HashMap<String, String>,
}

impl std::fmt::Debug for OrtSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OrtSession")
            .field("inputs", &self.inputs)
            .field("outputs", &self.outputs)
            .finish_non_exhaustive()
    }
}

fn unreadable(message: &str) -> bool {
    let lowered = message.to_ascii_lowercase();
    lowered.contains("protobuf")
        || lowered.contains("no such file")
        || lowered.contains("nosuchfile")
        || lowered.contains("load model")
        || lowered.contains("failed to open")
        || lowered.contains("external data")
}

impl OrtSession {
    pub fn open(
        path: &Path,
        settings: &Settings,
        threads: usize,
        policy: &ShapePolicy,
    ) -> Result<Self, SessionError> {
        let environment = environment()?;
        let inter = if settings.model_inter_op_threads > 0 {
            settings.model_inter_op_threads as usize
        } else {
            1
        };
        let intra = if settings.model_intra_op_threads > 0 {
            settings.model_intra_op_threads as usize
        } else {
            threads
        };
        let mut builder = Session::builder(environment)?
            .with_auto_device(AutoDevicePolicy::PreferCPU)?
            .with_execution_providers([ep::CPU::default()
                .with_arena_allocator(settings.model_arena)
                .build()])?
            .with_flush_to_zero()?
            .with_inter_threads(inter)?
            .with_intra_threads(intra)?
            .with_parallel_execution(inter > 1)?;
        let disabled = disabled_optimizers();
        if !disabled.is_empty() {
            builder = builder.with_disabled_optimizers(disabled.join(";"))?;
        }
        for (dimension, size) in policy.overrides(&policy.pinned()) {
            builder = builder.with_dimension_override(dimension, size as i64)?;
        }
        tracing::debug!(target: "MachineLearning", "Setting inter_op_num_threads to {inter}, intra_op_num_threads to {intra}");
        let commit = COMMIT.lock().unwrap_or_else(PoisonError::into_inner);
        let session = builder.commit_from_file(path).map_err(|error| {
            let message = error.to_string();
            if unreadable(&message) {
                SessionError::Unreadable(message)
            } else {
                SessionError::Ort(message)
            }
        })?;
        drop(commit);
        let inputs = session
            .inputs()
            .iter()
            .map(|outlet| Node::from_outlet(outlet.name(), outlet.dtype()))
            .collect();
        let outputs = session
            .outputs()
            .iter()
            .map(|outlet| Node::from_outlet(outlet.name(), outlet.dtype()))
            .collect();
        let metadata = {
            let meta = session.metadata()?;
            meta.custom_keys()?
                .into_iter()
                .filter_map(|key| meta.custom(&key).map(|value| (key, value)))
                .collect()
        };
        Ok(Self {
            session: Mutex::new(session),
            inputs,
            outputs,
            metadata,
        })
    }

    pub fn metadata(&self, key: &str) -> Option<&str> {
        self.metadata.get(key).map(String::as_str)
    }

    pub fn normalizes_input(&self) -> bool {
        self.inputs
            .first()
            .is_some_and(|node| node.element == Some(TensorElementType::Uint8))
    }

    pub fn input_name(&self) -> &str {
        self.inputs
            .first()
            .map_or("image", |node| node.name.as_str())
    }

    pub fn run(&self, inputs: Vec<(String, Input)>) -> Result<Vec<Output>, SessionError> {
        let mut values: Vec<(String, DynValue)> = Vec::with_capacity(inputs.len());
        for (name, input) in inputs {
            values.push((name, input.value()?));
        }
        let mut session = self.session.lock().unwrap_or_else(PoisonError::into_inner);
        let results = session.run(values)?;
        let mut outputs = Vec::with_capacity(self.outputs.len());
        for node in &self.outputs {
            let Some(value) = results.get(&node.name) else {
                return Err(SessionError::Output(format!("missing {}", node.name)));
            };
            let output = if let Ok((shape, data)) = value.try_extract_tensor::<f32>() {
                Output {
                    name: node.name.clone(),
                    shape: shape.iter().map(|dim| *dim as usize).collect(),
                    data: OutputData::F32(data.to_vec()),
                }
            } else if let Ok((shape, data)) = value.try_extract_tensor::<i32>() {
                Output {
                    name: node.name.clone(),
                    shape: shape.iter().map(|dim| *dim as usize).collect(),
                    data: OutputData::I32(data.to_vec()),
                }
            } else if let Ok((shape, data)) = value.try_extract_tensor::<i64>() {
                Output {
                    name: node.name.clone(),
                    shape: shape.iter().map(|dim| *dim as usize).collect(),
                    data: OutputData::I64(data.to_vec()),
                }
            } else {
                return Err(SessionError::Output(format!(
                    "{} has an unsupported type",
                    node.name
                )));
            };
            outputs.push(output);
        }
        Ok(outputs)
    }

    pub fn warm(&self, policy: &ShapePolicy) -> Result<(), SessionError> {
        let sizes: HashMap<String, usize> =
            policy.overrides(&policy.pinned()).into_iter().collect();
        let mut feed = Vec::new();
        for node in &self.inputs {
            let dims: Vec<usize> = node
                .shape
                .iter()
                .zip(node.symbols.iter().chain(std::iter::repeat(&String::new())))
                .map(|(dim, symbol)| {
                    if *dim >= 0 {
                        *dim as usize
                    } else {
                        sizes.get(symbol).copied().unwrap_or(1)
                    }
                })
                .collect();
            let count = dims.iter().product();
            let input = match node.element {
                Some(TensorElementType::Uint8) => Input::U8(dims, vec![0; count]),
                Some(TensorElementType::Int32) => Input::I32(dims, vec![0; count]),
                Some(TensorElementType::Int64) => Input::I64(dims, vec![0; count]),
                _ => Input::F32(dims, vec![0.0; count]),
            };
            feed.push((node.name.clone(), input));
        }
        self.run(feed).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pins_only_what_cannot_vary() {
        let policy = ShapePolicy {
            dims: vec![
                Shape {
                    batch: 1,
                    height: Some(32),
                    width: Some(64),
                },
                Shape {
                    batch: 4,
                    height: Some(32),
                    width: Some(128),
                },
            ],
        };
        assert_eq!(
            policy.pinned(),
            Shape {
                batch: 1,
                height: Some(32),
                width: None
            }
        );
    }

    #[test]
    fn names_every_alias_of_a_pinned_dimension() {
        let policy = ShapePolicy {
            dims: vec![Shape {
                batch: 1,
                height: Some(640),
                width: Some(640),
            }],
        };
        let overrides = policy.overrides(&policy.pinned());
        assert_eq!(
            overrides,
            vec![
                ("batch".to_owned(), 1),
                ("DynamicDimension.0".to_owned(), 1),
                ("None".to_owned(), 1),
                ("height".to_owned(), 640),
                ("DynamicDimension.1".to_owned(), 640),
                ("?".to_owned(), 640),
                ("width".to_owned(), 640),
                ("DynamicDimension.2".to_owned(), 640),
                ("?".to_owned(), 640),
            ]
        );
    }

    #[test]
    fn batches_follow_the_configured_maximum() {
        assert_eq!(batches(1), vec![1]);
        assert_eq!(batches(4), vec![1, 4]);
        assert_eq!(batches(0), vec![1]);
    }

    #[test]
    fn runs_split_the_rows_the_session_will_take() {
        assert_eq!(runs(5, &[4, 1]), vec![4, 1]);
        assert_eq!(runs(9, &[4, 1]), vec![4, 4, 1]);
        assert_eq!(runs(3, &[4, 1]), vec![1, 1, 1]);
        assert_eq!(runs(0, &[1]), Vec::<usize>::new());
    }
}
