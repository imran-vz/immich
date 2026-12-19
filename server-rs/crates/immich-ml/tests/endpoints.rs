use std::path::PathBuf;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use immich_ml::config::Settings;
use immich_ml::server::{AppState, app};
use serde_json::{Value, json};
use tower::ServiceExt;

const BOUNDARY: &str = "immich-ml-test-boundary";

enum Part<'a> {
    Text(&'a str, &'a str),
    File(&'a str, &'a [u8]),
}

fn multipart(parts: &[Part<'_>]) -> Vec<u8> {
    let mut body = Vec::new();
    for part in parts {
        body.extend_from_slice(format!("--{BOUNDARY}\r\n").as_bytes());
        match part {
            Part::Text(name, value) => {
                body.extend_from_slice(
                    format!("Content-Disposition: form-data; name=\"{name}\"\r\n\r\n").as_bytes(),
                );
                body.extend_from_slice(value.as_bytes());
            }
            Part::File(name, bytes) => {
                body.extend_from_slice(
                    format!(
                        "Content-Disposition: form-data; name=\"{name}\"; filename=\"blob\"\r\nContent-Type: application/octet-stream\r\n\r\n"
                    )
                    .as_bytes(),
                );
                body.extend_from_slice(bytes);
            }
        }
        body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(format!("--{BOUNDARY}--\r\n").as_bytes());
    body
}

fn settings(cache: Option<PathBuf>) -> Settings {
    let cache = cache.unwrap_or_else(|| std::env::temp_dir().join("immich-ml-endpoint-tests"));
    let cache = cache.to_string_lossy().into_owned();
    Settings::from_vars([
        ("MACHINE_LEARNING_CACHE_FOLDER", cache.as_str()),
        ("HF_ENDPOINT", "http://127.0.0.1:9"),
    ])
    .expect("settings")
}

fn router(cache: Option<PathBuf>) -> axum::Router {
    app(AppState::new(settings(cache)))
}

async fn send(
    router: &axum::Router,
    request: Request<Body>,
) -> (StatusCode, Option<String>, String) {
    let response = router.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes();
    (
        status,
        content_type,
        String::from_utf8_lossy(&bytes).into_owned(),
    )
}

async fn predict(router: &axum::Router, parts: &[Part<'_>]) -> (StatusCode, String) {
    let request = Request::post("/predict")
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={BOUNDARY}"),
        )
        .body(Body::from(multipart(parts)))
        .expect("request");
    let (status, _, body) = send(router, request).await;
    (status, body)
}

fn asset(path: &str) -> Vec<u8> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../e2e/test-assets");
    std::fs::read(root.join(path)).expect("asset")
}

fn responses() -> Value {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../machine-learning/responses.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("responses.json")).expect("json")
}

fn cosine(a: &[f64], b: &[f64]) -> f64 {
    let dot: f64 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let norm = |v: &[f64]| v.iter().map(|x| x * x).sum::<f64>().sqrt();
    dot / (norm(a) * norm(b))
}

fn floats(value: &Value) -> Vec<f64> {
    value
        .as_array()
        .expect("array")
        .iter()
        .map(|item| item.as_f64().expect("number"))
        .collect()
}

fn embedding(value: &Value) -> Vec<f64> {
    floats(&serde_json::from_str(value.as_str().expect("string")).expect("embedding json"))
}

