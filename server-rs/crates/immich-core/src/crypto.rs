use std::path::PathBuf;

use base64::Engine;
use rand::Rng;
use sha1::Sha1;
use sha2::{Digest, Sha256};
use tokio::io::AsyncReadExt;
use uuid::Uuid;

pub const SALT_ROUNDS: u32 = 10;
const HASH_FILE_CHUNK: usize = 64 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum CryptoError {
    #[error(transparent)]
    Bcrypt(#[from] bcrypt::BcryptError),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("blocking task failed: {0}")]
    Join(#[from] tokio::task::JoinError),
}

pub fn random_uuid() -> Uuid {
    Uuid::new_v4()
}

pub fn random_bytes(size: usize) -> Vec<u8> {
    let mut bytes = vec![0u8; size];
    rand::rng().fill_bytes(&mut bytes);
    bytes
}

pub fn random_bytes_as_text(bytes: usize) -> String {
    let encoded = base64::engine::general_purpose::STANDARD.encode(random_bytes(bytes));
    encoded
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect()
}

pub fn hash_sha256(value: impl AsRef<[u8]>) -> [u8; 32] {
    Sha256::digest(value.as_ref()).into()
}

pub fn hash_sha1(value: impl AsRef<[u8]>) -> [u8; 20] {
    Sha1::digest(value.as_ref()).into()
}

pub async fn hash_file(path: impl Into<PathBuf>) -> Result<[u8; 20], CryptoError> {
    let mut file = tokio::fs::File::open(path.into()).await?;
    let mut hasher = Sha1::new();
    let mut buffer = vec![0u8; HASH_FILE_CHUNK];
    loop {
        let read = file.read(&mut buffer).await?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher.finalize().into())
}

pub async fn hash_bcrypt(data: impl Into<Vec<u8>>, rounds: u32) -> Result<String, CryptoError> {
    let data = data.into();
    let hash = tokio::task::spawn_blocking(move || bcrypt::hash(data, rounds)).await??;
    Ok(hash)
}

pub async fn compare_bcrypt(data: impl Into<Vec<u8>>, encrypted: impl Into<String>) -> bool {
    let data = data.into();
    let encrypted = encrypted.into();
    tokio::task::spawn_blocking(move || bcrypt::verify(data, &encrypted).unwrap_or(false))
        .await
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn hashes_match_node() {
        assert_eq!(
            hex(&hash_sha256("abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            hex(&hash_sha1("abc")),
            "a9993e364706816aba3e25717850c26c9cd0d89d"
        );
        assert_eq!(
            hex(&hash_sha1("")),
            "da39a3ee5e6b4b0d3255bfef95601890afd80709"
        );
    }

    #[test]
    fn random_text_strips_non_word_characters() {
        for _ in 0..200 {
            let text = random_bytes_as_text(48);
            assert!(text.chars().all(|c| c.is_ascii_alphanumeric()));
            assert!(text.len() <= 64);
        }
        assert_eq!(random_bytes(16).len(), 16);
        assert_eq!(random_uuid().get_version_num(), 4);
    }

    #[tokio::test]
    async fn bcrypt_round_trip() {
        let hash = hash_bcrypt("password", 4).await.ok();
        let hash = hash.unwrap_or_default();
        assert!(hash.starts_with("$2b$04$"));
        assert!(compare_bcrypt("password", hash.clone()).await);
        assert!(!compare_bcrypt("wrong", hash).await);
        assert!(!compare_bcrypt("password", "not-a-hash").await);
        assert!(
            !compare_bcrypt(
                "password",
                "$2b$10$abcdefghijklmnopqrstuuABCDEFGHIJKLMNOPQRSTUVWXYZabcde"
            )
            .await
        );
    }

    #[tokio::test]
    async fn hashes_files_with_sha1() {
        let dir = std::env::temp_dir().join(format!("immich-core-{}", random_uuid()));
        let created = tokio::fs::create_dir_all(&dir).await;
        assert!(created.is_ok());
        let path = dir.join("file.txt");
        assert!(tokio::fs::write(&path, b"hello world").await.is_ok());
        let digest = hash_file(&path).await.ok().map(|digest| hex(&digest));
        assert_eq!(
            digest.as_deref(),
            Some("2aae6c35c94fcfb415dbe95f408b9ce91ee846ed")
        );
        let _ = tokio::fs::remove_dir_all(&dir).await;
    }
}
