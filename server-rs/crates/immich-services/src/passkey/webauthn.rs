use std::future::Future;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig};
use ciborium::Value as Cbor;
use serde_json::{Map, Value, json};

use super::attestation::{self, AttestationInput};
use super::cose::{self, CoseKey};
use super::signature::{Hash, digest};

pub const TIMEOUT_MS: i64 = 60_000;

const LENIENT: GeneralPurpose = GeneralPurpose::new(
    &base64::alphabet::URL_SAFE,
    GeneralPurposeConfig::new()
        .with_decode_padding_mode(DecodePaddingMode::Indifferent)
        .with_decode_allow_trailing_bits(true),
);

pub fn to_base64url(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

pub fn is_base64url(value: &str) -> bool {
    value
        .trim_end_matches('=')
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
        && !value.trim_end_matches('=').contains('=')
}

pub fn from_base64url(value: &str) -> Result<Vec<u8>, String> {
    let trimmed: String = value.chars().filter(|c| *c != '=').collect();
    LENIENT
        .decode(trimmed.as_bytes())
        .map_err(|error| error.to_string())
}

pub fn decode_lenient_base64url(value: &str) -> Vec<u8> {
    let normalized: String = value
        .chars()
        .map(|c| match c {
            '+' => '-',
            '/' => '_',
            other => other,
        })
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    let usable = match normalized.len() % 4 {
        1 => &normalized[..normalized.len() - 1],
        _ => normalized.as_str(),
    };
    LENIENT.decode(usable.as_bytes()).unwrap_or_default()
}

pub fn generate_challenge() -> String {
    to_base64url(&rand::random::<[u8; 32]>())
}

pub struct RegistrationOptionsInput<'a> {
    pub challenge: &'a str,
    pub rp_name: &'a str,
    pub rp_id: &'a str,
    pub user_id: &'a [u8],
    pub user_name: &'a str,
    pub user_display_name: &'a str,
    pub exclude_credentials: Vec<(String, Vec<String>)>,
}

pub fn registration_options(input: RegistrationOptionsInput<'_>) -> Result<Value, String> {
    let pub_key_cred_params: Vec<Value> = cose::SUPPORTED_ALGS
        .iter()
        .map(|alg| json!({ "alg": alg, "type": "public-key" }))
        .collect();
    let mut exclude = Vec::with_capacity(input.exclude_credentials.len());
    for (id, transports) in input.exclude_credentials {
        if !is_base64url(&id) {
            return Err(format!(
                "excludeCredential id \"{id}\" is not a valid base64url string"
            ));
        }
        exclude.push(json!({
            "id": id.trim_end_matches('=').replace('=', ""),
            "transports": transports,
            "type": "public-key",
        }));
    }
    Ok(json!({
        "challenge": input.challenge,
        "rp": { "name": input.rp_name, "id": input.rp_id },
        "user": {
            "id": to_base64url(input.user_id),
            "name": input.user_name,
            "displayName": input.user_display_name,
        },
        "pubKeyCredParams": pub_key_cred_params,
        "timeout": TIMEOUT_MS,
        "attestation": "none",
        "excludeCredentials": exclude,
        "authenticatorSelection": {
            "residentKey": "required",
            "userVerification": "required",
            "requireResidentKey": true,
        },
        "extensions": { "credProps": true },
        "hints": [],
    }))
}

