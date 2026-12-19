use axum::response::Response;
use http::{HeaderName, HeaderValue, StatusCode};
use immich_core::mime_types;
use immich_core::{ApiError, ApiResult};
use immich_db::repos::asset_media as repo;
use immich_openapi::refine::sanitize_filename;
use immich_openapi::{AssetMediaSize, Permission};
use url::form_urlencoded;
use uuid::Uuid;

use crate::access::{PersonId, require_access, require_person_access};
use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::file_response::{self, CacheControl, FileRequest, ImmichFileResponse};
use crate::system_config;

const LOG_CONTEXT: &str = "AssetMediaService";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThumbnailResult {
    File(ImmichFileResponse),
    Redirect(RedirectTarget),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RedirectTarget {
    Original,
    Preview,
}

pub fn cross_origin_header(auth: &Auth) -> Option<(HeaderName, HeaderValue)> {
    auth.session
        .as_ref()
        .is_none_or(|session| session.explicit)
        .then(|| {
            (
                HeaderName::from_static("cross-origin-resource-policy"),
                HeaderValue::from_static("cross-origin"),
            )
        })
}

fn basename(path: &str) -> &str {
    let trimmed = path.trim_end_matches('/');
    trimmed.rsplit('/').next().unwrap_or(trimmed)
}

pub fn get_file_name_without_extension(path: &str) -> String {
    let extension = mime_types::get_filename_extension(path);
    let base = basename(path);
    if extension.is_empty() {
        return base.to_owned();
    }
    base.strip_suffix(extension).unwrap_or(base).to_owned()
}

pub fn get_download_file_name(
    original_path: &str,
    original_file_name: &str,
    path: &str,
    storage_template_enabled: bool,
) -> String {
    let library_file_name = if storage_template_enabled {
        original_path
    } else {
        original_file_name
    };
    let name = sanitize_filename(&get_file_name_without_extension(library_file_name));
    let name = if name.is_empty() {
        "unnamed".to_owned()
    } else {
        name
    };
    format!("{name}{}", mime_types::get_filename_extension(path))
}

fn size_name(size: AssetMediaSize) -> &'static str {
    match size {
        AssetMediaSize::Fullsize => "fullsize",
        AssetMediaSize::Preview => "preview",
        AssetMediaSize::Thumbnail => "thumbnail",
    }
}

async fn send(
    request: FileRequest<'_>,
    file: ApiResult<ImmichFileResponse>,
) -> ApiResult<Response> {
    let file = match file {
        Ok(file) => file,
        Err(error) => {
            tracing::debug!(target: LOG_CONTEXT, "Failed to serve file: {error}");
            return Err(ApiError::status(StatusCode::NOT_FOUND));
        }
    };
    file_response::send_file(request, file)
        .await
        .map_err(|_| ApiError::status(StatusCode::NOT_FOUND))
}

pub async fn get_original(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    edited: bool,
) -> ApiResult<ImmichFileResponse> {
    require_access(ctx, auth, Permission::AssetDownload, &[id]).await?;
    let config = system_config::get_config(ctx, true).await?;
    let asset = repo::get_for_original(&ctx.db.api, id, auth.is_edited_only(edited))
        .await?
        .ok_or_else(|| ApiError::internal(anyhow::anyhow!("no result")))?;
    let path = asset
        .edited_path
        .clone()
        .unwrap_or_else(|| asset.original_path.clone());
    let file_name = get_download_file_name(
        &asset.original_path,
        &asset.original_file_name,
        &path,
        config.bool("storageTemplate.enabled"),
    );
    Ok(ImmichFileResponse {
        content_type: mime_types::lookup(&path).to_owned(),
        path,
        cache_control: CacheControl::PrivateWithCache,
        file_name: Some(file_name),
    })
}

pub async fn download_original(
    ctx: &Ctx,
    auth: &Auth,
    request: FileRequest<'_>,
    id: Uuid,
    edited: bool,
) -> ApiResult<Response> {
    send(request, get_original(ctx, auth, id, edited).await).await
}

pub async fn get_thumbnail(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    size: Option<AssetMediaSize>,
    edited: bool,
) -> ApiResult<ThumbnailResult> {
    require_access(ctx, auth, Permission::AssetView, &[id]).await?;
    let edited = auth.is_edited_only(edited);
    let file_type = size.unwrap_or(AssetMediaSize::Thumbnail);
    let asset = repo::get_for_thumbnail(&ctx.db.api, id, size_name(file_type), edited)
        .await?
        .ok_or_else(|| ApiError::internal(anyhow::anyhow!("no result")))?;

    if file_type == AssetMediaSize::Fullsize
        && mime_types::is_web_supported_image(&asset.original_path)
        && !edited
    {
        return Ok(ThumbnailResult::Redirect(RedirectTarget::Original));
    }

    let Some(path) = asset.path.filter(|path| !path.is_empty()) else {
        if size == Some(AssetMediaSize::Fullsize) {
            return Ok(ThumbnailResult::Redirect(RedirectTarget::Preview));
        }
        return Err(ApiError::not_found("Asset media not found"));
    };

    let base = if auth.is_metadata_hidden() {
        id.to_string()
    } else {
        get_file_name_without_extension(&asset.original_file_name)
    };
    let file_name = format!(
        "{base}_{}{}",
        size_name(file_type),
        mime_types::get_filename_extension(&path)
    );
    Ok(ThumbnailResult::File(ImmichFileResponse {
        file_name: Some(file_name),
        content_type: mime_types::lookup(&path).to_owned(),
        path,
        cache_control: CacheControl::PrivateWithCache,
    }))
}

