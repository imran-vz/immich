use serde_json::Value;

use super::{MlClient, MlError};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct OcrResult {
    pub text: Vec<String>,
    pub r#box: Vec<f64>,
    pub box_score: Vec<f64>,
    pub text_score: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OcrOptions<'a> {
    pub model_name: &'a str,
    pub min_detection_score: f64,
    pub min_recognition_score: f64,
    pub max_resolution: i64,
}

fn numbers(value: &Value, key: &'static str) -> Result<Vec<f64>, MlError> {
    value
        .get(key)
        .and_then(Value::as_array)
        .ok_or(MlError::InvalidResponse(key))?
        .iter()
        .map(|item| item.as_f64().ok_or(MlError::InvalidResponse(key)))
        .collect()
}

pub fn parse_ocr(value: &Value) -> Result<OcrResult, MlError> {
    let text = value
        .get("text")
        .and_then(Value::as_array)
        .ok_or(MlError::InvalidResponse("text"))?
        .iter()
        .map(|item| match item {
            Value::String(text) => Ok(text.clone()),
            _ => Err(MlError::InvalidResponse("text")),
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(OcrResult {
        text,
        r#box: numbers(value, "box")?,
        box_score: numbers(value, "boxScore")?,
        text_score: numbers(value, "textScore")?,
    })
}

impl MlClient {
    pub async fn ocr_typed(
        &self,
        image_path: &str,
        options: &OcrOptions<'_>,
    ) -> Result<OcrResult, MlError> {
        let response = self
            .ocr(
                image_path,
                options.model_name,
                options.min_detection_score,
                options.min_recognition_score,
                options.max_resolution,
            )
            .await?;
        parse_ocr(&response)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_python_response() {
        let parsed = parse_ocr(&json!({
            "text": ["Hello", "東京"],
            "box": [0.1, 0.2, 0.3, 0.2, 0.3, 0.4, 0.1, 0.4, 0.5, 0.5, 0.6, 0.5, 0.6, 0.6, 0.5, 0.6],
            "boxScore": [0.99, 0.95],
            "textScore": [0.98, 0.9],
        }))
        .expect("parse");
        assert_eq!(parsed.text, vec!["Hello", "東京"]);
        assert_eq!(parsed.r#box.len(), 16);
        assert_eq!(parsed.box_score, vec![0.99, 0.95]);
        assert_eq!(parsed.text_score, vec![0.98, 0.9]);
    }

    #[test]
    fn rejects_missing_fields() {
        assert!(parse_ocr(&json!({"text": []})).is_err());
        assert!(
            parse_ocr(&json!({"text": [1], "box": [], "boxScore": [], "textScore": []})).is_err()
        );
    }
}
