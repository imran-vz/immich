pub mod multipart;
pub mod receive;

use std::collections::HashMap;
use std::time::SystemTime;

use axum::body::Body;
use http::header::{CONTENT_LENGTH, CONTENT_TYPE, TRANSFER_ENCODING};
use http::{HeaderMap, StatusCode};
use immich_core::mime_types;
use immich_core::{ApiError, ApiResult};
use immich_db::repos::album as album_repo;
use immich_db::repos::asset as asset_repo;
use immich_db::repos::asset_upload as repo;
use immich_openapi::js::string_to_number;
use immich_openapi::{
    AssetBulkUploadCheckDto, AssetMediaCreateDto, AssetRejectReason, AssetUploadAction,
    AssetVisibility, Permission,
};
use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};
use uuid::Uuid;

use self::multipart::{latin1, media_type_is_multipart};
use self::receive::{Received, StoredFile, check_request, receive, remove_quietly};
use crate::access::{require_access, require_live_photo_access, require_quota};
use crate::album::{AlbumUpdateEvent, on_album_update};
use crate::auth::{Auth, AuthSharedLink};
use crate::ctx::Ctx;
use crate::jobs::{self, DeleteFilesJob, EntityJob, JobItem, JobSource};
use crate::search::from_checksum;
use crate::storage::StorageCore;

const LOG_TARGET: &str = "AssetMediaService";
const CHECKSUM_HEADER: &str = "x-immich-checksum";
const CHECKSUM_ALGORITHM_SHA1: &str = "sha1";
const ASSET_FILE_SIDECAR: &str = "sidecar";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UploadResult {
    Created(Uuid),
    Duplicate(Uuid),
}

impl UploadResult {
    pub fn id(self) -> Uuid {
        match self {
            UploadResult::Created(id) | UploadResult::Duplicate(id) => id,
        }
    }

    pub fn is_duplicate(self) -> bool {
        matches!(self, UploadResult::Duplicate(_))
    }
}

