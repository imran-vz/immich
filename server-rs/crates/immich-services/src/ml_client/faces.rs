use serde_json::Value;

use super::{MlClient, MlError};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoundingBox {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DetectedFace {
    pub bounding_box: BoundingBox,
    pub embedding: String,
    pub score: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FaceDetectionResult {
    pub image_width: f64,
    pub image_height: f64,
    pub faces: Vec<DetectedFace>,
}

fn number(value: &Value, key: &'static str) -> Result<f64, MlError> {
    value
        .get(key)
        .and_then(Value::as_f64)
        .ok_or(MlError::InvalidResponse(key))
}

fn embedding(value: &Value) -> Result<String, MlError> {
    match value.get("embedding") {
        Some(Value::String(text)) => Ok(text.clone()),
        Some(other) => Ok(other.to_string()),
        None => Err(MlError::InvalidResponse("embedding")),
    }
}

fn face(value: &Value) -> Result<DetectedFace, MlError> {
    let bounding_box = value
        .get("boundingBox")
        .ok_or(MlError::InvalidResponse("boundingBox"))?;
    Ok(DetectedFace {
        bounding_box: BoundingBox {
            x1: number(bounding_box, "x1")?,
            y1: number(bounding_box, "y1")?,
            x2: number(bounding_box, "x2")?,
            y2: number(bounding_box, "y2")?,
        },
        embedding: embedding(value)?,
        score: number(value, "score")?,
    })
}

pub fn parse_face_detection(response: &Value) -> Result<FaceDetectionResult, MlError> {
    let faces = response
        .get("facial-recognition")
        .and_then(Value::as_array)
        .ok_or(MlError::InvalidResponse("facial-recognition"))?
        .iter()
        .map(face)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(FaceDetectionResult {
        image_width: number(response, "imageWidth")?,
        image_height: number(response, "imageHeight")?,
        faces,
    })
}

impl MlClient {
    pub async fn detect_faces_typed(
        &self,
        image_path: &str,
        model_name: &str,
        min_score: f64,
    ) -> Result<FaceDetectionResult, MlError> {
        let response = self.detect_faces(image_path, model_name, min_score).await?;
        parse_face_detection(&response)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_python_response() {
        let response = json!({
            "facial-recognition": [
                {"boundingBox": {"x1": 10.0, "y1": 20.0, "x2": 110.0, "y2": 140.0}, "embedding": "[0.1,0.2]", "score": 0.91},
            ],
            "imageHeight": 1440,
            "imageWidth": 1080,
        });
        let parsed = parse_face_detection(&response).expect("parse");
        assert_eq!(parsed.image_width, 1080.0);
        assert_eq!(parsed.image_height, 1440.0);
        assert_eq!(parsed.faces.len(), 1);
        assert_eq!(parsed.faces[0].embedding, "[0.1,0.2]");
        assert_eq!(parsed.faces[0].bounding_box.x2, 110.0);
        assert_eq!(parsed.faces[0].score, 0.91);
    }

    #[test]
    fn missing_faces_is_an_error() {
        assert!(parse_face_detection(&json!({"imageHeight": 1, "imageWidth": 1})).is_err());
    }
}
