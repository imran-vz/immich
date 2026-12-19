use ml_dsa::{EncodedVerifyingKey, MlDsa44, MlDsa65, MlDsa87, MlDsaParams, VerifyingKey};
use p256::ecdsa::signature::hazmat::PrehashVerifier;
use ring::signature::{self as ring_sig, RsaPublicKeyComponents, UnparsedPublicKey};
use sha2::Digest;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hash {
    Sha1,
    Sha256,
    Sha384,
    Sha512,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Curve {
    P256,
    P384,
    P521,
}

impl Curve {
    pub fn coordinate_len(self) -> usize {
        match self {
            Self::P256 => 32,
            Self::P384 => 48,
            Self::P521 => 66,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MlDsaLevel {
    L44,
    L65,
    L87,
}

impl Hash {
    pub fn digest_len(self) -> usize {
        match self {
            Self::Sha1 => 20,
            Self::Sha256 => 32,
            Self::Sha384 => 48,
            Self::Sha512 => 64,
        }
    }
}

pub fn digest(hash: Hash, data: &[u8]) -> Vec<u8> {
    match hash {
        Hash::Sha1 => ring::digest::digest(&ring::digest::SHA1_FOR_LEGACY_USE_ONLY, data)
            .as_ref()
            .to_vec(),
        Hash::Sha256 => sha2::Sha256::digest(data).to_vec(),
        Hash::Sha384 => sha2::Sha384::digest(data).to_vec(),
        Hash::Sha512 => sha2::Sha512::digest(data).to_vec(),
    }
}

fn sec1_point(curve: Curve, x: &[u8], y: &[u8]) -> Option<Vec<u8>> {
    let len = curve.coordinate_len();
    if x.len() > len || y.len() > len {
        return None;
    }
    let mut point = Vec::with_capacity(1 + 2 * len);
    point.push(0x04);
    point.extend(std::iter::repeat_n(0, len - x.len()));
    point.extend_from_slice(x);
    point.extend(std::iter::repeat_n(0, len - y.len()));
    point.extend_from_slice(y);
    Some(point)
}

pub fn verify_ecdsa(
    curve: Curve,
    x: &[u8],
    y: &[u8],
    hash: Hash,
    signature: &[u8],
    data: &[u8],
) -> bool {
    let Some(point) = sec1_point(curve, x, y) else {
        return false;
    };
    let prehash = digest(hash, data);
    match curve {
        Curve::P256 => {
            let (Ok(key), Ok(sig)) = (
                p256::ecdsa::VerifyingKey::from_sec1_bytes(&point),
                p256::ecdsa::Signature::from_slice(signature),
            ) else {
                return false;
            };
            key.verify_prehash(&prehash, &sig).is_ok()
        }
        Curve::P384 => {
            let (Ok(key), Ok(sig)) = (
                p384::ecdsa::VerifyingKey::from_sec1_bytes(&point),
                p384::ecdsa::Signature::from_slice(signature),
            ) else {
                return false;
            };
            key.verify_prehash(&prehash, &sig).is_ok()
        }
        Curve::P521 => {
            let (Ok(key), Ok(sig)) = (
                p521::ecdsa::VerifyingKey::from_sec1_bytes(&point),
                p521::ecdsa::Signature::from_slice(signature),
            ) else {
                return false;
            };
            key.verify_prehash(&prehash, &sig).is_ok()
        }
    }
}

fn trim_leading_zeros(value: &[u8]) -> &[u8] {
    let start = value
        .iter()
        .position(|byte| *byte != 0)
        .unwrap_or(value.len());
    &value[start..]
}

pub fn verify_rsa_pkcs1(n: &[u8], e: &[u8], hash: Hash, signature: &[u8], data: &[u8]) -> bool {
    let params: &ring_sig::RsaParameters = match hash {
        Hash::Sha1 => &ring_sig::RSA_PKCS1_1024_8192_SHA1_FOR_LEGACY_USE_ONLY,
        Hash::Sha256 => &ring_sig::RSA_PKCS1_1024_8192_SHA256_FOR_LEGACY_USE_ONLY,
        Hash::Sha384 => &ring_sig::RSA_PKCS1_2048_8192_SHA384,
        Hash::Sha512 => &ring_sig::RSA_PKCS1_1024_8192_SHA512_FOR_LEGACY_USE_ONLY,
    };
    RsaPublicKeyComponents {
        n: trim_leading_zeros(n),
        e: trim_leading_zeros(e),
    }
    .verify(params, data, signature)
    .is_ok()
}

pub fn verify_rsa_pss(n: &[u8], e: &[u8], hash: Hash, signature: &[u8], data: &[u8]) -> bool {
    let params: &ring_sig::RsaParameters = match hash {
        Hash::Sha1 => return false,
        Hash::Sha256 => &ring_sig::RSA_PSS_2048_8192_SHA256,
        Hash::Sha384 => &ring_sig::RSA_PSS_2048_8192_SHA384,
        Hash::Sha512 => &ring_sig::RSA_PSS_2048_8192_SHA512,
    };
    RsaPublicKeyComponents {
        n: trim_leading_zeros(n),
        e: trim_leading_zeros(e),
    }
    .verify(params, data, signature)
    .is_ok()
}

pub fn verify_ed25519(x: &[u8], signature: &[u8], data: &[u8]) -> bool {
    UnparsedPublicKey::new(&ring_sig::ED25519, x)
        .verify(data, signature)
        .is_ok()
}

fn verify_ml_dsa_with<P: MlDsaParams>(public_key: &[u8], signature: &[u8], data: &[u8]) -> bool {
    let Ok(encoded) = EncodedVerifyingKey::<P>::try_from(public_key) else {
        return false;
    };
    let Ok(signature) = ml_dsa::Signature::<P>::try_from(signature) else {
        return false;
    };
    VerifyingKey::<P>::decode(&encoded).verify_with_context(data, &[], &signature)
}

pub fn verify_ml_dsa(level: MlDsaLevel, public_key: &[u8], signature: &[u8], data: &[u8]) -> bool {
    match level {
        MlDsaLevel::L44 => verify_ml_dsa_with::<MlDsa44>(public_key, signature, data),
        MlDsaLevel::L65 => verify_ml_dsa_with::<MlDsa65>(public_key, signature, data),
        MlDsaLevel::L87 => verify_ml_dsa_with::<MlDsa87>(public_key, signature, data),
    }
}

pub fn verify_hmac(hash: Hash, key: &[u8], signature: &[u8], data: &[u8]) -> bool {
    let algorithm = match hash {
        Hash::Sha1 => ring::hmac::HMAC_SHA1_FOR_LEGACY_USE_ONLY,
        Hash::Sha256 => ring::hmac::HMAC_SHA256,
        Hash::Sha384 => ring::hmac::HMAC_SHA384,
        Hash::Sha512 => ring::hmac::HMAC_SHA512,
    };
    ring::hmac::verify(&ring::hmac::Key::new(algorithm, key), data, signature).is_ok()
}

pub fn parse_der_ecdsa(signature: &[u8]) -> Option<(&[u8], &[u8])> {
    let mut reader = DerReader::new(signature);
    let mut sequence = DerReader::new(reader.read_tlv(0x30)?);
    let r = sequence.read_tlv(0x02)?;
    let s = sequence.read_tlv(0x02)?;
    Some((r, s))
}

pub struct DerReader<'a> {
    data: &'a [u8],
}

impl<'a> DerReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data }
    }

    pub fn read_tlv(&mut self, tag: u8) -> Option<&'a [u8]> {
        let (&actual, rest) = self.data.split_first()?;
        if actual != tag {
            return None;
        }
        let (&first, mut rest) = rest.split_first()?;
        let len = if first & 0x80 == 0 {
            usize::from(first)
        } else {
            let count = usize::from(first & 0x7f);
            if count == 0 || count > 4 || rest.len() < count {
                return None;
            }
            let mut len = 0usize;
            for byte in &rest[..count] {
                len = (len << 8) | usize::from(*byte);
            }
            rest = &rest[count..];
            len
        };
        if rest.len() < len {
            return None;
        }
        let (value, remaining) = rest.split_at(len);
        self.data = remaining;
        Some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use p256::ecdsa::signature::hazmat::PrehashSigner;

    fn key() -> p256::ecdsa::SigningKey {
        p256::ecdsa::SigningKey::from_slice(&[7u8; 32]).expect("test fixture")
    }

    #[test]
    fn ecdsa_p256_round_trip() {
        let signing = key();
        let data = b"hello world";
        let prehash = digest(Hash::Sha256, data);
        let sig: p256::ecdsa::Signature = signing.sign_prehash(&prehash).expect("test fixture");
        let point = signing.verifying_key().to_sec1_point(false);
        let bytes = point.as_bytes();
        let (x, y) = bytes[1..].split_at(32);
        let raw = sig.to_bytes();
        assert!(verify_ecdsa(Curve::P256, x, y, Hash::Sha256, &raw, data));
        assert!(!verify_ecdsa(
            Curve::P256,
            x,
            y,
            Hash::Sha256,
            &raw,
            b"other"
        ));
        let der = sig.to_der();
        let (r, s) = parse_der_ecdsa(der.as_bytes()).expect("test fixture");
        assert!(r.len() <= 33 && s.len() <= 33);
    }

    #[test]
    fn hmac_round_trip() {
        let key = ring::hmac::Key::new(ring::hmac::HMAC_SHA256, b"secret");
        let tag = ring::hmac::sign(&key, b"data");
        assert!(verify_hmac(Hash::Sha256, b"secret", tag.as_ref(), b"data"));
        assert!(!verify_hmac(Hash::Sha256, b"other", tag.as_ref(), b"data"));
    }

    #[test]
    fn digest_lengths() {
        for hash in [Hash::Sha1, Hash::Sha256, Hash::Sha384, Hash::Sha512] {
            assert_eq!(digest(hash, b"x").len(), hash.digest_len());
        }
    }
}
