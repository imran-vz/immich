use ciborium::Value;

use super::signature::{self, Curve, Hash, MlDsaLevel};

pub const KEY_KTY: i64 = 1;
pub const KEY_ALG: i64 = 3;
pub const KEY_CRV: i64 = -1;
pub const KEY_X: i64 = -2;
pub const KEY_Y: i64 = -3;
pub const KEY_N: i64 = -1;
pub const KEY_E: i64 = -2;
pub const KEY_PUB: i64 = -1;

pub const KTY_OKP: i64 = 1;
pub const KTY_EC2: i64 = 2;
pub const KTY_RSA: i64 = 3;
pub const KTY_AKP: i64 = 7;

pub const CRV_P256: i64 = 1;
pub const CRV_P384: i64 = 2;
pub const CRV_P521: i64 = 3;
pub const CRV_ED25519: i64 = 6;
pub const CRV_SECP256K1: i64 = 8;

pub const ALG_ES256: i64 = -7;
pub const ALG_EDDSA: i64 = -8;
pub const ALG_ES384: i64 = -35;
pub const ALG_ES512: i64 = -36;
pub const ALG_PS256: i64 = -37;
pub const ALG_PS384: i64 = -38;
pub const ALG_PS512: i64 = -39;
pub const ALG_ES256K: i64 = -47;
pub const ALG_ML_DSA_44: i64 = -48;
pub const ALG_ML_DSA_65: i64 = -49;
pub const ALG_ML_DSA_87: i64 = -50;
pub const ALG_RS256: i64 = -257;
pub const ALG_RS384: i64 = -258;
pub const ALG_RS512: i64 = -259;
pub const ALG_RS1: i64 = -65535;

pub const ALL_ALGS: &[i64] = &[
    ALG_ES256,
    ALG_EDDSA,
    ALG_ES384,
    ALG_ES512,
    ALG_PS256,
    ALG_PS384,
    ALG_PS512,
    ALG_ES256K,
    ALG_ML_DSA_44,
    ALG_ML_DSA_65,
    ALG_ML_DSA_87,
    ALG_RS256,
    ALG_RS384,
    ALG_RS512,
    ALG_RS1,
];

pub const SUPPORTED_ALGS: &[i64] = &[ALG_ML_DSA_44, ALG_EDDSA, ALG_ES256, ALG_RS256];

pub fn is_cose_alg(alg: i64) -> bool {
    ALL_ALGS.contains(&alg)
}

pub fn decode_first(input: &[u8]) -> Result<Value, String> {
    let mut reader = input;
    ciborium::from_reader::<Value, _>(&mut reader).map_err(|error| error.to_string())
}

pub fn encode(value: &Value) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    ciborium::into_writer(value, &mut out).map_err(|error| error.to_string())?;
    Ok(out)
}

pub fn integer(value: &Value) -> Option<i64> {
    value
        .as_integer()
        .and_then(|integer| i64::try_from(i128::from(integer)).ok())
}

pub fn map_get(map: &Value, key: i64) -> Option<&Value> {
    map.as_map()?
        .iter()
        .find(|(entry, _)| integer(entry) == Some(key))
        .map(|(_, value)| value)
}

pub fn map_get_text<'a>(map: &'a Value, key: &str) -> Option<&'a Value> {
    map.as_map()?
        .iter()
        .find(|(entry, _)| entry.as_text() == Some(key))
        .map(|(_, value)| value)
}

#[derive(Debug, Clone)]
pub struct CoseKey {
    pub value: Value,
}

impl CoseKey {
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        Ok(Self {
            value: decode_first(bytes)?,
        })
    }

    pub fn int(&self, key: i64) -> Option<i64> {
        map_get(&self.value, key).and_then(integer)
    }

    pub fn bytes(&self, key: i64) -> Option<&[u8]> {
        map_get(&self.value, key)
            .and_then(Value::as_bytes)
            .map(Vec::as_slice)
    }

    pub fn alg(&self) -> Option<i64> {
        self.int(KEY_ALG)
    }

    pub fn kty(&self) -> Option<i64> {
        self.int(KEY_KTY)
    }
}

