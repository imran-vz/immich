use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use serde_json::Value;
use tokenizers::{PaddingDirection, PaddingParams, PaddingStrategy, Tokenizer, TruncationParams};

use crate::config::Settings;
use crate::constants::flores_code;
use crate::image::{PilFilter, RgbImage, pil_crop, pil_resize};
use crate::json;
use crate::model::{ModelError, ModelResult};
use crate::session::{Input, OrtSession, ShapePolicy};

fn read_json(path: &Path) -> ModelResult<Value> {
    let text = std::fs::read_to_string(path)
        .map_err(|error| ModelError::Io(format!("{}: {error}", path.display())))?;
    serde_json::from_str(&text)
        .map_err(|error| ModelError::Other(format!("{}: {error}", path.display())))
}

pub fn embedding_json(values: &[f32]) -> String {
    json::string(&json::floats(values))
}

#[derive(Debug)]
pub struct VisualEncoder {
    session: OrtSession,
    size: usize,
    filter: PilFilter,
    mean: [f32; 3],
    std: [f32; 3],
    resize_mode: String,
    config_path: PathBuf,
}

fn three(value: Option<&Value>, default: [f32; 3]) -> [f32; 3] {
    let Some(Value::Array(items)) = value else {
        return default;
    };
    let mut out = default;
    for (slot, item) in out.iter_mut().zip(items) {
        if let Some(number) = item.as_f64() {
            *slot = number as f32;
        }
    }
    out
}

impl VisualEncoder {
    pub fn load(model_dir: &Path, settings: &Settings, threads: usize) -> ModelResult<Self> {
        let config_path = model_dir.join("preprocess_cfg.json");
        let config = read_json(&config_path)?;
        let size = match config.get("size") {
            Some(Value::Array(items)) => items.first().and_then(Value::as_u64),
            Some(value) => value.as_u64(),
            None => None,
        }
        .ok_or_else(|| ModelError::Other("preprocess_cfg.json has no size".to_owned()))?
            as usize;
        let interpolation = config
            .get("interpolation")
            .and_then(Value::as_str)
            .unwrap_or("bicubic");
        let filter = PilFilter::from_name(interpolation).ok_or_else(|| {
            ModelError::Other(format!("Unsupported interpolation {interpolation:?}"))
        })?;
        let session = OrtSession::open(
            &model_dir.join("model.onnx"),
            settings,
            threads,
            &ShapePolicy::default(),
        )?;
        Ok(Self {
            session,
            size,
            filter,
            mean: three(config.get("mean"), [0.0; 3]),
            std: three(config.get("std"), [1.0; 3]),
            resize_mode: config
                .get("resize_mode")
                .and_then(Value::as_str)
                .unwrap_or("shortest")
                .to_owned(),
            config_path,
        })
    }

    pub fn session(&self) -> &OrtSession {
        &self.session
    }

    pub fn resize(&self, image: &RgbImage) -> ModelResult<RgbImage> {
        let size = self.size;
        match self.resize_mode.as_str() {
            "squash" => Ok(pil_resize(image, size, size, self.filter)?),
            "shortest" => {
                let (width, height) = (image.width as f64, image.height as f64);
                let (new_width, new_height) = if image.width < image.height {
                    (size, ((height / width) * size as f64) as usize)
                } else {
                    (((width / height) * size as f64) as usize, size)
                };
                let resized = pil_resize(image, new_width, new_height, self.filter)?;
                let left = (resized.width as f64 / 2.0 - size as f64 / 2.0) as i64;
                let upper = (resized.height as f64 / 2.0 - size as f64 / 2.0) as i64;
                Ok(pil_crop(
                    &resized,
                    left,
                    upper,
                    left + size as i64,
                    upper + size as i64,
                ))
            }
            mode => Err(ModelError::Other(format!(
                "Unsupported resize_mode '{mode}' in {}",
                self.config_path.display()
            ))),
        }
    }

    pub fn predict(&self, image: &RgbImage) -> ModelResult<String> {
        let resized = self.resize(image)?;
        let size = self.size;
        let input = if self.session.normalizes_input() {
            Input::U8(vec![1, size, size, 3], resized.data)
        } else {
            let mut planes = vec![0.0_f32; 3 * size * size];
            for (index, pixel) in resized.data.as_chunks::<3>().0.iter().enumerate() {
                for channel in 0..3 {
                    let scaled = f32::from(pixel[channel]) / 255.0;
                    planes[channel * size * size + index] =
                        scaled * (1.0 / self.std[channel]) - self.mean[channel] / self.std[channel];
                }
            }
            Input::F32(vec![1, 3, size, size], planes)
        };
        let outputs = self
            .session
            .run(vec![(self.session.input_name().to_owned(), input)])?;
        let first = outputs
            .first()
            .ok_or_else(|| ModelError::Other("no output".to_owned()))?;
        let width = first.shape.last().copied().unwrap_or(0);
        let values = first.floats()?;
        Ok(embedding_json(&values[..width.min(values.len())]))
    }
}

