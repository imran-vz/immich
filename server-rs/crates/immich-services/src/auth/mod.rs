mod repo;

pub use repo::system_metadata;
pub mod token;

use chrono::{DateTime, Duration, Utc};
use http::{HeaderMap, Method};
use immich_core::crypto::hash_sha256;
use immich_core::enums::{ImmichHeader, ImmichQuery};
use immich_core::{ApiError, ApiResult};
use immich_openapi::{AuthMeta, Permission, PermissionRequirement};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::ctx::Ctx;
use crate::user_agent::get_user_agent_details;

pub use token::{
    bearer_token, cookie_token, cookie_value, header_value, is_cross_origin_request, parse_cookies,
    query_value,
};

const LOG_CONTEXT: &str = "AuthService";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthUser {
    pub id: Uuid,
    #[serde(rename = "isAdmin")]
    pub is_admin: bool,
    pub name: String,
    pub email: String,
    #[serde(rename = "quotaUsageInBytes")]
    pub quota_usage_in_bytes: i64,
    #[serde(rename = "quotaSizeInBytes")]
    pub quota_size_in_bytes: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthApiKey {
    pub id: Uuid,
    pub permissions: Vec<Permission>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthSharedLink {
    pub id: Uuid,
    pub expires_at: Option<DateTime<Utc>>,
    pub user_id: Uuid,
    pub album_id: Option<Uuid>,
    pub show_exif: bool,
    pub allow_upload: bool,
    pub allow_download: bool,
    pub password: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthSession {
    pub id: Uuid,
    pub has_elevated_permission: bool,
    pub explicit: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Auth {
    pub user: AuthUser,
    pub api_key: Option<AuthApiKey>,
    pub shared_link: Option<AuthSharedLink>,
    pub session: Option<AuthSession>,
}

impl Auth {
    pub fn user_id(&self) -> Uuid {
        self.user.id
    }

    pub fn is_admin(&self) -> bool {
        self.user.is_admin
    }

    pub fn session_id(&self) -> Option<Uuid> {
        self.session.as_ref().map(|session| session.id)
    }

    pub fn has_elevated_permission(&self) -> bool {
        self.session
            .as_ref()
            .is_some_and(|session| session.has_elevated_permission)
    }

    pub fn is_metadata_hidden(&self) -> bool {
        self.shared_link
            .as_ref()
            .is_some_and(|link| !link.show_exif)
    }

    pub fn is_edited_only(&self, edited: bool) -> bool {
        self.shared_link.is_some() || edited
    }

    pub fn is_granted(&self, permission: Permission) -> bool {
        match &self.api_key {
            Some(api_key) => is_granted(&[permission], &api_key.permissions),
            None => true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuthRoute {
    pub admin: bool,
    pub shared_link: bool,
    pub permission: Option<Permission>,
}

impl AuthRoute {
    pub fn from_meta(meta: &AuthMeta) -> Self {
        Self {
            admin: meta.admin_only,
            shared_link: meta.shared_link,
            permission: match meta.permission {
                PermissionRequirement::All => Some(Permission::All),
                PermissionRequirement::NotRequired => None,
                PermissionRequirement::Required(permission) => Some(permission),
            },
        }
    }

    pub const fn websocket() -> Self {
        Self {
            admin: false,
            shared_link: false,
            permission: Some(Permission::All),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct AuthRequest<'a> {
    pub headers: &'a HeaderMap,
    pub query: &'a [(String, String)],
    pub method: &'a Method,
    pub uri: &'a str,
}

pub fn is_granted(requested: &[Permission], current: &[Permission]) -> bool {
    if current.contains(&Permission::All) {
        return true;
    }
    requested
        .iter()
        .all(|permission| current.contains(permission))
}

fn permission_wire(permission: Permission) -> String {
    serde_json::to_value(permission)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}

pub async fn authenticate(
    ctx: &Ctx,
    request: &AuthRequest<'_>,
    route: &AuthRoute,
) -> ApiResult<Auth> {
    let auth = validate(ctx, request).await?;

    if !auth.user.is_admin && route.admin {
        tracing::warn!(target: LOG_CONTEXT, "Denied access to admin only route: {}", request.uri);
        return Err(ApiError::forbidden("Forbidden"));
    }

    if auth.shared_link.is_some() && !route.shared_link {
        tracing::warn!(target: LOG_CONTEXT, "Denied access to non-shared route: {}", request.uri);
        return Err(ApiError::forbidden("Forbidden"));
    }

    if let (Some(api_key), Some(permission)) = (&auth.api_key, route.permission)
        && !is_granted(&[permission], &api_key.permissions)
    {
        return Err(ApiError::forbidden(format!(
            "Missing required permission: {}",
            permission_wire(permission)
        )));
    }

    Ok(auth)
}

pub async fn validate(ctx: &Ctx, request: &AuthRequest<'_>) -> ApiResult<Auth> {
    let headers = request.headers;
    let query = request.query;
    let share_key = header_value(headers, ImmichHeader::SharedLinkKey.as_str())
        .or_else(|| query_value(query, ImmichQuery::SharedLinkKey.as_str()));
    let share_slug = header_value(headers, ImmichHeader::SharedLinkSlug.as_str())
        .or_else(|| query_value(query, ImmichQuery::SharedLinkSlug.as_str()));
    let explicit_session = header_value(headers, ImmichHeader::UserToken.as_str())
        .or_else(|| header_value(headers, ImmichHeader::SessionToken.as_str()))
        .or_else(|| query_value(query, ImmichQuery::SessionKey.as_str()))
        .or_else(|| bearer_token(headers));
    let explicit = explicit_session.is_some();
    let session = explicit_session.or_else(|| cookie_token(headers));
    let api_key = header_value(headers, ImmichHeader::ApiKey.as_str())
        .or_else(|| query_value(query, ImmichQuery::ApiKey.as_str()));

    if let Some(key) = share_key {
        return validate_shared_link_key(ctx, &key).await;
    }

    if let Some(slug) = share_slug {
        return validate_shared_link_slug(ctx, &slug).await;
    }

    if let Some(session) = session {
        if !explicit && is_cross_origin_request(headers, Some(request.method.as_str())) {
            tracing::warn!(
                target: LOG_CONTEXT,
                "Blocked cross-origin request: origin={}, host={}, sec-fetch-site={}",
                header_value(headers, "origin").unwrap_or_else(|| "undefined".into()),
                header_value(headers, "host").unwrap_or_else(|| "undefined".into()),
                header_value(headers, "sec-fetch-site").unwrap_or_else(|| "undefined".into()),
            );
            return Err(ApiError::forbidden("Cross-origin request blocked"));
        }
        return validate_session(ctx, &session, headers, explicit).await;
    }

    if let Some(api_key) = api_key {
        return validate_api_key(ctx, &api_key).await;
    }

    Err(ApiError::unauthorized("Authentication required"))
}

pub fn decode_shared_link_key(key: &str) -> Vec<u8> {
    if key.chars().count() == 100 {
        token::decode_hex_lenient(key)
    } else {
        token::decode_base64_lenient(key)
    }
}

fn is_valid_shared_link(link: &repo::SharedLinkRow, now: DateTime<Utc>) -> bool {
    link.user.is_some() && link.expires_at.is_none_or(|expires_at| expires_at > now)
}

fn shared_link_auth(link: repo::SharedLinkRow) -> Option<Auth> {
    let user = link.user?.0;
    Some(Auth {
        user,
        api_key: None,
        session: None,
        shared_link: Some(AuthSharedLink {
            id: link.id,
            expires_at: link.expires_at,
            user_id: link.user_id,
            album_id: link.album_id,
            show_exif: link.show_exif,
            allow_upload: link.allow_upload,
            allow_download: link.allow_download,
            password: link.password,
        }),
    })
}

pub async fn validate_shared_link_key(ctx: &Ctx, key: &str) -> ApiResult<Auth> {
    let bytes = decode_shared_link_key(key);
    let link = repo::shared_link_by_key(&ctx.db.api, &bytes).await?;
    match link {
        Some(link) if is_valid_shared_link(&link, Utc::now()) => {
            shared_link_auth(link).ok_or_else(|| ApiError::unauthorized("Invalid share key"))
        }
        _ => Err(ApiError::unauthorized("Invalid share key")),
    }
}

pub async fn validate_shared_link_slug(ctx: &Ctx, slug: &str) -> ApiResult<Auth> {
    let link = repo::shared_link_by_slug(&ctx.db.api, slug).await?;
    match link {
        Some(link) if is_valid_shared_link(&link, Utc::now()) => {
            shared_link_auth(link).ok_or_else(|| ApiError::unauthorized("Invalid share slug"))
        }
        _ => Err(ApiError::unauthorized("Invalid share slug")),
    }
}

pub async fn validate_api_key(ctx: &Ctx, key: &str) -> ApiResult<Auth> {
    let hashed = hash_sha256(key);
    if let Some(row) = repo::api_key_by_key(&ctx.db.api, &hashed).await?
        && let Some(user) = row.user
    {
        let permissions = row
            .permissions
            .iter()
            .filter_map(|wire| wire.parse::<Permission>().ok())
            .collect();
        return Ok(Auth {
            user: user.0,
            api_key: Some(AuthApiKey {
                id: row.id,
                permissions,
            }),
            shared_link: None,
            session: None,
        });
    }
    Err(ApiError::unauthorized("Invalid API key"))
}

pub const SESSION_REFRESH_INTERVAL: Duration = Duration::hours(1);
pub const PIN_EXTENSION: Duration = Duration::minutes(5);

pub fn session_needs_refresh(
    updated_at: DateTime<Utc>,
    stored_app_version: Option<&str>,
    app_version: Option<&str>,
    now: DateTime<Utc>,
) -> bool {
    now - updated_at > SESSION_REFRESH_INTERVAL || stored_app_version != app_version
}

pub async fn validate_session(
    ctx: &Ctx,
    token: &str,
    headers: &HeaderMap,
    explicit: bool,
) -> ApiResult<Auth> {
    let hashed = hash_sha256(token);
    let now = Utc::now();
    let Some(session) = repo::session_by_token(&ctx.db.api, &hashed, now).await? else {
        return Err(ApiError::unauthorized("Invalid user token"));
    };
    let Some(user) = session.user else {
        return Err(ApiError::unauthorized("Invalid user token"));
    };

    let details = get_user_agent_details(headers);
    if session_needs_refresh(
        session.updated_at,
        session.app_version.as_deref(),
        details.app_version.as_deref(),
        now,
    ) {
        repo::touch_session(
            &ctx.db.api,
            session.id,
            Utc::now(),
            details.app_version.as_deref(),
            &details.device_os,
            &details.device_type,
        )
        .await?;
    }

    let mut has_elevated_permission = false;
    if let Some(pin_expires_at) = session.pin_expires_at {
        has_elevated_permission = pin_expires_at > now;
        if has_elevated_permission && now + PIN_EXTENSION > pin_expires_at {
            repo::set_pin_expires_at(&ctx.db.api, session.id, Some(Utc::now() + PIN_EXTENSION))
                .await?;
        }
    }

    Ok(Auth {
        user: user.0,
        api_key: None,
        shared_link: None,
        session: Some(AuthSession {
            id: session.id,
            has_elevated_permission,
            explicit,
        }),
    })
}

pub async fn is_setup_available(ctx: &Ctx) -> ApiResult<bool> {
    if !ctx.env.setup_allow {
        return Ok(false);
    }
    let state = repo::system_metadata(&ctx.db.api, "setup").await?;
    let complete = state
        .as_ref()
        .and_then(|value| value.get("isComplete"))
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    Ok(!complete)
}

pub async fn require_setup_available(ctx: &Ctx) -> ApiResult<()> {
    if is_setup_available(ctx).await? {
        Ok(())
    } else {
        Err(ApiError::bad_request("Admin setup is not available"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_permission_grants_everything() {
        assert!(is_granted(&[Permission::AssetRead], &[Permission::All]));
        assert!(is_granted(
            &[Permission::AssetRead],
            &[Permission::AssetRead, Permission::AlbumRead]
        ));
        assert!(!is_granted(&[Permission::All], &[Permission::AssetRead]));
        assert!(!is_granted(&[Permission::AssetRead], &[]));
    }

    #[test]
    fn permission_wire_names() {
        assert_eq!(permission_wire(Permission::AssetRead), "asset.read");
        assert_eq!(permission_wire(Permission::All), "all");
    }

    #[test]
    fn refresh_throttle() {
        let now = Utc::now();
        assert!(!session_needs_refresh(
            now - Duration::minutes(30),
            None,
            None,
            now
        ));
        assert!(session_needs_refresh(
            now - Duration::minutes(61),
            None,
            None,
            now
        ));
        assert!(session_needs_refresh(now, Some("1.0"), Some("1.1"), now));
        assert!(session_needs_refresh(now, None, Some("1.1"), now));
    }

    #[test]
    fn shared_link_key_encodings() {
        let hex = "ab".repeat(50);
        assert_eq!(decode_shared_link_key(&hex), vec![0xab; 50]);
        assert_eq!(decode_shared_link_key("AQID"), vec![1, 2, 3]);
        assert_eq!(decode_shared_link_key("-_8"), vec![0xfb, 0xff]);
    }
}
