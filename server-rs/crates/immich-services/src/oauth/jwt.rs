use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::{Map, Value};

use crate::passkey::signature::{self, Curve, Hash};

pub fn now_seconds() -> f64 {
    let now = chrono::Utc::now();
    now.timestamp() as f64
}

fn b64u(value: &str) -> Result<Vec<u8>, String> {
    URL_SAFE_NO_PAD
        .decode(value.trim_end_matches('='))
        .map_err(|error| error.to_string())
}

fn json_object(bytes: &[u8], label: &str) -> Result<Map<String, Value>, String> {
    let value: Value = serde_json::from_slice(bytes)
        .map_err(|_| format!("failed to parse JWT {label} body as base64url encoded JSON"))?;
    match value {
        Value::Object(map) => Ok(map),
        _ => Err(format!("JWT {label} must be a top level object")),
    }
}

#[derive(Debug, Clone)]
pub struct Jws {
    pub header: Map<String, Value>,
    pub claims: Map<String, Value>,
    pub signing_input: String,
    pub signature: Vec<u8>,
}

pub fn decode(token: &str) -> Result<Jws, String> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() == 5 {
        return Err("JWE decryption is not configured".to_owned());
    }
    if parts.len() != 3 {
        return Err("Invalid JWT".to_owned());
    }
    let header = json_object(
        &b64u(parts[0]).map_err(|_| "failed to parse JWT Header")?,
        "Header",
    )?;
    let claims = json_object(
        &b64u(parts[1]).map_err(|_| "failed to parse JWT Payload")?,
        "Payload",
    )?;
    Ok(Jws {
        header,
        claims,
        signing_input: format!("{}.{}", parts[0], parts[1]),
        signature: b64u(parts[2]).unwrap_or_default(),
    })
}

