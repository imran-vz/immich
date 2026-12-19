pub mod attestation;
#[cfg(test)]
pub mod authenticator;
pub mod cose;
#[cfg(test)]
mod live_tests;
pub mod signature;
pub mod webauthn;

use std::collections::HashMap;
use std::sync::OnceLock;

use chrono::{Duration, Utc};
use immich_core::{ApiError, ApiResult};
use immich_db::repos::{auth_challenge, passkey as passkey_repo, user_auth};
use immich_openapi::js::JsDate;
use immich_openapi::{
    AdminConfigPasskeyDto, LoginResponseDto, PasskeyAuthenticationFinishDto,
    PasskeyAuthenticationOptionsDto, PasskeyRegistrationFinishDto, PasskeyRegistrationOptionsDto,
    PasskeyResponseDto, PasskeyUpdateDto, Permission,
};
use serde_json::Value;
use uuid::Uuid;

use crate::access::require_access;
use crate::auth::Auth;
use crate::auth_flows::{self, LoginDetails};
use crate::ctx::Ctx;
use crate::resource::{self, ResourceEvent, paths};

const LOG_CONTEXT: &str = "PasskeyService";
const RP_NAME: &str = "Immich";
const CHALLENGE_TTL: Duration = Duration::minutes(5);
const AAGUIDS_JSON: &str = include_str!("passkey/aaguids.json");

fn aaguid_names() -> &'static HashMap<String, String> {
    static NAMES: OnceLock<HashMap<String, String>> = OnceLock::new();
    NAMES.get_or_init(|| serde_json::from_str(AAGUIDS_JSON).unwrap_or_default())
}

pub fn aaguid_name(aaguid: &str) -> Option<&'static str> {
    aaguid_names().get(aaguid).map(String::as_str)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelyingParty {
    pub origin: String,
    pub rp_id: String,
}

fn hostname(url: &url::Url) -> String {
    match url.host() {
        Some(url::Host::Ipv6(address)) => format!("[{address}]"),
        Some(host) => host.to_string(),
        None => String::new(),
    }
}

pub fn get_relying_party(
    config: &AdminConfigPasskeyDto,
    origin: Option<&str>,
) -> ApiResult<RelyingParty> {
    let origin = origin
        .filter(|origin| !origin.is_empty())
        .ok_or_else(|| ApiError::bad_request("Origin header is missing"))?;
    let host = url::Url::parse(origin)
        .map(|url| hostname(&url))
        .map_err(|_| ApiError::bad_request("Origin header is invalid"))?;

    let Some(domain) = config.domain.as_deref().filter(|domain| !domain.is_empty()) else {
        return Ok(RelyingParty {
            origin: origin.to_owned(),
            rp_id: host,
        });
    };

    let rp_id = url::Url::parse(domain)
        .map(|url| hostname(&url))
        .map_err(ApiError::internal)?;
    let trusted = config.additional_domains.iter().any(|value| {
        url::Url::parse(value)
            .map(|url| url.origin().ascii_serialization() == origin)
            .unwrap_or(false)
    });
    if host != rp_id && !trusted {
        return Err(ApiError::bad_request("Origin is not trusted"));
    }
    Ok(RelyingParty {
        origin: origin.to_owned(),
        rp_id,
    })
}

async fn require_enabled(ctx: &Ctx) -> ApiResult<AdminConfigPasskeyDto> {
    let config = ctx.config.config_uncached().await?;
    if !config.dto.passkey.enabled {
        return Err(ApiError::bad_request("Passkeys are disabled"));
    }
    Ok(config.dto.passkey.clone())
}

fn require_session(auth: &Auth) -> ApiResult<()> {
    if auth.session.is_none() {
        return Err(ApiError::bad_request(
            "This endpoint can only be used with a session token",
        ));
    }
    Ok(())
}

fn into_options(value: Value) -> ApiResult<indexmap::IndexMap<String, Value>> {
    match value {
        Value::Object(map) => Ok(map.into_iter().collect()),
        _ => Err(ApiError::internal(anyhow::anyhow!(
            "unexpected options value"
        ))),
    }
}

