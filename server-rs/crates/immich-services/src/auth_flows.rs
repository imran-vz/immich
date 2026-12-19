pub mod cookies;
pub mod events;
pub mod mapper;

use base64::Engine;
use chrono::{Duration, Utc};
use immich_core::crypto::{
    SALT_ROUNDS, compare_bcrypt, hash_bcrypt, hash_sha256, random_bytes_as_text,
};
use immich_core::enums::AuthType;
use immich_core::{ApiError, ApiResult};
use immich_db::repos::{session as session_repo, user_auth as user_repo};
use immich_openapi::{
    AuthCodeCreateDto, AuthCodeExchangeDto, AuthCodeResponseDto, AuthStatusResponseDto,
    ChangePasswordDto, LoginCredentialDto, LoginResponseDto, LogoutResponseDto, PinCodeChangeDto,
    PinCodeResetDto, PinCodeSetupDto, SessionUnlockDto, SignUpDto, UserAdminResponseDto,
    ValidateAccessTokenResponseDto,
};
use serde_json::Value;
use uuid::Uuid;

use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::resource::{self, ResourceEvent, paths};
use crate::session::invalidate_other_sessions;

pub use mapper::{map_login_response, map_user_admin};

const LOG_CONTEXT: &str = "AuthService";
pub const LOGIN_DUMMY_HASH: &str = "$2b$10$abcdefghijklmnopqrstuuABCDEFGHIJKLMNOPQRSTUVWXYZabcde";
pub const LOGIN_URL: &str = "/auth/login?autoLaunch=0";
pub const AUTH_CODE_TTL: Duration = Duration::minutes(1);
pub const PIN_UNLOCK_DURATION: Duration = Duration::minutes(15);
const SESSION_TOKEN_ONLY: &str = "This endpoint can only be used with a session token";

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LoginDetails {
    pub is_secure: bool,
    pub client_ip: String,
    pub device_type: String,
    pub device_os: String,
    pub app_version: Option<String>,
}

async fn validate_secret(input: &str, existing: Option<&str>) -> bool {
    match existing {
        Some(existing) if !existing.is_empty() => compare_bcrypt(input, existing).await,
        _ => false,
    }
}

async fn hash_secret(secret: &str) -> ApiResult<String> {
    hash_bcrypt(secret, SALT_ROUNDS)
        .await
        .map_err(ApiError::internal)
}

fn hash_code(value: &str) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(hash_sha256(value))
}

fn require_session(auth: &Auth) -> ApiResult<Uuid> {
    auth.session_id()
        .ok_or_else(|| ApiError::bad_request(SESSION_TOKEN_ONLY))
}

fn not_found_row() -> ApiError {
    ApiError::internal(sqlx::Error::RowNotFound)
}

pub async fn sign_up_admin(ctx: &Ctx, dto: SignUpDto) -> ApiResult<UserAdminResponseDto> {
    if user_repo::get_by_email(&ctx.db.api, &dto.email)
        .await?
        .is_some()
    {
        tracing::debug!(target: LOG_CONTEXT, "User creation rejected: user already exists");
        return Err(ApiError::bad_request("Email is not available"));
    }

    let password = hash_secret(&dto.password).await?;
    let mut connection = ctx.db.api.acquire().await?;
    let user = user_repo::create_admin(
        &mut connection,
        &user_repo::NewAdminUser {
            email: &dto.email,
            name: dto.name.as_deref().unwrap_or_default(),
            password: &password,
            storage_label: "admin",
        },
    )
    .await?;
    user_repo::upsert_setup_metadata(&mut *connection).await?;
    immich_core::telemetry::on_user_create();

    Ok(map_user_admin(&user))
}

