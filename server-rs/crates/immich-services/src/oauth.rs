pub mod claims;
pub mod client;
pub mod jwt;

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use base64::Engine;
use chrono::Utc;
use http::StatusCode;
use immich_core::crypto::{hash_sha256, random_bytes_as_text};
use immich_core::{ApiError, ApiResult};
use immich_db::repos::{
    oauth as oauth_repo, session as session_repo, user as user_repo, user_auth,
};
use immich_openapi::{
    AdminConfigOAuthDto, LoginResponseDto, OAuthAuthorizeResponseDto, OAuthBackchannelLogoutDto,
    OAuthCallbackDto, OAuthConfigDto, UserAdminResponseDto,
};
use serde_json::{Map, Value};
use uuid::Uuid;

use self::claims::{Claim, ClaimNames, OAuthProfile};
use self::client::OAuthClient;
use crate::auth::Auth;
use crate::auth_flows::{LoginDetails, events, map_login_response, map_user_admin};
use crate::ctx::Ctx;
use crate::resource::{self, ResourceEvent, paths};

const LOG_CONTEXT: &str = "AuthService";
const REPO_CONTEXT: &str = "OAuthRepository";
const DEFAULT_STORAGE_LABEL_CLAIM: &str = "preferred_username";
const JWKS_MAX_AGE: Duration = Duration::from_secs(600);
const JWKS_COOLDOWN: Duration = Duration::from_secs(30);
const JWKS_TIMEOUT: Duration = Duration::from_secs(5);

pub struct AuthorizeResult {
    pub body: OAuthAuthorizeResponseDto,
    pub state_cookie: Option<String>,
    pub code_verifier_cookie: Option<String>,
}

async fn oauth_config(ctx: &Ctx) -> ApiResult<AdminConfigOAuthDto> {
    Ok(ctx.config.config_uncached().await?.dto.oauth.clone())
}

fn require_enabled(config: &AdminConfigOAuthDto) -> ApiResult<()> {
    if !config.enabled {
        return Err(ApiError::bad_request("OAuth is not enabled"));
    }
    Ok(())
}

async fn get_client(config: &AdminConfigOAuthDto) -> ApiResult<OAuthClient> {
    client::discover(config).await.map_err(|error| {
        tracing::error!(target: REPO_CONTEXT, "Error in OAuth discovery: {error}");
        ApiError::http(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Error in OAuth discovery: {error}"),
        )
    })
}

fn resolve_redirect_uri(config: &AdminConfigOAuthDto, url: &str) -> String {
    claims::resolve_redirect_uri(
        config.mobile_override_enabled,
        &config.mobile_redirect_uri,
        url,
    )
}

pub fn mobile_redirect(url: &str) -> String {
    claims::mobile_redirect(url)
}

pub async fn authorize(ctx: &Ctx, dto: OAuthConfigDto) -> ApiResult<AuthorizeResult> {
    let config = oauth_config(ctx).await?;
    require_enabled(&config)?;
    let redirect_uri = resolve_redirect_uri(&config, &dto.redirect_uri);
    let client = get_client(&config).await?;

    let state = dto.state.clone().unwrap_or_else(client::random_token);
    let (code_verifier, code_challenge) = match dto
        .code_challenge
        .as_deref()
        .filter(|challenge| !challenge.is_empty())
    {
        Some(challenge) => (None, challenge.to_owned()),
        None => {
            let verifier = client::random_token();
            let challenge = client::pkce_challenge(&verifier);
            (Some(verifier), challenge)
        }
    };

    let mut params: Vec<(&str, &str)> = vec![
        ("redirect_uri", redirect_uri.as_str()),
        ("scope", config.scope.as_str()),
        ("state", state.as_str()),
    ];
    if !config.prompt.is_empty() {
        params.push(("prompt", config.prompt.as_str()));
    }
    if client.supports_pkce() {
        params.push(("code_challenge", code_challenge.as_str()));
        params.push(("code_challenge_method", "S256"));
    }
    let url = client
        .authorization_url(&params)
        .map_err(|error| ApiError::internal(anyhow::anyhow!(error)))?;

    let state_cookie = match dto.state.as_deref() {
        Some(provided) if !provided.is_empty() => None,
        _ => Some(state),
    };
    Ok(AuthorizeResult {
        body: OAuthAuthorizeResponseDto { url },
        state_cookie,
        code_verifier_cookie: code_verifier,
    })
}