pub fn map_passkey(passkey: &passkey_repo::PasskeyRow) -> PasskeyResponseDto {
    PasskeyResponseDto {
        id: passkey.id,
        name: passkey.name.clone(),
        created_at: JsDate::from_utc(passkey.created_at),
        updated_at: JsDate::from_utc(passkey.updated_at),
        used_at: passkey.used_at.map(JsDate::from_utc),
    }
}

pub async fn start_registration(
    ctx: &Ctx,
    auth: &Auth,
    origin: Option<&str>,
) -> ApiResult<PasskeyRegistrationOptionsDto> {
    require_session(auth)?;
    let config = require_enabled(ctx).await?;
    let party = get_relying_party(&config, origin)?;
    let passkeys = passkey_repo::search(&ctx.db.api, None, Some(auth.user.id)).await?;

    let challenge = webauthn::generate_challenge();
    let user_id = auth.user.id.to_string();
    let options = webauthn::registration_options(webauthn::RegistrationOptionsInput {
        challenge: &challenge,
        rp_name: RP_NAME,
        rp_id: &party.rp_id,
        user_id: user_id.as_bytes(),
        user_name: &auth.user.email,
        user_display_name: &auth.user.name,
        exclude_credentials: passkeys
            .into_iter()
            .map(|passkey| (passkey.credential_id, passkey.transports))
            .collect(),
    })
    .map_err(|error| ApiError::internal(anyhow::anyhow!(error)))?;

    auth_challenge::create(
        &ctx.db.api,
        &auth_challenge::NewAuthChallenge {
            challenge_type: auth_challenge::TYPE_PASSKEY_REGISTRATION,
            challenge: &challenge,
            user_id: Some(auth.user.id),
            code_challenge: None,
            expires_at: Utc::now() + CHALLENGE_TTL,
        },
    )
    .await?;

    into_options(options)
}

fn transports_of(value: Option<Value>) -> Vec<String> {
    match value {
        Some(Value::Array(items)) => items
            .into_iter()
            .filter_map(|item| match item {
                Value::String(text) => Some(text),
                Value::Null => None,
                other => Some(other.to_string()),
            })
            .collect(),
        _ => Vec::new(),
    }
}

pub async fn finish_registration(
    ctx: &Ctx,
    auth: &Auth,
    dto: PasskeyRegistrationFinishDto,
    origin: Option<&str>,
    details: &LoginDetails,
) -> ApiResult<PasskeyResponseDto> {
    require_session(auth)?;
    let config = require_enabled(ctx).await?;
    let party = get_relying_party(&config, origin)?;
    let user_id = auth.user.id;

    let consume = |challenge: String| async move {
        let record = auth_challenge::consume(
            &ctx.db.api,
            auth_challenge::TYPE_PASSKEY_REGISTRATION,
            &challenge,
            None,
            Utc::now(),
        )
        .await
        .map_err(|error| error.to_string())?;
        Ok(record.and_then(|record| record.user_id) == Some(user_id))
    };

    let result =
        webauthn::verify_registration(&dto.response, consume, &party.origin, &party.rp_id).await;
    let info = match result {
        Ok(Some(info)) => info,
        Ok(None) => return Err(ApiError::bad_request("Passkey registration failed")),
        Err(error) => {
            tracing::warn!(
                target: LOG_CONTEXT,
                "Passkey registration failed for user {user_id}: {error}"
            );
            return Err(ApiError::bad_request("Passkey registration failed"));
        }
    };

    if passkey_repo::get_by_credential_id(&ctx.db.api, &info.credential_id)
        .await?
        .is_some()
    {
        return Err(ApiError::bad_request("Passkey is already registered"));
    }

    let device_name = [details.device_type.as_str(), details.device_os.as_str()]
        .into_iter()
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>()
        .join(" on ");
    let name = dto
        .name
        .as_deref()
        .filter(|name| !name.is_empty())
        .or_else(|| aaguid_name(&info.aaguid))
        .or(Some(device_name.as_str()).filter(|name| !name.is_empty()))
        .unwrap_or("Passkey")
        .to_owned();

    let transports = transports_of(info.transports.clone());
    let passkey = passkey_repo::create(
        &ctx.db.api,
        &passkey_repo::NewPasskey {
            user_id,
            name: &name,
            credential_id: &info.credential_id,
            public_key: &info.public_key,
            counter: i64::from(info.counter),
            transports: &transports,
            backed_up: info.backed_up,
            device_type: info.device_type,
        },
    )
    .await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![user_id],
            changed: vec![paths::passkeys()],
            deleted: vec![],
        },
    );

    Ok(map_passkey(&passkey))
}

