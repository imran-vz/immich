pub mod jobs;

#[cfg(test)]
mod tests;

use axum::body::Body;
use axum::response::Response;
use bytes::Bytes;
use chrono::{SubsecRound, Utc};
use futures::StreamExt;
use http::header::{CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_TYPE};
use http::{HeaderValue, StatusCode};
use immich_core::error::{ApiError, ApiResult};
use immich_db::repos::asset::{self as asset_repo, AssetUpdate};
use immich_db::repos::integrity::{self as repo, IntegrityReportListRow, IntegrityReportRow};
use immich_db::repos::user as user_repo;
use immich_openapi::js::JsDate;
use immich_openapi::{IntegrityReport, IntegrityReportSummaryResponseDto};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use serde::Serialize;
use uuid::Uuid;

use crate::asset::asset_visibility_dependent_paths;
use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::file_response::{CacheControl, FileRequest, ImmichFileResponse, send_file};
use crate::resource::{self, ResourceEvent, paths};
use crate::storage::node_path;
use crate::websocket::ClientEvent;

pub(crate) const LOG_TARGET: &str = "IntegrityService";
pub(crate) const STATUS_TRASHED: &str = "trashed";
const DEFAULT_PAGE_SIZE: i64 = 100;
const CSV_HEADER: &str = "id,type,assetId,fileAssetId,path\n";
const CSV_CHANNEL_CAPACITY: usize = 16;