struct ProfileResult {
    raw: Map<String, Value>,
    sid: Option<String>,
    id_token: Option<String>,
}

async fn get_profile_and_sid(
    config: &AdminConfigOAuthDto,
    url: &str,
    expected_state: &str,
    code_verifier: &str,
) -> ApiResult<ProfileResult> {
    let client = get_client(config).await?;
    let verifier = client.supports_pkce().then_some(code_verifier);
    let result = async {
        let tokens = client
            .authorization_code_grant(url, expected_state, verifier)
            .await?;
        let raw = match &tokens.id_token_claims {
            Some(claims) if claims.contains_key("email") => {
                tracing::debug!(target: REPO_CONTEXT, "Using ID token claims instead of userinfo endpoint");
                claims.clone()
            }
            _ => client.fetch_userinfo(&tokens.access_token).await?,
        };
        if !claims_truthy(raw.get("sub")) {
            return Err("Unexpected profile response, no `sub`".to_owned());
        }
        let sid = tokens
            .id_token
            .as_ref()
            .and(tokens.id_token_claims.as_ref())
            .and_then(|claims| claims.get("sid"))
            .and_then(Value::as_str)
            .map(str::to_owned);
        Ok(ProfileResult {
            raw,
            sid,
            id_token: tokens.id_token,
        })
    }
    .await;
    result.map_err(|error: String| {
        if error.contains("unexpected JWT \"alg\" header parameter") {
            tracing::warn!(
                target: REPO_CONTEXT,
                "Algorithm mismatch. Make sure the signing algorithm is set correctly in the OAuth settings. Or, that you have specified a signing key in your OAuth provider."
            );
        }
        tracing::error!(target: REPO_CONTEXT, "OAuth login failed: {error}");
        ApiError::internal(anyhow::anyhow!("OAuth login failed: {error}"))
    })
}

fn claims_truthy(value: Option<&Value>) -> bool {
    crate::passkey::webauthn::is_truthy(value)
}

fn parse_claims(raw: &Map<String, Value>, config: &AdminConfigOAuthDto) -> ApiResult<OAuthProfile> {
    claims::parse_profile(
        raw,
        &ClaimNames {
            storage_label: &config.storage_label_claim,
            storage_quota: &config.storage_quota_claim,
            role: &config.role_claim,
            default_storage_quota: config.default_storage_quota,
        },
    )
    .map_err(|error| ApiError::internal(anyhow::anyhow!(error)))
}

fn require_state(dto: &OAuthCallbackDto, headers: &http::HeaderMap) -> ApiResult<(String, String)> {
    let state = dto
        .state
        .clone()
        .or_else(|| crate::auth::cookie_value(headers, "immich_oauth_state"))
        .filter(|state| !state.is_empty())
        .ok_or_else(|| ApiError::bad_request("OAuth state is missing"))?;
    let verifier = dto
        .code_verifier
        .clone()
        .or_else(|| crate::auth::cookie_value(headers, "immich_oauth_code_verifier"))
        .filter(|verifier| !verifier.is_empty())
        .ok_or_else(|| ApiError::bad_request("OAuth code verifier is missing"))?;
    Ok((state, verifier))
}

