use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use futures::StreamExt;
use serde::Deserialize;
use tokio::io::AsyncWriteExt;

use crate::config::Settings;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
const READ_TIMEOUT: Duration = Duration::from_secs(60);

static ACTIVE: AtomicUsize = AtomicUsize::new(0);

struct Active;

impl Active {
    fn start() -> Self {
        ACTIVE.fetch_add(1, Ordering::SeqCst);
        Self
    }
}

impl Drop for Active {
    fn drop(&mut self) {
        ACTIVE.fetch_sub(1, Ordering::SeqCst);
    }
}

pub fn in_progress() -> bool {
    ACTIVE.load(Ordering::SeqCst) > 0
}

const IGNORED_SUFFIXES: [&str; 2] = [".armnn", ".rknn"];

#[derive(Debug, thiserror::Error)]
pub enum DownloadError {
    #[error("{0}")]
    Http(#[from] reqwest::Error),
    #[error("{0}")]
    Io(#[from] std::io::Error),
    #[error("{0}")]
    Invalid(String),
}

#[derive(Debug, Deserialize)]
struct Sibling {
    rfilename: String,
}

#[derive(Debug, Deserialize)]
struct RepoInfo {
    #[serde(default)]
    siblings: Vec<Sibling>,
}

pub fn ignored(file: &str) -> bool {
    IGNORED_SUFFIXES.iter().any(|suffix| file.ends_with(suffix))
}

fn safe_join(root: &Path, file: &str) -> Result<PathBuf, DownloadError> {
    let relative = Path::new(file);
    let safe = relative
        .components()
        .all(|component| matches!(component, Component::Normal(_)));
    if !safe {
        return Err(DownloadError::Invalid(format!(
            "Refusing to write outside cache: {file}"
        )));
    }
    Ok(root.join(relative))
}

fn encode_path(file: &str) -> String {
    file.split('/')
        .map(|segment| {
            segment
                .bytes()
                .map(|byte| match byte {
                    b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                        char::from(byte).to_string()
                    }
                    other => format!("%{other:02X}"),
                })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn client() -> Result<reqwest::Client, DownloadError> {
    let mut headers = reqwest::header::HeaderMap::new();
    if let Ok(token) = std::env::var("HF_TOKEN")
        && !token.is_empty()
        && let Ok(value) = reqwest::header::HeaderValue::from_str(&format!("Bearer {token}"))
    {
        headers.insert(reqwest::header::AUTHORIZATION, value);
    }
    Ok(reqwest::Client::builder()
        .user_agent("immich-ml")
        .connect_timeout(CONNECT_TIMEOUT)
        .read_timeout(READ_TIMEOUT)
        .default_headers(headers)
        .build()?)
}

async fn fetch(client: &reqwest::Client, url: &str, target: &Path) -> Result<(), DownloadError> {
    let response = client.get(url).send().await?.error_for_status()?;
    if let Some(parent) = target.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    let partial = target.with_extension(format!(
        "{}.incomplete",
        target
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
    ));
    let mut file = tokio::fs::File::create(&partial).await?;
    let mut stream = response.bytes_stream();
    while let Some(chunk) = stream.next().await {
        file.write_all(&chunk?).await?;
    }
    file.flush().await?;
    drop(file);
    tokio::fs::rename(&partial, target).await?;
    Ok(())
}

pub async fn snapshot(
    settings: &Settings,
    name: &str,
    cache_dir: &Path,
) -> Result<(), DownloadError> {
    let endpoint = settings.hf_endpoint.trim_end_matches('/');
    let repo = format!("{}/{}", settings.model_organization, name);
    let revision = &settings.model_revision;
    let client = client()?;
    let info: RepoInfo = client
        .get(format!(
            "{endpoint}/api/models/{repo}/revision/{}",
            encode_path(revision)
        ))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    tokio::fs::create_dir_all(cache_dir).await?;
    for sibling in info
        .siblings
        .iter()
        .filter(|sibling| !ignored(&sibling.rfilename))
    {
        let target = safe_join(cache_dir, &sibling.rfilename)?;
        if tokio::fs::try_exists(&target).await.unwrap_or(false) {
            continue;
        }
        let url = format!(
            "{endpoint}/{repo}/resolve/{}/{}",
            encode_path(revision),
            encode_path(&sibling.rfilename)
        );
        tracing::debug!(target: "MachineLearning", "Downloading {url}");
        fetch(&client, &url, &target).await?;
    }
    Ok(())
}

pub fn download_snapshot(
    settings: &Settings,
    name: &str,
    cache_dir: &Path,
) -> Result<(), DownloadError> {
    let _active = Active::start();
    match tokio::runtime::Handle::try_current() {
        Ok(handle) => handle.block_on(snapshot(settings, name, cache_dir)),
        Err(_) => tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?
            .block_on(snapshot(settings, name, cache_dir)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_accelerator_formats() {
        assert!(ignored("detection/rknpu/rk3588/model.rknn"));
        assert!(ignored("model.armnn"));
        assert!(!ignored("detection/model.onnx"));
        assert!(!ignored("recognition/charset.txt"));
    }

    #[test]
    fn refuses_paths_outside_cache() {
        let root = Path::new("/cache");
        assert!(safe_join(root, "../etc/passwd").is_err());
        assert!(safe_join(root, "/etc/passwd").is_err());
        assert_eq!(
            safe_join(root, "textual/model.onnx").ok(),
            Some(PathBuf::from("/cache/textual/model.onnx"))
        );
    }

    #[test]
    fn reports_running_downloads() {
        assert!(!in_progress());
        let first = Active::start();
        let second = Active::start();
        drop(first);
        assert!(in_progress());
        drop(second);
        assert!(!in_progress());
    }

    #[test]
    fn encodes_each_segment() {
        assert_eq!(encode_path("a b/c+d.onnx"), "a%20b/c%2Bd.onnx");
    }
}