#[tokio::test]
async fn root_endpoint() {
    let (status, content_type, body) = send(
        &router(None),
        Request::get("/").body(Body::empty()).expect("request"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(content_type.as_deref(), Some("application/json"));
    assert_eq!(body, r#"{"message":"Immich ML"}"#);
}

#[tokio::test]
async fn ping_endpoint() {
    let (status, _, body) = send(
        &router(None),
        Request::get("/ping").body(Body::empty()).expect("request"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "pong");
}

#[tokio::test]
async fn unknown_routes_and_methods_answer_like_fastapi() {
    let router = router(None);
    let (status, _, body) = send(
        &router,
        Request::get("/nope").body(Body::empty()).expect("request"),
    )
    .await;
    assert_eq!(
        (status, body.as_str()),
        (StatusCode::NOT_FOUND, r#"{"detail":"Not Found"}"#)
    );
    let (status, _, body) = send(
        &router,
        Request::post("/ping").body(Body::empty()).expect("request"),
    )
    .await;
    assert_eq!(
        (status, body.as_str()),
        (
            StatusCode::METHOD_NOT_ALLOWED,
            r#"{"detail":"Method Not Allowed"}"#
        )
    );
}

#[tokio::test]
async fn predict_requires_entries() {
    let router = router(None);
    let (status, body) = predict(&router, &[Part::Text("text", "hello")]).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        body,
        r#"{"detail":[{"type":"missing","loc":["body","entries"],"msg":"Field required","input":null}]}"#
    );
    let request = Request::post("/predict")
        .body(Body::empty())
        .expect("request");
    let (status, _, plain) = send(&router, request).await;
    assert_eq!((status, plain), (StatusCode::UNPROCESSABLE_ENTITY, body));
}

#[tokio::test]
async fn predict_rejects_invalid_entries() {
    let router = router(None);
    for (entries, detail) in [
        ("{}", "No model task requested."),
        (r#"{"clip":{"visual":null}}"#, "No model task requested."),
        ("{nope", "Invalid request format."),
        ("[]", "Invalid request format."),
        (r#"{"foo":{}}"#, "Invalid request format."),
        (
            r#"{"clip":{"visual":{"modelName":"ViT-B-32__openai","x":1}}}"#,
            "Invalid request format.",
        ),
        (
            r#"{"clip":{"visual":{"modelName":"buffalo_l"}}}"#,
            "Invalid request format.",
        ),
        (
            r#"{"clip":{"visual":{"modelName":"test_model_name"}}}"#,
            "Invalid request format.",
        ),
    ] {
        let (status, body) = predict(
            &router,
            &[Part::Text("entries", entries), Part::Text("text", "x")],
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{entries}");
        assert_eq!(body, json!({ "detail": detail }).to_string(), "{entries}");
    }
}

#[tokio::test]
async fn predict_requires_image_or_text() {
    let entries = json!({"clip": {"visual": {"modelName": "ViT-B-32__openai"}}}).to_string();
    let (status, body) = predict(
        &router(None),
        &[Part::Text("entries", &entries), Part::Text("text", "")],
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        body,
        r#"{"detail":"Either image or text must be provided"}"#
    );
}

#[tokio::test]
async fn predict_refuses_a_model_without_what_it_depends_on() {
    let router = router(None);
    let image = asset("metadata/faces/portrait.jpg");
    let entries =
        json!({"facial-recognition": {"recognition": {"modelName": "buffalo_l"}}}).to_string();
    let (status, body) = predict(
        &router,
        &[Part::Text("entries", &entries), Part::File("image", &image)],
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        body,
        r#"{"detail":"FaceRecognizer depends on output of (<ModelType.DETECTION: 'detection'>, <ModelTask.FACIAL_RECOGNITION: 'facial-recognition'>)"}"#
    );
    let entries = json!({"ocr": {"recognition": {"modelName": "PP-OCRv5_mobile"}}}).to_string();
    let (status, body) = predict(
        &router,
        &[Part::Text("entries", &entries), Part::File("image", &image)],
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body.starts_with(r#"{"detail":"TextRecognizer depends on output of"#));
}

#[tokio::test]
async fn predict_fails_on_an_undecodable_image() {
    let entries = json!({"clip": {"visual": {"modelName": "ViT-B-32__openai"}}}).to_string();
    for bytes in [&b""[..], b"not an image"] {
        let (status, body) = predict(
            &router(None),
            &[Part::Text("entries", &entries), Part::File("image", bytes)],
        )
        .await;
        assert_eq!(
            (status, body.as_str()),
            (StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error")
        );
    }
}

#[tokio::test]
async fn predict_stops_retrying_a_model_that_failed_to_load_twice() {
    let cache = std::env::temp_dir().join(format!("immich-ml-missing-{}", std::process::id()));
    let router = router(Some(cache.clone()));
    let entries = json!({"clip": {"textual": {"modelName": "ViT-B-32__openai"}}}).to_string();
    let (status, body) = predict(
        &router,
        &[Part::Text("entries", &entries), Part::Text("text", "x")],
    )
    .await;
    assert_eq!(
        (status, body.as_str()),
        (StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error")
    );
    let (status, body) = predict(
        &router,
        &[Part::Text("entries", &entries), Part::Text("text", "x")],
    )
    .await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        body,
        r#"{"detail":"Failed to load model 'ViT-B-32__openai'"}"#
    );
    let _ = std::fs::remove_dir_all(cache);
}

fn model_cache() -> Option<PathBuf> {
    std::env::var("MACHINE_LEARNING_CACHE_FOLDER")
        .ok()
        .map(PathBuf::from)
}

#[tokio::test]
#[ignore = "loads models from MACHINE_LEARNING_CACHE_FOLDER"]
async fn clip_image_endpoint() {
    let router = router(model_cache());
    let entries = json!({"clip": {"visual": {"modelName": "ViT-B-32__openai"}}}).to_string();
    let image = asset("albums/nature/silver_fir.jpg");
    let (status, body) = predict(
        &router,
        &[Part::Text("entries", &entries), Part::File("image", &image)],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let actual: Value = serde_json::from_str(&body).expect("json");
    let expected = floats(&responses()["clip"]["image"]);
    assert!(cosine(&embedding(&actual["clip"]), &expected) >= 0.999);
}

#[tokio::test]
#[ignore = "loads models from MACHINE_LEARNING_CACHE_FOLDER"]
async fn clip_text_endpoint() {
    let router = router(model_cache());
    let entries = json!({"clip": {"textual": {"modelName": "ViT-B-32__openai"}}}).to_string();
    let (status, body) = predict(
        &router,
        &[
            Part::Text("entries", &entries),
            Part::Text("text", "a photo of a forest"),
        ],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let actual: Value = serde_json::from_str(&body).expect("json");
    let expected = floats(&responses()["clip"]["text"]);
    assert!(cosine(&embedding(&actual["clip"]), &expected) >= 0.999);
}

#[tokio::test]
#[ignore = "loads models from MACHINE_LEARNING_CACHE_FOLDER"]
async fn face_endpoint() {
    let router = router(model_cache());
    let entries = json!({
        "facial-recognition": {
            "detection": {"modelName": "buffalo_l", "options": {"minScore": 0.7}},
            "recognition": {"modelName": "buffalo_l"}
        }
    })
    .to_string();
    let image = asset("metadata/faces/portrait.jpg");
    let (status, body) = predict(
        &router,
        &[Part::Text("entries", &entries), Part::File("image", &image)],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let actual: Value = serde_json::from_str(&body).expect("json");
    let expected = &responses()["facial-recognition"];
    assert_eq!(actual["imageWidth"], expected["imageWidth"]);
    assert_eq!(actual["imageHeight"], expected["imageHeight"]);
    let faces = actual["facial-recognition"].as_array().expect("faces");
    let expected_faces = expected["faces"].as_array().expect("faces");
    assert_eq!(faces.len(), expected_faces.len());
    for (face, wanted) in faces.iter().zip(expected_faces) {
        for corner in ["x1", "y1", "x2", "y2"] {
            let difference = face["boundingBox"][corner].as_f64().expect("corner")
                - wanted["boundingBox"][corner].as_f64().expect("corner");
            assert!(difference.abs() <= 1.0, "{corner}");
        }
        let score =
            face["score"].as_f64().expect("score") - wanted["score"].as_f64().expect("score");
        assert!(score.abs() <= 0.01);
        assert!(
            cosine(
                &embedding(&face["embedding"]),
                &floats(&wanted["embedding"])
            ) >= 0.999
        );
    }
}

#[tokio::test]
#[ignore = "loads models from MACHINE_LEARNING_CACHE_FOLDER"]
async fn ocr_endpoint() {
    let router = router(model_cache());
    let entries = json!({
        "ocr": {
            "detection": {"modelName": "PP-OCRv5_mobile", "options": {"maxResolution": 736, "minScore": 0.5}},
            "recognition": {"modelName": "PP-OCRv5_mobile", "options": {"minScore": 0.9}}
        }
    })
    .to_string();
    let image = asset("albums/text/craft-beer.jpg");
    let (status, body) = predict(
        &router,
        &[Part::Text("entries", &entries), Part::File("image", &image)],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let actual: Value = serde_json::from_str(&body).expect("json");
    let actual = &actual["ocr"];
    let expected = &responses()["ocr"];
    let texts: Vec<&str> = actual["text"]
        .as_array()
        .expect("text")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let wanted: Vec<&str> = expected["text"]
        .as_array()
        .expect("text")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let shared: Vec<(usize, usize)> = wanted
        .iter()
        .enumerate()
        .filter_map(|(line, text)| {
            texts
                .iter()
                .position(|found| found == text)
                .map(|found| (found, line))
        })
        .collect();
    assert!(shared.len() as f64 >= 0.9 * wanted.len() as f64);
    assert!(shared.len() as f64 >= 0.9 * texts.len() as f64);
    let boxes = floats(&actual["box"]);
    let expected_boxes = floats(&expected["box"]);
    for (found, line) in shared {
        for offset in 0..8 {
            assert!((boxes[8 * found + offset] - expected_boxes[8 * line + offset]).abs() <= 0.01);
        }
    }
}

#[tokio::test]
#[ignore = "loads models from MACHINE_LEARNING_CACHE_FOLDER"]
async fn combined_request_answers_each_task_once() {
    let state = AppState::new(settings(model_cache()));
    let router = app(Arc::clone(&state));
    let entries = json!({
        "clip": {"visual": {"modelName": "ViT-B-32__openai"}},
        "facial-recognition": {"detection": {"modelName": "buffalo_l"}, "recognition": {"modelName": "buffalo_l"}},
        "ocr": {"detection": {"modelName": "PP-OCRv5_mobile"}, "recognition": {"modelName": "PP-OCRv5_mobile"}}
    })
    .to_string();
    let image = asset("metadata/faces/portrait.jpg");
    let (status, body) = predict(
        &router,
        &[Part::Text("entries", &entries), Part::File("image", &image)],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let positions: Vec<usize> = [
        "\"clip\":",
        "\"facial-recognition\":",
        "\"ocr\":",
        "\"imageHeight\":",
        "\"imageWidth\":",
    ]
    .iter()
    .map(|key| body.find(key).expect("key"))
    .collect();
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{body}");
    assert_eq!(state.cache.len(), 5);
}