pub async fn start_authentication(
    ctx: &Ctx,
    origin: Option<&str>,
) -> ApiResult<PasskeyAuthenticationOptionsDto> {
    let config = require_enabled(ctx).await?;
    let party = get_relying_party(&config, origin)?;
    let challenge = webauthn::generate_challenge();
    let options = webauthn::authentication_options(&party.rp_id, &challenge);

    auth_challenge::create(
        &ctx.db.api,
        &auth_challenge::NewAuthChallenge {
            challenge_type: auth_challenge::TYPE_PASSKEY_AUTHENTICATION,
            challenge: &challenge,
            user_id: None,
            code_challenge: None,
            expires_at: Utc::now() + CHALLENGE_TTL,
        },
    )
    .await?;

    into_options(options)
}

fn invalid_passkey() -> ApiError {
    ApiError::unauthorized("Invalid passkey")
}

pub async fn finish_authentication(
    ctx: &Ctx,
    dto: PasskeyAuthenticationFinishDto,
    origin: Option<&str>,
    details: &LoginDetails,
) -> ApiResult<LoginResponseDto> {
    let config = require_enabled(ctx).await?;
    let party = get_relying_party(&config, origin)?;

    let passkey = passkey_repo::get_by_credential_id(&ctx.db.api, &dto.response.id).await?;
    let user_id = dto
        .response
        .response
        .user_handle
        .as_deref()
        .filter(|handle| !handle.is_empty())
        .map(|handle| {
            String::from_utf8_lossy(&webauthn::decode_lenient_base64url(handle)).into_owned()
        })
        .filter(|user_id| !user_id.is_empty());
    let passkey = match passkey {
        Some(passkey)
            if user_id
                .as_deref()
                .is_none_or(|user_id| user_id == passkey.user_id.to_string()) =>
        {
            passkey
        }
        _ => {
            tracing::warn!(
                target: LOG_CONTEXT,
                "Failed passkey login attempt from ip address {}",
                details.client_ip
            );
            return Err(invalid_passkey());
        }
    };

    let response = serde_json::to_value(&dto.response).map_err(ApiError::internal)?;
    let consume = |challenge: String| async move {
        let record = auth_challenge::consume(
            &ctx.db.api,
            auth_challenge::TYPE_PASSKEY_AUTHENTICATION,
            &challenge,
            None,
            Utc::now(),
        )
        .await
        .map_err(|error| error.to_string())?;
        Ok(record.is_some())
    };
    let result = webauthn::verify_authentication(
        &response,
        consume,
        &party.origin,
        &party.rp_id,
        webauthn::StoredCredential {
            public_key: &passkey.public_key,
            counter: passkey.counter,
        },
    )
    .await;
    let new_counter = match result {
        Ok(Some(counter)) => counter,
        Ok(None) => return Err(invalid_passkey()),
        Err(error) => {
            tracing::warn!(
                target: LOG_CONTEXT,
                "Failed passkey login attempt from ip address {}: {error}",
                details.client_ip
            );
            return Err(invalid_passkey());
        }
    };

    let user = user_auth::get(&ctx.db.api, passkey.user_id)
        .await?
        .ok_or_else(invalid_passkey)?;

    passkey_repo::update_usage(&ctx.db.api, passkey.id, i64::from(new_counter), Utc::now()).await?;

    auth_flows::create_login_response(ctx, &user, details).await
}

