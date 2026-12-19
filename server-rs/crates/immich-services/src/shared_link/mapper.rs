use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chrono::{DateTime, NaiveDate, Utc};
use immich_db::repos::album::AlbumMetadataRow;
use immich_db::repos::asset::{AssetRow, PgText};
use immich_db::repos::shared_link::{SharedLinkAlbumJson, SharedLinkAssetJson, SharedLinkRow};
use immich_openapi::{AssetIdErrorReason, JsDate};
use serde::Serialize;
use uuid::Uuid;

use crate::asset::mapper::{
    AssetRelations, AssetResponseDto, DateValue, MapAssetOptions, UserResponseDto, map_asset_parts,
    map_user,
};
use crate::auth::Auth;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AlbumUserResponseDto {
    pub user: UserResponseDto,
    pub role: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SharedLinkAlbumResponseDto {
    #[serde(rename = "albumName")]
    pub album_name: String,
    pub description: String,
    #[serde(rename = "albumThumbnailAssetId")]
    pub album_thumbnail_asset_id: Option<Uuid>,
    #[serde(rename = "createdAt")]
    pub created_at: DateValue,
    #[serde(rename = "updatedAt")]
    pub updated_at: DateValue,
    pub id: Uuid,
    #[serde(rename = "albumUsers")]
    pub album_users: Vec<AlbumUserResponseDto>,
    pub shared: bool,
    #[serde(rename = "hasSharedLink")]
    pub has_shared_link: bool,
    #[serde(rename = "startDate", skip_serializing_if = "Option::is_none")]
    pub start_date: Option<DateValue>,
    #[serde(rename = "endDate", skip_serializing_if = "Option::is_none")]
    pub end_date: Option<DateValue>,
    #[serde(rename = "assetCount")]
    pub asset_count: i64,
    #[serde(rename = "isActivityEnabled")]
    pub is_activity_enabled: bool,
    #[serde(rename = "isPinned")]
    pub is_pinned: bool,
    pub order: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SharedLinkResponseDto {
    pub id: Uuid,
    pub description: Option<String>,
    pub password: Option<String>,
    #[serde(rename = "userId")]
    pub user_id: Uuid,
    pub key: String,
    #[serde(rename = "type")]
    pub link_type: String,
    #[serde(rename = "createdAt")]
    pub created_at: JsDate,
    #[serde(rename = "expiresAt")]
    pub expires_at: Option<JsDate>,
    pub assets: Vec<AssetResponseDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub album: Option<SharedLinkAlbumResponseDto>,
    #[serde(rename = "allowUpload")]
    pub allow_upload: bool,
    #[serde(rename = "allowDownload")]
    pub allow_download: bool,
    #[serde(rename = "showMetadata")]
    pub show_metadata: bool,
    pub slug: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct AssetIdsResponseDto {
    #[serde(rename = "assetId")]
    pub asset_id: Uuid,
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<AssetIdErrorReason>,
}

impl AssetIdsResponseDto {
    pub fn success(asset_id: Uuid) -> Self {
        Self {
            asset_id,
            success: true,
            error: None,
        }
    }

    pub fn failure(asset_id: Uuid, error: AssetIdErrorReason) -> Self {
        Self {
            asset_id,
            success: false,
            error: Some(error),
        }
    }
}

pub fn encode_key(key: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(key)
}

fn hex_bytes(value: &str) -> Vec<u8> {
    let hex = value.get(2..).unwrap_or_default();
    let mut bytes = Vec::with_capacity(hex.len() / 2);
    for pair in hex.as_bytes().chunks(2) {
        let Some(byte) = std::str::from_utf8(pair)
            .ok()
            .filter(|text| text.len() == 2)
            .and_then(|text| u8::from_str_radix(text, 16).ok())
        else {
            break;
        };
        bytes.push(byte);
    }
    bytes
}

fn parse_date(value: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(value)
        .map(|date| date.with_timezone(&Utc))
        .unwrap_or_default()
}

fn to_asset_row(asset: &SharedLinkAssetJson) -> AssetRow {
    AssetRow {
        id: asset.id,
        owner_id: asset.owner_id,
        asset_type: PgText(asset.asset_type.clone()),
        original_path: asset.original_path.clone(),
        file_created_at: parse_date(&asset.file_created_at),
        file_modified_at: parse_date(&asset.file_modified_at),
        is_favorite: asset.is_favorite,
        duration: asset.duration,
        checksum: hex_bytes(&asset.checksum),
        live_photo_video_id: asset.live_photo_video_id,
        updated_at: parse_date(&asset.updated_at),
        created_at: parse_date(&asset.created_at),
        original_file_name: asset.original_file_name.clone(),
        thumbhash: asset
            .thumbhash
            .as_deref()
            .filter(|value| !value.is_empty())
            .map(hex_bytes),
        is_offline: asset.is_offline,
        library_id: asset.library_id,
        is_external: asset.is_external,
        deleted_at: asset.deleted_at.as_deref().map(parse_date),
        local_date_time: parse_date(&asset.local_date_time),
        stack_id: asset.stack_id,
        duplicate_id: asset.duplicate_id,
        status: PgText(asset.status.clone()),
        update_id: asset.update_id,
        visibility: PgText(asset.visibility.clone()),
        width: asset.width,
        height: asset.height,
        is_edited: asset.is_edited,
        checksum_algorithm: PgText(asset.checksum_algorithm.clone()),
    }
}

pub fn map_shared_asset(asset: &SharedLinkAssetJson, auth: &Auth) -> AssetResponseDto {
    let row = to_asset_row(asset);
    let relations = AssetRelations {
        exif: asset.exif_info.as_ref(),
        ..AssetRelations::default()
    };
    let mut response = map_asset_parts(&row, &relations, &MapAssetOptions::for_auth(auth));
    match &mut response {
        AssetResponseDto::Full(full) => {
            full.created_at = DateValue::raw(&asset.created_at);
            full.file_created_at = DateValue::raw(&asset.file_created_at);
            full.file_modified_at = DateValue::raw(&asset.file_modified_at);
            full.local_date_time = DateValue::raw(&asset.local_date_time);
            full.updated_at = DateValue::raw(&asset.updated_at);
        }
        AssetResponseDto::Sanitized(sanitized) => {
            sanitized.local_date_time = DateValue::raw(&asset.local_date_time);
        }
    }
    response
}

pub fn map_album(album: &SharedLinkAlbumJson, auth: &Auth) -> SharedLinkAlbumResponseDto {
    let album_users = if auth.shared_link.is_some() {
        Vec::new()
    } else {
        album
            .album_users
            .iter()
            .map(|album_user| AlbumUserResponseDto {
                user: map_user(&album_user.user),
                role: album_user.role.clone(),
            })
            .collect()
    };
    SharedLinkAlbumResponseDto {
        album_name: album.album_name.clone(),
        description: album.description.clone().unwrap_or_default(),
        album_thumbnail_asset_id: album.album_thumbnail_asset_id,
        created_at: DateValue::raw(&album.created_at),
        updated_at: DateValue::raw(&album.updated_at),
        id: album.id,
        album_users,
        shared: true,
        has_shared_link: true,
        start_date: None,
        end_date: None,
        asset_count: 0,
        is_activity_enabled: album.is_activity_enabled,
        is_pinned: album.is_pinned,
        order: album.order.clone(),
    }
}

pub fn map_shared_link(link: &SharedLinkRow, auth: &Auth) -> SharedLinkResponseDto {
    SharedLinkResponseDto {
        id: link.id,
        description: link.description.clone(),
        password: link.password.clone(),
        user_id: link.user_id,
        key: encode_key(&link.key),
        link_type: link.link_type.clone(),
        created_at: JsDate::from_utc(link.created_at),
        expires_at: link.expires_at.map(JsDate::from_utc),
        assets: link
            .assets()
            .iter()
            .map(|asset| map_shared_asset(asset, auth))
            .collect(),
        album: link.album().map(|album| map_album(album, auth)),
        allow_upload: link.allow_upload,
        allow_download: link.allow_download,
        show_metadata: link.show_exif,
        slug: link.slug.clone(),
    }
}

fn date_value(date: NaiveDate) -> DateValue {
    DateValue::Date(JsDate::from_utc(
        date.and_time(chrono::NaiveTime::MIN).and_utc(),
    ))
}

pub fn apply_album_metadata(
    album: &mut SharedLinkAlbumResponseDto,
    metadata: Option<&AlbumMetadataRow>,
) {
    album.start_date = metadata.and_then(|row| row.start_date).map(date_value);
    album.end_date = metadata.and_then(|row| row.end_date).map(date_value);
    album.asset_count = metadata.map_or(0, |row| i64::from(row.asset_count));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_postgres_hex() {
        assert_eq!(hex_bytes("\\x0102ff"), vec![1, 2, 255]);
        assert_eq!(hex_bytes("\\x01zz02"), vec![1]);
        assert!(hex_bytes("").is_empty());
    }

    #[test]
    fn encodes_key_as_base64url() {
        assert_eq!(encode_key(&[0xfb, 0xff]), "-_8");
    }

    #[test]
    fn asset_ids_response_order() {
        let id = Uuid::nil();
        let value = serde_json::to_string(&AssetIdsResponseDto::failure(
            id,
            AssetIdErrorReason::Duplicate,
        ))
        .unwrap_or_default();
        assert_eq!(
            value,
            format!("{{\"assetId\":\"{id}\",\"success\":false,\"error\":\"duplicate\"}}")
        );
    }

    #[test]
    fn metadata_dates_render_as_utc_midnight() {
        let mut album = map_album(
            &SharedLinkAlbumJson::default(),
            &Auth {
                user: crate::auth::AuthUser {
                    id: Uuid::nil(),
                    is_admin: false,
                    name: String::new(),
                    email: String::new(),
                    quota_usage_in_bytes: 0,
                    quota_size_in_bytes: None,
                },
                api_key: None,
                shared_link: None,
                session: None,
            },
        );
        let row = AlbumMetadataRow {
            album_id: Uuid::nil(),
            start_date: NaiveDate::from_ymd_opt(2024, 1, 2),
            end_date: None,
            last_modified_asset_timestamp: None,
            asset_count: 3,
        };
        apply_album_metadata(&mut album, Some(&row));
        let value = serde_json::to_value(&album).unwrap_or_default();
        assert_eq!(value["startDate"], "2024-01-02T00:00:00.000Z");
        assert!(value.get("endDate").is_none());
        assert_eq!(value["assetCount"], 3);
        assert_eq!(value["description"], "");
    }
}
