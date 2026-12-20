pub mod dto;
mod pipe;
pub mod sfv;
mod state;

use std::future::Future;
use std::io;
use std::sync::Arc;
use std::time::SystemTime;

use axum::body::Body;
use chrono::{DateTime, Utc};
use http::{HeaderMap, HeaderName, HeaderValue, StatusCode};
use immich_core::{ApiError, ApiResult, mime_types};
use immich_db::repos::access::IdSet;
use immich_db::repos::asset_upload as asset_repo;
use immich_db::repos::resumable_upload::{
    self as repo, CompleteSharedLink, UploadCreate, UploadRow,
};
use immich_openapi::{AssetTypeEnum, StorageFolder};
use serde::Serialize;
use uuid::Uuid;

use self::dto::{StartUploadDto, UploadAssetData};
use self::pipe::{PipeError, PipeOptions};
pub use self::state::{UploadLock, lock};
use self::state::{abort_existing_request, add_request, request_key};
use crate::access::{require_live_photo_access, require_quota, require_upload_access};
use crate::album::{AlbumUpdateEvent, on_album_update};
use crate::asset_media::upload::add_to_shared_link;
use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::jobs::{self, EntityJob, JobItem, JobSource};
use crate::storage::{StorageCore, node_path};
use crate::system_config::{self, SystemConfig};
use crate::websocket::ClientEvent;

const LOG_TARGET: &str = "AssetUploadService";
const INCONSISTENT_LENGTH_TYPE: &str =
    "https://iana.org/assignments/http-problem-types#inconsistent-upload-length";
const MISMATCHING_OFFSET_TYPE: &str =
    "https://iana.org/assignments/http-problem-types#mismatching-upload-offset";
const PROBLEM_JSON: &str = "application/problem+json";
const JSON: &str = "application/json";

pub struct InterimResponse {
    pub location: String,
    pub limits: String,
    pub version: Option<f64>,
}

pub type InterimSender = Arc<dyn Fn(&InterimResponse) + Send + Sync>;

pub struct UploadRequest {
    pub headers: HeaderMap,
    pub body: Body,
    pub interim: Option<InterimSender>,
}

#[derive(Debug)]
pub enum UploadReply {
    Json {
        status: StatusCode,
        content_type: &'static str,
        body: Vec<u8>,
    },
    Empty(StatusCode),
    Destroy,
}

#[derive(Serialize)]
struct MediaResponse {
    id: Uuid,
    status: &'static str,
}

#[derive(Serialize)]
struct InconsistentLength {
    #[serde(rename = "type")]
    kind: &'static str,
    title: &'static str,
}

#[derive(Serialize)]
struct OffsetMismatch {
    #[serde(rename = "type")]
    kind: &'static str,
    title: &'static str,
    #[serde(rename = "expected-offset", serialize_with = "js_number")]
    expected: f64,
    #[serde(rename = "provided-offset", serialize_with = "js_number")]
    provided: f64,
}

fn js_number<S: serde::Serializer>(value: &f64, serializer: S) -> Result<S::Ok, S::Error> {
    immich_openapi::js::serialize_f64(*value, serializer)
}

fn json(
    status: StatusCode,
    content_type: &'static str,
    body: &impl Serialize,
) -> ApiResult<UploadReply> {
    Ok(UploadReply::Json {
        status,
        content_type,
        body: immich_openapi::js::to_json_vec(body).map_err(ApiError::internal)?,
    })
}

fn media(id: Uuid, status: &'static str) -> ApiResult<UploadReply> {
    json(StatusCode::OK, JSON, &MediaResponse { id, status })
}

fn duplicate(id: Uuid) -> ApiResult<UploadReply> {
    media(id, "duplicate")
}

fn inconsistent_length() -> ApiResult<UploadReply> {
    json(
        StatusCode::BAD_REQUEST,
        PROBLEM_JSON,
        &InconsistentLength {
            kind: INCONSISTENT_LENGTH_TYPE,
            title: "inconsistent length values for upload",
        },
    )
}