pub fn hash_for_alg(alg: i64) -> Result<Hash, String> {
    match alg {
        ALG_RS1 => Ok(Hash::Sha1),
        ALG_ES256 | ALG_PS256 | ALG_RS256 => Ok(Hash::Sha256),
        ALG_ES384 | ALG_PS384 | ALG_RS384 => Ok(Hash::Sha384),
        ALG_ES512 | ALG_PS512 | ALG_RS512 | ALG_EDDSA => Ok(Hash::Sha512),
        _ => Err(format!(
            "Could not map COSE alg value of {alg} to a WebCrypto hash alg name"
        )),
    }
}

fn component_len(crv: i64) -> Result<usize, String> {
    match crv {
        CRV_P256 => Ok(32),
        CRV_P384 => Ok(48),
        CRV_P521 => Ok(66),
        _ => Err(format!("Unexpected COSE crv value of {crv} (EC2)")),
    }
}

fn normalize_component(bytes: &[u8], len: usize) -> Result<Vec<u8>, String> {
    if bytes.len() < len {
        let mut out = vec![0; len - bytes.len()];
        out.extend_from_slice(bytes);
        Ok(out)
    } else if bytes.len() == len {
        Ok(bytes.to_vec())
    } else if bytes.len() == len + 1 && bytes[0] == 0 && bytes[1] & 0x80 == 0x80 {
        Ok(bytes[1..].to_vec())
    } else {
        Err(format!(
            "Invalid signature component length {}, expected {len}",
            bytes.len()
        ))
    }
}

pub fn unwrap_ec2_signature(signature: &[u8], crv: i64) -> Result<Vec<u8>, String> {
    let (r, s) = signature::parse_der_ecdsa(signature)
        .ok_or_else(|| "Unable to parse ECDSA signature".to_owned())?;
    let len = component_len(crv)?;
    let mut out = normalize_component(r, len)?;
    out.extend(normalize_component(s, len)?);
    Ok(out)
}

fn is_known_crv(crv: i64) -> bool {
    matches!(
        crv,
        CRV_P256 | CRV_P384 | CRV_P521 | CRV_ED25519 | CRV_SECP256K1
    )
}

pub fn verify(
    key: &CoseKey,
    signature: &[u8],
    data: &[u8],
    hash_override: Option<i64>,
) -> Result<bool, String> {
    let kty = key.kty();
    match kty {
        Some(KTY_EC2) => {
            let crv = key.int(KEY_CRV).unwrap_or_default();
            if !is_known_crv(crv) {
                return Err(format!("unknown COSE curve {crv}"));
            }
            let unwrapped = unwrap_ec2_signature(signature, crv)?;
            verify_ec2(key, &unwrapped, data, hash_override)
        }
        Some(KTY_RSA) => verify_rsa(key, signature, data, hash_override),
        Some(KTY_OKP) => verify_okp(key, signature, data),
        Some(KTY_AKP) => verify_akp(key, signature, data),
        _ => Err(format!(
            "Signature verification with public key of kty {} is not supported by this method",
            kty.map(|kty| kty.to_string())
                .unwrap_or_else(|| "undefined".to_owned())
        )),
    }
}

fn nonzero(value: Option<i64>) -> Option<i64> {
    value.filter(|value| *value != 0)
}

fn verify_ec2(
    key: &CoseKey,
    signature: &[u8],
    data: &[u8],
    hash_override: Option<i64>,
) -> Result<bool, String> {
    let alg = nonzero(key.alg()).ok_or("Public key was missing alg (EC2)")?;
    let crv = nonzero(key.int(KEY_CRV)).ok_or("Public key was missing crv (EC2)")?;
    let x = key.bytes(KEY_X).ok_or("Public key was missing x (EC2)")?;
    let y = key.bytes(KEY_Y).ok_or("Public key was missing y (EC2)")?;
    let curve = match crv {
        CRV_P256 => Curve::P256,
        CRV_P384 => Curve::P384,
        CRV_P521 => Curve::P521,
        _ => return Err(format!("Unexpected COSE crv value of {crv} (EC2)")),
    };
    if x.len() != curve.coordinate_len() || y.len() != curve.coordinate_len() {
        return Err("Invalid EC key coordinates".to_owned());
    }
    let hash = hash_for_alg(hash_override.unwrap_or(alg))?;
    Ok(signature::verify_ecdsa(curve, x, y, hash, signature, data))
}