pub async fn login(
    ctx: &Ctx,
    dto: LoginCredentialDto,
    details: &LoginDetails,
) -> ApiResult<LoginResponseDto> {
    let config = ctx.config.get_uncached().await;
    if !config
        .pointer("/passwordLogin/enabled")
        .and_then(Value::as_bool)
        .unwrap_or(true)
    {
        return Err(ApiError::unauthorized("Password login has been disabled"));
    }

    let user = user_repo::get_by_email_with_password(&ctx.db.api, &dto.email).await?;
    let hash = user
        .as_ref()
        .and_then(|user| user.password.clone())
        .unwrap_or_else(|| LOGIN_DUMMY_HASH.to_owned());
    let is_authenticated = compare_bcrypt(dto.password.as_str(), hash).await;

    match user {
        Some(user)
            if is_authenticated && user.password.as_deref().is_some_and(|p| !p.is_empty()) =>
        {
            create_login_response(ctx, &user.user, details).await
        }
        _ => {
            tracing::warn!(
                target: LOG_CONTEXT,
                "Failed login attempt for user {} from ip address {}",
                dto.email,
                details.client_ip
            );
            Err(ApiError::unauthorized("Incorrect email or password"))
        }
    }
}

pub async fn create_login_response(
    ctx: &Ctx,
    user: &user_repo::UserAdminRow,
    details: &LoginDetails,
) -> ApiResult<LoginResponseDto> {
    let token = random_bytes_as_text(32);
    let hashed = hash_sha256(&token);
    session_repo::create(
        &ctx.db.api,
        &session_repo::NewSession {
            token: &hashed,
            user_id: user.id,
            device_type: Some(&details.device_type),
            device_os: Some(&details.device_os),
            app_version: details.app_version.as_deref(),
            ..Default::default()
        },
    )
    .await?;

    tracing::debug!(
        target: LOG_CONTEXT,
        "Successful login with device: {}",
        serde_json::json!({
            "userName": user.name,
            "deviceOS": details.device_os,
            "deviceType": details.device_type,
            "appVersion": details.app_version,
        })
    );

    Ok(map_login_response(user, token))
}

pub async fn create_code(
    ctx: &Ctx,
    auth: &Auth,
    dto: AuthCodeCreateDto,
) -> ApiResult<AuthCodeResponseDto> {
    require_session(auth)?;
    let code = random_bytes_as_text(32);
    session_repo::create_app_login_code(
        &ctx.db.api,
        &hash_code(&code),
        auth.user_id(),
        &dto.code_challenge,
        Utc::now() + AUTH_CODE_TTL,
    )
    .await?;
    Ok(AuthCodeResponseDto { code })
}

pub async fn exchange_code(
    ctx: &Ctx,
    dto: AuthCodeExchangeDto,
    details: &LoginDetails,
) -> ApiResult<LoginResponseDto> {
    let record = session_repo::consume_app_login_code(
        &ctx.db.api,
        &hash_code(&dto.code),
        &hash_code(&dto.code_verifier),
        Utc::now(),
    )
    .await?;
    let user = match record.and_then(|record| record.user_id) {
        Some(user_id) => user_repo::get(&ctx.db.api, user_id).await?,
        None => None,
    };
    let Some(user) = user else {
        return Err(ApiError::unauthorized("Invalid code"));
    };
    create_login_response(ctx, &user, details).await
}

pub async fn logout(
    ctx: &Ctx,
    auth: &Auth,
    auth_type: Option<&str>,
) -> ApiResult<LogoutResponseDto> {
    let mut oauth_bearer_token = None;
    if let Some(session_id) = auth.session_id() {
        let session = session_repo::get(&ctx.db.api, session_id).await?;
        oauth_bearer_token = session.and_then(|session| session.oauth_bearer_token);
        session_repo::delete(&ctx.db.api, session_id).await?;
        events::session_deleted(ctx, session_id);
    }

    Ok(LogoutResponseDto {
        successful: true,
        redirect_uri: logout_endpoint(ctx, auth_type, oauth_bearer_token.as_deref()).await?,
    })
}

async fn logout_endpoint(
    ctx: &Ctx,
    auth_type: Option<&str>,
    bearer: Option<&str>,
) -> ApiResult<String> {
    if auth_type != Some(AuthType::OAuth.as_str()) {
        return Ok(LOGIN_URL.to_owned());
    }
    let Some(endpoint) = crate::oauth::get_logout_endpoint(ctx).await? else {
        return Ok(LOGIN_URL.to_owned());
    };
    let mut url = url::Url::parse(&endpoint)
        .map_err(ApiError::internal)?;
    if let Some(bearer) = bearer.filter(|bearer| !bearer.is_empty()) {
        set_search_param(&mut url, "id_token_hint", bearer);
    }
    Ok(url.to_string())
}

