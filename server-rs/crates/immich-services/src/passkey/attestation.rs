use ciborium::Value;
use x509_cert::Certificate;
use x509_cert::der::asn1::{ObjectIdentifier, OctetString};
use x509_cert::der::{Decode, Encode};
use x509_cert::ext::pkix::BasicConstraints;

use super::cose::{self, CoseKey};
use super::signature::DerReader;

const OID_COUNTRY: &str = "2.5.4.6";
const OID_ORGANIZATION: &str = "2.5.4.10";
const OID_ORGANIZATIONAL_UNIT: &str = "2.5.4.11";
const OID_COMMON_NAME: &str = "2.5.4.3";
const OID_BASIC_CONSTRAINTS: &str = "2.5.29.19";
const OID_FIDO_GEN_CE_AAGUID: &str = "1.3.6.1.4.1.45724.1.1.4";
const OID_EC_PUBLIC_KEY: &str = "1.2.840.10045.2.1";
const OID_SECP256R1: &str = "1.2.840.10045.3.1.7";
const OID_SECP384R1: &str = "1.3.132.0.34";
const OID_RSA_ENCRYPTION: &str = "1.2.840.113549.1.1.1";
const OID_ML_DSA_44: &str = "2.16.840.1.101.3.4.3.17";
const OID_ML_DSA_65: &str = "2.16.840.1.101.3.4.3.18";
const OID_ML_DSA_87: &str = "2.16.840.1.101.3.4.3.19";

pub struct AttestationInput<'a> {
    pub att_stmt: &'a Value,
    pub auth_data: &'a [u8],
    pub client_data_hash: &'a [u8],
    pub rp_id_hash: &'a [u8],
    pub credential_id: &'a [u8],
    pub credential_public_key: &'a [u8],
    pub aaguid: &'a [u8],
}

fn stmt<'a>(input: &'a AttestationInput<'_>, key: &str) -> Option<&'a Value> {
    cose::map_get_text(input.att_stmt, key).filter(|value| !matches!(value, Value::Null))
}

fn x5c(input: &AttestationInput<'_>) -> Option<Vec<Vec<u8>>> {
    let array = stmt(input, "x5c")?.as_array()?;
    Some(
        array
            .iter()
            .filter_map(|value| value.as_bytes().cloned())
            .collect(),
    )
}

pub fn verify_none(input: &AttestationInput<'_>) -> Result<bool, String> {
    let size = input
        .att_stmt
        .as_map()
        .map(Vec::len)
        .ok_or("Attestation statement was not a map")?;
    if size > 0 {
        return Err("None attestation had unexpected attestation statement".to_owned());
    }
    Ok(true)
}

pub fn verify_packed(input: &AttestationInput<'_>) -> Result<bool, String> {
    let sig = stmt(input, "sig")
        .and_then(Value::as_bytes)
        .ok_or("No attestation signature provided in attestation statement (Packed)")?;
    let alg = stmt(input, "alg")
        .and_then(cose::integer)
        .filter(|alg| *alg != 0)
        .ok_or("Attestation statement did not contain alg (Packed)")?;
    if !cose::is_cose_alg(alg) {
        return Err(format!(
            "Attestation statement contained invalid alg {alg} (Packed)"
        ));
    }
    let mut signature_base = input.auth_data.to_vec();
    signature_base.extend_from_slice(input.client_data_hash);

    match x5c(input) {
        Some(chain) => {
            let leaf = chain
                .first()
                .ok_or("Certificate chain was empty (Packed|Full)")?;
            let info = CertificateInfo::parse(leaf)?;
            if info.ou.as_deref() != Some("Authenticator Attestation") {
                return Err(
                    "Certificate OU was not \"Authenticator Attestation\" (Packed|Full)".to_owned(),
                );
            }
            if info.cn.as_deref().is_none_or(str::is_empty) {
                return Err("Certificate CN was empty (Packed|Full)".to_owned());
            }
            if info.o.as_deref().is_none_or(str::is_empty) {
                return Err("Certificate O was empty (Packed|Full)".to_owned());
            }
            if info.c.as_deref().is_none_or(|c| c.chars().count() != 2) {
                return Err(
                    "Certificate C was not two-character ISO 3166 code (Packed|Full)".to_owned(),
                );
            }
            if info.basic_constraints_ca {
                return Err(
                    "Certificate basic constraints CA was not `false` (Packed|Full)".to_owned(),
                );
            }
            if !info.is_v3 {
                return Err(
                    "Certificate version was not `3` (ASN.1 value of 2) (Packed|Full)".to_owned(),
                );
            }
            let now = std::time::SystemTime::now();
            if info.not_before > now {
                return Err("Certificate not good before (Packed|Full)".to_owned());
            }
            if info.not_after < now {
                return Err("Certificate not good after (Packed|Full)".to_owned());
            }
            if let Some(ext) = &info.aaguid_extension
                && ext.as_slice() != input.aaguid
            {
                return Err(format!(
                    "Certificate extension id-fido-gen-ce-aaguid ({OID_FIDO_GEN_CE_AAGUID}) value of \"{}\" was present but not equal to attestation statement AAGUID value of \"{}\" (Packed|Full)",
                    hex::encode(ext),
                    hex::encode(input.aaguid)
                ));
            }
            let key = certificate_cose_key(leaf)?;
            cose::verify(&key, sig, &signature_base, Some(alg))
        }
        None => {
            let key = CoseKey::decode(input.credential_public_key)?;
            cose::verify(&key, sig, &signature_base, Some(alg))
        }
    }
}