pub fn authentication_options(rp_id: &str, challenge: &str) -> Value {
    json!({
        "rpId": rp_id,
        "challenge": challenge,
        "timeout": TIMEOUT_MS,
        "userVerification": "required",
    })
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Flags {
    pub up: bool,
    pub uv: bool,
    pub be: bool,
    pub bs: bool,
    pub at: bool,
    pub ed: bool,
}

#[derive(Debug, Clone, Default)]
pub struct AuthenticatorData {
    pub rp_id_hash: Vec<u8>,
    pub flags: Flags,
    pub counter: u32,
    pub aaguid: Option<Vec<u8>>,
    pub credential_id: Option<Vec<u8>>,
    pub credential_public_key: Option<Vec<u8>>,
}

const BAD_EDDSA_CBOR: [u8; 17] = [
    0xa3, 0x01, 0x63, 0x4f, 0x4b, 0x50, 0x03, 0x27, 0x20, 0x67, 0x45, 0x64, 0x32, 0x35, 0x35, 0x31,
    0x39,
];

fn decode_first_reencoded(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let value = cose::decode_first(bytes)?;
    cose::encode(&value)
}

pub fn parse_authenticator_data(auth_data: &[u8]) -> Result<AuthenticatorData, String> {
    if auth_data.len() < 37 {
        return Err(format!(
            "Authenticator data was {} bytes, expected at least 37 bytes",
            auth_data.len()
        ));
    }
    let flags_int = auth_data[32];
    let flags = Flags {
        up: flags_int & 1 != 0,
        uv: flags_int & (1 << 2) != 0,
        be: flags_int & (1 << 3) != 0,
        bs: flags_int & (1 << 4) != 0,
        at: flags_int & (1 << 6) != 0,
        ed: flags_int & (1 << 7) != 0,
    };
    let counter = u32::from_be_bytes([auth_data[33], auth_data[34], auth_data[35], auth_data[36]]);
    let mut parsed = AuthenticatorData {
        rp_id_hash: auth_data[..32].to_vec(),
        flags,
        counter,
        ..Default::default()
    };
    let mut pointer = 37;
    let out_of_range = || "Offset is outside the bounds of the DataView".to_owned();
    if flags.at {
        let aaguid = auth_data
            .get(pointer..pointer + 16)
            .ok_or_else(out_of_range)?;
        parsed.aaguid = Some(aaguid.to_vec());
        pointer += 16;
        let len_bytes = auth_data
            .get(pointer..pointer + 2)
            .ok_or_else(out_of_range)?;
        let credential_len = usize::from(u16::from_be_bytes([len_bytes[0], len_bytes[1]]));
        pointer += 2;
        let end = (pointer + credential_len).min(auth_data.len());
        parsed.credential_id = Some(auth_data[pointer..end].to_vec());
        pointer += credential_len;
        let rest = auth_data.get(pointer..).unwrap_or_default();
        let encoded = if rest.starts_with(&BAD_EDDSA_CBOR) {
            let mut patched = rest.to_vec();
            patched[0] = 0xa4;
            decode_first_reencoded(&patched)?
        } else {
            decode_first_reencoded(rest)?
        };
        pointer += encoded.len();
        parsed.credential_public_key = Some(encoded);
    }
    if flags.ed {
        let rest = auth_data.get(pointer..).unwrap_or_default();
        let encoded = decode_first_reencoded(rest)
            .map_err(|error| format!("Error decoding authenticator extensions: {error}"))?;
        pointer += encoded.len();
    }
    if auth_data.len() > pointer {
        return Err("Leftover bytes detected while parsing authenticator data".to_owned());
    }
    Ok(parsed)
}

pub fn aaguid_to_string(aaguid: &[u8]) -> String {
    let hex = hex::encode(aaguid);
    if hex.len() != 32 {
        return hex;
    }
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

pub fn parse_backup_flags(flags: Flags) -> Result<(&'static str, bool), String> {
    let device_type = if flags.be {
        "multiDevice"
    } else {
        "singleDevice"
    };
    if device_type == "singleDevice" && flags.bs {
        return Err(
            "Single-device credential indicated that it was backed up, which should be impossible."
                .to_owned(),
        );
    }
    Ok((device_type, flags.bs))
}

pub fn is_truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(value)) => *value,
        Some(Value::Number(number)) => number.as_f64().is_some_and(|n| n != 0.0 && !n.is_nan()),
        Some(Value::String(value)) => !value.is_empty(),
        Some(_) => true,
    }
}

fn js_display(value: Option<&Value>) -> String {
    match value {
        None => "undefined".to_owned(),
        Some(Value::String(value)) => value.clone(),
        Some(other) => other.to_string(),
    }
}

fn check_credential(response: &Value) -> Result<(), String> {
    let id = response.get("id");
    if !is_truthy(id) {
        return Err("Missing credential ID".to_owned());
    }
    if id != response.get("rawId") {
        return Err("Credential ID was not base64url-encoded".to_owned());
    }
    let credential_type = response.get("type");
    if credential_type.and_then(Value::as_str) != Some("public-key") {
        return Err(format!(
            "Unexpected credential type {}, expected \"public-key\"",
            js_display(credential_type)
        ));
    }
    Ok(())
}

fn decode_client_data(value: Option<&Value>) -> Result<(Map<String, Value>, Vec<u8>), String> {
    let encoded = value
        .and_then(Value::as_str)
        .ok_or("Credential response clientDataJSON was not a string")?;
    let bytes = from_base64url(encoded)?;
    let text = String::from_utf8_lossy(&bytes);
    let parsed: Value = serde_json::from_str(&text).map_err(|error| error.to_string())?;
    match parsed {
        Value::Object(map) => Ok((map, bytes)),
        _ => Err("clientDataJSON was not an object".to_owned()),
    }
}

