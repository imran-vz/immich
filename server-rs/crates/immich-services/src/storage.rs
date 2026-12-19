pub mod bootstrap;
pub mod file_migration;
pub mod fs;
pub mod jobs;
pub mod luxon;
pub mod moves;
pub mod node_path;
pub mod template;
pub mod template_service;

pub use bootstrap::on_bootstrap;

use std::fmt::Display;
use std::sync::RwLock;

pub use immich_openapi::{AssetFileType, StorageFolder};

use crate::ctx::Ctx;

static MEDIA_LOCATION: RwLock<Option<String>> = RwLock::new(None);

pub fn set_media_location(location: impl Into<String>) {
    if let Ok(mut guard) = MEDIA_LOCATION.write() {
        *guard = Some(location.into());
    }
}

pub fn media_location(ctx: &Ctx) -> String {
    MEDIA_LOCATION
        .read()
        .ok()
        .and_then(|guard| guard.clone())
        .unwrap_or_else(|| ctx.env.detect_media_location())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PathType {
    File(AssetFileType),
    Original,
    EncodedVideo,
    Face,
    Profile,
}

impl PathType {
    pub const fn as_str(self) -> &'static str {
        match self {
            PathType::File(file_type) => file_type.as_str(),
            PathType::Original => "original",
            PathType::EncodedVideo => "encoded_video",
            PathType::Face => "face",
            PathType::Profile => "profile",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "original" => PathType::Original,
            "encoded_video" => PathType::EncodedVideo,
            "face" => PathType::Face,
            "profile" => PathType::Profile,
            "fullsize" => PathType::File(AssetFileType::Fullsize),
            "preview" => PathType::File(AssetFileType::Preview),
            "thumbnail" => PathType::File(AssetFileType::Thumbnail),
            "sidecar" => PathType::File(AssetFileType::Sidecar),
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImagePathOptions<'a> {
    pub file_type: AssetFileType,
    pub format: &'a str,
    pub is_edited: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageCore {
    media_location: String,
    readonly: bool,
}

impl StorageCore {
    pub fn new(media_location: impl Into<String>) -> Self {
        Self {
            media_location: media_location.into(),
            readonly: false,
        }
    }

    pub fn from_ctx(ctx: &Ctx) -> Self {
        Self {
            media_location: media_location(ctx),
            readonly: ctx.env.rs.readonly_media,
        }
    }

    pub fn with_readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    pub fn media_location(&self) -> &str {
        &self.media_location
    }

    pub fn is_readonly(&self) -> bool {
        self.readonly
    }

    pub fn get_base_folder(&self, folder: StorageFolder) -> String {
        node_path::join([self.media_location.as_str(), folder.as_str()])
    }

    pub fn get_folder_location(&self, folder: StorageFolder, user_id: impl Display) -> String {
        node_path::join([self.get_base_folder(folder), user_id.to_string()])
    }

    pub fn get_library_folder(&self, storage_label: Option<&str>, user_id: impl Display) -> String {
        let folder = match storage_label.filter(|label| !label.is_empty()) {
            Some(label) => label.to_owned(),
            None => user_id.to_string(),
        };
        node_path::join([self.get_base_folder(StorageFolder::Library), folder])
    }

    pub fn get_person_thumbnail_path(
        &self,
        owner_id: impl Display,
        person_group_id: impl Display,
        format: &str,
    ) -> String {
        self.get_nested_path(
            StorageFolder::Thumbs,
            owner_id,
            &format!("{person_group_id}.{format}"),
        )
    }

    pub fn get_image_path(
        &self,
        owner_id: impl Display,
        asset_id: impl Display,
        options: ImagePathOptions<'_>,
    ) -> String {
        let edited = if options.is_edited { "_edited" } else { "" };
        self.get_nested_path(
            StorageFolder::Thumbs,
            owner_id,
            &format!(
                "{asset_id}_{}{edited}.{}",
                options.file_type.as_str(),
                options.format
            ),
        )
    }

    pub fn get_encoded_video_path(&self, owner_id: impl Display, asset_id: impl Display) -> String {
        self.get_nested_path(
            StorageFolder::EncodedVideo,
            owner_id,
            &format!("{asset_id}.mp4"),
        )
    }

    pub fn get_hls_session_folder(
        &self,
        owner_id: impl Display,
        session_id: impl Display,
    ) -> String {
        self.get_nested_path(
            StorageFolder::EncodedVideo,
            owner_id,
            &session_id.to_string(),
        )
    }

    pub fn get_hls_variant_folder(
        &self,
        owner_id: impl Display,
        session_id: impl Display,
        variant_index: u32,
    ) -> String {
        node_path::join([
            self.get_hls_session_folder(owner_id, session_id),
            variant_index.to_string(),
        ])
    }

    pub fn get_android_motion_path(&self, owner_id: impl Display, uuid: impl Display) -> String {
        self.get_nested_path(
            StorageFolder::EncodedVideo,
            owner_id,
            &format!("{uuid}-MP.mp4"),
        )
    }

    pub fn is_android_motion_path(&self, original_path: &str) -> bool {
        original_path.starts_with(&self.get_base_folder(StorageFolder::EncodedVideo))
    }

    pub fn is_immich_path(&self, path: &str) -> bool {
        let resolved = node_path::resolve(&[path]);
        let normalized_path = with_trailing_slash(resolved);
        let normalized_media = with_trailing_slash(self.media_location.clone());
        normalized_path.starts_with(&normalized_media)
    }

    pub fn get_nested_folder(
        &self,
        folder: StorageFolder,
        owner_id: impl Display,
        filename: &str,
    ) -> String {
        node_path::join([
            self.get_folder_location(folder, owner_id),
            js_slice(filename, 0, 2),
            js_slice(filename, 2, 4),
        ])
    }

    pub fn get_nested_path(
        &self,
        folder: StorageFolder,
        owner_id: impl Display,
        filename: &str,
    ) -> String {
        node_path::join([
            self.get_nested_folder(folder, owner_id, filename).as_str(),
            filename,
        ])
    }

    pub fn get_upload_folder(
        &self,
        user_id: impl Display,
        file_uuid: impl Display,
        is_profile: bool,
    ) -> String {
        if is_profile {
            self.get_folder_location(StorageFolder::Profile, user_id)
        } else {
            self.get_nested_folder(StorageFolder::Upload, user_id, &file_uuid.to_string())
        }
    }
}

fn with_trailing_slash(mut value: String) -> String {
    if !value.ends_with('/') {
        value.push('/');
    }
    value
}

pub fn js_slice(value: &str, start: usize, end: usize) -> String {
    let units: Vec<u16> = value.encode_utf16().collect();
    let end = end.min(units.len());
    let start = start.min(end);
    String::from_utf16_lossy(&units[start..end])
}

#[cfg(test)]
mod tests {
    use super::*;

    const USER: &str = "e5a3a6b4-0f8c-4bfa-9a39-6c1b3a3d1e10";
    const ASSET: &str = "0a1b2c3d-1111-2222-3333-444455556666";

    fn core() -> StorageCore {
        StorageCore::new("/data")
    }

    #[test]
    fn folder_paths() {
        let core = core();
        assert_eq!(core.get_base_folder(StorageFolder::Thumbs), "/data/thumbs");
        assert_eq!(
            core.get_folder_location(StorageFolder::Profile, USER),
            format!("/data/profile/{USER}")
        );
        assert_eq!(
            core.get_library_folder(Some("admin"), USER),
            "/data/library/admin"
        );
        assert_eq!(
            core.get_library_folder(Some(""), USER),
            format!("/data/library/{USER}")
        );
        assert_eq!(
            core.get_library_folder(None, USER),
            format!("/data/library/{USER}")
        );
        assert_eq!(
            StorageCore::new("/data/").get_base_folder(StorageFolder::EncodedVideo),
            "/data/encoded-video"
        );
        assert_eq!(
            StorageCore::new("./upload").get_base_folder(StorageFolder::Upload),
            "upload/upload"
        );
    }

    #[test]
    fn nested_paths() {
        let core = core();
        assert_eq!(
            core.get_image_path(
                USER,
                ASSET,
                ImagePathOptions {
                    file_type: AssetFileType::Preview,
                    format: "jpeg",
                    is_edited: false
                }
            ),
            format!("/data/thumbs/{USER}/0a/1b/{ASSET}_preview.jpeg")
        );
        assert_eq!(
            core.get_image_path(
                USER,
                ASSET,
                ImagePathOptions {
                    file_type: AssetFileType::Fullsize,
                    format: "webp",
                    is_edited: true
                }
            ),
            format!("/data/thumbs/{USER}/0a/1b/{ASSET}_fullsize_edited.webp")
        );
        assert_eq!(
            core.get_encoded_video_path(USER, ASSET),
            format!("/data/encoded-video/{USER}/0a/1b/{ASSET}.mp4")
        );
        assert_eq!(
            core.get_android_motion_path(USER, "ffeeddcc-0000"),
            format!("/data/encoded-video/{USER}/ff/ee/ffeeddcc-0000-MP.mp4")
        );
        assert_eq!(
            core.get_person_thumbnail_path(USER, ASSET, "jpeg"),
            format!("/data/thumbs/{USER}/0a/1b/{ASSET}.jpeg")
        );
        assert_eq!(
            core.get_hls_variant_folder(USER, ASSET, 2),
            format!("/data/encoded-video/{USER}/0a/1b/{ASSET}/2")
        );
        assert_eq!(
            core.get_upload_folder(USER, ASSET, false),
            format!("/data/upload/{USER}/0a/1b")
        );
        assert_eq!(
            core.get_upload_folder(USER, ASSET, true),
            format!("/data/profile/{USER}")
        );
        assert_eq!(
            core.get_nested_folder(StorageFolder::Upload, USER, "a"),
            format!("/data/upload/{USER}/a")
        );
    }

    #[test]
    fn immich_path_checks() {
        let core = core();
        assert!(core.is_immich_path("/data/library/x.jpg"));
        assert!(core.is_immich_path("/data"));
        assert!(!core.is_immich_path("/database/x.jpg"));
        assert!(!core.is_immich_path("/data/../etc/passwd"));
        assert!(core.is_android_motion_path(&format!("/data/encoded-video/{USER}/x-MP.mp4")));
        assert!(!core.is_android_motion_path("/data/library/x.mp4"));
    }

    #[test]
    fn path_type_round_trip() {
        for value in [
            "original",
            "encoded_video",
            "face",
            "profile",
            "fullsize",
            "preview",
            "thumbnail",
            "sidecar",
        ] {
            assert_eq!(PathType::parse(value).map(PathType::as_str), Some(value));
        }
    }
}
#[cfg(test)]
mod db_tests;

#[cfg(test)]
mod core_golden {
    use std::collections::HashMap;

    use super::*;

    const USER: &str = "e5a3a6b4-0f8c-4bfa-9a39-6c1b3a3d1e10";
    const ASSET: &str = "0a1b2c3d-1111-2222-3333-444455556666";

    #[test]
    fn matches_node_storage_core() {
        let Ok(golden) = serde_json::from_str::<HashMap<String, Vec<String>>>(include_str!(
            "storage/golden/core.json"
        )) else {
            panic!("core golden does not parse");
        };
        for (location, expected) in golden {
            let core = StorageCore::new(location.as_str());
            let image = |file_type, format, is_edited| {
                core.get_image_path(
                    USER,
                    ASSET,
                    ImagePathOptions {
                        file_type,
                        format,
                        is_edited,
                    },
                )
            };
            let actual = vec![
                core.get_base_folder(StorageFolder::Thumbs),
                core.get_folder_location(StorageFolder::Profile, USER),
                core.get_library_folder(Some("Ad & min"), USER),
                core.get_library_folder(Some(""), USER),
                core.get_person_thumbnail_path(USER, ASSET, "jpeg"),
                image(AssetFileType::Preview, "webp", true),
                image(AssetFileType::Thumbnail, "jpeg", false),
                core.get_encoded_video_path(USER, ASSET),
                core.get_android_motion_path(USER, "f00ba4"),
                core.get_hls_variant_folder(USER, ASSET, 3),
                core.get_nested_folder(StorageFolder::Upload, USER, "x"),
                core.get_nested_path(StorageFolder::Upload, USER, "😀abc.jpg"),
            ];
            assert_eq!(actual[..], expected[..12], "media location {location}");
            if location.starts_with('/') {
                assert_eq!(
                    core.is_immich_path(&format!("{location}/library/x"))
                        .to_string(),
                    expected[12]
                );
                assert_eq!(core.is_immich_path("/data2/x").to_string(), expected[13]);
            }
            assert_eq!(
                core.is_android_motion_path(&format!("{location}/encoded-video/x"))
                    .to_string(),
                expected[14]
            );
        }
    }
}