impl Serialize for UploadResult {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(2))?;
        match self {
            UploadResult::Created(id) => {
                map.serialize_entry("id", id)?;
                map.serialize_entry("status", "created")?;
            }
            UploadResult::Duplicate(id) => {
                map.serialize_entry("status", "duplicate")?;
                map.serialize_entry("id", id)?;
            }
        }
        map.end()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BulkUploadCheckResult {
    pub id: String,
    pub action: AssetUploadAction,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<AssetRejectReason>,
    #[serde(rename = "assetId", skip_serializing_if = "Option::is_none")]
    pub asset_id: Option<Uuid>,
    #[serde(rename = "isTrashed", skip_serializing_if = "Option::is_none")]
    pub is_trashed: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BulkUploadCheckResponse {
    pub results: Vec<BulkUploadCheckResult>,
}

pub struct UploadRequest {
    pub checksum: Option<String>,
    pub content_type: Option<Vec<u8>>,
    pub has_body: bool,
    pub body: Option<serde_json::Value>,
    pub stream: Body,
}

fn header_text(headers: &HeaderMap, name: impl http::header::AsHeaderName) -> Option<String> {
    headers.get(name).map(|value| latin1(value.as_bytes()))
}

impl UploadRequest {
    pub fn new(headers: &HeaderMap, body: Option<serde_json::Value>, stream: Body) -> Self {
        let checksums: Vec<String> = headers
            .get_all(CHECKSUM_HEADER)
            .iter()
            .map(|value| latin1(value.as_bytes()))
            .collect();
        let has_body = headers.contains_key(TRANSFER_ENCODING)
            || header_text(headers, CONTENT_LENGTH)
                .is_some_and(|value| !string_to_number(&value).is_nan());
        Self {
            checksum: (!checksums.is_empty()).then(|| checksums.join(", ")),
            content_type: headers
                .get(CONTENT_TYPE)
                .map(|value| value.as_bytes().to_vec()),
            has_body,
            body,
            stream,
        }
    }

    fn is_multipart(&self) -> bool {
        self.has_body
            && self
                .content_type
                .as_deref()
                .is_some_and(|value| media_type_is_multipart(&latin1(value)))
    }
}

pub async fn get_upload_asset_id_by_checksum(
    ctx: &Ctx,
    auth: &Auth,
    checksum: Option<&str>,
) -> ApiResult<Option<UploadResult>> {
    let Some(checksum) = checksum.filter(|checksum| !checksum.is_empty()) else {
        return Ok(None);
    };
    require_access(ctx, auth, Permission::AssetUpload, &[auth.user.id]).await?;
    let id =
        repo::get_upload_asset_id_by_checksum(&ctx.db.api, auth.user.id, &from_checksum(checksum))
            .await?;
    Ok(id.map(UploadResult::Duplicate))
}

pub async fn upload_asset(
    ctx: &Ctx,
    auth: &Auth,
    request: UploadRequest,
) -> ApiResult<UploadResult> {
    let ctx = ctx.clone();
    let auth = auth.clone();
    let correlation = crate::resource::current_correlation_id();
    let task = tokio::spawn(crate::resource::with_correlation_id(
        correlation,
        async move { handle_upload(&ctx, &auth, request).await },
    ));
    task.await.map_err(ApiError::internal)?
}

async fn discard(received: &Received) {
    for path in received.paths() {
        remove_quietly(&path).await;
    }
}

async fn handle_upload(ctx: &Ctx, auth: &Auth, request: UploadRequest) -> ApiResult<UploadResult> {
    if let Some(duplicate) =
        get_upload_asset_id_by_checksum(ctx, auth, request.checksum.as_deref()).await?
    {
        return Ok(duplicate);
    }

    let multipart = request.is_multipart();
    let received = match (multipart, request.content_type.as_deref()) {
        (true, Some(content_type)) => {
            let boundary = check_request(content_type)?;
            receive(ctx, auth, &boundary, request.stream.into_data_stream()).await?
        }
        _ => Received::default(),
    };

    let parsed = if multipart {
        immich_openapi::parse_multipart_asset_media_create_dto(&received.fields)
    } else {
        immich_openapi::zod::parse_opt(
            immich_openapi::ASSET_MEDIA_CREATE_DTO,
            request.body.as_ref(),
        )
    };
    let dto = match parsed {
        Ok(dto) => dto,
        Err(issues) => {
            discard(&received).await;
            return Err(ApiError::validation(issues));
        }
    };

    let Received { asset, sidecar, .. } = received;
    let Some(file) = asset else {
        let message = if sidecar.is_some() {
            "Field(s) assetData should not be empty"
        } else {
            "File is required"
        };
        if let Some(sidecar) = &sidecar {
            remove_quietly(&sidecar.path).await;
        }
        return Err(ApiError::bad_request(message));
    };

    upload(ctx, auth, &dto, &file, sidecar.as_ref()).await
}

enum Failure {
    Duplicate,
    Error(ApiError),
}

impl<E: Into<ApiError>> From<E> for Failure {
    fn from(error: E) -> Self {
        Failure::Error(error.into())
    }
}

pub async fn upload(
    ctx: &Ctx,
    auth: &Auth,
    dto: &AssetMediaCreateDto,
    file: &StoredFile,
    sidecar: Option<&StoredFile>,
) -> ApiResult<UploadResult> {
    let mut created = None;
    let error = match create(ctx, auth, dto, file, sidecar, &mut created).await {
        Ok(id) => return Ok(UploadResult::Created(id)),
        Err(error) => error,
    };

    jobs::queue(
        ctx,
        JobItem::FileDelete(DeleteFilesJob {
            files: vec![
                Some(file.path.clone()),
                sidecar.map(|sidecar| sidecar.path.clone()),
            ],
            force: None,
        }),
    )
    .await?;

    match error {
        Failure::Duplicate => {
            let Some(duplicate_id) =
                repo::get_upload_asset_id_by_checksum(&ctx.db.api, auth.user.id, &file.checksum)
                    .await?
            else {
                tracing::error!(target: LOG_TARGET, "Error locating duplicate for checksum constraint");
                return Err(ApiError::status(StatusCode::INTERNAL_SERVER_ERROR));
            };
            if let Some(shared_link) = &auth.shared_link {
                add_to_shared_link(ctx, shared_link, duplicate_id).await?;
            }
            tracing::debug!(target: LOG_TARGET, "Duplicate asset upload rejected: existing asset {duplicate_id}");
            Ok(UploadResult::Duplicate(duplicate_id))
        }
        Failure::Error(error) => {
            if let Some(id) = created {
                asset_repo::remove(&ctx.db.api, id).await?;
            }
            tracing::error!(target: LOG_TARGET, "Error uploading file {error}");
            Err(error)
        }
    }
}

fn file_time(date: &immich_openapi::JsDate) -> SystemTime {
    SystemTime::from(date.0)
}

async fn create(
    ctx: &Ctx,
    auth: &Auth,
    dto: &AssetMediaCreateDto,
    file: &StoredFile,
    sidecar: Option<&StoredFile>,
    created: &mut Option<Uuid>,
) -> Result<Uuid, Failure> {
    require_access(ctx, auth, Permission::AssetUpload, &[auth.user.id]).await?;
    require_quota(auth, i64::try_from(file.size).unwrap_or(i64::MAX))?;

    if let Some(video_id) = dto.live_photo_video_id {
        require_live_photo_access(ctx, auth, video_id).await?;
        crate::asset::on_before_link(ctx, auth.user.id, video_id).await?;
    }

    let asset_type = mime_types::asset_type(&file.path);
    let visibility = dto.visibility.unwrap_or(AssetVisibility::Timeline);
    let original_file_name = dto
        .filename
        .as_deref()
        .filter(|name| !name.is_empty())
        .unwrap_or(&file.original_name);
    let insert = repo::AssetCreate {
        owner_id: auth.user.id,
        checksum: &file.checksum,
        checksum_algorithm: CHECKSUM_ALGORITHM_SHA1,
        original_path: &file.path,
        file_created_at: dto.file_created_at.0,
        file_modified_at: dto.file_modified_at.0,
        local_date_time: dto.file_created_at.0,
        asset_type: asset_type.as_str(),
        is_favorite: dto.is_favorite,
        duration: dto.duration.filter(|duration| *duration != 0),
        visibility: visibility.as_str(),
        live_photo_video_id: dto.live_photo_video_id,
        original_file_name,
    };
    let id = match repo::create(&ctx.db.api, &insert).await {
        Ok(id) => id,
        Err(error) if repo::is_asset_checksum_constraint(&error) => {
            return Err(Failure::Duplicate);
        }
        Err(error) => return Err(error.into()),
    };
    *created = Some(id);

    if let Some(metadata) = dto.metadata.as_ref().filter(|items| !items.is_empty()) {
        let items = metadata
            .iter()
            .map(|item| serde_json::to_value(&item.value).map(|value| (item.key.clone(), value)))
            .collect::<Result<Vec<_>, _>>()
            .map_err(ApiError::internal)?;
        asset_repo::upsert_metadata(&ctx.db.api, id, &items).await?;
    }

    let storage = StorageCore::from_ctx(ctx);
    let modified = file_time(&dto.file_modified_at);
    if let Some(sidecar) = sidecar {
        asset_repo::upsert_file(&ctx.db.api, id, ASSET_FILE_SIDECAR, &sidecar.path, false).await?;
        storage
            .utimes(&sidecar.path, SystemTime::now(), modified)
            .await?;
    }
    storage
        .utimes(&file.path, SystemTime::now(), modified)
        .await?;
    repo::upsert_exif_file_size(
        &ctx.db.api,
        id,
        i64::try_from(file.size).unwrap_or(i64::MAX),
    )
    .await?;

    jobs::queue(
        ctx,
        JobItem::AssetExtractMetadata(EntityJob {
            source: Some(JobSource::Upload),
            ..EntityJob::new(id)
        }),
    )
    .await?;

    if let Some(shared_link) = &auth.shared_link {
        add_to_shared_link(ctx, shared_link, id).await?;
    }

    on_asset_create(ctx, auth.user.id, file.size).await?;
    ctx.events.emit(immich_core::events::Event::asset_create(id, auth.user.id)).await.map_err(immich_core::ApiError::internal)?;

    Ok(id)
}

async fn on_asset_create(ctx: &Ctx, owner_id: Uuid, size: u64) -> ApiResult<()> {
    repo::update_usage(
        &ctx.db.api,
        owner_id,
        i64::try_from(size).unwrap_or(i64::MAX),
    )
    .await?;
    Ok(())
}

pub async fn add_to_shared_link(
    ctx: &Ctx,
    shared_link: &AuthSharedLink,
    asset_id: Uuid,
) -> ApiResult<()> {
    let Some(album_id) = shared_link.album_id else {
        repo::add_shared_link_assets(&ctx.db.api, shared_link.id, &[asset_id]).await?;
        return Ok(());
    };
    let Some(album) = album_repo::get_by_id(&ctx.db.api, album_id, None).await? else {
        return Ok(());
    };
    album_repo::add_asset_ids(&ctx.db.api, album.id, &[asset_id]).await?;
    let user_ids = album.user_ids();
    on_album_update(
        ctx,
        &AlbumUpdateEvent {
            id: album.id,
            user_ids: user_ids.clone(),
            recipient_ids: user_ids,
        },
    )
    .await
}

pub async fn bulk_upload_check(
    ctx: &Ctx,
    auth: &Auth,
    dto: &AssetBulkUploadCheckDto,
) -> ApiResult<BulkUploadCheckResponse> {
    let checksums: Vec<Vec<u8>> = dto
        .assets
        .iter()
        .map(|asset| from_checksum(&asset.checksum))
        .collect();
    if checksums.is_empty() {
        return Err(ApiError::internal(anyhow::anyhow!(
            "syntax error at or near \")\""
        )));
    }
    let rows = repo::get_by_checksums(&ctx.db.api, auth.user.id, &checksums).await?;
    let mut by_checksum: HashMap<Vec<u8>, (Uuid, bool)> = HashMap::new();
    for row in rows {
        by_checksum.insert(row.checksum, (row.id, row.deleted_at.is_some()));
    }
    let results = dto
        .assets
        .iter()
        .zip(&checksums)
        .map(|(asset, checksum)| match by_checksum.get(checksum) {
            Some((asset_id, is_trashed)) => BulkUploadCheckResult {
                id: asset.id.clone(),
                action: AssetUploadAction::Reject,
                reason: Some(AssetRejectReason::Duplicate),
                asset_id: Some(*asset_id),
                is_trashed: Some(*is_trashed),
            },
            None => BulkUploadCheckResult {
                id: asset.id.clone(),
                action: AssetUploadAction::Accept,
                reason: None,
                asset_id: None,
                is_trashed: None,
            },
        })
        .collect();
    Ok(BulkUploadCheckResponse { results })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn response_key_order_matches_node() {
        let id = Uuid::nil();
        assert_eq!(
            serde_json::to_string(&UploadResult::Created(id)).ok(),
            Some(format!(r#"{{"id":"{id}","status":"created"}}"#))
        );
        assert_eq!(
            serde_json::to_string(&UploadResult::Duplicate(id)).ok(),
            Some(format!(r#"{{"status":"duplicate","id":"{id}"}}"#))
        );
    }

    #[test]
    fn detects_request_bodies() {
        let mut headers = HeaderMap::new();
        headers.insert(
            CONTENT_TYPE,
            http::HeaderValue::from_static("multipart/form-data; boundary=x"),
        );
        assert!(!UploadRequest::new(&headers, None, Body::empty()).is_multipart());
        headers.insert(CONTENT_LENGTH, http::HeaderValue::from_static("10"));
        headers.append(CHECKSUM_HEADER, http::HeaderValue::from_static("a"));
        headers.append(CHECKSUM_HEADER, http::HeaderValue::from_static("b"));
        let request = UploadRequest::new(&headers, None, Body::empty());
        assert!(request.is_multipart());
        assert_eq!(request.checksum.as_deref(), Some("a, b"));
    }
}
