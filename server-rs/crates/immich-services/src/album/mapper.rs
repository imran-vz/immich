use chrono::{NaiveDate, NaiveTime};
use immich_db::repos::album::{AlbumMetadataRow, AlbumRow, AlbumUserJson, ContributorCountRow};
use immich_openapi::{AlbumUserRole, AssetOrder, JsDate};
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use crate::asset::mapper::{UserResponseDto, map_user};
use crate::auth::Auth;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AlbumUserResponseDto {
    pub user: UserResponseDto,
    pub role: AlbumUserRole,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContributorCountResponseDto {
    pub user_id: Uuid,
    pub asset_count: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AlbumResponseDto {
    pub album_name: String,
    pub description: String,
    pub album_thumbnail_asset_id: Option<Uuid>,
    pub created_at: JsDate,
    pub updated_at: JsDate,
    pub id: Uuid,
    pub album_users: Vec<AlbumUserResponseDto>,
    pub shared: bool,
    pub has_shared_link: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<JsDate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<JsDate>,
    pub asset_count: i64,
    pub is_activity_enabled: bool,
    pub is_pinned: bool,
    pub order: AssetOrder,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified_asset_timestamp: Option<JsDate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contributor_counts: Option<Vec<ContributorCountResponseDto>>,
}

pub fn parse_role(role: &str) -> AlbumUserRole {
    serde_json::from_value(Value::String(role.to_owned())).unwrap_or(AlbumUserRole::Editor)
}

pub fn parse_order(order: &str) -> AssetOrder {
    serde_json::from_value(Value::String(order.to_owned())).unwrap_or(AssetOrder::Desc)
}

fn map_album_user(album_user: &AlbumUserJson) -> AlbumUserResponseDto {
    AlbumUserResponseDto {
        user: map_user(&album_user.user),
        role: parse_role(&album_user.role),
    }
}

fn date_to_js(date: NaiveDate) -> JsDate {
    JsDate::from_utc(date.and_time(NaiveTime::MIN).and_utc())
}

pub fn map_album(album: &AlbumRow, auth: Option<&Auth>) -> AlbumResponseDto {
    let album_users: Vec<AlbumUserResponseDto> = album.users().iter().map(map_album_user).collect();
    let has_shared_link = !album.links().is_empty();
    let has_shared_user = album_users.len() > 1;
    let is_shared_link_auth = auth.is_some_and(|auth| auth.shared_link.is_some());
    AlbumResponseDto {
        album_name: album.album_name.clone(),
        description: album.description.clone().unwrap_or_default(),
        album_thumbnail_asset_id: album.album_thumbnail_asset_id,
        created_at: JsDate::from_utc(album.created_at),
        updated_at: JsDate::from_utc(album.updated_at),
        id: album.id,
        album_users: if is_shared_link_auth {
            Vec::new()
        } else {
            album_users
        },
        shared: has_shared_user || has_shared_link,
        has_shared_link,
        start_date: None,
        end_date: None,
        asset_count: 0,
        is_activity_enabled: album.is_activity_enabled,
        is_pinned: album.is_pinned,
        order: parse_order(&album.order),
        last_modified_asset_timestamp: None,
        contributor_counts: None,
    }
}

pub fn apply_metadata(dto: &mut AlbumResponseDto, metadata: Option<&AlbumMetadataRow>) {
    dto.start_date = metadata.and_then(|row| row.start_date).map(date_to_js);
    dto.end_date = metadata.and_then(|row| row.end_date).map(date_to_js);
    dto.asset_count = metadata.map_or(0, |row| i64::from(row.asset_count));
    dto.last_modified_asset_timestamp = metadata
        .and_then(|row| row.last_modified_asset_timestamp)
        .map(JsDate::from_utc);
}

pub fn map_contributor_count(row: &ContributorCountRow) -> ContributorCountResponseDto {
    ContributorCountResponseDto {
        user_id: row.user_id,
        asset_count: row.asset_count,
    }
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, Utc};
    use immich_db::repos::album::AlbumSharedLinkJson;
    use immich_db::repos::asset::UserJson;
    use serde_json::json;
    use sqlx::types::Json;

    use super::*;
    use crate::auth::{AuthSharedLink, AuthUser};

    fn at(text: &str) -> DateTime<Utc> {
        match DateTime::parse_from_rfc3339(text) {
            Ok(value) => value.with_timezone(&Utc),
            Err(error) => panic!("{error}"),
        }
    }

    fn user(id: u128, name: &str) -> AlbumUserJson {
        AlbumUserJson {
            role: if id == 1 { "owner" } else { "viewer" }.to_owned(),
            user: UserJson {
                id: Uuid::from_u128(id),
                name: name.to_owned(),
                email: format!("{name}@immich.cloud"),
                avatar_color: None,
                profile_image_path: String::new(),
                profile_changed_at: "2026-12-18T21:42:34.217451+00:00".to_owned(),
            },
        }
    }

    fn album(users: Vec<AlbumUserJson>, links: Option<Vec<AlbumSharedLinkJson>>) -> AlbumRow {
        AlbumRow {
            id: Uuid::from_u128(10),
            album_name: "Album".to_owned(),
            created_at: at("2026-12-18T21:42:35.874123Z"),
            album_thumbnail_asset_id: None,
            updated_at: at("2026-12-18T21:42:36Z"),
            description: None,
            deleted_at: None,
            is_activity_enabled: true,
            order: "asc".to_owned(),
            is_pinned: false,
            album_users: Some(Json(users)),
            shared_links: links.map(Json),
        }
    }

    fn shared_link_auth() -> Auth {
        Auth {
            user: AuthUser {
                id: Uuid::from_u128(1),
                is_admin: false,
                name: "owner".to_owned(),
                email: "owner@immich.cloud".to_owned(),
                quota_usage_in_bytes: 0,
                quota_size_in_bytes: None,
            },
            api_key: None,
            shared_link: Some(AuthSharedLink {
                id: Uuid::from_u128(20),
                expires_at: None,
                user_id: Uuid::from_u128(1),
                album_id: Some(Uuid::from_u128(10)),
                show_exif: true,
                allow_upload: false,
                allow_download: true,
                password: None,
            }),
            session: None,
        }
    }

    #[test]
    fn maps_album_without_metadata() {
        let dto = map_album(&album(vec![user(1, "owner")], None), None);
        let value = match serde_json::to_value(&dto) {
            Ok(value) => value,
            Err(error) => panic!("{error}"),
        };
        assert_eq!(value["description"], json!(""));
        assert_eq!(value["createdAt"], json!("2026-12-18T21:42:35.874Z"));
        assert_eq!(value["order"], json!("asc"));
        assert_eq!(value["assetCount"], json!(0));
        assert_eq!(value["shared"], json!(false));
        assert_eq!(value["hasSharedLink"], json!(false));
        assert_eq!(
            value["albumUsers"][0]["user"]["profileChangedAt"],
            json!("2026-12-18T21:42:34.217451+00:00")
        );
        for key in [
            "startDate",
            "endDate",
            "lastModifiedAssetTimestamp",
            "contributorCounts",
        ] {
            assert!(value.get(key).is_none(), "{key}");
        }
    }

    #[test]
    fn hides_users_for_shared_link_auth() {
        let links = vec![AlbumSharedLinkJson {
            id: Uuid::from_u128(20),
            user_id: Uuid::from_u128(1),
        }];
        let row = album(vec![user(1, "owner")], Some(links));
        let dto = map_album(&row, Some(&shared_link_auth()));
        assert!(dto.album_users.is_empty());
        assert!(dto.shared);
        assert!(dto.has_shared_link);

        let row = album(vec![user(1, "owner"), user(2, "viewer")], None);
        let dto = map_album(&row, None);
        assert_eq!(dto.album_users.len(), 2);
        assert_eq!(dto.album_users[1].role, AlbumUserRole::Viewer);
        assert!(dto.shared);
    }

    #[test]
    fn applies_metadata_dates_as_utc_midnight() {
        let mut dto = map_album(&album(vec![user(1, "owner")], None), None);
        apply_metadata(
            &mut dto,
            Some(&AlbumMetadataRow {
                album_id: Uuid::from_u128(10),
                start_date: NaiveDate::from_ymd_opt(2007, 12, 6),
                end_date: NaiveDate::from_ymd_opt(2019, 6, 1),
                last_modified_asset_timestamp: Some(at("2026-12-18T21:42:34.920555Z")),
                asset_count: 3,
            }),
        );
        let value = match serde_json::to_value(&dto) {
            Ok(value) => value,
            Err(error) => panic!("{error}"),
        };
        assert_eq!(value["startDate"], json!("2007-12-06T00:00:00.000Z"));
        assert_eq!(value["endDate"], json!("2019-06-01T00:00:00.000Z"));
        assert_eq!(
            value["lastModifiedAssetTimestamp"],
            json!("2026-12-18T21:42:34.920Z")
        );
        assert_eq!(value["assetCount"], json!(3));

        apply_metadata(&mut dto, None);
        assert_eq!(dto.asset_count, 0);
        assert!(dto.start_date.is_none());
    }
}