pub enum AlgCheck<'a> {
    Exact(&'a str),
    OneOf(&'a [Value]),
    Missing,
}

pub fn check_alg(header: &Map<String, Value>, check: AlgCheck<'_>) -> Result<(), String> {
    let alg = header.get("alg");
    let ok = match check {
        AlgCheck::Exact(expected) => alg.and_then(Value::as_str) == Some(expected),
        AlgCheck::OneOf(list) => alg.is_some_and(|alg| list.contains(alg)),
        AlgCheck::Missing => {
            return Err(
                "missing client or server configuration to verify used JWT \"alg\" header parameter"
                    .to_owned(),
            );
        }
    };
    if !ok {
        return Err("unexpected JWT \"alg\" header parameter".to_owned());
    }
    if header.contains_key("crit") {
        return Err("no JWT \"crit\" header parameter extensions are supported".to_owned());
    }
    Ok(())
}

fn is_number(value: Option<&Value>) -> bool {
    matches!(value, Some(Value::Number(_)))
}

fn number(value: Option<&Value>) -> f64 {
    value.and_then(Value::as_f64).unwrap_or(f64::NAN)
}

pub fn validate_timestamps(claims: &Map<String, Value>, tolerance: f64) -> Result<(), String> {
    let now = now_seconds();
    if let Some(exp) = claims.get("exp") {
        if !is_number(Some(exp)) {
            return Err("unexpected JWT \"exp\" (expiration time) claim type".to_owned());
        }
        if number(Some(exp)) <= now - tolerance {
            return Err("unexpected JWT \"exp\" (expiration time) claim value".to_owned());
        }
    }
    if claims.get("iat").is_some_and(|iat| !iat.is_number()) {
        return Err("unexpected JWT \"iat\" (issued at) claim type".to_owned());
    }
    if claims.get("iss").is_some_and(|iss| !iss.is_string()) {
        return Err("unexpected JWT \"iss\" (issuer) claim type".to_owned());
    }
    if let Some(nbf) = claims.get("nbf") {
        if !nbf.is_number() {
            return Err("unexpected JWT \"nbf\" (not before) claim type".to_owned());
        }
        if number(Some(nbf)) > now + tolerance {
            return Err("unexpected JWT \"nbf\" (not before) claim value".to_owned());
        }
    }
    if claims
        .get("aud")
        .is_some_and(|aud| !aud.is_string() && !aud.is_array())
    {
        return Err("unexpected JWT \"aud\" (audience) claim type".to_owned());
    }
    Ok(())
}

pub fn validate_audience(claims: &Map<String, Value>, client_id: &str) -> Result<(), String> {
    let ok = match claims.get("aud") {
        Some(Value::Array(values)) => values.iter().any(|value| value.as_str() == Some(client_id)),
        Some(Value::String(value)) => value == client_id,
        _ => false,
    };
    if ok {
        Ok(())
    } else {
        Err("unexpected JWT \"aud\" (audience) claim value".to_owned())
    }
}

pub fn validate_issuer(claims: &Map<String, Value>, issuer: &str) -> Result<(), String> {
    if claims.get("iss").and_then(Value::as_str) != Some(issuer) {
        return Err("unexpected JWT \"iss\" (issuer) claim value".to_owned());
    }
    Ok(())
}

pub const ID_TOKEN_TOLERANCE: f64 = 30.0;

pub fn validate_id_token(
    token: &str,
    signing_alg: &str,
    issuer: &str,
    client_id: &str,
) -> Result<Map<String, Value>, String> {
    let jws = decode(token)?;
    check_alg(&jws.header, AlgCheck::Exact(signing_alg))?;
    validate_timestamps(&jws.claims, ID_TOKEN_TOLERANCE)?;
    let claims = jws.claims;
    for claim in ["aud", "exp", "iat", "iss", "sub"] {
        if !claims.contains_key(claim) {
            return Err(format!("JWT \"{claim}\" claim missing"));
        }
    }
    validate_issuer(&claims, issuer)?;
    validate_audience(&claims, client_id)?;
    if !claims.get("sub").is_some_and(Value::is_string) {
        return Err("unexpected JWT \"sub\" claim type".to_owned());
    }
    if let Some(Value::Array(aud)) = claims.get("aud")
        && aud.len() != 1
    {
        match claims.get("azp") {
            None => {
                return Err(
                    "ID Token \"aud\" (audience) claim includes additional untrusted audiences"
                        .to_owned(),
                );
            }
            Some(azp) if azp.as_str() != Some(client_id) => {
                return Err("unexpected ID Token \"azp\" (authorized party) claim value".to_owned());
            }
            Some(_) => {}
        }
    }
    if let Some(auth_time) = claims.get("auth_time")
        && !auth_time
            .as_f64()
            .is_some_and(|value| value.is_finite() && value >= 0.0)
    {
        return Err("ID Token \"auth_time\" (authentication time) must be a number".to_owned());
    }
    if claims.contains_key("nonce") {
        return Err("unexpected ID Token \"nonce\" claim value".to_owned());
    }
    Ok(claims)
}

pub fn validate_userinfo_jwt(
    token: &str,
    check: AlgCheck<'_>,
    issuer: &str,
    client_id: &str,
) -> Result<Map<String, Value>, String> {
    let jws = decode(token)?;
    check_alg(&jws.header, check)?;
    validate_timestamps(&jws.claims, ID_TOKEN_TOLERANCE)?;
    if jws.claims.contains_key("aud") {
        validate_audience(&jws.claims, client_id)?;
    }
    if jws.claims.contains_key("iss") {
        validate_issuer(&jws.claims, issuer)?;
    }
    Ok(jws.claims)
}

pub fn kty_for_alg(alg: &str) -> Option<&'static str> {
    match alg {
        "RS256" | "RS384" | "RS512" | "PS256" | "PS384" | "PS512" => Some("RSA"),
        "ES256" | "ES384" | "ES512" => Some("EC"),
        "EdDSA" | "Ed25519" => Some("OKP"),
        "HS256" | "HS384" | "HS512" => Some("oct"),
        _ => None,
    }
}

pub fn select_keys<'a>(keys: &'a [Value], alg: &str, kid: Option<&str>) -> Vec<&'a Value> {
    let kty = kty_for_alg(alg);
    keys.iter()
        .filter(|jwk| {
            let field = |name: &str| jwk.get(name).and_then(Value::as_str);
            if kty.is_none() || field("kty") != kty {
                return false;
            }
            if let Some(kid) = kid
                && field("kid") != Some(kid)
            {
                return false;
            }
            if let Some(jwk_alg) = field("alg")
                && jwk_alg != alg
            {
                return false;
            }
            if let Some(usage) = field("use")
                && usage != "sig"
            {
                return false;
            }
            if let Some(Value::Array(ops)) = jwk.get("key_ops")
                && !ops.iter().any(|op| op.as_str() == Some("verify"))
            {
                return false;
            }
            match alg {
                "ES256" => field("crv") == Some("P-256"),
                "ES384" => field("crv") == Some("P-384"),
                "ES512" => field("crv") == Some("P-521"),
                "EdDSA" | "Ed25519" => field("crv") == Some("Ed25519"),
                _ => true,
            }
        })
        .collect()
}

