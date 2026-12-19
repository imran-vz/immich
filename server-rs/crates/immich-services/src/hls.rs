mod pending;
pub mod playlist;
mod transcoder;

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard};
use std::time::Duration;

use immich_core::{ApiError, ApiResult};
use immich_db::repos::video_stream as repo;
use immich_openapi::Permission;
use uuid::Uuid;

use self::pending::PendingEvents;
use self::playlist::{
    RealtimeOptions, StreamInfo, generate_main_playlist, generate_media_playlist,
    position_to_segment_index, segmentation,
};
pub use self::transcoder::{has_session, process_id, shutdown};
use crate::access::require_access;
use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::file_response::{CacheControl, ImmichFileResponse};
use crate::storage::{StorageCore, node_path};
use crate::system_config;

const SEGMENT_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Default)]
struct ApiSession {
    last_requested_segment: Option<i64>,
    last_variant_index: Option<i64>,
}

static SESSIONS: LazyLock<Mutex<HashMap<Uuid, ApiSession>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static PENDING_SEGMENTS: LazyLock<PendingEvents> =
    LazyLock::new(|| PendingEvents::new(SEGMENT_TIMEOUT));

fn sessions() -> MutexGuard<'static, HashMap<Uuid, ApiSession>> {
    match SESSIONS.lock() {
        Ok(sessions) => sessions,
        Err(poisoned) => poisoned.into_inner(),
    }
}

fn segment_key(session_id: Uuid, variant_index: i64, segment_index: i64) -> String {
    format!("{session_id}:{variant_index}:{segment_index}")
}

pub(crate) fn on_session_result(session_id: Uuid, error: Option<&str>) {
    let Some(error) = error else {
        return;
    };
    sessions().remove(&session_id);
    PENDING_SEGMENTS.reject_by_prefix(&format!("{session_id}:"), error);
}

pub(crate) fn on_session_end(session_id: Uuid) {
    sessions().remove(&session_id);
    PENDING_SEGMENTS.reject_by_prefix(&format!("{session_id}:"), "Session ended");
}

pub(crate) fn on_segment_result(session_id: Uuid, variant_index: i64, segment_index: i64) {
    PENDING_SEGMENTS.complete(
        &segment_key(session_id, variant_index, segment_index),
        Ok(()),
    );
}

fn parse_stream_info(row: repo::StreamInfoRow) -> ApiResult<StreamInfo> {
    Ok(StreamInfo {
        video_stream: serde_json::from_value(row.video_stream.0).map_err(ApiError::internal)?,
        packets: serde_json::from_value(row.packets.0).map_err(ApiError::internal)?,
    })
}

