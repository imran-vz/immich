pub mod zip;

use std::collections::{HashMap, HashSet};
use std::io;
use std::path::Path;

use axum::body::Body;
use axum::response::Response;
use bytes::Bytes;
use futures::SinkExt;
use futures::channel::mpsc;
use http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use http::{HeaderValue, StatusCode};
use immich_core::{ApiError, ApiResult};
use immich_db::repos::download::{self as repo, OriginalRow};
use immich_openapi::refine::sanitize_filename;
use immich_openapi::{
    DownloadArchiveDto, DownloadArchiveInfo, DownloadInfoDto, DownloadResponseDto, Permission,
};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use uuid::Uuid;

use crate::access::require_access;
use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::user;
use crate::user::preferences::get_preferences;
use zip::ZipStreamWriter;

const LOG_CONTEXT: &str = "DownloadService";
const GIB: i64 = 1024 * 1024 * 1024;
const DEFAULT_ARCHIVE_SIZE: i64 = 4 * GIB;
const FOLDER_ENCODED_VIDEO: &str = "encoded-video";
const CHANNEL_CAPACITY: usize = 8;

const URI_COMPONENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'!')
    .remove(b'~')
    .remove(b'*')
    .remove(b'\'')
    .remove(b'(')
    .remove(b')');

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadFile {
    pub path: String,
    pub name: String,
    pub extension: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveEntry {
    pub path: String,
    pub filename: String,
}

struct ArchiveBuilder {
    target_size: i64,
    archives: Vec<DownloadArchiveInfo>,
    current: DownloadArchiveInfo,
}

impl ArchiveBuilder {
    fn new(target_size: i64) -> Self {
        Self {
            target_size,
            archives: Vec::new(),
            current: empty_archive(),
        }
    }

    fn add(&mut self, id: Uuid, size: Option<i64>) {
        self.current.asset_ids.push(id);
        self.current.size += size.unwrap_or(0);
        if self.current.size <= self.target_size {
            return;
        }
        let archive = std::mem::replace(&mut self.current, empty_archive());
        self.archives.push(archive);
    }

    fn finish(mut self) -> DownloadResponseDto {
        if !self.current.asset_ids.is_empty() {
            self.archives.push(self.current);
        }
        let total_size = self.archives.iter().map(|archive| archive.size).sum();
        DownloadResponseDto {
            total_size,
            archives: self.archives,
        }
    }
}

fn empty_archive() -> DownloadArchiveInfo {
    DownloadArchiveInfo {
        size: 0,
        asset_ids: Vec::new(),
    }
}

pub fn is_android_motion_path(media_location: &str, original_path: &str) -> bool {
    let base = Path::new(media_location).join(FOLDER_ENCODED_VIDEO);
    original_path.starts_with(&*base.to_string_lossy())
}

pub async fn get_download_info(
    ctx: &Ctx,
    auth: &Auth,
    dto: DownloadInfoDto,
) -> ApiResult<DownloadResponseDto> {
    let assets = if let Some(asset_ids) = &dto.asset_ids {
        require_access(ctx, auth, Permission::AssetDownload, asset_ids).await?;
        repo::download_asset_ids(&ctx.db.api, asset_ids).await?
    } else if let Some(album_id) = dto.album_id {
        require_access(ctx, auth, Permission::AlbumDownload, &[album_id]).await?;
        repo::download_album_id(&ctx.db.api, album_id).await?
    } else if let Some(user_id) = dto.user_id {
        require_access(ctx, auth, Permission::TimelineDownload, &[user_id]).await?;
        repo::download_user_id(&ctx.db.api, user_id).await?
    } else {
        return Err(ApiError::bad_request(
            "assetIds, albumId, or userId is required",
        ));
    };

    let target_size = dto
        .archive_size
        .filter(|size| *size != 0)
        .unwrap_or(DEFAULT_ARCHIVE_SIZE);
    let metadata = user::get_metadata(ctx, auth.user.id).await?;
    let preferences = get_preferences(&metadata);
    let include_embedded_videos = preferences
        .pointer("/download/includeEmbeddedVideos")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);

    let mut builder = ArchiveBuilder::new(target_size);
    let mut motion_ids: Vec<Uuid> = Vec::new();
    let mut seen_motion_ids = HashSet::new();
    for asset in assets {
        if let Some(motion_id) = asset.live_photo_video_id
            && seen_motion_ids.insert(motion_id)
        {
            motion_ids.push(motion_id);
        }
        builder.add(asset.id, asset.size);
    }

    if !motion_ids.is_empty() {
        let media_location = ctx.env.detect_media_location();
        for motion in repo::download_motion_asset_ids(&ctx.db.api, &motion_ids).await? {
            if is_android_motion_path(&media_location, &motion.original_path)
                && !include_embedded_videos
            {
                continue;
            }
            builder.add(motion.id, motion.size);
        }
    }

    Ok(builder.finish())
}

