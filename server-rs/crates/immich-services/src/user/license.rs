use base64::Engine;
use ring::signature::{RSA_PKCS1_2048_8192_SHA256, UnparsedPublicKey};

use crate::auth::token::decode_base64_lenient;

const TAG_SEQUENCE: u8 = 0x30;
const TAG_BIT_STRING: u8 = 0x03;

fn read_der(input: &[u8]) -> Option<(u8, &[u8], &[u8])> {
    let (&tag, rest) = input.split_first()?;
    let (&first, rest) = rest.split_first()?;
    let (length, rest) = if first & 0x80 == 0 {
        (usize::from(first), rest)
    } else {
        let count = usize::from(first & 0x7f);
        if count == 0 || count > 4 || rest.len() < count {
            return None;
        }
        let length = rest[..count]
            .iter()
            .fold(0usize, |acc, byte| (acc << 8) | usize::from(*byte));
        (length, &rest[count..])
    };
    if rest.len() < length {
        return None;
    }
    Some((tag, &rest[..length], &rest[length..]))
}

fn rsa_public_key_from_spki(der: &[u8]) -> Option<Vec<u8>> {
    let (tag, spki, _) = read_der(der)?;
    if tag != TAG_SEQUENCE {
        return None;
    }
    let (tag, _, rest) = read_der(spki)?;
    if tag != TAG_SEQUENCE {
        return None;
    }
    let (tag, bits, _) = read_der(rest)?;
    if tag != TAG_BIT_STRING {
        return None;
    }
    let (&unused, key) = bits.split_first()?;
    (unused == 0).then(|| key.to_vec())
}

fn spki_from_pem(pem: &str) -> Option<Vec<u8>> {
    let body: String = pem
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("-----"))
        .collect();
    base64::engine::general_purpose::STANDARD.decode(body).ok()
}

pub fn verify_sha256(value: &str, encrypted_value: &str, public_key: &str) -> bool {
    let Ok(pem) = base64::engine::general_purpose::STANDARD.decode(public_key) else {
        return false;
    };
    let Some(key) = std::str::from_utf8(&pem)
        .ok()
        .and_then(spki_from_pem)
        .and_then(|der| rsa_public_key_from_spki(&der))
    else {
        return false;
    };
    let signature = decode_base64_lenient(encrypted_value);
    UnparsedPublicKey::new(&RSA_PKCS1_2048_8192_SHA256, key)
        .verify(value.as_bytes(), &signature)
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_PUBLIC_KEY: &str = include_str!("testdata/license_public_key.b64");
    const TEST_LICENSE: &str = "IMCL-AAAA-BBBB-CCCC-DDDD-EEEE-FFFF-GGGG-HHHH";
    const TEST_ACTIVATION: &str = include_str!("testdata/license_activation.b64");

    #[test]
    fn verifies_signed_license() {
        assert!(verify_sha256(
            TEST_LICENSE,
            TEST_ACTIVATION.trim(),
            TEST_PUBLIC_KEY.trim()
        ));
        assert!(!verify_sha256(
            "IMCL-AAAA-BBBB-CCCC-DDDD-EEEE-FFFF-GGGG-HHHI",
            TEST_ACTIVATION.trim(),
            TEST_PUBLIC_KEY.trim()
        ));
        assert!(!verify_sha256(
            TEST_LICENSE,
            "invalid",
            TEST_PUBLIC_KEY.trim()
        ));
    }

    #[test]
    fn rejects_with_production_keys() {
        let Ok(env) = immich_core::env::Env::from_vars(Vec::<(String, String)>::new()) else {
            return;
        };
        let keys = env.license_public_key;
        assert!(!verify_sha256(
            TEST_LICENSE,
            TEST_ACTIVATION.trim(),
            keys.client
        ));
        assert!(!verify_sha256(
            TEST_LICENSE,
            TEST_ACTIVATION.trim(),
            keys.server
        ));
    }
}