fn hash_for(alg: &str) -> Option<Hash> {
    match &alg[alg.len().saturating_sub(3)..] {
        "256" => Some(Hash::Sha256),
        "384" => Some(Hash::Sha384),
        "512" => Some(Hash::Sha512),
        _ => None,
    }
}

pub fn verify_with_jwk(jwk: &Value, alg: &str, data: &[u8], sig: &[u8]) -> bool {
    let bytes = |name: &str| {
        jwk.get(name)
            .and_then(Value::as_str)
            .and_then(|value| b64u(value).ok())
    };
    match alg {
        "RS256" | "RS384" | "RS512" | "PS256" | "PS384" | "PS512" => {
            let (Some(n), Some(e), Some(hash)) = (bytes("n"), bytes("e"), hash_for(alg)) else {
                return false;
            };
            if alg.starts_with("RS") {
                signature::verify_rsa_pkcs1(&n, &e, hash, sig, data)
            } else {
                signature::verify_rsa_pss(&n, &e, hash, sig, data)
            }
        }
        "ES256" | "ES384" | "ES512" => {
            let curve = match alg {
                "ES256" => Curve::P256,
                "ES384" => Curve::P384,
                _ => Curve::P521,
            };
            let (Some(x), Some(y), Some(hash)) = (bytes("x"), bytes("y"), hash_for(alg)) else {
                return false;
            };
            if sig.len() != curve.coordinate_len() * 2 {
                return false;
            }
            signature::verify_ecdsa(curve, &x, &y, hash, sig, data)
        }
        "EdDSA" | "Ed25519" => bytes("x").is_some_and(|x| signature::verify_ed25519(&x, sig, data)),
        _ => false,
    }
}

pub fn verify_hmac(alg: &str, secret: &[u8], data: &[u8], sig: &[u8]) -> bool {
    hash_for(alg).is_some_and(|hash| signature::verify_hmac(hash, secret, sig, data))
}

pub const LOGOUT_EVENT: &str = "http://schemas.openid.net/event/backchannel-logout";
const LOGOUT_TOLERANCE: f64 = 5.0;
const LOGOUT_MAX_AGE: f64 = 120.0;

pub fn validate_logout_claims(
    claims: &Map<String, Value>,
    issuer: &str,
    client_id: &str,
) -> Result<(), String> {
    for claim in ["iat", "aud", "iss"] {
        if !claims.contains_key(claim) {
            return Err(format!("missing required \"{claim}\" claim"));
        }
    }
    if claims.get("iss").and_then(Value::as_str) != Some(issuer) {
        return Err("unexpected \"iss\" claim value".to_owned());
    }
    let audience_ok = match claims.get("aud") {
        Some(Value::String(aud)) => aud == client_id,
        Some(Value::Array(values)) => values.iter().any(|value| value.as_str() == Some(client_id)),
        _ => false,
    };
    if !audience_ok {
        return Err("unexpected \"aud\" claim value".to_owned());
    }
    let now = now_seconds();
    let iat = claims
        .get("iat")
        .and_then(Value::as_f64)
        .ok_or("\"iat\" claim must be a number")?;
    if let Some(nbf) = claims.get("nbf") {
        let nbf = nbf.as_f64().ok_or("\"nbf\" claim must be a number")?;
        if nbf > now + LOGOUT_TOLERANCE {
            return Err("\"nbf\" claim timestamp check failed".to_owned());
        }
    }
    if let Some(exp) = claims.get("exp") {
        let exp = exp.as_f64().ok_or("\"exp\" claim must be a number")?;
        if exp <= now - LOGOUT_TOLERANCE {
            return Err("\"exp\" claim timestamp check failed".to_owned());
        }
    }
    let age = now - iat;
    if age - LOGOUT_TOLERANCE > LOGOUT_MAX_AGE {
        return Err("\"iat\" claim timestamp check failed (too far in the past)".to_owned());
    }
    if age < -LOGOUT_TOLERANCE {
        return Err("\"iat\" claim timestamp check failed (it should be in the past)".to_owned());
    }
    let events_ok = match claims.get("events") {
        Some(Value::Object(events)) => {
            crate::passkey::webauthn::is_truthy(events.get(LOGOUT_EVENT))
        }
        Some(Value::Array(_)) => false,
        _ => false,
    };
    if !events_ok {
        return Err("Missing backchannel-logout event claim".to_owned());
    }
    if crate::passkey::webauthn::is_truthy(claims.get("nonce")) {
        return Err("Logout token must not contain a nonce".to_owned());
    }
    Ok(())
}

