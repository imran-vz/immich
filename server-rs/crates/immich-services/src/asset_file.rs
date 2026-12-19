use axum::response::Response;
use immich_core::{ApiError, ApiResult, mime_types};
use immich_db::repos::asset_file::{self as repo, AssetFileRow, AssetFileSearch};
use immich_db::repos::fragments::FILE_TYPE_SIDECAR;
use immich_openapi::{
    AssetFileResponseDto, AssetFileType, JsDate, Permission, SearchAssetFilesParams,
};
use uuid::Uuid;

use crate::access::require_access;
use crate::asset_media::serve::get_file_name_without_extension;
use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::file_response::{CacheControl, FileRequest, ImmichFileResponse, send_file};
use crate::jobs::{self, DeleteFilesJob, JobItem};
use crate::resource::{self, ResourceEvent, paths};

pub fn map_asset_file(row: &AssetFileRow) -> AssetFileResponseDto {
    AssetFileResponseDto {
        id: row.id,
        created_at: JsDate::from_utc(row.created_at),
        updated_at: JsDate::from_utc(row.updated_at),
        r#type: row
            .file_type
            .as_str()
            .parse()
            .unwrap_or(AssetFileType::Preview),
        path: row.path.clone(),
        is_edited: row.is_edited,
        is_progressive: row.is_progressive,
        is_transparent: row.is_transparent,
    }
}

async fn find_or_fail(ctx: &Ctx, id: Uuid) -> ApiResult<AssetFileRow> {
    repo::get(&ctx.db.api, id)
        .await?
        .ok_or_else(|| ApiError::bad_request("Asset file not found"))
}

pub async fn search(
    ctx: &Ctx,
    auth: &Auth,
    params: &SearchAssetFilesParams,
) -> ApiResult<Vec<AssetFileResponseDto>> {
    require_access(ctx, auth, Permission::AssetRead, &[params.asset_id]).await?;
    let rows = repo::search(
        &ctx.db.api,
        &AssetFileSearch {
            asset_id: params.asset_id,
            file_type: params.r#type.map(|value| value.as_str().to_owned()),
            is_edited: params.is_edited,
            is_progressive: params.is_progressive,
            is_transparent: params.is_transparent,
        },
    )
    .await?;
    Ok(rows.iter().map(map_asset_file).collect())
}

pub async fn get(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<AssetFileResponseDto> {
    require_access(ctx, auth, Permission::AssetFileRead, &[id]).await?;
    Ok(map_asset_file(&find_or_fail(ctx, id).await?))
}

pub async fn download(
    ctx: &Ctx,
    auth: &Auth,
    request: FileRequest<'_>,
    id: Uuid,
) -> ApiResult<Response> {
    require_access(ctx, auth, Permission::AssetFileDownload, &[id]).await?;
    let file = find_or_fail(ctx, id).await?;
    let file_name = format!(
        "{}{}",
        get_file_name_without_extension(&file.path),
        mime_types::get_filename_extension(&file.path)
    );
    send_file(
        request,
        ImmichFileResponse {
            content_type: mime_types::lookup(&file.path).to_owned(),
            path: file.path,
            cache_control: CacheControl::PrivateWithCache,
            file_name: Some(file_name),
        },
    )
    .await
}

pub async fn delete(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<()> {
    require_access(ctx, auth, Permission::AssetFileDelete, &[id]).await?;
    let file = find_or_fail(ctx, id).await?;
    if file.file_type.as_str() == FILE_TYPE_SIDECAR {
        return Err(ApiError::bad_request("Sidecar files cannot be deleted"));
    }
    repo::delete(&ctx.db.api, id).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user.id],
            changed: Vec::new(),
            deleted: vec![paths::asset_file(id)],
        },
    );
    jobs::queue(ctx, JobItem::FileDelete(DeleteFilesJob::new([file.path]))).await
}
