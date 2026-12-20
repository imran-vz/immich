use anyhow::anyhow;
use bytes::Bytes;
use futures::Stream;
use immich_core::{ApiError, ApiResult};
use immich_openapi::refine::sanitize_filename;
use tokio::io::AsyncWriteExt;
use uuid::Uuid;

use super::storage::{FOLDER_PROFILE, get_filename_extension, get_folder_location, is_profile};
use crate::ctx::Ctx;
use crate::media::{self, image::DecodeOptions, image::Input};
use crate::storage::StorageCore;

const PROFILE_FIELD: &str = "file";

fn is_multipart(content_type: Option<&str>) -> bool {
    content_type.is_some_and(|value| {
        value
            .split(';')
            .next()
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase()
            .starts_with("multipart/")
    })
}

fn multipart_error(error: multer::Error) -> ApiError {
    match error {
        multer::Error::NoBoundary => ApiError::bad_request("Multipart: Boundary not found"),
        multer::Error::IncompleteStream
        | multer::Error::IncompleteFieldData { .. }
        | multer::Error::IncompleteHeaders => {
            ApiError::bad_request("Multipart: Unexpected end of form")
        }
        multer::Error::StreamReadFailed(error) => ApiError::internal(anyhow!("{error}")),
        other => ApiError::bad_request(format!("Multipart: {other}")),
    }
}

async fn remove_quietly(path: &str) {
    let _ = tokio::fs::remove_file(path).await;
}

async fn write_field(field: &mut multer::Field<'_>, path: &str) -> ApiResult<u64> {
    let mut file = tokio::fs::File::create(path).await?;
    let mut size = 0u64;
    while let Some(chunk) = field.chunk().await.map_err(multipart_error)? {
        size += chunk.len() as u64;
        file.write_all(&chunk).await?;
    }
    file.flush().await?;
    Ok(size)
}

pub async fn receive_upload<S, O, E>(
    ctx: &Ctx,
    user_id: Uuid,
    content_type: Option<&str>,
    stream: S,
) -> ApiResult<Option<String>>
where
    S: Stream<Item = Result<O, E>> + Send + 'static,
    O: Into<Bytes> + 'static,
    E: Into<Box<dyn std::error::Error + Send + Sync>> + 'static,
{
    let Some(content_type) = content_type.filter(|value| is_multipart(Some(value))) else {
        return Ok(None);
    };
    let boundary = multer::parse_boundary(content_type)
        .map_err(|_| ApiError::bad_request("Multipart: Boundary not found"))?;
    StorageCore::from_ctx(ctx).guard_write()?;
    let mut multipart = multer::Multipart::new(stream, boundary);
    let mut body_filename: Option<String> = None;
    let mut uploaded: Option<String> = None;

    let result = async {
        while let Some(mut field) = multipart.next_field().await.map_err(multipart_error)? {
            let name = field.name().unwrap_or_default().to_owned();
            let Some(original_name) = field.file_name().map(str::to_owned) else {
                let text = field.text().await.map_err(multipart_error)?;
                if name == "filename" && body_filename.is_none() {
                    body_filename = Some(text);
                }
                continue;
            };
            if original_name.is_empty() {
                while field.chunk().await.map_err(multipart_error)?.is_some() {}
                continue;
            }
            if name != PROFILE_FIELD || uploaded.is_some() {
                return Err(ApiError::bad_request(format!(
                    "Unexpected file field - {name}"
                )));
            }
            let filename = body_filename
                .clone()
                .filter(|value| !value.is_empty())
                .unwrap_or(original_name);
            if !is_profile(&filename) {
                tracing::error!(target: "AssetMediaService", "Unsupported file type {filename}");
                return Err(ApiError::bad_request(format!(
                    "Unsupported file type {filename}"
                )));
            }
            let folder = get_folder_location(ctx, FOLDER_PROFILE, user_id);
            tokio::fs::create_dir_all(&folder).await?;
            let upload_name = sanitize_filename(&format!(
                "{}{}",
                Uuid::new_v4(),
                get_filename_extension(&filename)
            ));
            let path = folder.join(upload_name).to_string_lossy().into_owned();
            uploaded = Some(path.clone());
            let size = write_field(&mut field, &path).await?;
            if size == 0 {
                remove_quietly(&path).await;
                uploaded = None;
                return Err(ApiError::bad_request("File is empty"));
            }
        }
        Ok(())
    }
    .await;

    if let Err(error) = result {
        if let Some(path) = &uploaded {
            remove_quietly(path).await;
        }
        return Err(error);
    }
    Ok(uploaded)
}

pub async fn generate_profile_image(
    ctx: &Ctx,
    user_id: Uuid,
    input: &str,
) -> anyhow::Result<String> {
    StorageCore::from_ctx(ctx).guard_write()?;
    let config = media::image_config(ctx)
        .await
        .map_err(|error| anyhow!("{error}"))?;
    let folder = get_folder_location(ctx, FOLDER_PROFILE, user_id);
    let output = folder.join(format!("{}.{}", Uuid::new_v4(), config.thumbnail.format));
    tokio::fs::create_dir_all(&folder).await?;
    let decoded = media::image::decode_image(
        ctx,
        Input::Path(input.to_owned()),
        DecodeOptions {
            profile: media::image::parse_profile(&config.colorspace),
            strict: true,
            orientation: None,
            size: None,
        },
    )
    .await
    .map_err(|error| anyhow!("{error}"))?;
    let output = output.to_string_lossy().into_owned();
    let options = config
        .thumbnail
        .options(media::THUMBNAIL_DECODING_TIER, Vec::new());
    media::image::generate_thumbnail(ctx, &decoded, &options, &output)
        .await
        .map_err(|error| anyhow!("{error}"))?;
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multipart_detection() {
        assert!(is_multipart(Some("multipart/form-data; boundary=x")));
        assert!(!is_multipart(Some("application/json")));
        assert!(!is_multipart(None));
    }
}