pub async fn callback(
    ctx: &Ctx,
    dto: OAuthCallbackDto,
    headers: &http::HeaderMap,
    details: &LoginDetails,
) -> ApiResult<LoginResponseDto> {
    let config = oauth_config(ctx).await?;
    require_enabled(&config)?;
    let (expected_state, code_verifier) = require_state(&dto, headers)?;

    let url = resolve_redirect_uri(&config, &dto.url);
    let profile_result =
        get_profile_and_sid(&config, &url, &expected_state, &code_verifier).await?;
    let profile = parse_claims(&profile_result.raw, &config)?;
    tracing::debug!(target: LOG_CONTEXT, "Logging in with OAuth: {}", serde_json::to_string(&profile_result.raw).unwrap_or_default());

    let mut user = oauth_repo::get_by_oauth_id(&ctx.db.api, &profile.sub).await?;

    if user.is_none()
        && let Some(email) = profile.email.as_deref().filter(|email| !email.is_empty())
        && let Some(email_user) = user_auth::get_by_email(&ctx.db.api, email).await?
    {
        if email_user
            .oauth_id
            .as_deref()
            .is_some_and(|oauth_id| !oauth_id.is_empty())
        {
            tracing::debug!(target: LOG_CONTEXT, "OAuth login conflict: email already linked to different account");
            return Err(ApiError::bad_request("OAuth authentication failed"));
        }
        user = Some(
            update_user(
                ctx,
                email_user.id,
                &oauth_repo::OAuthUserUpdate {
                    oauth_id: Some(Some(profile.sub.clone())),
                    ..Default::default()
                },
            )
            .await?,
        );
    }

    let is_admin = profile.is_admin_role == Some(true);
    if let Some(existing) = &user
        && profile.is_admin_role.is_some()
        && is_admin != existing.is_admin
    {
        user = Some(
            update_user(
                ctx,
                existing.id,
                &oauth_repo::OAuthUserUpdate {
                    is_admin: Some(is_admin),
                    ..Default::default()
                },
            )
            .await?,
        );
    }

    let user = match user {
        Some(user) => sync_claims(ctx, user, &profile, &config).await?,
        None => {
            if !config.auto_register {
                tracing::warn!(
                    target: LOG_CONTEXT,
                    "Unable to register {}/{}. User does not exist and auto registering is disabled. To enable set OAuth Auto Register to true in admin settings.",
                    profile.sub,
                    profile.email.as_deref().filter(|email| !email.is_empty()).unwrap_or("(no email)")
                );
                return Err(ApiError::bad_request("OAuth authentication failed"));
            }
            let Some(email) = profile.email.clone().filter(|email| !email.is_empty()) else {
                return Err(ApiError::bad_request(
                    "OAuth profile does not have an email address",
                ));
            };
            tracing::info!(target: LOG_CONTEXT, "Registering new user: {}/{}", profile.sub, email);
            create_user(
                ctx,
                oauth_repo::NewOAuthUser {
                    name: profile.display_name(),
                    email,
                    oauth_id: profile.sub.clone(),
                    quota_size_in_bytes: profile.initial_quota(),
                    storage_label: match &profile.storage_label {
                        Claim::Value(label) => Some(label.clone()),
                        _ => None,
                    },
                    is_admin,
                    cluster_group_id: Uuid::nil(),
                },
            )
            .await?
        }
    };

    if user.profile_image_path.is_empty()
        && let Some(picture) = profile
            .picture
            .as_deref()
            .filter(|picture| !picture.is_empty())
    {
        sync_profile_picture(ctx, &user, picture).await;
    }

    create_login_response(
        ctx,
        &user,
        details,
        profile_result.sid.as_deref(),
        profile_result.id_token.as_deref(),
    )
    .await
}

async fn update_user(
    ctx: &Ctx,
    id: Uuid,
    update: &oauth_repo::OAuthUserUpdate,
) -> ApiResult<user_auth::UserAdminRow> {
    Ok(oauth_repo::update_user(&ctx.db.api, id, update).await?)
}

