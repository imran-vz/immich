use base64::Engine;
use base64::engine::DecodePaddingMode;
use base64::engine::general_purpose::{GeneralPurpose, GeneralPurposeConfig, URL_SAFE_NO_PAD};
use ring::hmac;
use serde_json::{Map, Value, json};

pub const TOKEN_LIFETIME_SECONDS: i64 = 4 * 60 * 60;

const LENIENT: GeneralPurpose = GeneralPurpose::new(
    &base64::alphabet::URL_SAFE,
    GeneralPurposeConfig::new()
        .with_encode_padding(false)
        .with_decode_padding_mode(DecodePaddingMode::Indifferent),
);

fn algorithm(name: &str) -> Option<hmac::Algorithm> {
    match name {
        "HS256" => Some(hmac::HMAC_SHA256),
        "HS384" => Some(hmac::HMAC_SHA384),
        "HS512" => Some(hmac::HMAC_SHA512),
        _ => None,
    }
}

pub fn sign(secret: &str, data: &Map<String, Value>, issued_at: i64) -> String {
    let header = URL_SAFE_NO_PAD.encode(br#"{"alg":"HS256"}"#);
    let mut payload = data.clone();
    payload.insert("iat".to_owned(), json!(issued_at));
    payload.insert("exp".to_owned(), json!(issued_at + TOKEN_LIFETIME_SECONDS));
    let payload = URL_SAFE_NO_PAD.encode(Value::Object(payload).to_string());
    let signing_input = format!("{header}.{payload}");
    let key = hmac::Key::new(hmac::HMAC_SHA256, secret.as_bytes());
    let signature = URL_SAFE_NO_PAD.encode(hmac::sign(&key, signing_input.as_bytes()).as_ref());
    format!("{signing_input}.{signature}")
}

fn decode_json(part: &str) -> Option<Value> {
    let bytes = LENIENT.decode(part).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn numeric_claim(payload: &Map<String, Value>, name: &str) -> Result<Option<f64>, ()> {
    match payload.get(name) {
        None => Ok(None),
        Some(Value::Number(number)) => number.as_f64().map(Some).ok_or(()),
        Some(_) => Err(()),
    }
}

pub fn verify(token: &str, secret: &str, now: i64) -> Option<Map<String, Value>> {
    let parts: Vec<&str> = token.split('.').collect();
    let [header, payload, signature] = parts.as_slice() else {
        return None;
    };
    let Value::Object(header_value) = decode_json(header)? else {
        return None;
    };
    if header_value.contains_key("crit") || header_value.get("b64").is_some() {
        return None;
    }
    let algorithm = algorithm(header_value.get("alg")?.as_str()?)?;
    let signature = LENIENT.decode(signature).ok()?;
    let key = hmac::Key::new(algorithm, secret.as_bytes());
    hmac::verify(&key, format!("{header}.{payload}").as_bytes(), &signature).ok()?;
    let Value::Object(claims) = decode_json(payload)? else {
        return None;
    };
    let now = now as f64;
    numeric_claim(&claims, "iat").ok()?;
    if let Some(exp) = numeric_claim(&claims, "exp").ok()?
        && exp <= now
    {
        return None;
    }
    if let Some(nbf) = numeric_claim(&claims, "nbf").ok()?
        && nbf > now
    {
        return None;
    }
    Some(claims)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn username(name: &str) -> Map<String, Value> {
        let mut map = Map::new();
        map.insert("username".to_owned(), json!(name));
        map
    }

    #[test]
    fn signs_like_jose() {
        let token = sign("secret", &username("cli-admin"), 1_797_625_980);
        let parts: Vec<&str> = token.split('.').collect();
        assert_eq!(parts[0], "eyJhbGciOiJIUzI1NiJ9");
        assert_eq!(
            parts[1],
            "eyJ1c2VybmFtZSI6ImNsaS1hZG1pbiIsImlhdCI6MTc5NzYyNTk4MCwiZXhwIjoxNzk3NjQwMzgwfQ"
        );
    }

    #[test]
    fn verifies_tokens() {
        let token = sign("secret", &username("Immich Admin"), 1_000);
        let claims = verify(&token, "secret", 1_001);
        assert_eq!(
            claims.map(Value::Object),
            Some(json!({ "username": "Immich Admin", "iat": 1_000, "exp": 15_400 }))
        );
        assert!(verify(&token, "other", 1_001).is_none());
        assert!(verify(&token, "secret", 15_400).is_none());
        assert!(verify("a.b", "secret", 0).is_none());
        assert!(verify("token", "secret", 0).is_none());
    }
}