fn verify_rsa(
    key: &CoseKey,
    signature: &[u8],
    data: &[u8],
    hash_override: Option<i64>,
) -> Result<bool, String> {
    let alg = nonzero(key.alg()).ok_or("Public key was missing alg (RSA)")?;
    if !is_cose_alg(alg) {
        return Err(format!("Public key had invalid alg {alg} (RSA)"));
    }
    let n = key.bytes(KEY_N).ok_or("Public key was missing n (RSA)")?;
    let e = key.bytes(KEY_E).ok_or("Public key was missing e (RSA)")?;
    let hash = hash_for_alg(hash_override.unwrap_or(alg))?;
    match alg {
        ALG_RS256 | ALG_RS384 | ALG_RS512 | ALG_RS1 => {
            Ok(signature::verify_rsa_pkcs1(n, e, hash, signature, data))
        }
        ALG_PS256 | ALG_PS384 | ALG_PS512 => {
            Ok(signature::verify_rsa_pss(n, e, hash, signature, data))
        }
        _ => Err(format!("Unexpected RSA key algorithm {alg}")),
    }
}

fn verify_okp(key: &CoseKey, signature: &[u8], data: &[u8]) -> Result<bool, String> {
    let alg = nonzero(key.alg()).ok_or("Public key was missing alg (OKP)")?;
    if !is_cose_alg(alg) {
        return Err(format!("Public key had invalid alg {alg} (OKP)"));
    }
    let crv = nonzero(key.int(KEY_CRV)).ok_or("Public key was missing crv (OKP)")?;
    let x = key.bytes(KEY_X).ok_or("Public key was missing x (OKP)")?;
    if crv != CRV_ED25519 {
        return Err(format!("Unexpected COSE crv value of {crv} (OKP)"));
    }
    Ok(signature::verify_ed25519(x, signature, data))
}

fn verify_akp(key: &CoseKey, signature: &[u8], data: &[u8]) -> Result<bool, String> {
    let alg = nonzero(key.alg()).ok_or("Public key was missing alg (AKP)")?;
    if !is_cose_alg(alg) {
        return Err(format!("Public key had invalid alg {alg} (AKP)"));
    }
    let public_key = key
        .bytes(KEY_PUB)
        .ok_or("Public key was missing pub (AKP)")?;
    let level = match alg {
        ALG_ML_DSA_44 => MlDsaLevel::L44,
        ALG_ML_DSA_65 => MlDsaLevel::L65,
        ALG_ML_DSA_87 => MlDsaLevel::L87,
        _ => {
            return Err(format!(
                "Could not map COSE alg value of {alg} to a WebCrypto key alg name"
            ));
        }
    };
    Ok(signature::verify_ml_dsa(level, public_key, signature, data))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_and_reencode_ec2_key() {
        let key = Value::Map(vec![
            (Value::Integer(1.into()), Value::Integer(2.into())),
            (Value::Integer(3.into()), Value::Integer((-7).into())),
            (Value::Integer((-1).into()), Value::Integer(1.into())),
            (Value::Integer((-2).into()), Value::Bytes(vec![1; 32])),
            (Value::Integer((-3).into()), Value::Bytes(vec![2; 32])),
        ]);
        let bytes = encode(&key).expect("test fixture");
        let decoded = CoseKey::decode(&bytes).expect("test fixture");
        assert_eq!(decoded.alg(), Some(ALG_ES256));
        assert_eq!(decoded.kty(), Some(KTY_EC2));
        assert_eq!(decoded.bytes(KEY_X), Some(&[1u8; 32][..]));
        assert_eq!(encode(&decoded.value).expect("test fixture"), bytes);
    }

    #[test]
    fn normalizes_signature_components() {
        assert_eq!(
            normalize_component(&[1], 2).expect("test fixture"),
            vec![0, 1]
        );
        let mut long = vec![0, 0x80];
        long.extend([1; 31]);
        assert_eq!(
            normalize_component(&long, 32).expect("test fixture").len(),
            32
        );
        let mut bad = vec![0, 0x10];
        bad.extend([1; 31]);
        assert!(normalize_component(&bad, 32).is_err());
    }

    #[test]
    fn hash_mapping() {
        assert_eq!(hash_for_alg(ALG_EDDSA).expect("test fixture"), Hash::Sha512);
        assert_eq!(hash_for_alg(ALG_RS1).expect("test fixture"), Hash::Sha1);
        assert!(hash_for_alg(ALG_ML_DSA_44).is_err());
    }
}
