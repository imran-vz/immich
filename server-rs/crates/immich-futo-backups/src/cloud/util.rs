use base64::Engine;
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::Orchestrator;
use crate::backends::{Backend, YuccaBackend};
use crate::consts::REPOSITORY_DEFAULT_CLOUD_UUID;
use crate::error::{FutoError, FutoResult};
use crate::js;

pub fn sha256_hex(text: &str) -> String {
    hex::encode(Sha256::digest(text.as_bytes()))
}

pub fn random_base64url(length: usize) -> String {
    let bytes: Vec<u8> = (0..length).map(|_| rand::random::<u8>()).collect();
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

pub fn prop(body: Option<&Value>, key: &str) -> FutoResult<Option<Value>> {
    match body {
        None => Err(FutoError::type_error(format!(
            "Cannot read properties of undefined (reading '{key}')"
        ))),
        Some(Value::Null) => Err(FutoError::type_error(format!(
            "Cannot read properties of null (reading '{key}')"
        ))),
        Some(Value::Object(map)) => Ok(map.get(key).cloned()),
        Some(_) => Ok(None),
    }
}

pub fn template(value: Option<&Value>) -> String {
    value.map_or_else(|| "undefined".to_owned(), js::to_string)
}

pub fn pg_text(value: Option<&Value>) -> Option<String> {
    match value {
        None | Some(Value::Null) => None,
        Some(Value::String(text)) => Some(text.clone()),
        Some(other) => Some(js::stringify(other)),
    }
}

pub struct CloudBackend {
    pub configuration: Value,
    pub backend: YuccaBackend,
}

impl Orchestrator {
    pub async fn cloud_yucca_backend(&self) -> FutoResult<Option<CloudBackend>> {
        let row = self.backend_repo_get(REPOSITORY_DEFAULT_CLOUD_UUID).await?;
        Ok(row.and_then(|row| match row.backend {
            Some(Backend::Yucca(backend)) => Some(CloudBackend {
                configuration: row.configuration,
                backend,
            }),
            _ => None,
        }))
    }

    pub async fn cloud_signed_in_backend(&self) -> FutoResult<Option<YuccaBackend>> {
        Ok(self
            .cloud_yucca_backend()
            .await?
            .map(|cloud| cloud.backend)
            .filter(|backend| !backend.is_signed_out()))
    }
}

pub fn js_error_name(error: &FutoError) -> String {
    match error {
        FutoError::Upstream(_) => "Error".to_owned(),
        other => other.name(),
    }
}

pub fn js_error_string(error: &FutoError) -> String {
    let name = js_error_name(error);
    let message = error.message();
    if message.is_empty() {
        name
    } else {
        format!("{name}: {message}")
    }
}