async fn sync_claims(
    ctx: &Ctx,
    user: user_auth::UserAdminRow,
    profile: &OAuthProfile,
    config: &AdminConfigOAuthDto,
) -> ApiResult<user_auth::UserAdminRow> {
    let mut updates = oauth_repo::OAuthUserUpdate::default();
    if config.storage_label_claim != DEFAULT_STORAGE_LABEL_CLAIM
        && let Some(label) = profile.storage_label.as_option()
        && label.map(String::as_str) != user.storage_label.as_deref()
    {
        let duplicate = match label.filter(|label| !label.is_empty()) {
            Some(label) => oauth_repo::get_by_storage_label_id(&ctx.db.api, label).await?,
            None => None,
        };
        if duplicate.is_some_and(|id| id != user.id) {
            tracing::warn!(
                target: LOG_CONTEXT,
                "Unable to sync OAuth storage label for user {}: label already in use",
                user.id
            );
        } else {
            updates.storage_label = Some(label.cloned());
        }
    }
    if let Some(quota) = profile.quota_bytes.as_option()
        && quota.copied() != user.quota_size_in_bytes
    {
        updates.quota_size_in_bytes = Some(quota.copied());
    }
    if updates.storage_label.is_none() && updates.quota_size_in_bytes.is_none() {
        return Ok(user);
    }
    if updates
        .quota_size_in_bytes
        .is_some_and(|quota| quota.is_some_and(|quota| quota != 0))
    {
        user_repo::sync_usage(&ctx.db.api, Some(user.id)).await?;
    }
    updates.updated_at = Some(Utc::now());
    update_user(ctx, user.id, &updates).await
}

async fn create_user(
    ctx: &Ctx,
    mut user: oauth_repo::NewOAuthUser,
) -> ApiResult<user_auth::UserAdminRow> {
    if user_auth::get_by_email(&ctx.db.api, &user.email)
        .await?
        .is_some()
    {
        tracing::debug!(target: LOG_CONTEXT, "User creation rejected: user already exists");
        return Err(ApiError::bad_request("Email is not available"));
    }
    if !user.is_admin && user_repo::get_admin(&ctx.db.api).await?.is_none() {
        return Err(ApiError::bad_request(
            "The first registered account must the administrator.",
        ));
    }
    if let Some(label) = user.storage_label.as_mut()
        && !label.is_empty()
    {
        *label = immich_openapi::refine::sanitize_filename(label);
    }
    user.cluster_group_id = user_repo::create_cluster_group(&ctx.db.api).await?;
    let created = oauth_repo::create_user(&ctx.db.api, &user).await?;
    if user.is_admin {
        user_repo::set_setup_complete(&ctx.db.api).await?;
    }
    immich_core::telemetry::on_user_create();
    Ok(created)
}

