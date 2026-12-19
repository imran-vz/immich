use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

const TOKEN_LIFETIME_SECONDS: i64 = 4 * 60 * 60;
const SECRET_BYTES: usize = 64;

pub fn generate_secret() -> String {
    hex::encode(immich_core::crypto::random_bytes(SECRET_BYTES))
}

pub fn sign_jwt(secret: &str, username: &str, issued_at: i64) -> anyhow::Result<String> {
    let header = URL_SAFE_NO_PAD.encode(br#"{"alg":"HS256"}"#);
    let payload = serde_json::json!({
        "username": username,
        "iat": issued_at,
        "exp": issued_at + TOKEN_LIFETIME_SECONDS,
    });
    let payload = URL_SAFE_NO_PAD.encode(payload.to_string());
    let signing_input = format!("{header}.{payload}");
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes())
        .map_err(|error| anyhow::anyhow!("{error}"))?;
    mac.update(signing_input.as_bytes());
    let signature = URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());
    Ok(format!("{signing_input}.{signature}"))
}

pub fn login_url(base_url: &str, secret: &str) -> anyhow::Result<String> {
    let token = sign_jwt(secret, "cli-admin", chrono::Utc::now().timestamp())?;
    Ok(format!("{base_url}/maintenance?token={token}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signs_like_jose() {
        let token = sign_jwt("secret", "cli-admin", 1_797_625_980).ok();
        let token = token.unwrap_or_default();
        let parts: Vec<&str> = token.split('.').collect();
        assert_eq!(parts.len(), 3);
        assert_eq!(parts[0], "eyJhbGciOiJIUzI1NiJ9");
        assert_eq!(
            parts[1],
            "eyJ1c2VybmFtZSI6ImNsaS1hZG1pbiIsImlhdCI6MTc5NzYyNTk4MCwiZXhwIjoxNzk3NjQwMzgwfQ"
        );
        assert_eq!(generate_secret().len(), 128);
    }
}