fn set_search_param(url: &mut url::Url, key: &str, value: &str) {
    let mut replaced = false;
    let pairs: Vec<(String, String)> = url
        .query_pairs()
        .filter_map(|(name, current)| {
            if name != key {
                return Some((name.into_owned(), current.into_owned()));
            }
            if replaced {
                return None;
            }
            replaced = true;
            Some((name.into_owned(), value.to_owned()))
        })
        .collect();
    let mut query = url.query_pairs_mut();
    query.clear().extend_pairs(pairs);
    if !replaced {
        query.append_pair(key, value);
    }
}

pub async fn change_password(
    ctx: &Ctx,
    auth: &Auth,
    dto: ChangePasswordDto,
) -> ApiResult<UserAdminResponseDto> {
    let user = user_repo::get_for_change_password(&ctx.db.api, auth.user_id())
        .await?
        .ok_or_else(not_found_row)?;
    if !validate_secret(&dto.password, user.password.as_deref()).await {
        return Err(ApiError::bad_request("Wrong password"));
    }

    let hashed = hash_secret(&dto.new_password).await?;
    let updated = user_repo::update_password(&ctx.db.api, auth.user_id(), &hashed).await?;

    invalidate_other_sessions(ctx, auth.user_id(), auth.session_id()).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![updated.id],
            changed: vec![paths::my_user(), paths::sessions()],
            deleted: vec![],
        },
    );

    Ok(map_user_admin(&updated))
}

async fn pin_code_user(ctx: &Ctx, auth: &Auth) -> ApiResult<user_repo::UserSecretsRow> {
    user_repo::get_for_pin_code(&ctx.db.api, auth.user_id())
        .await?
        .ok_or_else(not_found_row)
}