pub fn extname(path: &str) -> &str {
    let trimmed = path.trim_end_matches('/');
    let base = match trimmed.rfind('/') {
        Some(index) => &trimmed[index + 1..],
        None => trimmed,
    };
    if base.chars().all(|c| c == '.') {
        return "";
    }
    match base.rfind('.') {
        Some(0) | None => "",
        Some(index) => &base[index..],
    }
}

pub fn get_filename_extension(path: &str) -> &str {
    let extension = extname(path);
    if extension.is_empty() && path.starts_with('.') && !path[1..].contains('.') {
        return path;
    }
    extension
}

pub fn basename<'a>(path: &'a str, extension: &str) -> &'a str {
    if !extension.is_empty() && path == extension {
        return "";
    }
    let trimmed = path.trim_end_matches('/');
    let base = match trimmed.rfind('/') {
        Some(index) => &trimmed[index + 1..],
        None => trimmed,
    };
    if !extension.is_empty()
        && base != extension
        && let Some(stripped) = base.strip_suffix(extension)
    {
        return stripped;
    }
    base
}

pub fn get_file_name_without_extension(path: &str) -> &str {
    basename(path, get_filename_extension(path))
}

pub fn get_download_file(
    original_path: &str,
    original_file_name: &str,
    edited_path: Option<&str>,
    storage_template_enabled: bool,
) -> DownloadFile {
    let path = edited_path.unwrap_or(original_path);
    let library_file_name = if storage_template_enabled {
        original_path
    } else {
        original_file_name
    };
    let name = sanitize_filename(get_file_name_without_extension(library_file_name));
    let name = if name.is_empty() {
        "unnamed".to_owned()
    } else {
        name
    };
    DownloadFile {
        path: path.to_owned(),
        name,
        extension: get_filename_extension(path).to_owned(),
    }
}

pub fn plan_archive(
    asset_ids: &[Uuid],
    assets: Vec<OriginalRow>,
    storage_template_enabled: bool,
) -> Vec<ArchiveEntry> {
    let asset_map: HashMap<Uuid, OriginalRow> =
        assets.into_iter().map(|asset| (asset.id, asset)).collect();
    let mut counts: HashMap<String, usize> = HashMap::new();
    let mut entries = Vec::new();
    for asset_id in asset_ids {
        let Some(asset) = asset_map.get(asset_id) else {
            continue;
        };
        let file = get_download_file(
            &asset.original_path,
            &asset.original_file_name,
            asset.edited_path.as_deref(),
            storage_template_enabled,
        );
        let mut filename = format!("{}{}", file.name, file.extension);
        let count = counts.entry(filename.clone()).or_insert(0);
        let previous = *count;
        *count += 1;
        if previous != 0 {
            filename = format!("{}+{}{}", file.name, previous, file.extension);
        }
        entries.push(ArchiveEntry {
            path: file.path,
            filename,
        });
    }
    entries
}

pub fn archive_disposition(archive_name: &str) -> String {
    format!(
        "attachment; filename*=UTF-8''{}.zip",
        utf8_percent_encode(archive_name, URI_COMPONENT)
    )
}

fn disposition_header(archive_name: &str) -> Option<HeaderValue> {
    if archive_name.is_empty() {
        return Some(HeaderValue::from_static(""));
    }
    HeaderValue::from_str(&archive_disposition(archive_name)).ok()
}

pub async fn download_archive(
    ctx: &Ctx,
    auth: &Auth,
    dto: DownloadArchiveDto,
) -> ApiResult<Response> {
    require_access(ctx, auth, Permission::AssetDownload, &dto.asset_ids).await?;

    let config = ctx.config.config().await;
    let storage_template_enabled = config.bool("storageTemplate.enabled");
    let edited = auth.shared_link.is_some() || dto.edited.unwrap_or(false);
    if dto.asset_ids.is_empty() {
        return Err(ApiError::internal(anyhow::anyhow!(
            "syntax error at or near \")\""
        )));
    }
    let assets = repo::get_for_originals(&ctx.db.api, &dto.asset_ids, edited).await?;
    let entries = plan_archive(&dto.asset_ids, assets, storage_template_enabled);

    let (sender, receiver) = mpsc::channel::<io::Result<Bytes>>(CHANNEL_CAPACITY);
    tokio::spawn(write_archive(entries, sender));

    let mut response = Response::new(Body::from_stream(receiver));
    *response.status_mut() = StatusCode::OK;
    let headers = response.headers_mut();
    headers.insert(
        CONTENT_TYPE,
        HeaderValue::from_static("application/octet-stream"),
    );
    if let Some(value) = dto.archive_name.as_deref().and_then(disposition_header) {
        headers.insert(CONTENT_DISPOSITION, value);
    }
    Ok(response)
}

async fn write_archive(entries: Vec<ArchiveEntry>, sender: mpsc::Sender<io::Result<Bytes>>) {
    let mut error_sender = sender.clone();
    if let Err(error) = write_entries(entries, sender).await {
        if error.kind() == io::ErrorKind::BrokenPipe {
            return;
        }
        tracing::error!(target: LOG_CONTEXT, "Failed to write archive: {error}");
        let _ = error_sender.send(Err(error)).await;
    }
}

