use bytes::Bytes;
use futures::Stream;
use immich_core::error::{ApiError, ApiResult};
use tokio::io::AsyncWriteExt;

use super::names::is_valid_database_backup_name;
use super::{INVALID_BACKUP_NAME, backups_folder};
use crate::ctx::Ctx;
use crate::storage::{StorageCore, node_path};

const FILE_FIELD: &str = "file";

fn is_multipart(content_type: &str) -> bool {
    content_type
        .split(';')
        .next()
        .map(|mime| mime.trim().to_ascii_lowercase().starts_with("multipart/"))
        .unwrap_or(false)
}

fn busboy_basename(filename: &str) -> &str {
    filename.rsplit(['/', '\\']).next().unwrap_or(filename)
}

fn multipart_error(error: multer::Error) -> ApiError {
    match error {
        multer::Error::NoBoundary => ApiError::bad_request("Multipart: Boundary not found"),
        multer::Error::IncompleteStream
        | multer::Error::IncompleteFieldData { .. }
        | multer::Error::IncompleteHeaders => {
            ApiError::bad_request("Multipart: Unexpected end of form")
        }
        multer::Error::StreamReadFailed(error) => ApiError::internal(anyhow::anyhow!("{error}")),
        other => ApiError::bad_request(format!("Multipart: {other}")),
    }
}

struct Partial {
    path: String,
    kept: bool,
}

impl Drop for Partial {
    fn drop(&mut self) {
        if !self.kept {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

pub async fn receive_backup<S, O, E>(
    ctx: &Ctx,
    content_type: Option<&str>,
    body: S,
) -> ApiResult<()>
where
    S: Stream<Item = Result<O, E>> + Send + 'static,
    O: Into<Bytes> + 'static,
    E: Into<Box<dyn std::error::Error + Send + Sync>> + 'static,
{
    let missing = || {
        ApiError::internal(anyhow::anyhow!(
            "Cannot read properties of undefined (reading 'originalname')"
        ))
    };
    let Some(content_type) = content_type.filter(|value| is_multipart(value)) else {
        return Err(missing());
    };
    let boundary = crate::asset_media::upload::receive::check_request(content_type.as_bytes())?;
    StorageCore::from_ctx(ctx).guard_write()?;
    let mut multipart = multer::Multipart::new(body, boundary);
    let folder = backups_folder(ctx);
    let mut received: Option<(String, Partial)> = None;

    while let Some(mut field) = multipart.next_field().await.map_err(multipart_error)? {
        let Some(original_name) = field.file_name().map(str::to_owned) else {
            while field.chunk().await.map_err(multipart_error)?.is_some() {}
            continue;
        };
        if original_name.is_empty() {
            while field.chunk().await.map_err(multipart_error)?.is_some() {}
            continue;
        }
        let name = field.name().unwrap_or_default().to_owned();
        if name != FILE_FIELD || received.is_some() {
            return Err(ApiError::bad_request(format!(
                "Unexpected file field - {name}"
            )));
        }
        let partial = Partial {
            path: node_path::join([
                folder.as_str(),
                &format!(".uploaded-{}.partial", uuid::Uuid::new_v4()),
            ]),
            kept: false,
        };
        let mut file = tokio::fs::File::create(&partial.path)
            .await
            .map_err(ApiError::internal)?;
        while let Some(chunk) = field.chunk().await.map_err(multipart_error)? {
            file.write_all(&chunk).await.map_err(ApiError::internal)?;
        }
        file.flush().await.map_err(ApiError::internal)?;
        received = Some((busboy_basename(&original_name).to_owned(), partial));
    }

    let Some((original_name, mut partial)) = received else {
        return Err(missing());
    };
    let filename = node_path::basename(&original_name).to_owned();
    if !is_valid_database_backup_name(&filename) {
        return Err(ApiError::bad_request(INVALID_BACKUP_NAME));
    }
    let target = node_path::join([folder.as_str(), &format!("uploaded-{filename}")]);
    tokio::fs::rename(&partial.path, &target)
        .await
        .map_err(ApiError::internal)?;
    partial.kept = true;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multipart_detection_and_names() {
        assert!(is_multipart("multipart/form-data; boundary=x"));
        assert!(!is_multipart("application/json"));
        assert!(is_multipart("Multipart/Mixed"));
        assert_eq!(busboy_basename("a/b\\c.sql"), "c.sql");
        assert_eq!(busboy_basename("c.sql"), "c.sql");
    }
}