const URI_COMPONENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'!')
    .remove(b'~')
    .remove(b'*')
    .remove(b'\'')
    .remove(b'(')
    .remove(b')');

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IntegrityReportItemDto {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub report_type: String,
    pub path: String,
    pub asset_id: Option<Uuid>,
    pub file_asset_id: Option<Uuid>,
    pub created_at: JsDate,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IntegrityReportPageDto {
    pub items: Vec<IntegrityReportItemDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

pub fn map_report_item(row: IntegrityReportRow) -> IntegrityReportItemDto {
    IntegrityReportItemDto {
        id: row.id,
        report_type: row.report_type,
        path: row.path,
        asset_id: row.asset_id,
        file_asset_id: row.file_asset_id,
        created_at: JsDate::from(row.created_at),
    }
}

pub async fn get_integrity_report_summary(
    ctx: &Ctx,
) -> ApiResult<IntegrityReportSummaryResponseDto> {
    let counts = repo::get_integrity_report_summary(&ctx.db.api).await?;
    let count = |report: IntegrityReport| {
        counts
            .iter()
            .find(|(kind, _)| kind == report.as_str())
            .map_or(0, |(_, count)| *count)
    };
    Ok(IntegrityReportSummaryResponseDto {
        untracked_file: count(IntegrityReport::UntrackedFile),
        missing_file: count(IntegrityReport::MissingFile),
        checksum_mismatch: count(IntegrityReport::ChecksumMismatch),
    })
}

pub async fn get_integrity_report(
    ctx: &Ctx,
    report_type: IntegrityReport,
    cursor: Option<&str>,
    limit: Option<i64>,
) -> ApiResult<IntegrityReportPageDto> {
    let limit = limit.unwrap_or(DEFAULT_PAGE_SIZE);
    let mut rows =
        repo::get_integrity_report(&ctx.db.api, report_type.as_str(), cursor, limit).await?;
    let page = usize::try_from(limit).unwrap_or(usize::MAX);
    let next_cursor = rows.get(page).map(|row| row.id.to_string());
    rows.truncate(page);
    Ok(IntegrityReportPageDto {
        items: rows.into_iter().map(map_report_item).collect(),
        next_cursor,
    })
}

fn csv_line(row: &IntegrityReportListRow) -> String {
    let id_or_null = |id: Option<Uuid>| id.map_or_else(|| "null".to_owned(), |id| id.to_string());
    format!(
        "{},{},{},{},\"{}\"\n",
        row.id,
        row.report_type,
        id_or_null(row.asset_id),
        id_or_null(row.file_asset_id),
        row.path.replace('"', "\"\"")
    )
}

pub fn csv_file_name(now_millis: i64, report_type: IntegrityReport) -> String {
    let name = format!("{now_millis}-{}.csv", report_type.as_str());
    format!(
        "attachment; filename=\"{}\"",
        utf8_percent_encode(&name, URI_COMPONENT)
    )
}

pub fn get_integrity_report_csv(ctx: &Ctx, report_type: IntegrityReport) -> ApiResult<Response> {
    let (tx, rx) =
        tokio::sync::mpsc::channel::<Result<Bytes, std::io::Error>>(CSV_CHANNEL_CAPACITY);
    let pool = ctx.db.api.clone();
    tokio::spawn(async move {
        if tx
            .send(Ok(Bytes::from_static(CSV_HEADER.as_bytes())))
            .await
            .is_err()
        {
            return;
        }
        let mut rows = repo::stream_integrity_reports(&pool, report_type.as_str());
        while let Some(row) = rows.next().await {
            let chunk = row
                .map(|row| Bytes::from(csv_line(&row)))
                .map_err(std::io::Error::other);
            let failed = chunk.is_err();
            if tx.send(chunk).await.is_err() || failed {
                return;
            }
        }
    });
    let stream = futures::stream::unfold(rx, |mut rx| async move {
        rx.recv().await.map(|chunk| (chunk, rx))
    });

    let mut response = Response::new(Body::from_stream(stream));
    *response.status_mut() = StatusCode::OK;
    let headers = response.headers_mut();
    headers.insert(
        CONTENT_TYPE,
        HeaderValue::from_static("text/csv; charset=utf-8"),
    );
    headers.insert(
        CACHE_CONTROL,
        HeaderValue::from_static("private, no-cache, no-transform"),
    );
    let disposition = csv_file_name(Utc::now().timestamp_millis(), report_type);
    headers.insert(
        CONTENT_DISPOSITION,
        HeaderValue::from_str(&disposition).map_err(ApiError::internal)?,
    );
    Ok(response)
}

pub async fn get_integrity_report_file(
    ctx: &Ctx,
    request: FileRequest<'_>,
    id: Uuid,
) -> ApiResult<Response> {
    let report = match repo::get_by_id(&ctx.db.api, id).await {
        Ok(report) => report,
        Err(error) => {
            tracing::debug!(target: LOG_TARGET, "Failed to find integrity report {id}: {error}");
            return Err(ApiError::status(StatusCode::NOT_FOUND));
        }
    };
    let file_name = node_path::basename(&report.path).to_owned();
    send_file(
        request,
        ImmichFileResponse {
            path: report.path,
            content_type: "application/octet-stream".to_owned(),
            cache_control: CacheControl::PrivateWithoutCache,
            file_name: Some(file_name),
        },
    )
    .await
}

pub(crate) fn trash_update() -> AssetUpdate {
    AssetUpdate {
        deleted_at: Some(Some(Utc::now().trunc_subsecs(3))),
        status: Some(STATUS_TRASHED.to_owned()),
        ..AssetUpdate::default()
    }
}

pub(crate) async fn unlink(path: &str) -> std::io::Result<()> {
    match tokio::fs::remove_file(path).await {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            tracing::warn!(target: "StorageRepository", "File {path} does not exist.");
            Ok(())
        }
        Err(error) => Err(error),
    }
}

pub async fn delete_integrity_report(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<()> {
    let report = repo::get_by_id(&ctx.db.api, id).await?;

    if let Some(asset_id) = report.asset_id {
        let asset = asset_repo::get_by_ids(&ctx.db.api, &[asset_id]).await?;
        asset_repo::update_all(&ctx.db.api, &[asset_id], &trash_update()).await?;
        if let Some(asset) = asset.first() {
            let mut changed = vec![paths::asset(asset_id), paths::asset_statistics()];
            changed.extend(asset_visibility_dependent_paths());
            resource::send(
                ctx,
                ResourceEvent {
                    user_ids: vec![asset.owner_id],
                    changed,
                    deleted: Vec::new(),
                },
            );
        }
        ctx.ws.client_send(
            [auth.user.id.to_string()],
            ClientEvent::OnAssetTrash(vec![asset_id]),
        );
        repo::delete_by_id(&ctx.db.api, id).await?;
    } else if let Some(file_asset_id) = report.file_asset_id {
        asset_repo::delete_files(&ctx.db.api, &[file_asset_id]).await?;
    } else {
        let tracked =
            repo::get_tracked_paths(&ctx.db.api, std::slice::from_ref(&report.path)).await?;
        if tracked.is_empty() {
            unlink(&report.path).await?;
        }
        repo::delete_by_id(&ctx.db.api, id).await?;
    }

    resource::send(
        ctx,
        ResourceEvent {
            user_ids: user_repo::get_admin_ids(&ctx.db.api).await?,
            changed: vec![paths::integrity_report(), paths::integrity_report_summary()],
            deleted: Vec::new(),
        },
    );
    Ok(())
}