pub async fn setup_pin_code(ctx: &Ctx, auth: &Auth, dto: PinCodeSetupDto) -> ApiResult<()> {
    let user = pin_code_user(ctx, auth).await?;
    if user.pin_code.as_deref().is_some_and(|pin| !pin.is_empty()) {
        return Err(ApiError::bad_request("User already has a PIN code"));
    }

    let hashed = hash_secret(&dto.pin_code).await?;
    user_repo::update_pin_code(&ctx.db.api, auth.user_id(), Some(&hashed)).await?;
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

pub async fn reset_pin_code(ctx: &Ctx, auth: &Auth, dto: PinCodeResetDto) -> ApiResult<()> {
    let user = pin_code_user(ctx, auth).await?;
    validate_pin_code(&user, dto.pin_code.as_deref(), dto.password.as_deref()).await?;

    user_repo::update_pin_code(&ctx.db.api, auth.user_id(), None).await?;
    session_repo::lock_all(&ctx.db.api, auth.user_id()).await?;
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

pub async fn change_pin_code(ctx: &Ctx, auth: &Auth, dto: PinCodeChangeDto) -> ApiResult<()> {
    let user = pin_code_user(ctx, auth).await?;
    validate_pin_code(&user, dto.pin_code.as_deref(), dto.password.as_deref()).await?;

    let hashed = hash_secret(&dto.new_pin_code).await?;
    user_repo::update_pin_code(&ctx.db.api, auth.user_id(), Some(&hashed)).await?;
    Ok(())
}

async fn validate_pin_code(
    user: &user_repo::UserSecretsRow,
    pin_code: Option<&str>,
    password: Option<&str>,
) -> ApiResult<()> {
    let Some(existing_pin) = user.pin_code.as_deref().filter(|pin| !pin.is_empty()) else {
        return Err(ApiError::bad_request("User does not have a PIN code"));
    };

    if let Some(password) = password.filter(|password| !password.is_empty()) {
        if !validate_secret(password, user.password.as_deref()).await {
            return Err(ApiError::bad_request("Wrong password"));
        }
    } else if let Some(pin_code) = pin_code.filter(|pin| !pin.is_empty()) {
        if !validate_secret(pin_code, Some(existing_pin)).await {
            return Err(ApiError::bad_request("Wrong PIN code"));
        }
    } else {
        return Err(ApiError::bad_request(
            "Either password or pinCode is required",
        ));
    }
    Ok(())
}

pub async fn unlock_session(ctx: &Ctx, auth: &Auth, dto: SessionUnlockDto) -> ApiResult<()> {
    let session_id = require_session(auth)?;
    let user = pin_code_user(ctx, auth).await?;
    validate_pin_code(&user, dto.pin_code.as_deref(), None).await?;

    session_repo::update_pin_expires_at(
        &ctx.db.api,
        session_id,
        Some(Utc::now() + PIN_UNLOCK_DURATION),
    )
    .await?;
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

pub async fn lock_session(ctx: &Ctx, auth: &Auth) -> ApiResult<()> {
    let session_id = require_session(auth)?;
    session_repo::update_pin_expires_at(&ctx.db.api, session_id, None).await?;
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

pub async fn get_auth_status(ctx: &Ctx, auth: &Auth) -> ApiResult<AuthStatusResponseDto> {
    let Some(user) = user_repo::get_for_pin_code(&ctx.db.api, auth.user_id()).await? else {
        return Err(ApiError::unauthorized("Unauthorized"));
    };

    let session = match auth.session_id() {
        Some(id) => session_repo::get(&ctx.db.api, id).await?,
        None => None,
    };
    let iso = |date: chrono::DateTime<Utc>| immich_openapi::js::JsDate::from(date).to_iso_string();

    Ok(AuthStatusResponseDto {
        pin_code: user.pin_code.as_deref().is_some_and(|pin| !pin.is_empty()),
        password: user.password.as_deref().is_some_and(|pw| !pw.is_empty()),
        is_elevated: auth.has_elevated_permission(),
        expires_at: session.as_ref().and_then(|s| s.expires_at).map(iso),
        pin_expires_at: session.as_ref().and_then(|s| s.pin_expires_at).map(iso),
    })
}

pub fn validate_access_token() -> ValidateAccessTokenResponseDto {
    ValidateAccessTokenResponseDto { auth_status: true }
}

pub async fn unlink_all_oauth_accounts(ctx: &Ctx) -> ApiResult<()> {
    user_repo::unlink_all_oauth(&ctx.db.api).await?;
    let users = user_repo::get_list_ids(&ctx.db.api).await?;
    let admins: Vec<Uuid> = users.iter().filter(|u| u.is_admin).map(|u| u.id).collect();
    let all: Vec<Uuid> = users.iter().map(|u| u.id).collect();
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: admins.clone(),
            changed: vec![paths::admin_users()],
            deleted: vec![],
        },
    );
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: all.clone(),
            changed: vec![paths::my_user()],
            deleted: vec![],
        },
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_hash_is_base64url() {
        assert_eq!(
            hash_code("abc"),
            "ungWv48Bz-pBQUDeXa4iI7ADYaOWF3qctBD_YfIAFa0"
        );
    }

    #[tokio::test]
    async fn dummy_hash_never_matches() {
        assert!(!compare_bcrypt("admin", LOGIN_DUMMY_HASH).await);
        assert!(!validate_secret("admin", None).await);
        assert!(!validate_secret("admin", Some("")).await);
    }

    #[tokio::test]
    async fn pin_code_rules() {
        let pin = hash_bcrypt("123456", 4).await.unwrap_or_default();
        let password = hash_bcrypt("password", 4).await.unwrap_or_default();
        let user = user_repo::UserSecretsRow {
            pin_code: Some(pin),
            password: Some(password),
        };
        assert!(validate_pin_code(&user, Some("123456"), None).await.is_ok());
        assert!(
            validate_pin_code(&user, None, Some("password"))
                .await
                .is_ok()
        );
        assert!(
            validate_pin_code(&user, Some("123456"), Some("wrong"))
                .await
                .is_err()
        );
        assert!(
            validate_pin_code(&user, Some("000000"), None)
                .await
                .is_err()
        );
        assert!(validate_pin_code(&user, None, None).await.is_err());
        let no_pin = user_repo::UserSecretsRow {
            pin_code: None,
            password: None,
        };
        assert!(
            validate_pin_code(&no_pin, Some("123456"), None)
                .await
                .is_err()
        );
    }
}