fn assert_valid_expected_origin(origin: &str) -> Result<(), String> {
    if !origin.starts_with("https://") {
        return Ok(());
    }
    if origin.ends_with('/') {
        return Err(format!(
            "\"{origin}\" is not a valid expected origin. Remove the trailing \"/\" and try again"
        ));
    }
    let ascii = url::Url::parse(origin)
        .map(|url| url.origin().ascii_serialization())
        .map_err(|error| error.to_string())?;
    if ascii != origin {
        return Err(format!(
            "\"{origin}\" is not a valid expected origin. Replace it with its ASCII punycode representation \"{ascii}\" and try again"
        ));
    }
    Ok(())
}

fn match_expected_origin(origin: Option<&Value>, expected: &str) -> Result<(), String> {
    assert_valid_expected_origin(expected)?;
    if origin.and_then(Value::as_str) != Some(expected) {
        return Err(format!(
            "Unexpected response origin \"{}\", expected one of: {expected}",
            js_display(origin)
        ));
    }
    Ok(())
}

fn match_expected_rp_id(rp_id_hash: &[u8], rp_id: &str) -> Result<(), String> {
    let ascii = url::Url::parse(&format!("https://{rp_id}"))
        .ok()
        .and_then(|url| url.host_str().map(str::to_owned));
    if ascii.as_deref() != Some(rp_id) {
        return Err(format!(
            "\"{rp_id}\" is not a valid expected RP ID. Replace it with its ASCII punycode representation and try again"
        ));
    }
    if digest(Hash::Sha256, rp_id.as_bytes()) != rp_id_hash {
        return Err("Unexpected RP ID hash".to_owned());
    }
    Ok(())
}

fn check_token_binding(value: Option<&Value>, allowed: &[&str]) -> Result<(), String> {
    if !is_truthy(value) {
        return Ok(());
    }
    let Some(Value::Object(binding)) = value else {
        return Err("Unexpected value for TokenBinding".to_owned());
    };
    let status = binding.get("status").and_then(Value::as_str);
    if !status.is_some_and(|status| allowed.contains(&status)) {
        return Err(format!(
            "Unexpected tokenBinding.status value of \"{}\"",
            js_display(binding.get("status"))
        ));
    }
    Ok(())
}

async fn check_challenge<F, Fut>(challenge: Option<&Value>, expected: F) -> Result<(), String>
where
    F: FnOnce(String) -> Fut,
    Fut: Future<Output = Result<bool, String>>,
{
    let challenge = challenge
        .and_then(Value::as_str)
        .ok_or("Custom challenge verifier returned false")?;
    if !expected(challenge.to_owned()).await? {
        return Err(format!(
            "Custom challenge verifier returned false for registration response challenge \"{challenge}\""
        ));
    }
    Ok(())
}

#[derive(Debug, Clone)]
pub struct RegistrationInfo {
    pub aaguid: String,
    pub credential_id: String,
    pub public_key: Vec<u8>,
    pub counter: u32,
    pub transports: Option<Value>,
    pub backed_up: bool,
    pub device_type: &'static str,
}