fn offset_mismatch(
    headers: &mut HeaderMap,
    expected: f64,
    provided: f64,
) -> ApiResult<UploadReply> {
    set(
        headers,
        "upload-offset",
        &immich_openapi::js::number_to_string(expected),
    );
    json(
        StatusCode::CONFLICT,
        PROBLEM_JSON,
        &OffsetMismatch {
            kind: MISMATCHING_OFFSET_TYPE,
            title: "offset from request does not match offset of resource",
            expected,
            provided,
        },
    )
}

fn set(headers: &mut HeaderMap, name: &'static str, value: &str) {
    if let Ok(value) = HeaderValue::from_str(value) {
        headers.insert(HeaderName::from_static(name), value);
    }
}

fn set_complete(headers: &mut HeaderMap, complete: bool) {
    set(
        headers,
        "upload-complete",
        if complete { "?1" } else { "?0" },
    );
}

fn config_number(config: &SystemConfig, key: &str) -> Option<f64> {
    match config.get(key) {
        None | Some(serde_json::Value::Null) => None,
        value => Some(immich_openapi::js::value_to_number(value)),
    }
}

pub fn upload_limits(config: &SystemConfig, created_at: Option<DateTime<Utc>>) -> String {
    let age = created_at.map_or(0.0, |created| {
        ((Utc::now() - created).num_milliseconds() as f64 / 1000.0).floor()
    });
    let max_age = config_number(config, "upload.maxAge").map(|max_age| (max_age - age).max(0.0));
    [
        ("max-size", config_number(config, "upload.maxSize")),
        ("min-size", config_number(config, "upload.minSize")),
        (
            "max-append-size",
            config_number(config, "upload.maxAppendSize"),
        ),
        (
            "min-append-size",
            config_number(config, "upload.minAppendSize"),
        ),
        ("max-age", max_age),
    ]
    .into_iter()
    .filter_map(|(key, value)| {
        value.map(|value| format!("{key}={}", immich_openapi::js::number_to_string(value)))
    })
    .collect::<Vec<_>>()
    .join(", ")
}

async fn detached<Fut>(response: &mut HeaderMap, task: Fut) -> ApiResult<UploadReply>
where
    Fut: Future<Output = (ApiResult<UploadReply>, HeaderMap)> + Send + 'static,
{
    let correlation = crate::resource::current_correlation_id();
    let handle = tokio::spawn(crate::resource::with_correlation_id(correlation, task));
    let (result, headers) = handle.await.map_err(ApiError::internal)?;
    let mut current = None;
    for (name, value) in headers {
        if let Some(name) = name {
            current = Some(name);
        }
        if let Some(name) = &current {
            response.insert(name.clone(), value);
        }
    }
    result
}

fn pipe_failure(error: PipeError) -> ApiResult<UploadReply> {
    match error {
        PipeError::Aborted | PipeError::Destroyed => Ok(UploadReply::Destroy),
        PipeError::Write(error) => Err(ApiError::internal(error)),
    }
}

struct Started {
    id: Uuid,
    path: String,
    created_at: Option<DateTime<Utc>>,
}

pub async fn start_upload(
    ctx: &Ctx,
    auth: &Auth,
    request: UploadRequest,
    response: &mut HeaderMap,
) -> ApiResult<UploadReply> {
    let dto = dto::parse_start(&request.headers)?;
    let ctx = ctx.clone();
    let auth = auth.clone();
    detached(response, async move {
        let mut headers = HeaderMap::new();
        let result = start(
            &ctx,
            &auth,
            dto,
            request.body,
            request.interim,
            &mut headers,
        )
        .await;
        (result, headers)
    })
    .await
}