#[derive(Debug)]
struct TokenTable {
    path: PathBuf,
    offset: u64,
    width: usize,
    element_size: usize,
}

impl TokenTable {
    fn open(model_dir: &Path, name: &str) -> ModelResult<Self> {
        let path = model_dir.join("model.safetensors");
        let mut file = File::open(&path).map_err(|error| ModelError::Io(error.to_string()))?;
        let mut length = [0_u8; 8];
        file.read_exact(&mut length)
            .map_err(|error| ModelError::Io(error.to_string()))?;
        let header_length = u64::from_le_bytes(length);
        let mut header = vec![0_u8; usize::try_from(header_length).unwrap_or(0)];
        file.read_exact(&mut header)
            .map_err(|error| ModelError::Io(error.to_string()))?;
        let header: Value = serde_json::from_slice(&header)
            .map_err(|error| ModelError::Other(error.to_string()))?;
        let entry = header
            .get(name)
            .ok_or_else(|| ModelError::Other(format!("token table {name} not found")))?;
        let start = entry
            .pointer("/data_offsets/0")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        let width = entry
            .pointer("/shape/1")
            .and_then(Value::as_u64)
            .unwrap_or(0) as usize;
        let element_size = match entry.get("dtype").and_then(Value::as_str) {
            Some("F32") => 4,
            Some("F16") => 2,
            other => {
                return Err(ModelError::Other(format!(
                    "unsupported token table dtype {other:?}"
                )));
            }
        };
        Ok(Self {
            path,
            offset: 8 + header_length + start,
            width,
            element_size,
        })
    }

    fn rows(&self, ids: &[i64]) -> ModelResult<Vec<f32>> {
        let mut file = File::open(&self.path).map_err(|error| ModelError::Io(error.to_string()))?;
        let row_bytes = self.width * self.element_size;
        let mut out = Vec::with_capacity(ids.len() * self.width);
        let mut buffer = vec![0_u8; row_bytes];
        for id in ids {
            let position = self.offset + u64::try_from(*id).unwrap_or(0) * row_bytes as u64;
            file.seek(SeekFrom::Start(position))
                .and_then(|_| file.read_exact(&mut buffer))
                .map_err(|error| ModelError::Io(error.to_string()))?;
            if self.element_size == 4 {
                out.extend(
                    buffer
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .map(|bytes| f32::from_le_bytes(*bytes)),
                );
            } else {
                out.extend(
                    buffer
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .map(|bytes| half_to_f32(u16::from_le_bytes(*bytes))),
                );
            }
        }
        Ok(out)
    }
}

fn half_to_f32(bits: u16) -> f32 {
    let sign = u32::from(bits >> 15) << 31;
    let exponent = u32::from((bits >> 10) & 0x1f);
    let mantissa = u32::from(bits & 0x3ff);
    let value = match (exponent, mantissa) {
        (0, 0) => sign,
        (0, _) => {
            let magnitude = mantissa as f32 * 2f32.powi(-24);
            return if sign != 0 { -magnitude } else { magnitude };
        }
        (31, 0) => sign | 0x7f80_0000,
        (31, _) => sign | 0x7fc0_0000,
        _ => sign | ((exponent + 112) << 23) | (mantissa << 13),
    };
    f32::from_bits(value)
}

pub fn clean_text(text: &str, canonicalize: bool) -> String {
    let is_space = |c: char| c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c);
    let joined = text
        .split(is_space)
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if canonicalize {
        joined
            .chars()
            .filter(|c| !c.is_ascii_punctuation())
            .collect::<String>()
            .to_lowercase()
    } else {
        joined
    }
}

#[derive(Debug)]
pub struct TextualEncoder {
    session: OrtSession,
    tokenizer: Tokenizer,
    canonicalize: bool,
    is_nllb: bool,
    mclip: bool,
    table: Option<TokenTable>,
}