pub async fn verify_registration<F, Fut>(
    response: &Value,
    expected_challenge: F,
    expected_origin: &str,
    expected_rp_id: &str,
) -> Result<Option<RegistrationInfo>, String>
where
    F: FnOnce(String) -> Fut,
    Fut: Future<Output = Result<bool, String>>,
{
    check_credential(response)?;
    let attestation_response = response.get("response");
    let (client_data, client_data_bytes) =
        decode_client_data(attestation_response.and_then(|value| value.get("clientDataJSON")))?;
    let client_type = client_data.get("type");
    if client_type.and_then(Value::as_str) != Some("webauthn.create") {
        return Err(format!(
            "Unexpected registration response type: {}",
            js_display(client_type)
        ));
    }
    check_challenge(client_data.get("challenge"), expected_challenge).await?;
    match_expected_origin(client_data.get("origin"), expected_origin)?;
    check_token_binding(
        client_data.get("tokenBinding"),
        &["present", "supported", "not-supported"],
    )?;

    let attestation_object = attestation_response
        .and_then(|value| value.get("attestationObject"))
        .and_then(Value::as_str)
        .ok_or("attestationObject was not a string")?;
    let attestation_object = from_base64url(attestation_object)?;
    let decoded = cose::decode_first(&attestation_object)?;
    if decoded.as_map().is_none() {
        return Err("Attestation object was not a map".to_owned());
    }
    let fmt = cose::map_get_text(&decoded, "fmt").and_then(Cbor::as_text);
    let auth_data = cose::map_get_text(&decoded, "authData")
        .and_then(Cbor::as_bytes)
        .ok_or("Attestation object authData was not bytes")?;
    let att_stmt = cose::map_get_text(&decoded, "attStmt").unwrap_or(&Cbor::Null);
    let parsed = parse_authenticator_data(auth_data)?;
    match_expected_rp_id(&parsed.rp_id_hash, expected_rp_id)?;
    if !parsed.flags.up {
        return Err("User presence was required, but user was not present".to_owned());
    }
    if !parsed.flags.uv {
        return Err("User verification was required, but user could not be verified".to_owned());
    }
    let credential_id = parsed
        .credential_id
        .as_deref()
        .ok_or("No credential ID was provided by authenticator")?;
    let credential_public_key = parsed
        .credential_public_key
        .as_deref()
        .ok_or("No public key was provided by authenticator")?;
    let aaguid = parsed
        .aaguid
        .as_deref()
        .ok_or("No AAGUID was present during registration")?;
    let key = CoseKey::decode(credential_public_key)?;
    let alg = key
        .alg()
        .ok_or("Credential public key was missing numeric alg")?;
    if !cose::SUPPORTED_ALGS.contains(&alg) {
        let supported: Vec<String> = cose::SUPPORTED_ALGS.iter().map(i64::to_string).collect();
        return Err(format!(
            "Unexpected public key alg \"{alg}\", expected one of \"{}\"",
            supported.join(", ")
        ));
    }
    let client_data_hash = digest(Hash::Sha256, &client_data_bytes);
    let input = AttestationInput {
        att_stmt,
        auth_data,
        client_data_hash: &client_data_hash,
        rp_id_hash: &parsed.rp_id_hash,
        credential_id,
        credential_public_key,
        aaguid,
    };
    let verified = match fmt {
        Some("fido-u2f") => attestation::verify_fido_u2f(&input)?,
        Some("packed") => attestation::verify_packed(&input)?,
        Some("none") => attestation::verify_none(&input)?,
        Some(other @ ("android-safetynet" | "android-key" | "tpm" | "apple")) => {
            return Err(format!("Unsupported Attestation Format: {other}"));
        }
        other => {
            return Err(format!(
                "Unsupported Attestation Format: {}",
                other.unwrap_or("undefined")
            ));
        }
    };
    if !verified {
        return Ok(None);
    }
    let (device_type, backed_up) = parse_backup_flags(parsed.flags)?;
    Ok(Some(RegistrationInfo {
        aaguid: aaguid_to_string(aaguid),
        credential_id: to_base64url(credential_id),
        public_key: credential_public_key.to_vec(),
        counter: parsed.counter,
        transports: attestation_response
            .and_then(|value| value.get("transports"))
            .cloned(),
        backed_up,
        device_type,
    }))
}

pub struct StoredCredential<'a> {
    pub public_key: &'a [u8],
    pub counter: i64,
}