pub fn verify_fido_u2f(input: &AttestationInput<'_>) -> Result<bool, String> {
    let public_key = cose_to_pkcs(input.credential_public_key)?;
    let mut signature_base = vec![0x00];
    signature_base.extend_from_slice(input.rp_id_hash);
    signature_base.extend_from_slice(input.client_data_hash);
    signature_base.extend_from_slice(input.credential_id);
    signature_base.extend_from_slice(&public_key);

    let sig = stmt(input, "sig");
    let chain = x5c(input)
        .ok_or("No attestation certificate provided in attestation statement (FIDOU2F)")?;
    let sig = sig
        .and_then(Value::as_bytes)
        .ok_or("No attestation signature provided in attestation statement (FIDOU2F)")?;
    if input.aaguid.iter().any(|byte| *byte != 0) {
        return Err("AAGUID was not expected value".to_owned());
    }
    let leaf = chain
        .first()
        .ok_or("Certificate chain was empty (FIDOU2F)")?;
    let key = certificate_cose_key(leaf)?;
    cose::verify(&key, sig, &signature_base, Some(cose::ALG_ES256))
}

fn cose_to_pkcs(credential_public_key: &[u8]) -> Result<Vec<u8>, String> {
    let key = CoseKey::decode(credential_public_key)?;
    let x = key
        .bytes(cose::KEY_X)
        .ok_or("COSE public key was missing x")?;
    let mut out = vec![0x04];
    out.extend_from_slice(x);
    if let Some(y) = key.bytes(cose::KEY_Y) {
        out.extend_from_slice(y);
    }
    Ok(out)
}

struct CertificateInfo {
    c: Option<String>,
    o: Option<String>,
    ou: Option<String>,
    cn: Option<String>,
    basic_constraints_ca: bool,
    is_v3: bool,
    not_before: std::time::SystemTime,
    not_after: std::time::SystemTime,
    aaguid_extension: Option<Vec<u8>>,
}

fn oid(value: &str) -> Result<ObjectIdentifier, String> {
    ObjectIdentifier::new(value).map_err(|error| error.to_string())
}

impl CertificateInfo {
    fn parse(der: &[u8]) -> Result<Self, String> {
        let certificate = Certificate::from_der(der).map_err(|error| error.to_string())?;
        let tbs = &certificate.tbs_certificate;
        let mut info = Self {
            c: None,
            o: None,
            ou: None,
            cn: None,
            basic_constraints_ca: false,
            is_v3: tbs.version == x509_cert::certificate::Version::V3,
            not_before: tbs.validity.not_before.to_system_time(),
            not_after: tbs.validity.not_after.to_system_time(),
            aaguid_extension: None,
        };
        let (country, organization, unit, common) = (
            oid(OID_COUNTRY)?,
            oid(OID_ORGANIZATION)?,
            oid(OID_ORGANIZATIONAL_UNIT)?,
            oid(OID_COMMON_NAME)?,
        );
        for rdn in tbs.subject.0.iter() {
            let Some(attribute) = rdn.0.iter().next() else {
                continue;
            };
            let value = String::from_utf8_lossy(attribute.value.value()).into_owned();
            if attribute.oid == country {
                info.c = Some(value);
            } else if attribute.oid == organization {
                info.o = Some(value);
            } else if attribute.oid == unit {
                info.ou = Some(value);
            } else if attribute.oid == common {
                info.cn = Some(value);
            }
        }
        let (basic, aaguid) = (oid(OID_BASIC_CONSTRAINTS)?, oid(OID_FIDO_GEN_CE_AAGUID)?);
        for extension in tbs.extensions.iter().flatten() {
            if extension.extn_id == basic {
                let constraints = BasicConstraints::from_der(extension.extn_value.as_bytes())
                    .map_err(|error| error.to_string())?;
                info.basic_constraints_ca = constraints.ca;
            }
            if extension.extn_id == aaguid && info.aaguid_extension.is_none() {
                let value = OctetString::from_der(extension.extn_value.as_bytes())
                    .map_err(|error| error.to_string())?;
                info.aaguid_extension = Some(value.as_bytes().to_vec());
            }
        }
        Ok(info)
    }
}