pub async fn search(
    ctx: &Ctx,
    auth: &Auth,
    id: Option<Uuid>,
) -> ApiResult<Vec<PasskeyResponseDto>> {
    let passkeys = passkey_repo::search(&ctx.db.api, id, Some(auth.user.id)).await?;
    Ok(passkeys.iter().map(map_passkey).collect())
}

pub async fn get(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<PasskeyResponseDto> {
    require_access(ctx, auth, Permission::PasskeyRead, &[id]).await?;
    let passkey = passkey_repo::get(&ctx.db.api, id)
        .await?
        .ok_or_else(|| ApiError::bad_request("Passkey not found"))?;
    Ok(map_passkey(&passkey))
}

pub async fn update(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    dto: PasskeyUpdateDto,
) -> ApiResult<PasskeyResponseDto> {
    require_access(ctx, auth, Permission::PasskeyUpdate, &[id]).await?;
    let passkey = passkey_repo::update_name(&ctx.db.api, id, dto.name.as_deref()).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user.id],
            changed: vec![paths::passkey(id)],
            deleted: vec![],
        },
    );
    Ok(map_passkey(&passkey))
}

pub async fn delete(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<()> {
    require_access(ctx, auth, Permission::PasskeyDelete, &[id]).await?;
    passkey_repo::delete(&ctx.db.api, id).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user.id],
            changed: vec![],
            deleted: vec![paths::passkey(id)],
        },
    );
    Ok(())
}

pub fn well_known_origins(config: &AdminConfigPasskeyDto) -> Option<Result<Vec<String>, String>> {
    let domain = config
        .domain
        .as_deref()
        .filter(|domain| !domain.is_empty())?;
    if !config.enabled {
        return None;
    }
    Some(
        std::iter::once(domain)
            .chain(config.additional_domains.iter().map(String::as_str))
            .map(|value| {
                url::Url::parse(value)
                    .map(|url| url.origin().ascii_serialization())
                    .map_err(|error| error.to_string())
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(domain: Option<&str>, additional: &[&str]) -> AdminConfigPasskeyDto {
        AdminConfigPasskeyDto {
            enabled: true,
            domain: domain.map(str::to_owned),
            additional_domains: additional.iter().map(|value| (*value).to_owned()).collect(),
        }
    }

    #[test]
    fn relying_party_rules() {
        let cfg = config(None, &[]);
        assert!(get_relying_party(&cfg, None).is_err());
        assert!(get_relying_party(&cfg, Some("not a url")).is_err());
        assert_eq!(
            get_relying_party(&cfg, Some("http://localhost:2283")).expect("test fixture"),
            RelyingParty {
                origin: "http://localhost:2283".to_owned(),
                rp_id: "localhost".to_owned()
            }
        );
        let cfg = config(
            Some("https://photos.example.com"),
            &["https://other.example.org"],
        );
        assert_eq!(
            get_relying_party(&cfg, Some("https://photos.example.com"))
                .expect("test fixture")
                .rp_id,
            "photos.example.com"
        );
        assert!(get_relying_party(&cfg, Some("https://other.example.org")).is_ok());
        assert!(get_relying_party(&cfg, Some("https://evil.example.net")).is_err());
    }

    #[test]
    fn aaguid_names_load() {
        assert_eq!(
            aaguid_name("fbfc3007-154e-4ecc-8c0b-6e020557d7bd"),
            Some("Apple Passwords")
        );
        assert_eq!(aaguid_name("00000000-0000-0000-0000-000000000000"), None);
    }

    #[test]
    fn well_known() {
        let cfg = config(
            Some("https://photos.example.com/"),
            &["https://b.example.com:8443/x"],
        );
        assert_eq!(
            well_known_origins(&cfg)
                .expect("test fixture")
                .expect("test fixture"),
            vec![
                "https://photos.example.com".to_owned(),
                "https://b.example.com:8443".to_owned()
            ]
        );
        assert!(well_known_origins(&config(None, &[])).is_none());
    }
}