async fn create_login_response(
    ctx: &Ctx,
    user: &user_auth::UserAdminRow,
    details: &LoginDetails,
    oauth_sid: Option<&str>,
    oauth_bearer_token: Option<&str>,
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
            oauth_sid,
            oauth_bearer_token,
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

async fn fetch_picture(url: &str) -> anyhow::Result<Vec<u8>> {
    if let Some(rest) = url.strip_prefix("data:") {
        let (meta, data) = rest
            .split_once(',')
            .ok_or_else(|| anyhow::anyhow!("fetch failed"))?;
        if meta.to_ascii_lowercase().ends_with(";base64") {
            let cleaned: String = data.chars().filter(|c| !c.is_ascii_whitespace()).collect();
            let decoded = percent_encoding::percent_decode_str(&cleaned).collect::<Vec<u8>>();
            return base64::engine::general_purpose::STANDARD
                .decode(decoded)
                .map_err(|_| anyhow::anyhow!("fetch failed"));
        }
        return Ok(percent_encoding::percent_decode_str(data).collect());
    }
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    let client = CLIENT.get_or_init(crate::http_client::with_default_timeouts);
    let response = client.get(url).send().await?;
    if !response.status().is_success() {
        return Err(anyhow::anyhow!(
            "Failed to fetch picture: {}",
            response.status().canonical_reason().unwrap_or_default()
        ));
    }
    Ok(response.bytes().await?.to_vec())
}

async fn sync_profile_picture(ctx: &Ctx, user: &user_auth::UserAdminRow, url: &str) {
    let result = async {
        let data = fetch_picture(url).await?;
        let input = std::env::temp_dir().join(format!("immich-oauth-picture-{}", Uuid::new_v4()));
        tokio::fs::write(&input, &data).await?;
        let generated = crate::user::profile_image::generate_profile_image(
            ctx,
            user.id,
            &input.to_string_lossy(),
        )
        .await;
        let _ = tokio::fs::remove_file(&input).await;
        let path = generated?;
        oauth_repo::update_user(
            &ctx.db.api,
            user.id,
            &oauth_repo::OAuthUserUpdate {
                profile_image_path: Some(path),
                profile_changed_at: Some(Utc::now()),
                ..Default::default()
            },
        )
        .await?;
        if !user.profile_image_path.is_empty() {
            crate::user::hooks::queue_file_delete(ctx, vec![user.profile_image_path.clone()])
                .await?;
        }
        anyhow::Ok(())
    }
    .await;
    if let Err(error) = result {
        tracing::warn!(target: LOG_CONTEXT, "Unable to sync oauth profile picture: {error}");
    }
}

pub async fn link(
    ctx: &Ctx,
    auth: &Auth,
    dto: OAuthCallbackDto,
    headers: &http::HeaderMap,
) -> ApiResult<UserAdminResponseDto> {
    let (expected_state, code_verifier) = require_state(&dto, headers)?;
    let config = oauth_config(ctx).await?;
    let result = get_profile_and_sid(&config, &dto.url, &expected_state, &code_verifier).await?;
    let profile = parse_claims(&result.raw, &config)?;
    if let Some(duplicate) = oauth_repo::get_by_oauth_id(&ctx.db.api, &profile.sub).await?
        && duplicate.id != auth.user.id
    {
        tracing::warn!(
            target: LOG_CONTEXT,
            "OAuth link account failed: sub is already linked to another user ({}).",
            duplicate.email
        );
        return Err(ApiError::bad_request(
            "This OAuth account has already been linked to another user.",
        ));
    }

    if let Some(session) = &auth.session
        && (result.sid.is_some() || result.id_token.is_some())
    {
        oauth_repo::update_session_oauth(
            &ctx.db.api,
            session.id,
            result.sid.as_deref().map(Some),
            result.id_token.as_deref().map(Some),
        )
        .await?;
    }

    let user = update_user(
        ctx,
        auth.user.id,
        &oauth_repo::OAuthUserUpdate {
            oauth_id: Some(Some(profile.sub)),
            ..Default::default()
        },
    )
    .await?;
    send_my_user(ctx, auth.user.id);
    Ok(map_user_admin(&user))
}

fn send_my_user(ctx: &Ctx, user_id: Uuid) {
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![user_id],
            changed: vec![paths::my_user()],
            deleted: vec![],
        },
    );
}

pub async fn unlink(ctx: &Ctx, auth: &Auth) -> ApiResult<UserAdminResponseDto> {
    if let Some(session) = &auth.session {
        oauth_repo::update_session_oauth(&ctx.db.api, session.id, Some(None), Some(None)).await?;
    }
    let user = update_user(
        ctx,
        auth.user.id,
        &oauth_repo::OAuthUserUpdate {
            oauth_id: Some(None),
            ..Default::default()
        },
    )
    .await?;
    send_my_user(ctx, auth.user.id);
    Ok(map_user_admin(&user))
}

pub async fn get_logout_endpoint(ctx: &Ctx) -> ApiResult<Option<String>> {
    let config = oauth_config(ctx).await?;
    if !config.enabled {
        return Ok(None);
    }
    if !config.end_session_endpoint.is_empty() {
        return Ok(Some(config.end_session_endpoint.clone()));
    }
    Ok(get_client(&config).await?.end_session_endpoint())
}

struct CachedJwks {
    fetched: Instant,
    keys: Vec<Value>,
}

fn jwks_cache() -> &'static Mutex<HashMap<String, CachedJwks>> {
    static CACHE: OnceLock<Mutex<HashMap<String, CachedJwks>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