fn int_key(key: i64) -> Value {
    Value::Integer(key.into())
}

pub fn certificate_cose_key(der: &[u8]) -> Result<CoseKey, String> {
    let certificate = Certificate::from_der(der).map_err(|error| error.to_string())?;
    let spki = &certificate.tbs_certificate.subject_public_key_info;
    let algorithm = spki.algorithm.oid;
    let raw = spki.subject_public_key.raw_bytes();
    let value = if algorithm == oid(OID_EC_PUBLIC_KEY)? {
        let parameters = spki
            .algorithm
            .parameters
            .as_ref()
            .ok_or("Certificate public key was missing parameters (EC2)")?;
        let named_curve =
            ObjectIdentifier::from_der(&parameters.to_der().map_err(|error| error.to_string())?)
                .map_err(|error| error.to_string())?;
        let (alg, crv) = if named_curve == oid(OID_SECP256R1)? {
            (cose::ALG_ES256, cose::CRV_P256)
        } else if named_curve == oid(OID_SECP384R1)? {
            (cose::ALG_ES384, cose::CRV_P384)
        } else {
            return Err(format!(
                "Certificate public key contained unexpected namedCurve {named_curve} (EC2)"
            ));
        };
        if raw.first() != Some(&0x04) {
            return Err(
                "TODO: Figure out how to handle public keys in \"compressed form\"".to_owned(),
            );
        }
        let half = (raw.len() - 1) / 2;
        let x = raw[1..1 + half].to_vec();
        let y = raw[1 + half..].to_vec();
        Value::Map(vec![
            (int_key(cose::KEY_KTY), int_key(cose::KTY_EC2)),
            (int_key(cose::KEY_ALG), int_key(alg)),
            (int_key(cose::KEY_CRV), int_key(crv)),
            (int_key(cose::KEY_X), Value::Bytes(x)),
            (int_key(cose::KEY_Y), Value::Bytes(y)),
        ])
    } else if algorithm == oid(OID_RSA_ENCRYPTION)? {
        let mut reader = DerReader::new(raw);
        let mut sequence = DerReader::new(reader.read_tlv(0x30).ok_or("Invalid RSA public key")?);
        let n = sequence.read_tlv(0x02).ok_or("Invalid RSA public key")?;
        let e = sequence.read_tlv(0x02).ok_or("Invalid RSA public key")?;
        Value::Map(vec![
            (int_key(cose::KEY_KTY), int_key(cose::KTY_RSA)),
            (int_key(cose::KEY_ALG), int_key(cose::ALG_RS256)),
            (int_key(cose::KEY_N), Value::Bytes(n.to_vec())),
            (int_key(cose::KEY_E), Value::Bytes(e.to_vec())),
        ])
    } else {
        let alg = if algorithm == oid(OID_ML_DSA_44)? {
            cose::ALG_ML_DSA_44
        } else if algorithm == oid(OID_ML_DSA_65)? {
            cose::ALG_ML_DSA_65
        } else if algorithm == oid(OID_ML_DSA_87)? {
            cose::ALG_ML_DSA_87
        } else {
            return Err(format!(
                "Certificate public key contained unexpected algorithm ID {algorithm}"
            ));
        };
        Value::Map(vec![
            (int_key(cose::KEY_KTY), int_key(cose::KTY_AKP)),
            (int_key(cose::KEY_ALG), int_key(alg)),
            (int_key(cose::KEY_PUB), Value::Bytes(raw.to_vec())),
        ])
    };
    Ok(CoseKey { value })
}