async fn start(
    ctx: &Ctx,
    auth: &Auth,
    dto: StartUploadDto,
    body: Body,
    interim: Option<InterimSender>,
    headers: &mut HeaderMap,
) -> ApiResult<UploadReply> {
    require_upload_access(Some(auth))?;
    StorageCore::from_ctx(ctx).guard_write()?;
    let config = system_config::get_config(ctx, true).await?;
    set(headers, "upload-limit", &upload_limits(&config, None));
    if dto.is_resumable {
        set_complete(headers, false);
    }
    let min_size = config_number(&config, "upload.minSize").unwrap_or(0.0);
    let max_size = config_number(&config, "upload.maxSize");
    let upload_length = dto.upload_length.unwrap_or(0.0);
    if upload_length == 0.0
        || upload_length.is_nan()
        || (!dto.is_complete && upload_length < min_size)
        || max_size.is_some_and(|max_size| upload_length > max_size)
    {
        return Err(ApiError::bad_request(
            "Upload length must be known and within the upload limits",
        ));
    }

    let inconsistent = if dto.is_complete {
        upload_length != dto.content_length
    } else {
        dto.content_length > upload_length
    };
    if inconsistent {
        return inconsistent_length();
    }

    if auth.shared_link.is_none()
        && let Some(duplicate_id) =
            asset_repo::get_upload_asset_id_by_checksum(&ctx.db.api, auth.user.id, &dto.checksum)
                .await?
    {
        if dto.is_resumable {
            set_complete(headers, true);
        }
        return duplicate(duplicate_id);
    }

    let Started {
        id,
        path,
        created_at,
    } = on_start(ctx, auth, &dto.asset_data, &dto.checksum, upload_length).await?;
    let is_duplicate = created_at.is_some();
    if dto.is_resumable
        && let Some(interim) = interim
    {
        interim(&InterimResponse {
            location: format!("/api/uploads/{id}"),
            limits: upload_limits(&config, created_at),
            version: dto.version,
        });
    }

    let key = request_key(auth.user.id, id);
    if is_duplicate {
        abort_existing_request(&key);
    }
    let request = add_request(key);
    let lock = lock(id).await;
    if is_duplicate {
        let Some(upload) = get_upload(ctx, auth, id).await? else {
            return Err(ApiError::conflict("Upload was cancelled"));
        };
        match upload.size {
            None => return duplicate(id),
            Some(size) if size as f64 != upload_length => {
                on_cancel(ctx, id, &path).await?;
                return inconsistent_length();
            }
            Some(_) => {}
        }
    }

    let file = pipe::open(&path, false, !is_duplicate)
        .await
        .map_err(ApiError::internal)?;
    let mut hasher = dto
        .is_complete
        .then(|| ring::digest::Context::new(&ring::digest::SHA1_FOR_LEGACY_USE_ONLY));
    let piped = pipe::pipe(
        body,
        file,
        PipeOptions {
            abort: Some(request.abort()),
            hasher: hasher.as_mut(),
            sync: dto.is_complete,
        },
    )
    .await;
    if let Err(error) = piped {
        drop(lock);
        return pipe_failure(error);
    }
    if dto.is_resumable {
        set_complete(headers, dto.is_complete);
    }
    if !dto.is_complete {
        set(headers, "location", &format!("/api/uploads/{id}"));
        return Ok(UploadReply::Empty(StatusCode::CREATED));
    }
    let actual = hasher
        .map(|hasher| hasher.finish().as_ref().to_vec())
        .unwrap_or_default();
    let result = on_complete(
        ctx,
        auth,
        id,
        &path,
        &dto.checksum,
        &actual,
        dto.asset_data.file_modified_at,
    )
    .await;
    drop(lock);
    result
}

pub async fn resume_upload(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    request: UploadRequest,
    response: &mut HeaderMap,
) -> ApiResult<UploadReply> {
    let dto = dto::parse_resume(&request.headers)?;
    let ctx = ctx.clone();
    let auth = auth.clone();
    detached(response, async move {
        let mut headers = HeaderMap::new();
        let result = resume(&ctx, &auth, id, dto, request.body, &mut headers).await;
        (result, headers)
    })
    .await
}