async fn write_entries(
    entries: Vec<ArchiveEntry>,
    sender: mpsc::Sender<io::Result<Bytes>>,
) -> io::Result<()> {
    let mut writer = ZipStreamWriter::new(sender);
    for entry in entries {
        let realpath = match tokio::fs::canonicalize(&entry.path).await {
            Ok(path) => path,
            Err(_) => {
                tracing::warn!(target: LOG_CONTEXT, "Unable to resolve realpath {}", entry.path);
                entry.path.clone().into()
            }
        };
        writer.add_file(&realpath, &entry.filename).await?;
    }
    writer.finish().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: u128, file_name: &str, path: &str, edited: Option<&str>) -> OriginalRow {
        OriginalRow {
            id: Uuid::from_u128(id),
            original_file_name: file_name.to_owned(),
            edited_path: edited.map(str::to_owned),
            original_path: path.to_owned(),
        }
    }

    #[test]
    fn filename_helpers() {
        assert_eq!(extname("/a/b/IMG_1.jpg"), ".jpg");
        assert_eq!(extname(".bashrc"), "");
        assert_eq!(extname("a."), ".");
        assert_eq!(extname(".."), "");
        assert_eq!(extname("noext"), "");
        assert_eq!(get_filename_extension(".jpg"), ".jpg");
        assert_eq!(get_filename_extension("archive.tar.gz"), ".gz");
        assert_eq!(get_file_name_without_extension("IMG_1.HEIC"), "IMG_1");
        assert_eq!(get_file_name_without_extension(".jpg"), "");
        assert_eq!(get_file_name_without_extension("/x/y/photo"), "photo");
        assert_eq!(basename("aaa/bbb", "bbb"), "bbb");
    }

    #[test]
    fn download_file_names() {
        let file = get_download_file("/data/upload/u/ab/cd/uuid.jpg", "example.png", None, false);
        assert_eq!(file.name, "example");
        assert_eq!(file.extension, ".jpg");

        let file = get_download_file(
            "/data/library/admin/2024/IMG_1.jpg",
            "original.jpg",
            None,
            true,
        );
        assert_eq!(file.name, "IMG_1");

        let file = get_download_file(
            "/data/upload/x.heic",
            "a:b?.heic",
            Some("/data/thumbs/x_edited.jpeg"),
            false,
        );
        assert_eq!(file.name, "ab");
        assert_eq!(file.path, "/data/thumbs/x_edited.jpeg");
        assert_eq!(file.extension, ".jpeg");

        let file = get_download_file("/data/upload/x.jpg", ".jpg", None, false);
        assert_eq!(file.name, "unnamed");
    }

    #[test]
    fn archive_plan_deduplicates_names() {
        let ids = [1, 2, 3, 4, 2].map(Uuid::from_u128);
        let assets = vec![
            row(1, "example.png", "/p/1.png", None),
            row(2, "example.png", "/p/2.png", None),
            row(3, "example.jpg", "/p/3.jpg", None),
        ];
        let entries = plan_archive(&ids, assets, false);
        let names: Vec<&str> = entries.iter().map(|e| e.filename.as_str()).collect();
        assert_eq!(
            names,
            vec![
                "example.png",
                "example+1.png",
                "example.jpg",
                "example+2.png"
            ]
        );
        assert_eq!(entries[1].path, "/p/2.png");
    }

    #[test]
    fn archive_splitting() {
        let mut builder = ArchiveBuilder::new(10);
        builder.add(Uuid::from_u128(1), Some(4));
        builder.add(Uuid::from_u128(2), Some(6));
        builder.add(Uuid::from_u128(3), Some(1));
        builder.add(Uuid::from_u128(4), None);
        builder.add(Uuid::from_u128(5), Some(20));
        builder.add(Uuid::from_u128(6), Some(2));
        let result = builder.finish();
        assert_eq!(result.total_size, 33);
        let sizes: Vec<i64> = result.archives.iter().map(|a| a.size).collect();
        assert_eq!(sizes, vec![11, 20, 2]);
        let counts: Vec<usize> = result.archives.iter().map(|a| a.asset_ids.len()).collect();
        assert_eq!(counts, vec![3, 2, 1]);
    }

    #[test]
    fn disposition_encoding() {
        assert_eq!(
            archive_disposition("my photos (1)"),
            "attachment; filename*=UTF-8''my%20photos%20(1).zip"
        );
        assert_eq!(
            archive_disposition("ä/b"),
            "attachment; filename*=UTF-8''%C3%A4%2Fb.zip"
        );
    }

    #[test]
    fn android_motion_path() {
        assert!(is_android_motion_path(
            "/data",
            "/data/encoded-video/u/ab/cd/x-MP.mp4"
        ));
        assert!(!is_android_motion_path("/data", "/data/upload/u/x.mov"));
    }
}
