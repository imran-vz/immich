use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ciborium::Value as Cbor;
use p256::ecdsa::signature::hazmat::PrehashSigner;
use p256::ecdsa::{Signature, SigningKey};
use serde_json::{Value, json};

use super::cose;
use super::signature::{Hash, digest};

pub const FLAG_UP: u8 = 0x01;
pub const FLAG_UV: u8 = 0x04;
pub const FLAG_BE: u8 = 0x08;
pub const FLAG_BS: u8 = 0x10;
pub const FLAG_AT: u8 = 0x40;

pub struct SoftAuthenticator {
    pub key: SigningKey,
    pub credential_id: Vec<u8>,
    pub aaguid: [u8; 16],
    pub counter: u32,
    pub flags: u8,
}

fn b64(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

fn int(value: i64) -> Cbor {
    Cbor::Integer(value.into())
}

pub enum Attestation {
    None,
    Packed,
}

impl SoftAuthenticator {
    pub fn new(seed: u8, aaguid: [u8; 16]) -> Self {
        let key = SigningKey::from_slice(&[seed; 32]).expect("test fixture");
        Self {
            key,
            credential_id: (0..32).map(|index| seed.wrapping_add(index)).collect(),
            aaguid,
            counter: 0,
            flags: FLAG_UP | FLAG_UV | FLAG_BE | FLAG_BS,
        }
    }

    pub fn cose_public_key(&self) -> Vec<u8> {
        let point = self.key.verifying_key().to_sec1_point(false);
        let bytes = point.as_bytes();
        let value = Cbor::Map(vec![
            (int(cose::KEY_KTY), int(cose::KTY_EC2)),
            (int(cose::KEY_ALG), int(cose::ALG_ES256)),
            (int(cose::KEY_CRV), int(cose::CRV_P256)),
            (int(cose::KEY_X), Cbor::Bytes(bytes[1..33].to_vec())),
            (int(cose::KEY_Y), Cbor::Bytes(bytes[33..65].to_vec())),
        ]);
        cose::encode(&value).expect("test fixture")
    }

    pub fn auth_data(&self, rp_id: &str, attested: bool) -> Vec<u8> {
        let mut data = digest(Hash::Sha256, rp_id.as_bytes());
        data.push(self.flags | if attested { FLAG_AT } else { 0 });
        data.extend_from_slice(&self.counter.to_be_bytes());
        if attested {
            data.extend_from_slice(&self.aaguid);
            data.extend_from_slice(
                &u16::try_from(self.credential_id.len())
                    .expect("test fixture")
                    .to_be_bytes(),
            );
            data.extend_from_slice(&self.credential_id);
            data.extend_from_slice(&self.cose_public_key());
        }
        data
    }

    fn sign(&self, data: &[u8]) -> Vec<u8> {
        let prehash = digest(Hash::Sha256, data);
        let signature: Signature = self.key.sign_prehash(&prehash).expect("test fixture");
        signature.to_der().as_bytes().to_vec()
    }

    pub fn client_data(kind: &str, challenge: &str, origin: &str) -> Vec<u8> {
        json!({ "type": kind, "challenge": challenge, "origin": origin, "crossOrigin": false })
            .to_string()
            .into_bytes()
    }

    pub fn register(
        &self,
        challenge: &str,
        origin: &str,
        rp_id: &str,
        attestation: Attestation,
    ) -> Value {
        let client_data = Self::client_data("webauthn.create", challenge, origin);
        let auth_data = self.auth_data(rp_id, true);
        let att_stmt = match attestation {
            Attestation::None => Cbor::Map(vec![]),
            Attestation::Packed => {
                let mut signed = auth_data.clone();
                signed.extend(digest(Hash::Sha256, &client_data));
                Cbor::Map(vec![
                    (Cbor::Text("alg".to_owned()), int(cose::ALG_ES256)),
                    (
                        Cbor::Text("sig".to_owned()),
                        Cbor::Bytes(self.sign(&signed)),
                    ),
                ])
            }
        };
        let fmt = match attestation {
            Attestation::None => "none",
            Attestation::Packed => "packed",
        };
        let object = Cbor::Map(vec![
            (Cbor::Text("fmt".to_owned()), Cbor::Text(fmt.to_owned())),
            (Cbor::Text("attStmt".to_owned()), att_stmt),
            (Cbor::Text("authData".to_owned()), Cbor::Bytes(auth_data)),
        ]);
        let id = b64(&self.credential_id);
        json!({
            "id": id,
            "rawId": id,
            "type": "public-key",
            "response": {
                "clientDataJSON": b64(&client_data),
                "attestationObject": b64(&cose::encode(&object).expect("test fixture")),
                "transports": ["internal", "hybrid"],
            },
            "clientExtensionResults": {},
            "authenticatorAttachment": "platform",
        })
    }

    pub fn assert(
        &mut self,
        challenge: &str,
        origin: &str,
        rp_id: &str,
        user_handle: Option<&str>,
    ) -> Value {
        self.counter += 1;
        let client_data = Self::client_data("webauthn.get", challenge, origin);
        let auth_data = self.auth_data(rp_id, false);
        let mut signed = auth_data.clone();
        signed.extend(digest(Hash::Sha256, &client_data));
        let id = b64(&self.credential_id);
        let mut response = json!({
            "clientDataJSON": b64(&client_data),
            "authenticatorData": b64(&auth_data),
            "signature": b64(&self.sign(&signed)),
        });
        if let Some(handle) = user_handle {
            response["userHandle"] = Value::String(b64(handle.as_bytes()));
        }
        json!({
            "id": id,
            "rawId": id,
            "type": "public-key",
            "response": response,
            "clientExtensionResults": {},
            "authenticatorAttachment": "platform",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::webauthn;
    use super::*;

    const ORIGIN: &str = "http://localhost:2283";
    const RP_ID: &str = "localhost";

    async fn accept(_: String) -> Result<bool, String> {
        Ok(true)
    }

    async fn reject(_: String) -> Result<bool, String> {
        Ok(false)
    }

    #[tokio::test]
    async fn registration_none_and_packed() {
        let authenticator = SoftAuthenticator::new(3, [0; 16]);
        for attestation in [Attestation::None, Attestation::Packed] {
            let response = authenticator.register("abc", ORIGIN, RP_ID, attestation);
            let info = webauthn::verify_registration(&response, accept, ORIGIN, RP_ID)
                .await
                .expect("test fixture")
                .expect("test fixture");
            assert_eq!(info.credential_id, b64(&authenticator.credential_id));
            assert_eq!(info.public_key, authenticator.cose_public_key());
            assert_eq!(info.device_type, "multiDevice");
            assert!(info.backed_up);
            assert_eq!(info.aaguid, "00000000-0000-0000-0000-000000000000");
        }
    }

    #[tokio::test]
    async fn registration_failures() {
        let authenticator = SoftAuthenticator::new(4, [0; 16]);
        let response = authenticator.register("abc", ORIGIN, RP_ID, Attestation::Packed);
        assert!(
            webauthn::verify_registration(&response, reject, ORIGIN, RP_ID)
                .await
                .is_err()
        );
        assert!(
            webauthn::verify_registration(&response, accept, "http://evil", RP_ID)
                .await
                .is_err()
        );
        assert!(
            webauthn::verify_registration(&response, accept, ORIGIN, "example.com")
                .await
                .is_err()
        );
        let mut tampered = response.clone();
        tampered["rawId"] = Value::String("other".to_owned());
        assert!(
            webauthn::verify_registration(&tampered, accept, ORIGIN, RP_ID)
                .await
                .is_err()
        );

        let mut forged = response.clone();
        forged["response"]["clientDataJSON"] = Value::String(b64(&SoftAuthenticator::client_data(
            "webauthn.create",
            "other",
            ORIGIN,
        )));
        let packed_sig_mismatch =
            webauthn::verify_registration(&forged, accept, ORIGIN, RP_ID).await;
        assert!(packed_sig_mismatch.is_ok_and(|result| result.is_none()));

        let mut no_uv = SoftAuthenticator::new(6, [0; 16]);
        no_uv.flags = FLAG_UP;
        let response = no_uv.register("abc", ORIGIN, RP_ID, Attestation::None);
        assert!(
            webauthn::verify_registration(&response, accept, ORIGIN, RP_ID)
                .await
                .is_err()
        );

        let mut bad_backup = SoftAuthenticator::new(7, [0; 16]);
        bad_backup.flags = FLAG_UP | FLAG_UV | FLAG_BS;
        let response = bad_backup.register("abc", ORIGIN, RP_ID, Attestation::None);
        assert!(
            webauthn::verify_registration(&response, accept, ORIGIN, RP_ID)
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn authentication_round_trip() {
        let mut authenticator = SoftAuthenticator::new(8, [0; 16]);
        let public_key = authenticator.cose_public_key();
        let response = authenticator.assert("xyz", ORIGIN, RP_ID, Some("user"));
        let counter = webauthn::verify_authentication(
            &response,
            accept,
            ORIGIN,
            RP_ID,
            webauthn::StoredCredential {
                public_key: &public_key,
                counter: 0,
            },
        )
        .await
        .expect("test fixture");
        assert_eq!(counter, Some(1));

        let replay = webauthn::verify_authentication(
            &response,
            accept,
            ORIGIN,
            RP_ID,
            webauthn::StoredCredential {
                public_key: &public_key,
                counter: 1,
            },
        )
        .await;
        assert!(replay.is_err());

        let other = SoftAuthenticator::new(9, [0; 16]).cose_public_key();
        let wrong_key = webauthn::verify_authentication(
            &response,
            accept,
            ORIGIN,
            RP_ID,
            webauthn::StoredCredential {
                public_key: &other,
                counter: 0,
            },
        )
        .await;
        assert!(wrong_key.is_ok_and(|result| result.is_none()));
    }
}