async fn resume(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    dto: dto::ResumeUploadDto,
    body: Body,
    headers: &mut HeaderMap,
) -> ApiResult<UploadReply> {
    require_upload_access(Some(auth))?;
    StorageCore::from_ctx(ctx).guard_write()?;
    let key = request_key(auth.user.id, id);
    abort_existing_request(&key);
    let request = add_request(key);
    let lock = lock(id).await;
    let Some(upload) = get_upload(ctx, auth, id).await? else {
        return Err(ApiError::not_found("Asset not found"));
    };
    let Some(size) = upload.size.map(|size| size as f64) else {
        set_complete(headers, true);
        return duplicate(id);
    };

    let expected = current_offset(&upload.path).await?;
    if expected != dto.upload_offset {
        return offset_mismatch(headers, expected, dto.upload_offset);
    }

    let new_offset = dto.upload_offset + dto.content_length;
    if dto.upload_length.is_some_and(|length| length != size)
        || new_offset > size
        || (dto.upload_complete && new_offset != size)
    {
        on_cancel(ctx, id, &upload.path).await?;
        return inconsistent_length();
    }

    let file = pipe::open(&upload.path, true, false)
        .await
        .map_err(ApiError::internal)?;
    let piped = pipe::pipe(
        body,
        file,
        PipeOptions {
            abort: Some(request.abort()),
            hasher: None,
            sync: dto.upload_complete,
        },
    )
    .await;
    if let Err(error) = piped {
        drop(lock);
        return pipe_failure(error);
    }
    set_complete(headers, dto.upload_complete);
    if !dto.upload_complete {
        set(
            headers,
            "upload-offset",
            &immich_openapi::js::number_to_string(new_offset),
        );
        return Ok(UploadReply::Empty(StatusCode::NO_CONTENT));
    }

    let actual = immich_core::crypto::hash_file(upload.path.as_str())
        .await
        .map_err(ApiError::internal)?;
    let result = on_complete(
        ctx,
        auth,
        id,
        &upload.path,
        &upload.checksum,
        &actual,
        upload.file_modified_at,
    )
    .await;
    drop(lock);
    result
}

pub async fn upload_sidecar(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    body: Body,
) -> ApiResult<UploadReply> {
    let ctx = ctx.clone();
    let auth = auth.clone();
    let mut ignored = HeaderMap::new();
    detached(&mut ignored, async move {
        let result = sidecar(&ctx, &auth, id, body).await;
        (result, HeaderMap::new())
    })
    .await
}

async fn sidecar(ctx: &Ctx, auth: &Auth, id: Uuid, body: Body) -> ApiResult<UploadReply> {
    require_upload_access(Some(auth))?;
    StorageCore::from_ctx(ctx).guard_write()?;
    let lock = lock(id).await;
    let Some(upload) = get_upload(ctx, auth, id).await? else {
        return Err(ApiError::not_found("Asset not found"));
    };
    if upload.size.is_none() {
        return Err(ApiError::bad_request("Upload is already complete"));
    }
    let sidecar_path = format!("{}.xmp", upload.path);
    let file = pipe::open(&sidecar_path, false, false)
        .await
        .map_err(ApiError::internal)?;
    let piped = pipe::pipe(
        body,
        file,
        PipeOptions {
            abort: None,
            hasher: None,
            sync: false,
        },
    )
    .await;
    if let Err(error) = piped {
        drop(lock);
        return pipe_failure(error);
    }
    StorageCore::from_ctx(ctx)
        .utimes(
            &sidecar_path,
            SystemTime::now(),
            SystemTime::from(upload.file_modified_at),
        )
        .await?;
    repo::update_sidecar_path(&ctx.db.api, id, &sidecar_path).await?;
    drop(lock);
    Ok(UploadReply::Empty(StatusCode::NO_CONTENT))
}