pub async fn verify_authentication<F, Fut>(
    response: &Value,
    expected_challenge: F,
    expected_origin: &str,
    expected_rp_id: &str,
    credential: StoredCredential<'_>,
) -> Result<Option<u32>, String>
where
    F: FnOnce(String) -> Fut,
    Fut: Future<Output = Result<bool, String>>,
{
    check_credential(response)?;
    let assertion = response.get("response");
    let (client_data, client_data_bytes) =
        decode_client_data(assertion.and_then(|value| value.get("clientDataJSON")))?;
    let client_type = client_data.get("type");
    if client_type.and_then(Value::as_str) != Some("webauthn.get") {
        return Err(format!(
            "Unexpected authentication response type: {}",
            js_display(client_type)
        ));
    }
    check_challenge(client_data.get("challenge"), expected_challenge).await?;
    let top_origin = client_data.get("topOrigin");
    if is_truthy(client_data.get("crossOrigin")) {
        if is_truthy(top_origin) {
            return Err(format!(
                "Detected cross-origin authentication response from top origin of \"{}\", but a value for `expectedTopOrigin` was not specified",
                js_display(top_origin)
            ));
        }
    } else if is_truthy(top_origin) {
        return Err(format!(
            "Unexpected top origin of \"{}\" within a non-cross-origin authentication response",
            js_display(top_origin)
        ));
    }
    match_expected_origin(client_data.get("origin"), expected_origin)?;
    let authenticator_data = assertion
        .and_then(|value| value.get("authenticatorData"))
        .and_then(Value::as_str)
        .filter(|value| is_base64url(value))
        .ok_or("Credential response authenticatorData was not a base64url string")?;
    let signature = assertion
        .and_then(|value| value.get("signature"))
        .and_then(Value::as_str)
        .filter(|value| is_base64url(value))
        .ok_or("Credential response signature was not a base64url string")?;
    let user_handle = assertion.and_then(|value| value.get("userHandle"));
    if is_truthy(user_handle) && !user_handle.is_some_and(Value::is_string) {
        return Err("Credential response userHandle was not a string".to_owned());
    }
    check_token_binding(
        client_data.get("tokenBinding"),
        &["present", "supported", "notSupported"],
    )?;
    let auth_data = from_base64url(authenticator_data)?;
    let parsed = parse_authenticator_data(&auth_data)?;
    match_expected_rp_id(&parsed.rp_id_hash, expected_rp_id)?;
    if !parsed.flags.up {
        return Err("User not present during authentication".to_owned());
    }
    if !parsed.flags.uv {
        return Err("User verification required, but user could not be verified".to_owned());
    }
    let client_data_hash = digest(Hash::Sha256, &client_data_bytes);
    let mut signature_base = auth_data.clone();
    signature_base.extend_from_slice(&client_data_hash);
    let signature = from_base64url(signature)?;
    let counter = i64::from(parsed.counter);
    if (counter > 0 || credential.counter > 0) && counter <= credential.counter {
        return Err(format!(
            "Response counter value {counter} was lower than expected {}",
            credential.counter
        ));
    }
    let key = CoseKey::decode(credential.public_key)?;
    if key.alg().is_none() {
        return Err("Credential public key was missing numeric alg".to_owned());
    }
    parse_backup_flags(parsed.flags)?;
    let verified = cose::verify(&key, &signature, &signature_base, None)?;
    Ok(verified.then_some(parsed.counter))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64url_helpers() {
        assert!(is_base64url("abc-_"));
        assert!(is_base64url("abc=="));
        assert!(!is_base64url("ab+c"));
        assert_eq!(from_base64url("YWJj").expect("test fixture"), b"abc");
        assert_eq!(from_base64url("YWJjZA==").expect("test fixture"), b"abcd");
        assert_eq!(decode_lenient_base64url("YWJj"), b"abc");
    }

    #[test]
    fn aaguid_formatting() {
        let bytes = hex::decode("adce000235bcc60a648b0b25f1f05503").expect("test fixture");
        assert_eq!(
            aaguid_to_string(&bytes),
            "adce0002-35bc-c60a-648b-0b25f1f05503"
        );
    }

    #[test]
    fn registration_options_shape() {
        let options = registration_options(RegistrationOptionsInput {
            challenge: "abc",
            rp_name: "Immich",
            rp_id: "localhost",
            user_id: b"abc",
            user_name: "a@b.c",
            user_display_name: "A",
            exclude_credentials: vec![(
                "AAAA".to_owned(),
                vec!["usb".to_owned(), "internal".to_owned()],
            )],
        })
        .expect("test fixture");
        assert_eq!(
            options.to_string(),
            r#"{"challenge":"abc","rp":{"name":"Immich","id":"localhost"},"user":{"id":"YWJj","name":"a@b.c","displayName":"A"},"pubKeyCredParams":[{"alg":-48,"type":"public-key"},{"alg":-8,"type":"public-key"},{"alg":-7,"type":"public-key"},{"alg":-257,"type":"public-key"}],"timeout":60000,"attestation":"none","excludeCredentials":[{"id":"AAAA","transports":["usb","internal"],"type":"public-key"}],"authenticatorSelection":{"residentKey":"required","userVerification":"required","requireResidentKey":true},"extensions":{"credProps":true},"hints":[]}"#
        );
        assert_eq!(
            authentication_options("localhost", "abc").to_string(),
            r#"{"rpId":"localhost","challenge":"abc","timeout":60000,"userVerification":"required"}"#
        );
    }

    #[test]
    fn rejects_short_authenticator_data() {
        assert!(parse_authenticator_data(&[0; 10]).is_err());
        let mut data = vec![0u8; 37];
        data[32] = 0x05;
        let parsed = parse_authenticator_data(&data).expect("test fixture");
        assert!(parsed.flags.up && parsed.flags.uv);
        data.push(1);
        assert!(parse_authenticator_data(&data).is_err());
    }

    #[test]
    fn backup_flags() {
        let flags = Flags {
            bs: true,
            ..Default::default()
        };
        assert!(parse_backup_flags(flags).is_err());
        let flags = Flags {
            be: true,
            bs: true,
            ..Default::default()
        };
        assert_eq!(
            parse_backup_flags(flags).expect("test fixture"),
            ("multiDevice", true)
        );
    }
}