pub fn check_jose_header(header: &Map<String, Value>, alg: &str) -> Result<(), String> {
    if header.get("alg").and_then(Value::as_str) != Some(alg) {
        return Err("\"alg\" (Algorithm) Header Parameter value not allowed".to_owned());
    }
    if header.contains_key("crit") {
        return Err("Extension Header Parameter not recognized".to_owned());
    }
    if header
        .get("b64")
        .is_some_and(|b64| b64 != &Value::Bool(true))
    {
        return Err("Unsupported b64 header".to_owned());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn encode(header: &Value, claims: &Value) -> String {
        format!(
            "{}.{}.{}",
            URL_SAFE_NO_PAD.encode(header.to_string()),
            URL_SAFE_NO_PAD.encode(claims.to_string()),
            URL_SAFE_NO_PAD.encode(b"sig")
        )
    }

    fn id_claims() -> Value {
        let now = now_seconds() as i64;
        json!({ "iss": "https://issuer", "aud": "client", "sub": "1", "iat": now, "exp": now + 60 })
    }

    #[test]
    fn id_token_validation() {
        let token = encode(&json!({ "alg": "RS256" }), &id_claims());
        assert!(validate_id_token(&token, "RS256", "https://issuer", "client").is_ok());
        assert!(validate_id_token(&token, "HS256", "https://issuer", "client").is_err());
        assert!(validate_id_token(&token, "RS256", "https://other", "client").is_err());
        assert!(validate_id_token(&token, "RS256", "https://issuer", "other").is_err());
        let mut claims = id_claims();
        claims["nonce"] = json!("x");
        let token = encode(&json!({ "alg": "RS256" }), &claims);
        assert!(validate_id_token(&token, "RS256", "https://issuer", "client").is_err());
        let mut claims = id_claims();
        claims["exp"] = json!(1);
        let token = encode(&json!({ "alg": "RS256" }), &claims);
        assert!(validate_id_token(&token, "RS256", "https://issuer", "client").is_err());
        let mut claims = id_claims();
        claims["aud"] = json!(["client", "other"]);
        let token = encode(&json!({ "alg": "RS256" }), &claims);
        assert!(validate_id_token(&token, "RS256", "https://issuer", "client").is_err());
        claims["azp"] = json!("client");
        let token = encode(&json!({ "alg": "RS256" }), &claims);
        assert!(validate_id_token(&token, "RS256", "https://issuer", "client").is_ok());
    }

    #[test]
    fn logout_claims() {
        let now = now_seconds() as i64;
        let mut claims = json!({
            "iss": "https://issuer",
            "aud": "client",
            "iat": now,
            "sid": "abc",
            "events": { LOGOUT_EVENT: {} },
        });
        assert!(
            validate_logout_claims(
                claims.as_object().expect("test fixture"),
                "https://issuer",
                "client"
            )
            .is_ok()
        );
        claims["iat"] = json!(now - 200);
        assert!(
            validate_logout_claims(
                claims.as_object().expect("test fixture"),
                "https://issuer",
                "client"
            )
            .is_err()
        );
        claims["iat"] = json!(now);
        claims["nonce"] = json!("n");
        assert!(
            validate_logout_claims(
                claims.as_object().expect("test fixture"),
                "https://issuer",
                "client"
            )
            .is_err()
        );
    }

    #[test]
    fn hmac_jws() {
        let key = ring::hmac::Key::new(ring::hmac::HMAC_SHA256, b"secret");
        let tag = ring::hmac::sign(&key, b"a.b");
        assert!(verify_hmac("HS256", b"secret", b"a.b", tag.as_ref()));
        assert!(!verify_hmac("HS256", b"nope", b"a.b", tag.as_ref()));
    }

    #[test]
    fn key_selection() {
        let keys = vec![
            json!({ "kty": "RSA", "kid": "a", "use": "sig" }),
            json!({ "kty": "RSA", "kid": "b", "alg": "PS256" }),
            json!({ "kty": "EC", "kid": "c", "crv": "P-256" }),
        ];
        assert_eq!(select_keys(&keys, "RS256", None).len(), 1);
        assert_eq!(select_keys(&keys, "PS256", None).len(), 2);
        assert_eq!(select_keys(&keys, "ES256", Some("c")).len(), 1);
        assert_eq!(select_keys(&keys, "ES384", None).len(), 0);
    }
}