pub async fn cancel_upload(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<UploadReply> {
    require_upload_access(Some(auth))?;
    abort_existing_request(&request_key(auth.user.id, id));
    let _lock = lock(id).await;
    let Some(upload) = get_upload(ctx, auth, id).await? else {
        return Err(ApiError::not_found("Asset not found"));
    };
    if upload.size.is_none() {
        return Err(ApiError::bad_request("Upload is already complete"));
    }
    on_cancel(ctx, id, &upload.path).await?;
    Ok(UploadReply::Empty(StatusCode::NO_CONTENT))
}

pub async fn get_upload_status(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    headers: &mut HeaderMap,
) -> ApiResult<UploadReply> {
    require_upload_access(Some(auth))?;
    let config = system_config::get_config(ctx, true).await?;
    abort_existing_request(&request_key(auth.user.id, id));
    let _lock = lock(id).await;
    let Some(upload) = get_upload(ctx, auth, id).await? else {
        return Err(ApiError::not_found("Asset not found"));
    };

    let offset = current_offset(&upload.path).await?;
    set_complete(headers, upload.size.is_none());
    set(
        headers,
        "upload-offset",
        &immich_openapi::js::number_to_string(offset),
    );
    set(headers, "cache-control", "no-store");
    let length = upload.size.map_or(offset, |size| size as f64);
    set(
        headers,
        "upload-length",
        &immich_openapi::js::number_to_string(length),
    );
    set(
        headers,
        "upload-limit",
        &upload_limits(&config, Some(upload.created_at)),
    );
    Ok(UploadReply::Empty(StatusCode::NO_CONTENT))
}

pub async fn get_upload_options(ctx: &Ctx, headers: &mut HeaderMap) -> ApiResult<UploadReply> {
    let config = system_config::get_config(ctx, true).await?;
    set(headers, "accept-patch", "application/partial-upload");
    set(headers, "upload-limit", &upload_limits(&config, None));
    Ok(UploadReply::Empty(StatusCode::OK))
}

async fn on_start(
    ctx: &Ctx,
    auth: &Auth,
    asset_data: &UploadAssetData,
    checksum: &[u8],
    upload_length: f64,
) -> ApiResult<Started> {
    let asset_id = Uuid::new_v4();
    let storage = StorageCore::from_ctx(ctx);
    let folder =
        storage.get_nested_folder(StorageFolder::Upload, auth.user.id, &asset_id.to_string());
    let path = node_path::join([
        folder.clone(),
        format!(
            "{asset_id}{}",
            node_path::extname(&asset_data.original_file_name)
        ),
    ]);
    if mime_types::asset_type(&path) == AssetTypeEnum::Other {
        return Err(ApiError::bad_request(format!(
            "{} is an unsupported file type",
            asset_data.original_file_name
        )));
    }

    let shared_link_id = auth.shared_link.as_ref().map(|link| link.id);
    if let Err(error) = require_quota(auth, upload_length as i64) {
        return match repo::get_by_checksum(&ctx.db.api, auth.user.id, checksum, shared_link_id)
            .await?
        {
            Some(existing) => Ok(Started {
                id: existing.id,
                path: existing.path,
                created_at: Some(existing.created_at),
            }),
            None => Err(error),
        };
    }

    if let Some(video_id) = asset_data.live_photo_video_id {
        require_live_photo_access(ctx, auth, video_id).await?;
    }

    let created = repo::create(
        &ctx.db.api,
        &UploadCreate {
            id: asset_id,
            owner_id: auth.user.id,
            shared_link_id,
            checksum,
            path: &path,
            size: upload_length as i64,
            file_created_at: asset_data.file_created_at,
            file_modified_at: asset_data.file_modified_at,
            original_file_name: &asset_data.original_file_name,
            is_favorite: asset_data.is_favorite,
            visibility: asset_data.visibility.as_deref(),
            live_photo_video_id: asset_data.live_photo_video_id,
            i_cloud_id: asset_data.i_cloud_id.as_deref(),
        },
    )
    .await?;
    if created.is_none() {
        return match repo::get_by_checksum(&ctx.db.api, auth.user.id, checksum, shared_link_id)
            .await?
        {
            Some(existing) => Ok(Started {
                id: existing.id,
                path: existing.path,
                created_at: Some(existing.created_at),
            }),
            None => Err(ApiError::conflict(
                "Another upload of this file is in progress",
            )),
        };
    }

    tokio::fs::create_dir_all(&folder).await?;
    Ok(Started {
        id: asset_id,
        path,
        created_at: None,
    })
}

async fn on_complete(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    path: &str,
    checksum: &[u8],
    actual: &[u8],
    file_modified_at: DateTime<Utc>,
) -> ApiResult<UploadReply> {
    if checksum != actual {
        on_cancel(ctx, id, path).await?;
        return Err(ApiError::bad_request(
            "File on server does not match provided checksum",
        ));
    }

    StorageCore::from_ctx(ctx)
        .utimes(path, SystemTime::now(), SystemTime::from(file_modified_at))
        .await?;

    tracing::info!(target: LOG_TARGET, "Completing upload for asset {id}");
    let asset_type = mime_types::asset_type(path);
    let shared_link = auth.shared_link.as_ref().map(|link| CompleteSharedLink {
        id: link.id,
        album_id: link.album_id,
    });
    let completed = repo::complete(&ctx.db.api, id, asset_type.as_str(), shared_link).await?;
    if let Some(duplicate_id) = completed.duplicate_id {
        on_cancel(ctx, id, path).await?;
        if let Some(link) = &auth.shared_link {
            add_to_shared_link(ctx, link, duplicate_id).await?;
        }
        return duplicate(duplicate_id);
    }

    ctx.events
        .emit(immich_core::events::Event::asset_create(id, auth.user.id))
        .await
        .map_err(ApiError::internal)?;
    jobs::queue(
        ctx,
        JobItem::AssetExtractMetadata(EntityJob {
            source: Some(JobSource::Upload),
            ..EntityJob::new(id)
        }),
    )
    .await?;
    if let Some(motion_id) = completed.motion_id {
        ctx.ws.client_send(
            [auth.user.id.to_string()],
            ClientEvent::OnAssetHidden(motion_id),
        );
    }
    if let (Some(album_id), Some(user_ids)) = (
        auth.shared_link.as_ref().and_then(|link| link.album_id),
        completed.album_user_ids,
    ) {
        on_album_update(
            ctx,
            &AlbumUpdateEvent {
                id: album_id,
                user_ids: user_ids.clone(),
                recipient_ids: user_ids,
            },
        )
        .await?;
    }

    media(id, "created")
}

async fn on_cancel(ctx: &Ctx, id: Uuid, path: &str) -> ApiResult<()> {
    tracing::info!(target: LOG_TARGET, "Cancelling upload for asset {id}");
    let sidecar_path = repo::get_sidecar_path(&ctx.db.api, id).await?.flatten();
    let storage = StorageCore::from_ctx(ctx);
    storage.unlink(path).await?;
    if let Some(sidecar_path) = sidecar_path.filter(|path| !path.is_empty()) {
        storage.unlink(&sidecar_path).await?;
    }
    repo::delete(&ctx.db.api, id).await?;
    Ok(())
}

async fn get_upload(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<Option<UploadRow>> {
    let shared_link = auth.shared_link.as_ref();
    let upload = repo::get(
        &ctx.db.api,
        id,
        auth.user.id,
        shared_link.map(|link| link.id),
    )
    .await?;
    let (Some(row), Some(link)) = (&upload, shared_link) else {
        return Ok(upload);
    };
    if row.size.is_some() {
        return Ok(upload);
    }
    let ids: IdSet = [id].into_iter().collect();
    let allowed =
        immich_db::repos::access::asset::check_shared_link_access(&ctx.db.api, link.id, &ids)
            .await?;
    Ok(allowed.contains(&id).then_some(upload).flatten())
}

async fn current_offset(path: &str) -> ApiResult<f64> {
    match tokio::fs::metadata(path).await {
        Ok(metadata) => Ok(metadata.len() as f64),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(0.0),
        Err(error) => Err(ApiError::internal(error)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_problem_bodies_like_node() {
        let body = serde_json::to_string(&OffsetMismatch {
            kind: MISMATCHING_OFFSET_TYPE,
            title: "offset from request does not match offset of resource",
            expected: 100_000.0,
            provided: 10_000.0,
        })
        .ok();
        assert_eq!(
            body.as_deref(),
            Some(
                r#"{"type":"https://iana.org/assignments/http-problem-types#mismatching-upload-offset","title":"offset from request does not match offset of resource","expected-offset":100000,"provided-offset":10000}"#
            )
        );
        let body = serde_json::to_string(&MediaResponse {
            id: Uuid::nil(),
            status: "duplicate",
        })
        .ok();
        assert_eq!(
            body.as_deref(),
            Some(r#"{"id":"00000000-0000-0000-0000-000000000000","status":"duplicate"}"#)
        );
    }
}
