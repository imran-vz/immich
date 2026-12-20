use bytes::Bytes;
use futures::Stream;
use http::StatusCode;
use immich_core::mime_types;
use immich_core::{ApiError, ApiResult};
use immich_openapi::refine::sanitize_filename;
use serde_json::Value;
use tokio::io::{AsyncWriteExt, BufWriter};
use uuid::Uuid;

use super::multipart::{
    ContentTypeCheck, Multipart, MultipartError, Part, check_content_type, latin1_bytes,
};
use crate::access::require_upload_access;
use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::jobs::{self, DeleteFilesJob, JobItem};
use crate::storage::StorageCore;
use crate::storage::node_path;

pub const ASSET_DATA: &str = "assetData";
pub const SIDECAR_DATA: &str = "sidecarData";
const LOG_TARGET: &str = "AssetMediaService";
const WRITE_BUFFER: usize = 256 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UploadField {
    Asset,
    Sidecar,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredFile {
    pub field: UploadField,
    pub uuid: Uuid,
    pub path: String,
    pub size: u64,
    pub checksum: Vec<u8>,
    pub original_name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Received {
    pub fields: Vec<(String, String)>,
    pub asset: Option<StoredFile>,
    pub sidecar: Option<StoredFile>,
}

impl Received {
    pub fn paths(&self) -> Vec<String> {
        self.asset
            .iter()
            .chain(self.sidecar.iter())
            .map(|file| file.path.clone())
            .collect()
    }
}

pub fn upload_folder(storage: &StorageCore, user_id: Uuid, uuid: Uuid) -> String {
    storage.get_upload_folder(user_id, uuid, false)
}

pub fn decode_form_data_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut rest = name;
    while let Some(index) = rest.find('%') {
        out.push_str(&rest[..index]);
        let code = rest.get(index + 1..index + 3).map(str::to_ascii_uppercase);
        let decoded = match code.as_deref() {
            Some("0A") => Some('\n'),
            Some("0D") => Some('\r'),
            Some("22") => Some('"'),
            _ => None,
        };
        match decoded {
            Some(character) => {
                out.push(character);
                rest = &rest[index + 3..];
            }
            None => {
                out.push('%');
                rest = &rest[index + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

pub fn original_name(filename: &str) -> String {
    String::from_utf8_lossy(&latin1_bytes(filename)).into_owned()
}

fn multipart_error(error: MultipartError) -> ApiError {
    match error {
        MultipartError::MalformedHeader => {
            ApiError::bad_request("Multipart: Malformed part header")
        }
        MultipartError::UnexpectedEnd => ApiError::bad_request("Multipart: Unexpected end of form"),
        MultipartError::Read(message) => ApiError::internal(anyhow::anyhow!(message)),
    }
}

pub fn check_request(content_type: &[u8]) -> ApiResult<String> {
    match check_content_type(content_type) {
        ContentTypeCheck::FormData { boundary } => Ok(boundary),
        ContentTypeCheck::NoBoundary => Err(ApiError::bad_request("Multipart: Boundary not found")),
        ContentTypeCheck::Unsupported => Err(ApiError::http(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "Unsupported content type",
        )),
        ContentTypeCheck::Malformed => Err(ApiError::internal(anyhow::anyhow!(
            "Malformed content type"
        ))),
    }
}

fn body_filename(fields: &[(String, String)]) -> ApiResult<Option<String>> {
    let body = immich_openapi::form::multipart_fields(fields);
    match body.get("filename") {
        None => Ok(None),
        Some(Value::String(text)) if text.is_empty() => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(ApiError::internal(anyhow::anyhow!(
            "The \"path\" argument must be of type string"
        ))),
    }
}

pub fn can_upload_file(
    auth: &Auth,
    field: UploadField,
    fields: &[(String, String)],
    original: &str,
) -> ApiResult<String> {
    require_upload_access(Some(auth))?;
    let filename = body_filename(fields)?.unwrap_or_else(|| original.to_owned());
    let allowed = match field {
        UploadField::Asset => mime_types::is_asset(&filename),
        UploadField::Sidecar => mime_types::is_sidecar(&filename),
    };
    if allowed {
        return Ok(filename);
    }
    tracing::error!(target: LOG_TARGET, "Unsupported file type {filename}");
    Err(ApiError::bad_request(format!(
        "Unsupported file type {filename}"
    )))
}

pub fn upload_filename(field: UploadField, uuid: Uuid, filename: &str) -> String {
    let extension = match field {
        UploadField::Asset => mime_types::get_filename_extension(filename),
        UploadField::Sidecar => ".xmp",
    };
    sanitize_filename(&format!("{uuid}{extension}"))
}

enum Failure {
    Rejected(ApiError),
    Aborted(String),
}

impl From<ApiError> for Failure {
    fn from(error: ApiError) -> Self {
        Failure::Rejected(error)
    }
}

impl From<MultipartError> for Failure {
    fn from(error: MultipartError) -> Self {
        match error {
            MultipartError::Read(message) => Failure::Aborted(message),
            other => Failure::Rejected(multipart_error(other)),
        }
    }
}

impl From<std::io::Error> for Failure {
    fn from(error: std::io::Error) -> Self {
        Failure::Rejected(error.into())
    }
}

struct Receiver<'a, S> {
    ctx: &'a Ctx,
    auth: &'a Auth,
    storage: StorageCore,
    parser: Multipart<S>,
    received: Received,
    started: Vec<String>,
    partial: Option<String>,
}

pub async fn remove_quietly(path: &str) {
    if let Err(error) = tokio::fs::remove_file(path).await
        && error.kind() != std::io::ErrorKind::NotFound
    {
        tracing::warn!(target: LOG_TARGET, "Unable to remove upload {path}: {error}");
    }
}

impl<S, E> Receiver<'_, S>
where
    S: Stream<Item = Result<Bytes, E>> + Unpin,
    E: std::fmt::Display,
{
    async fn run(&mut self) -> Result<(), Failure> {
        let mut asset_left = true;
        let mut sidecar_left = true;
        while let Some(part) = self.parser.next_part().await? {
            match part {
                Part::Field {
                    name,
                    value,
                    truncated,
                } => {
                    let Some(name) = name else {
                        return Err(ApiError::bad_request("Field name missing").into());
                    };
                    let name = decode_form_data_name(&name);
                    if truncated {
                        return Err(ApiError::bad_request(format!(
                            "Field value too long - {name}"
                        ))
                        .into());
                    }
                    self.received.fields.push((name, value));
                }
                Part::File { name, filename } => {
                    let Some(name) = name else {
                        return Err(ApiError::bad_request("Field name missing").into());
                    };
                    let name = decode_form_data_name(&name);
                    let Some(filename) = filename.filter(|filename| !filename.is_empty()) else {
                        continue;
                    };
                    let field = match name.as_str() {
                        ASSET_DATA if asset_left => {
                            asset_left = false;
                            UploadField::Asset
                        }
                        SIDECAR_DATA if sidecar_left => {
                            sidecar_left = false;
                            UploadField::Sidecar
                        }
                        _ => {
                            return Err(ApiError::bad_request(format!(
                                "Unexpected file field - {name}"
                            ))
                            .into());
                        }
                    };
                    let original = original_name(&decode_form_data_name(&filename));
                    let checked =
                        can_upload_file(self.auth, field, &self.received.fields, &original)?;
                    let stored = self.store(field, &checked, original).await?;
                    match field {
                        UploadField::Asset => self.received.asset = Some(stored),
                        UploadField::Sidecar => self.received.sidecar = Some(stored),
                    }
                }
            }
        }
        Ok(())
    }

    async fn store(
        &mut self,
        field: UploadField,
        filename: &str,
        original_name: String,
    ) -> Result<StoredFile, Failure> {
        require_upload_access(Some(self.auth))?;
        self.storage.guard_write()?;
        let uuid = Uuid::new_v4();
        let folder = upload_folder(&self.storage, self.auth.user.id, uuid);
        if !self.storage.exists_sync(&folder) {
            self.storage.mkdir_sync(&folder)?;
        }
        let path = node_path::join([folder, upload_filename(field, uuid, filename)]);
        self.started.push(path.clone());
        self.partial = Some(path.clone());
        let mut hasher = (field == UploadField::Asset)
            .then(|| ring::digest::Context::new(&ring::digest::SHA1_FOR_LEGACY_USE_ONLY));
        let mut writer =
            BufWriter::with_capacity(WRITE_BUFFER, tokio::fs::File::create(&path).await?);
        let mut size = 0u64;
        while let Some(chunk) = self.parser.next_chunk().await? {
            if let Some(hasher) = hasher.as_mut() {
                hasher.update(&chunk);
            }
            size += chunk.len() as u64;
            writer.write_all(&chunk).await?;
        }
        writer.flush().await?;
        drop(writer);
        if size == 0 {
            remove_quietly(&path).await;
            self.partial = None;
            return Err(ApiError::bad_request("File is empty").into());
        }
        self.partial = None;
        Ok(StoredFile {
            field,
            uuid,
            path,
            size,
            checksum: hasher
                .map(|hasher| hasher.finish().as_ref().to_vec())
                .unwrap_or_default(),
            original_name,
        })
    }

    async fn reject(&mut self) {
        for path in self.received.paths() {
            remove_quietly(&path).await;
        }
        if let Some(path) = self.partial.take() {
            remove_quietly(&path).await;
        }
        self.parser.drain().await;
    }

    async fn abort(&mut self, message: &str) {
        tracing::debug!(target: "FileUploadInterceptor", "Upload was cancelled: {message}");
        for path in self.received.paths() {
            remove_quietly(&path).await;
        }
        if let Some(path) = self.partial.take() {
            remove_quietly(&path).await;
        }
        for path in std::mem::take(&mut self.started) {
            let job = JobItem::FileDelete(DeleteFilesJob::new([path]));
            if let Err(error) = jobs::queue(self.ctx, job).await {
                tracing::error!(target: "FileUploadInterceptor", "{error}");
            }
        }
    }
}

pub async fn receive<S, E>(ctx: &Ctx, auth: &Auth, boundary: &str, stream: S) -> ApiResult<Received>
where
    S: Stream<Item = Result<Bytes, E>> + Unpin,
    E: std::fmt::Display,
{
    let mut receiver = Receiver {
        ctx,
        auth,
        storage: StorageCore::from_ctx(ctx),
        parser: Multipart::new(stream, boundary),
        received: Received::default(),
        started: Vec::new(),
        partial: None,
    };
    match receiver.run().await {
        Ok(()) => Ok(receiver.received),
        Err(Failure::Rejected(error)) => {
            receiver.reject().await;
            Err(error)
        }
        Err(Failure::Aborted(message)) => {
            receiver.abort(&message).await;
            Err(ApiError::internal(anyhow::anyhow!(
                "Request aborted: {message}"
            )))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_whatwg_escapes_only() {
        assert_eq!(decode_form_data_name("a%0a%0D%22b%20%"), "a\n\r\"b%20%");
        assert_eq!(
            original_name(&super::super::multipart::latin1("é".as_bytes())),
            "é"
        );
    }

    #[test]
    fn upload_names() {
        let uuid = Uuid::nil();
        assert_eq!(
            upload_filename(UploadField::Asset, uuid, "a.JPG"),
            format!("{uuid}.JPG")
        );
        assert_eq!(
            upload_filename(UploadField::Sidecar, uuid, "a.jpg"),
            format!("{uuid}.xmp")
        );
    }
}