impl TextualEncoder {
    pub fn load(
        model_name: &str,
        cache_dir: &Path,
        model_dir: &Path,
        mclip: bool,
        settings: &Settings,
        threads: usize,
    ) -> ModelResult<Self> {
        let session = OrtSession::open(
            &model_dir.join("model.onnx"),
            settings,
            threads,
            &ShapePolicy::default(),
        )?;
        let table = match session.metadata("embedding") {
            Some(name) => Some(TokenTable::open(model_dir, name)?),
            None => None,
        };
        let model_config = read_json(&cache_dir.join("config.json"))?;
        let text_config = model_config.get("text_cfg").cloned().unwrap_or(Value::Null);
        let tokenizer_config = read_json(&model_dir.join("tokenizer_config.json"))?;
        let context_length = text_config
            .get("context_length")
            .and_then(Value::as_u64)
            .unwrap_or(77) as usize;
        let pad_token = tokenizer_config
            .get("pad_token")
            .and_then(Value::as_str)
            .ok_or_else(|| ModelError::Other("tokenizer_config.json has no pad_token".to_owned()))?
            .to_owned();
        let mut tokenizer = Tokenizer::from_file(model_dir.join("tokenizer.json"))
            .map_err(|error| ModelError::Other(error.to_string()))?;
        let pad_id = tokenizer.token_to_id(&pad_token).ok_or_else(|| {
            ModelError::Other(format!(
                "Pad token '{pad_token}' not found in tokenizer vocab"
            ))
        })?;
        tokenizer.with_padding(Some(PaddingParams {
            strategy: PaddingStrategy::Fixed(context_length),
            direction: PaddingDirection::Right,
            pad_to_multiple_of: None,
            pad_id,
            pad_type_id: 0,
            pad_token,
        }));
        tokenizer
            .with_truncation(Some(TruncationParams {
                max_length: context_length,
                ..TruncationParams::default()
            }))
            .map_err(|error| ModelError::Other(error.to_string()))?;
        let canonicalize = text_config
            .pointer("/tokenizer_kwargs/clean")
            .and_then(Value::as_str)
            == Some("canonicalize");
        Ok(Self {
            session,
            tokenizer,
            canonicalize,
            is_nllb: model_name.starts_with("nllb"),
            mclip,
            table,
        })
    }

    pub fn session(&self) -> &OrtSession {
        &self.session
    }

    pub fn prepare_text(&self, text: &str, language: Option<&str>) -> String {
        let text = clean_text(text, self.canonicalize);
        if self.mclip || !self.is_nllb {
            return text;
        }
        let Some(language) = language else {
            return text;
        };
        let code = flores_code(language)
            .or_else(|| flores_code(language.split('-').next().unwrap_or(language)))
            .unwrap_or_else(|| {
                tracing::warn!(target: "MachineLearning", "Language '{language}' not found, defaulting to 'en'");
                "eng_Latn"
            });
        format!("{code}{text}")
    }

    pub fn tokenize(
        &self,
        text: &str,
        language: Option<&str>,
    ) -> ModelResult<(Vec<i64>, Vec<i64>)> {
        let prepared = self.prepare_text(text, language);
        let encoding = self
            .tokenizer
            .encode(prepared, true)
            .map_err(|error| ModelError::Other(error.to_string()))?;
        Ok((
            encoding.get_ids().iter().map(|id| i64::from(*id)).collect(),
            encoding
                .get_attention_mask()
                .iter()
                .map(|mask| i64::from(*mask))
                .collect(),
        ))
    }

    pub fn predict(&self, text: &str, language: Option<&str>) -> ModelResult<String> {
        let (ids, mask) = self.tokenize(text, language)?;
        let length = ids.len();
        let integers = |node_name: &str, values: &[i64]| -> Input {
            let wants_long = self
                .session
                .inputs
                .iter()
                .find(|node| node.name == node_name)
                .is_some_and(|node| node.element == Some(ort::value::TensorElementType::Int64));
            if wants_long {
                Input::I64(vec![1, length], values.to_vec())
            } else {
                Input::I32(
                    vec![1, length],
                    values.iter().map(|value| *value as i32).collect(),
                )
            }
        };
        let mut feed = Vec::new();
        for node in &self.session.inputs {
            let input = match node.name.as_str() {
                "token_embeds" => {
                    let Some(table) = &self.table else {
                        return Err(ModelError::Other(
                            "token_embeds without a token table".to_owned(),
                        ));
                    };
                    let rows = table.rows(&ids)?;
                    Input::F32(vec![1, length, table.width], rows)
                }
                "attention_mask" => integers("attention_mask", &mask),
                name if self.mclip && name == "input_ids" => integers(name, &ids),
                name => integers(name, &ids),
            };
            feed.push((node.name.clone(), input));
        }
        let outputs = self.session.run(feed)?;
        let first = outputs
            .first()
            .ok_or_else(|| ModelError::Other("no output".to_owned()))?;
        let width = first.shape.last().copied().unwrap_or(0);
        let values = first.floats()?;
        Ok(embedding_json(&values[..width.min(values.len())]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_text_like_python() {
        assert_eq!(
            clean_text("  a\tphoto\n of\u{1c}a  dog ", false),
            "a photo of a dog"
        );
        assert_eq!(clean_text("Hello, World!", true), "hello world");
    }

    #[test]
    fn widens_half_precision() {
        assert_eq!(half_to_f32(0x3c00), 1.0);
        assert_eq!(half_to_f32(0xc000), -2.0);
        assert_eq!(half_to_f32(0x0000), 0.0);
        assert!((half_to_f32(0x0001) - 5.960_464_5e-8).abs() < 1e-12);
    }
}
