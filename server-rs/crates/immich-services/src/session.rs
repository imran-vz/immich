use chrono::{Duration, Utc};
use immich_core::crypto::{hash_sha256, random_bytes_as_text};
use immich_core::{ApiError, ApiResult};
use immich_db::repos::session::{self as repo, SessionRow};
use immich_openapi::js::JsDate;
use immich_openapi::{
    Permission, SessionCreateDto, SessionCreateResponseDto, SessionResponseDto, SessionUpdateDto,
};
use uuid::Uuid;

use crate::access::require_access;
use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::resource::{self, ResourceEvent, paths};

const LOG_CONTEXT: &str = "SessionService";
pub const SESSION_MAX_AGE: Duration = Duration::days(90);

fn iso(date: chrono::DateTime<Utc>) -> String {
    JsDate::from(date).to_iso_string()
}

pub fn map_session(session: &SessionRow, current_id: Option<Uuid>) -> SessionResponseDto {
    SessionResponseDto {
        id: session.id,
        created_at: iso(session.created_at),
        updated_at: iso(session.updated_at),
        expires_at: session.expires_at.map(iso),
        current: current_id == Some(session.id),
        app_version: session.app_version.clone(),
        device_os: Some(session.device_os.clone()),
        device_type: Some(session.device_type.clone()),
        is_pending_sync_reset: session.is_pending_sync_reset,
    }
}

fn map_session_create(session: &SessionRow, token: String) -> SessionCreateResponseDto {
    let dto = map_session(session, None);
    SessionCreateResponseDto {
        app_version: dto.app_version,
        created_at: dto.created_at,
        current: dto.current,
        device_os: dto.device_os,
        device_type: dto.device_type,
        expires_at: dto.expires_at,
        id: dto.id,
        is_pending_sync_reset: dto.is_pending_sync_reset,
        token,
        updated_at: dto.updated_at,
    }
}

pub async fn handle_cleanup(ctx: &Ctx) -> ApiResult<usize> {
    let now = Utc::now();
    let sessions = repo::cleanup(&ctx.db.api, now, now - SESSION_MAX_AGE).await?;
    for session in &sessions {
        tracing::trace!(
            target: LOG_CONTEXT,
            "Deleted expired session token: {}/{}",
            session.device_os,
            session.device_type
        );
    }
    tracing::info!(target: LOG_CONTEXT, "Deleted {} expired session tokens", sessions.len());
    Ok(sessions.len())
}

pub async fn create(
    ctx: &Ctx,
    auth: &Auth,
    dto: SessionCreateDto,
) -> ApiResult<SessionCreateResponseDto> {
    let Some(parent_id) = auth.session_id() else {
        return Err(ApiError::bad_request(
            "This endpoint can only be used with a session token",
        ));
    };

    let token = random_bytes_as_text(32);
    let hashed = hash_sha256(&token);
    let expires_at = dto
        .duration
        .filter(|duration| *duration != 0)
        .map(|duration| Utc::now() + Duration::seconds(duration));
    let device_type = dto.device_type.map(Option::unwrap_or_default);
    let device_os = dto.device_os.map(Option::unwrap_or_default);
    let session = repo::create(
        &ctx.db.api,
        &repo::NewSession {
            token: &hashed,
            user_id: auth.user_id(),
            parent_id: Some(parent_id),
            expires_at,
            device_type: device_type.as_deref(),
            device_os: device_os.as_deref(),
            ..Default::default()
        },
    )
    .await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user_id()],
            changed: vec![paths::sessions()],
            deleted: vec![],
        },
    );

    Ok(map_session_create(&session, token))
}

pub async fn get_all(ctx: &Ctx, auth: &Auth) -> ApiResult<Vec<SessionResponseDto>> {
    let sessions = repo::get_by_user_id(&ctx.db.api, auth.user_id(), Utc::now()).await?;
    Ok(sessions
        .iter()
        .map(|session| map_session(session, auth.session_id()))
        .collect())
}

pub async fn update(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    dto: SessionUpdateDto,
) -> ApiResult<SessionResponseDto> {
    require_access(ctx, auth, Permission::SessionUpdate, &[id]).await?;

    let Some(is_pending_sync_reset) = dto.is_pending_sync_reset else {
        return Err(ApiError::bad_request("No fields to update"));
    };

    let session =
        repo::update_is_pending_sync_reset(&ctx.db.api, id, is_pending_sync_reset).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user_id()],
            changed: vec![paths::sessions()],
            deleted: vec![],
        },
    );

    Ok(map_session(&session, None))
}

pub async fn delete(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<()> {
    require_access(ctx, auth, Permission::AuthDeviceDelete, &[id]).await?;
    repo::delete(&ctx.db.api, id).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user_id()],
            changed: vec![paths::sessions()],
            deleted: vec![],
        },
    );
    Ok(())
}

pub async fn delete_all(ctx: &Ctx, auth: &Auth) -> ApiResult<()> {
    let user_id = auth.user_id();
    repo::invalidate_all(&ctx.db.api, user_id, auth.session_id()).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![user_id],
            changed: vec![paths::sessions()],
            deleted: vec![],
        },
    );
    Ok(())
}

pub async fn lock(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<()> {
    require_access(ctx, auth, Permission::SessionLock, &[id]).await?;
    repo::update_pin_expires_at(&ctx.db.api, id, None).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user_id()],
            changed: vec![paths::auth_status()],
            deleted: vec![],
        },
    );
    Ok(())
}

pub async fn invalidate_other_sessions(
    ctx: &Ctx,
    user_id: Uuid,
    current_session_id: Option<Uuid>,
) -> ApiResult<()> {
    repo::invalidate_all(&ctx.db.api, user_id, current_session_id).await?;
    Ok(())
}
