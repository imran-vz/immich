use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hmac::{KeyInit, Mac};
use serde_json::{Value, json};

use crate::Orchestrator;
use crate::consts::{REPOSITORY_DEFAULT_CLOUD_UUID, SESSION_TTL_MS};
use crate::enums::CookieName;
use crate::error::{FutoError, FutoResult};
use crate::js;

type HmacSha256 = hmac::Hmac<sha2::Sha256>;

fn sign(secret: &[u8], input: &str) -> FutoResult<String> {
    let mut mac =
        HmacSha256::new_from_slice(secret).map_err(|error| FutoError::error(error.to_string()))?;
    mac.update(input.as_bytes());
    Ok(URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes()))
}

pub fn issue_jwt(secret: &[u8], subject: &str, now_seconds: i64) -> FutoResult<String> {
    let header = URL_SAFE_NO_PAD.encode(js::stringify(&json!({ "alg": "HS256", "typ": "JWT" })));
    let payload = URL_SAFE_NO_PAD.encode(js::stringify(&json!({
        "iat": now_seconds,
        "exp": now_seconds + SESSION_TTL_MS / 1000,
        "sub": subject,
    })));
    let input = format!("{header}.{payload}");
    let signature = sign(secret, &input)?;
    Ok(format!("{input}.{signature}"))
}

pub fn verify_jwt(secret: &[u8], token: &str, subject: &str, now_seconds: i64) -> bool {
    let parts: Vec<&str> = token.split('.').collect();
    let [header, payload, signature] = parts.as_slice() else {
        return false;
    };
    let Ok(expected) = sign(secret, &format!("{header}.{payload}")) else {
        return false;
    };
    if expected != *signature {
        return false;
    }
    let Ok(header) = URL_SAFE_NO_PAD.decode(header) else {
        return false;
    };
    let Ok(header) = serde_json::from_slice::<Value>(&header) else {
        return false;
    };
    if js::get_str(&header, "alg") != Some("HS256") {
        return false;
    }
    let Ok(payload) = URL_SAFE_NO_PAD.decode(payload) else {
        return false;
    };
    let Ok(payload) = serde_json::from_slice::<Value>(&payload) else {
        return false;
    };
    if let Some(exp) = payload.get("exp").and_then(Value::as_f64) {
        #[allow(clippy::cast_precision_loss)]
        let now = now_seconds as f64;
        if now >= exp {
            return false;
        }
    }
    if let Some(nbf) = payload.get("nbf").and_then(Value::as_f64) {
        #[allow(clippy::cast_precision_loss)]
        let now = now_seconds as f64;
        if now < nbf {
            return false;
        }
    }
    js::get_str(&payload, "sub") == Some(subject)
}

pub fn parse_cookie(header: &str, name: &str) -> Option<String> {
    for pair in header.split(';') {
        let Some((key, value)) = pair.split_once('=') else {
            continue;
        };
        if key.trim() != name {
            continue;
        }
        let value = value.trim();
        let value = value
            .strip_prefix('"')
            .and_then(|value| value.strip_suffix('"'))
            .unwrap_or(value);
        return Some(
            percent_encoding::percent_decode_str(value)
                .decode_utf8()
                .map_or_else(|_| value.to_owned(), |decoded| decoded.into_owned()),
        );
    }
    None
}

fn now_seconds() -> i64 {
    js::now_ms() / 1000
}

impl Orchestrator {
    pub async fn session_cloud_configuration(&self) -> FutoResult<Value> {
        let cloud = self.backend_repo_get(REPOSITORY_DEFAULT_CLOUD_UUID).await?;
        Ok(match cloud {
            Some(cloud) if js::get_str(&cloud.configuration, "type") == Some("yucca") => {
                cloud.configuration
            }
            _ => Value::Null,
        })
    }

    pub fn session_is_enabled(&self) -> bool {
        self.config().require_session
    }

    pub fn session_is_required(&self, configuration: &Value) -> bool {
        if !self.session_is_enabled() {
            return false;
        }
        !configuration.is_null()
    }

    pub async fn session_issue(&self, user_id: &str) -> FutoResult<String> {
        let secret = self.get_session_secret().await?;
        issue_jwt(&secret, user_id, now_seconds())
    }

    pub async fn session_verify(
        &self,
        token: Option<&str>,
        configuration: &Value,
    ) -> FutoResult<Option<Value>> {
        let claimed = configuration
            .get("userId")
            .filter(|value| js::truthy(value))
            .map(js::to_string);
        let (Some(token), Some(claimed)) = (token.filter(|token| !token.is_empty()), claimed)
        else {
            return Ok(None);
        };
        let secret = self.get_session_secret().await?;
        if !verify_jwt(&secret, token, &claimed, now_seconds()) {
            return Ok(None);
        }
        Ok(Some(json!({ "userId": claimed })))
    }

    pub async fn session_authenticate(&self, token: Option<&str>) -> FutoResult<Value> {
        let configuration = self.session_cloud_configuration().await?;
        self.session_verify(token, &configuration)
            .await?
            .ok_or_else(|| FutoError::unauthorized("Session token is invalid or expired"))
    }

    pub async fn session_from_cookie_header(
        &self,
        header: Option<&str>,
        configuration: &Value,
    ) -> FutoResult<Option<Value>> {
        let Some(header) = header.filter(|header| !header.is_empty()) else {
            return Ok(None);
        };
        let token = parse_cookie(header, CookieName::SessionToken.as_str());
        self.session_verify(token.as_deref(), configuration).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn issues_and_verifies_tokens() {
        let secret = [7u8; 32];
        let token = issue_jwt(&secret, "user-1", 1_000).unwrap_or_default();
        assert!(verify_jwt(&secret, &token, "user-1", 1_001));
        assert!(!verify_jwt(&secret, &token, "user-2", 1_001));
        assert!(!verify_jwt(
            &secret,
            &token,
            "user-1",
            1_000 + SESSION_TTL_MS / 1000
        ));
        assert!(!verify_jwt(&[8u8; 32], &token, "user-1", 1_001));
    }

    #[test]
    fn parses_cookies() {
        assert_eq!(
            parse_cookie("a=1; sdk-session=x%20y", "sdk-session").as_deref(),
            Some("x y")
        );
        assert_eq!(parse_cookie("a=1", "sdk-session"), None);
    }
}