async fn fetch_jwks(uri: &str) -> Result<Vec<Value>, String> {
    let response = client::http()
        .get(uri)
        .header(
            reqwest::header::ACCEPT,
            "application/json, application/jwk-set+json",
        )
        .timeout(JWKS_TIMEOUT)
        .send()
        .await
        .map_err(|error| error.to_string())?;
    if response.status().as_u16() != 200 {
        return Err("Expected 200 OK from the JSON Web Key Set HTTP response".to_owned());
    }
    let body: Value = response.json().await.map_err(|error| error.to_string())?;
    match body.get("keys") {
        Some(Value::Array(keys)) if keys.iter().all(Value::is_object) => Ok(keys.clone()),
        _ => Err("JSON Web Key Set malformed".to_owned()),
    }
}

async fn jwks_keys(uri: &str, refresh_if_older_than: Duration) -> Result<Vec<Value>, String> {
    let cached = jwks_cache().lock().ok().and_then(|cache| {
        cache
            .get(uri)
            .filter(|entry| entry.fetched.elapsed() < refresh_if_older_than)
            .map(|entry| entry.keys.clone())
    });
    if let Some(keys) = cached {
        return Ok(keys);
    }
    let keys = fetch_jwks(uri).await?;
    if let Ok(mut cache) = jwks_cache().lock() {
        cache.insert(
            uri.to_owned(),
            CachedJwks {
                fetched: Instant::now(),
                keys: keys.clone(),
            },
        );
    }
    Ok(keys)
}

async fn verify_logout_token(
    config: &AdminConfigOAuthDto,
    token: &str,
) -> Result<Map<String, Value>, String> {
    let client = client::discover(config).await?;
    let algorithm = client.signing_alg.clone();
    let jws = jwt::decode(token)?;
    jwt::check_jose_header(&jws.header, &algorithm)?;
    let data = jws.signing_input.as_bytes();
    let verified = if algorithm.starts_with("HS") {
        jwt::verify_hmac(
            &algorithm,
            config.client_secret.as_bytes(),
            data,
            &jws.signature,
        )
    } else {
        let uri = client.jwks_uri().ok_or("Unable to get JWKS URI")?;
        let kid = jws.header.get("kid").and_then(Value::as_str);
        let mut keys = jwks_keys(&uri, JWKS_MAX_AGE).await?;
        if jwt::select_keys(&keys, &algorithm, kid).is_empty() {
            keys = jwks_keys(&uri, JWKS_COOLDOWN).await?;
        }
        let candidates = jwt::select_keys(&keys, &algorithm, kid);
        if candidates.is_empty() {
            return Err("no applicable key found in the JSON Web Key Set".to_owned());
        }
        candidates
            .into_iter()
            .any(|jwk| jwt::verify_with_jwk(jwk, &algorithm, data, &jws.signature))
    };
    if !verified {
        return Err("signature verification failed".to_owned());
    }
    jwt::validate_logout_claims(&jws.claims, &client.issuer, &config.client_id)?;
    Ok(jws.claims)
}

pub async fn backchannel_logout(ctx: &Ctx, dto: OAuthBackchannelLogoutDto) -> ApiResult<()> {
    let config = oauth_config(ctx).await?;
    if !config.enabled {
        return Err(ApiError::bad_request(
            "Received backchannel logout request but OAuth is not enabled",
        ));
    }
    let claims = match verify_logout_token(&config, &dto.logout_token).await {
        Ok(claims) => claims,
        Err(error) => {
            tracing::error!(target: LOG_CONTEXT, "Error backchannel logout: Error validating JWT logout token: {error}");
            return Err(ApiError::bad_request(
                "Error backchannel logout: token validation failed",
            ));
        }
    };
    let as_text = |value: Option<&Value>| match value {
        Some(Value::String(text)) if !text.is_empty() => Some(text.clone()),
        Some(value) if claims_truthy(Some(value)) => Some(value.to_string()),
        _ => None,
    };
    let sub = as_text(claims.get("sub"));
    let sid = as_text(claims.get("sid"));
    if sub.is_none() && sid.is_none() {
        return Err(ApiError::bad_request(
            "Invalid logout token: it must contain either a sub or a sid claim",
        ));
    }
    let deleted =
        oauth_repo::invalidate_sessions(&ctx.db.api, sid.as_deref(), sub.as_deref()).await?;
    for session_id in deleted {
        events::session_deleted(ctx, session_id);
    }
    Ok(())
}