pub fn redirect_url(url: &str, target: RedirectTarget) -> String {
    let mut parts = url.split('?');
    let path = parts.next().unwrap_or_default();
    let search = parts.next().unwrap_or_default();
    let mut params: Vec<(String, String)> = form_urlencoded::parse(search.as_bytes())
        .into_owned()
        .collect();
    let path = match target {
        RedirectTarget::Original => {
            params.retain(|(key, _)| key != "size");
            "original"
        }
        RedirectTarget::Preview => {
            let mut found = false;
            params.retain_mut(|(key, value)| {
                if key != "size" {
                    return true;
                }
                if found {
                    return false;
                }
                found = true;
                *value = size_name(AssetMediaSize::Preview).to_owned();
                true
            });
            if !found {
                params.push((
                    "size".to_owned(),
                    size_name(AssetMediaSize::Preview).to_owned(),
                ));
            }
            path
        }
    };
    let query = form_urlencoded::Serializer::new(String::new())
        .extend_pairs(params)
        .finish();
    format!("{path}?{query}")
}

pub async fn view_thumbnail(
    ctx: &Ctx,
    auth: &Auth,
    request: FileRequest<'_>,
    url: &str,
    id: Uuid,
    size: Option<AssetMediaSize>,
    edited: bool,
) -> ApiResult<Response> {
    match get_thumbnail(ctx, auth, id, size, edited).await? {
        ThumbnailResult::File(file) => send(request, Ok(file)).await,
        ThumbnailResult::Redirect(target) => {
            Ok(file_response::redirect(request, &redirect_url(url, target)))
        }
    }
}

pub async fn get_video(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<ImmichFileResponse> {
    require_access(ctx, auth, Permission::AssetView, &[id]).await?;
    let asset = repo::get_for_video(&ctx.db.api, id)
        .await?
        .ok_or_else(|| ApiError::not_found("Asset not found or asset is not a video"))?;
    let path = asset
        .encoded_video_path
        .filter(|path| !path.is_empty())
        .unwrap_or(asset.original_path);
    Ok(ImmichFileResponse {
        content_type: mime_types::lookup(&path).to_owned(),
        path,
        cache_control: CacheControl::PrivateWithCache,
        file_name: None,
    })
}

pub async fn playback_video(
    ctx: &Ctx,
    auth: &Auth,
    request: FileRequest<'_>,
    id: Uuid,
) -> ApiResult<Response> {
    send(request, get_video(ctx, auth, id).await).await
}

pub async fn get_person_thumbnail(
    ctx: &Ctx,
    auth: &Auth,
    person_group_id: Uuid,
) -> ApiResult<ImmichFileResponse> {
    require_person_access(
        ctx,
        auth,
        Permission::PersonRead,
        &[PersonId {
            owner_id: auth.user.id,
            person_group_id,
        }],
    )
    .await?;
    let person = repo::get_person_for_thumbnail(&ctx.db.api, auth.user.id, person_group_id).await?;
    let path = person
        .and_then(|person| {
            person
                .thumbnail_path
                .filter(|path| !path.is_empty())
                .or(person.shared_thumbnail_path.filter(|path| !path.is_empty()))
        })
        .ok_or_else(|| ApiError::status(StatusCode::NOT_FOUND))?;
    Ok(ImmichFileResponse {
        content_type: mime_types::lookup(&path).to_owned(),
        path,
        cache_control: CacheControl::PrivateWithoutCache,
        file_name: None,
    })
}

pub async fn person_thumbnail(
    ctx: &Ctx,
    auth: &Auth,
    request: FileRequest<'_>,
    person_group_id: Uuid,
) -> ApiResult<Response> {
    send(
        request,
        get_person_thumbnail(ctx, auth, person_group_id).await,
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_names() {
        assert_eq!(get_file_name_without_extension("/a/b/IMG_1.JPG"), "IMG_1");
        assert_eq!(get_file_name_without_extension(".bashrc"), "");
        assert_eq!(get_file_name_without_extension("noext"), "noext");
        assert_eq!(get_file_name_without_extension("a.b.webp"), "a.b");
        assert_eq!(
            get_download_file_name("/lib/x/photo.jpg", "IMG 1.HEIC", "/data/edit.jpeg", false),
            "IMG 1.jpeg"
        );
        assert_eq!(
            get_download_file_name("/lib/x/photo.jpg", "IMG 1.HEIC", "/lib/x/photo.jpg", true),
            "photo.jpg"
        );
        assert_eq!(
            get_download_file_name("/x/a.jpg", "con.jpg", "/x/a.jpg", false),
            "unnamed.jpg"
        );
        assert_eq!(
            get_download_file_name("/x/a.jpg", "a:b?.jpg", "/x/a.jpg", false),
            "ab.jpg"
        );
    }

    #[test]
    fn redirects() {
        let id = "/api/assets/0b1e/thumbnail";
        assert_eq!(
            redirect_url(
                &format!("{id}?size=fullsize&key=a+b%20c"),
                RedirectTarget::Original
            ),
            "original?key=a+b+c"
        );
        assert_eq!(
            redirect_url(&format!("{id}?size=fullsize"), RedirectTarget::Original),
            "original?"
        );
        assert_eq!(
            redirect_url(
                &format!("{id}?key=k&size=fullsize&size=x&edited=true"),
                RedirectTarget::Preview
            ),
            format!("{id}?key=k&size=preview&edited=true")
        );
        assert_eq!(
            redirect_url(&format!("{id}?x=~!*()'"), RedirectTarget::Preview),
            format!("{id}?x=%7E%21*%28%29%27&size=preview")
        );
        assert_eq!(
            redirect_url(&format!("{id}?size=fullsize?x=1"), RedirectTarget::Preview),
            format!("{id}?size=preview")
        );
    }
}