fn realtime_options(config: &system_config::SystemConfig) -> RealtimeOptions {
    let strings = config
        .get("ffmpeg.realtime.videoCodecs")
        .and_then(serde_json::Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(|value| value.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    let numbers = config
        .get("ffmpeg.realtime.resolutions")
        .and_then(serde_json::Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(serde_json::Value::as_f64)
                .collect()
        })
        .unwrap_or_default();
    RealtimeOptions {
        video_codecs: strings,
        resolutions: numbers,
    }
}

pub async fn get_main_playlist(ctx: &Ctx, auth: &Auth, asset_id: Uuid) -> ApiResult<String> {
    require_access(ctx, auth, Permission::AssetView, &[asset_id]).await?;
    let config = system_config::get_config(ctx, true).await?;
    if !config.bool("ffmpeg.realtime.enabled") {
        return Err(ApiError::bad_request(
            "Real-time transcoding is not enabled",
        ));
    }

    let Some(row) = repo::get_for_main_playlist(&ctx.db.api, asset_id).await? else {
        return Err(ApiError::not_found(
            "Asset metadata is not yet ready for streaming",
        ));
    };
    let info = parse_stream_info(row)?;

    let session_id = Uuid::new_v4();
    let created = tokio::time::timeout(
        Duration::from_secs(5),
        transcoder::on_session_request(ctx, session_id, asset_id, auth.user.id),
    )
    .await
    .unwrap_or_else(|_| Err(pending::TIMED_OUT.to_owned()));
    if let Err(error) = created {
        on_session_result(session_id, Some(&error));
        return Err(ApiError::internal(anyhow::anyhow!(error)));
    }
    track_session(session_id, None);

    generate_main_playlist(&session_id.to_string(), &realtime_options(&config), &info)
        .ok_or_else(|| ApiError::not_found("No supported variants for this video"))
}

pub async fn get_media_playlist(
    ctx: &Ctx,
    auth: &Auth,
    asset_id: Uuid,
    session_id: Uuid,
    variant_index: i64,
    position: Option<f64>,
) -> ApiResult<String> {
    require_access(ctx, auth, Permission::AssetView, &[asset_id]).await?;

    let row =
        repo::get_for_media_playlist(&ctx.db.api, asset_id, session_id, chrono::Utc::now()).await?;
    let Some(row) = row else {
        return Err(ApiError::not_found(
            "Asset not found or metadata not yet ready for streaming",
        ));
    };
    let info = parse_stream_info(row)?;
    let segmentation = segmentation(&info);
    let hinted = position.map(|position| position_to_segment_index(&segmentation, position));
    prewarm_variant(ctx, session_id, variant_index, hinted);
    Ok(generate_media_playlist(&info, &segmentation))
}

fn prewarm_variant(ctx: &Ctx, session_id: Uuid, variant_index: i64, hinted: Option<f64>) {
    let next = {
        let sessions = sessions();
        let session = sessions.get(&session_id);
        if session.is_some_and(|session| session.last_variant_index == Some(variant_index)) {
            return;
        }
        session
            .and_then(|session| session.last_requested_segment)
            .map(|segment| segment as f64 + 1.0)
    };
    let Some(segment_index) = hinted.or(next) else {
        return;
    };
    if !segment_index.is_finite() {
        return;
    }
    send_segment_request(ctx, session_id, variant_index, segment_index as i64);
}

fn send_segment_request(ctx: &Ctx, session_id: Uuid, variant_index: i64, segment_index: i64) {
    let ctx = ctx.clone();
    tokio::spawn(async move {
        transcoder::on_segment_request(&ctx, session_id, variant_index, segment_index).await;
    });
}

fn track_session(session_id: Uuid, variant_index: Option<i64>) {
    let mut sessions = sessions();
    let Some(session) = sessions.get_mut(&session_id) else {
        sessions.insert(
            session_id,
            ApiSession {
                last_requested_segment: None,
                last_variant_index: variant_index,
            },
        );
        return;
    };
    if let Some(previous) = session.last_variant_index
        && Some(previous) != variant_index
    {
        PENDING_SEGMENTS.reject_by_prefix(&format!("{session_id}:{previous}:"), "Variant changed");
    }
    session.last_variant_index = variant_index;
}

fn segment_index_for(
    session_id: Uuid,
    variant_index: i64,
    filename: &str,
    init_segment: Option<i64>,
) -> i64 {
    track_session(session_id, Some(variant_index));
    let mut sessions = sessions();
    let session = sessions.entry(session_id).or_default();
    if filename.ends_with(".mp4") {
        return init_segment.unwrap_or_else(|| session.last_requested_segment.unwrap_or(-1) + 1);
    }
    let index = filename
        .strip_prefix("seg_")
        .and_then(|rest| rest.strip_suffix(".m4s"))
        .and_then(|digits| digits.parse::<i64>().ok())
        .unwrap_or_default();
    session.last_requested_segment = Some(index);
    index
}

pub async fn get_segment(
    ctx: &Ctx,
    auth: &Auth,
    asset_id: Uuid,
    session_id: Uuid,
    variant_index: i64,
    filename: &str,
    init_segment: Option<i64>,
) -> ApiResult<ImmichFileResponse> {
    require_access(ctx, auth, Permission::AssetView, &[asset_id]).await?;

    if repo::get_session(&ctx.db.api, session_id, chrono::Utc::now())
        .await?
        .is_none()
    {
        return Err(ApiError::not_found("Session not found"));
    }

    let variant_dir = StorageCore::from_ctx(ctx).get_hls_variant_folder(
        auth.user.id,
        session_id,
        u32::try_from(variant_index).unwrap_or(u32::MAX),
    );
    let path = node_path::join([variant_dir.as_str(), filename]);
    let response = ImmichFileResponse {
        path: path.clone(),
        content_type: "video/mp4".to_owned(),
        cache_control: CacheControl::PrivateWithCache,
        file_name: None,
    };

    let segment_index = segment_index_for(session_id, variant_index, filename, init_segment);
    {
        let ctx = ctx.clone();
        tokio::spawn(async move {
            transcoder::on_heartbeat(&ctx, session_id, Some(segment_index)).await;
        });
    }

    if readable(&path).await {
        return Ok(response);
    }

    let waiter = PENDING_SEGMENTS.register(&segment_key(session_id, variant_index, segment_index));
    if readable(&path).await {
        return Ok(response);
    }
    send_segment_request(ctx, session_id, variant_index, segment_index);
    waiter
        .wait()
        .await
        .map_err(|error| ApiError::internal(anyhow::anyhow!(error)))?;
    Ok(response)
}

async fn readable(path: &str) -> bool {
    tokio::fs::File::open(path).await.is_ok()
}

pub async fn end_session(
    ctx: &Ctx,
    auth: &Auth,
    asset_id: Uuid,
    session_id: Uuid,
) -> ApiResult<()> {
    require_access(ctx, auth, Permission::AssetView, &[asset_id]).await?;
    let ctx = ctx.clone();
    tokio::spawn(async move {
        if let Err(error) = transcoder::on_session_end(&ctx, session_id).await {
            tracing::error!(target: "TranscodingService", "Failed to end HLS session {session_id}: {error}");
        }
    });
    Ok(())
}
