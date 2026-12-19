use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use chrono::{DateTime, Utc};
use immich_db::repos::asset::{
    AssetRow, AssetWithRelations, ExifJson, FaceJson, PersonJson, StackJson, TagJson, UserJson,
};
use immich_openapi::{AssetTypeEnum, AssetVisibility, JsDate, UserAvatarColor};
use serde::{Serialize, Serializer};
use uuid::Uuid;

use crate::auth::Auth;
use crate::user::mapper::{avatar_color_from_str, email_to_avatar_color};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DateValue {
    Date(JsDate),
    Raw(String),
}

impl DateValue {
    pub fn raw(value: impl Into<String>) -> Self {
        Self::Raw(value.into())
    }

    pub fn to_js_date(&self) -> Option<JsDate> {
        match self {
            Self::Date(date) => Some(*date),
            Self::Raw(text) => JsDate::parse(text),
        }
    }
}

impl From<DateTime<Utc>> for DateValue {
    fn from(value: DateTime<Utc>) -> Self {
        Self::Date(JsDate::from_utc(value))
    }
}

impl From<JsDate> for DateValue {
    fn from(value: JsDate) -> Self {
        Self::Date(value)
    }
}

impl From<String> for DateValue {
    fn from(value: String) -> Self {
        Self::Raw(value)
    }
}

impl From<&str> for DateValue {
    fn from(value: &str) -> Self {
        Self::Raw(value.to_owned())
    }
}

impl Serialize for DateValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Date(date) => date.serialize(serializer),
            Self::Raw(text) => serializer.serialize_str(text),
        }
    }
}

fn js_number<S: Serializer>(value: &Option<f64>, serializer: S) -> Result<S::Ok, S::Error> {
    immich_openapi::js::number(value, serializer)
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ExifResponseDto {
    pub make: Option<String>,
    pub model: Option<String>,
    #[serde(rename = "exifImageWidth")]
    pub exif_image_width: Option<i64>,
    #[serde(rename = "exifImageHeight")]
    pub exif_image_height: Option<i64>,
    #[serde(rename = "fileSizeInByte")]
    pub file_size_in_byte: Option<i64>,
    pub orientation: Option<String>,
    #[serde(rename = "dateTimeOriginal")]
    pub date_time_original: Option<DateValue>,
    #[serde(rename = "modifyDate")]
    pub modify_date: Option<DateValue>,
    #[serde(rename = "timeZone")]
    pub time_zone: Option<String>,
    #[serde(rename = "lensModel")]
    pub lens_model: Option<String>,
    #[serde(rename = "fNumber", serialize_with = "js_number")]
    pub f_number: Option<f64>,
    #[serde(rename = "focalLength", serialize_with = "js_number")]
    pub focal_length: Option<f64>,
    pub iso: Option<i64>,
    #[serde(rename = "exposureTime")]
    pub exposure_time: Option<String>,
    #[serde(serialize_with = "js_number")]
    pub latitude: Option<f64>,
    #[serde(serialize_with = "js_number")]
    pub longitude: Option<f64>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub country: Option<String>,
    pub description: Option<String>,
    #[serde(rename = "projectionType")]
    pub projection_type: Option<String>,
    pub rating: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct UserResponseDto {
    pub id: Uuid,
    pub email: String,
    pub name: String,
    #[serde(rename = "profileImagePath")]
    pub profile_image_path: String,
    #[serde(rename = "avatarColor")]
    pub avatar_color: UserAvatarColor,
    #[serde(rename = "profileChangedAt")]
    pub profile_changed_at: DateValue,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TagResponseDto {
    pub id: Uuid,
    #[serde(rename = "parentId", skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<Uuid>,
    pub name: String,
    pub value: String,
    #[serde(rename = "createdAt")]
    pub created_at: DateValue,
    #[serde(rename = "updatedAt")]
    pub updated_at: DateValue,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PersonResponseDto {
    pub id: Uuid,
    pub name: String,
    #[serde(rename = "birthDate")]
    pub birth_date: Option<String>,
    #[serde(rename = "thumbnailPath")]
    pub thumbnail_path: String,
    #[serde(rename = "isHidden")]
    pub is_hidden: bool,
    #[serde(rename = "isFavorite")]
    pub is_favorite: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(rename = "updatedAt", skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateValue>,
    #[serde(rename = "otherPeople")]
    pub other_people: Vec<serde_json::Value>,
    #[serde(rename = "sharedBy")]
    pub shared_by: Vec<serde_json::Value>,
    #[serde(rename = "sharedWith")]
    pub shared_with: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct AssetStackResponseDto {
    pub id: Uuid,
    #[serde(rename = "primaryAssetId")]
    pub primary_asset_id: Uuid,
    #[serde(rename = "assetCount")]
    pub asset_count: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FullAssetResponseDto {
    pub id: Uuid,
    #[serde(rename = "createdAt")]
    pub created_at: DateValue,
    #[serde(rename = "ownerId")]
    pub owner_id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<UserResponseDto>,
    #[serde(rename = "libraryId")]
    pub library_id: Option<Uuid>,
    #[serde(rename = "type")]
    pub asset_type: AssetTypeEnum,
    #[serde(rename = "originalPath")]
    pub original_path: String,
    #[serde(rename = "originalFileName")]
    pub original_file_name: String,
    #[serde(rename = "originalMimeType")]
    pub original_mime_type: String,
    pub thumbhash: Option<String>,
    #[serde(rename = "fileCreatedAt")]
    pub file_created_at: DateValue,
    #[serde(rename = "fileModifiedAt")]
    pub file_modified_at: DateValue,
    #[serde(rename = "localDateTime")]
    pub local_date_time: DateValue,
    #[serde(rename = "updatedAt")]
    pub updated_at: DateValue,
    #[serde(rename = "isFavorite")]
    pub is_favorite: bool,
    #[serde(rename = "isArchived")]
    pub is_archived: bool,
    #[serde(rename = "isTrashed")]
    pub is_trashed: bool,
    pub visibility: AssetVisibility,
    pub duration: Option<i64>,
    #[serde(rename = "exifInfo", skip_serializing_if = "Option::is_none")]
    pub exif_info: Option<ExifResponseDto>,
    #[serde(rename = "livePhotoVideoId")]
    pub live_photo_video_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<TagResponseDto>>,
    pub people: Vec<PersonResponseDto>,
    pub checksum: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stack: Option<Option<AssetStackResponseDto>>,
    #[serde(rename = "isOffline")]
    pub is_offline: bool,
    #[serde(rename = "hasMetadata")]
    pub has_metadata: bool,
    #[serde(rename = "duplicateId")]
    pub duplicate_id: Option<Uuid>,
    pub width: Option<i64>,
    pub height: Option<i64>,
    #[serde(rename = "isEdited")]
    pub is_edited: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SanitizedAssetResponseDto {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub asset_type: AssetTypeEnum,
    #[serde(rename = "originalMimeType")]
    pub original_mime_type: String,
    pub thumbhash: Option<String>,
    #[serde(rename = "localDateTime")]
    pub local_date_time: DateValue,
    pub duration: Option<i64>,
    #[serde(rename = "livePhotoVideoId")]
    pub live_photo_video_id: Option<Uuid>,
    #[serde(rename = "hasMetadata")]
    pub has_metadata: bool,
    pub width: Option<i64>,
    pub height: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum AssetResponseDto {
    Full(Box<FullAssetResponseDto>),
    Sanitized(SanitizedAssetResponseDto),
}

impl AssetResponseDto {
    pub fn id(&self) -> Uuid {
        match self {
            Self::Full(asset) => asset.id,
            Self::Sanitized(asset) => asset.id,
        }
    }

    pub fn as_full(&self) -> Option<&FullAssetResponseDto> {
        match self {
            Self::Full(asset) => Some(asset),
            Self::Sanitized(_) => None,
        }
    }

    pub fn to_openapi(&self) -> Option<immich_openapi::AssetResponseDto> {
        let value = serde_json::to_value(self).ok()?;
        serde_json::from_value(value).ok()
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MapAssetOptions {
    pub with_stack: bool,
    pub viewer_id: Option<Uuid>,
    pub is_shared_link: bool,
    pub hide_metadata: bool,
}

impl MapAssetOptions {
    pub fn for_auth(auth: &Auth) -> Self {
        Self {
            with_stack: false,
            viewer_id: Some(auth.user.id),
            is_shared_link: auth.shared_link.is_some(),
            hide_metadata: auth.is_metadata_hidden(),
        }
    }

    pub fn for_user(user_id: Uuid) -> Self {
        Self {
            viewer_id: Some(user_id),
            ..Self::default()
        }
    }

    pub fn with_stack(mut self, with_stack: bool) -> Self {
        self.with_stack = with_stack;
        self
    }
}

pub fn bytes_to_base64(bytes: &[u8]) -> String {
    STANDARD.encode(bytes)
}

pub fn hex_or_bytes_to_base64(value: &str) -> String {
    let hex = value.get(2..).unwrap_or_default();
    let mut bytes = Vec::with_capacity(hex.len() / 2);
    let mut chars = hex.as_bytes().chunks(2);
    for pair in chars.by_ref() {
        let Ok(text) = std::str::from_utf8(pair) else {
            break;
        };
        let Ok(byte) = u8::from_str_radix(text, 16) else {
            break;
        };
        bytes.push(byte);
    }
    STANDARD.encode(bytes)
}

pub fn map_exif(exif: &ExifJson) -> ExifResponseDto {
    ExifResponseDto {
        make: exif.make.clone(),
        model: exif.model.clone(),
        exif_image_width: exif.exif_image_width,
        exif_image_height: exif.exif_image_height,
        file_size_in_byte: exif.file_size_in_byte.filter(|size| *size != 0),
        orientation: exif.orientation.clone(),
        date_time_original: exif.date_time_original.clone().map(DateValue::Raw),
        modify_date: exif.modify_date.clone().map(DateValue::Raw),
        time_zone: exif.time_zone.clone(),
        lens_model: exif.lens_model.clone(),
        f_number: exif.f_number,
        focal_length: exif.focal_length,
        iso: exif.iso,
        exposure_time: exif.exposure_time.clone(),
        latitude: exif.latitude,
        longitude: exif.longitude,
        city: exif.city.clone(),
        state: exif.state.clone(),
        country: exif.country.clone(),
        description: exif.description.clone(),
        projection_type: exif.projection_type.clone(),
        rating: exif.rating,
    }
}

pub fn map_user(user: &UserJson) -> UserResponseDto {
    UserResponseDto {
        id: user.id,
        email: user.email.clone(),
        name: user.name.clone(),
        profile_image_path: user.profile_image_path.clone(),
        avatar_color: user
            .avatar_color
            .as_deref()
            .and_then(avatar_color_from_str)
            .unwrap_or_else(|| email_to_avatar_color(&user.email)),
        profile_changed_at: DateValue::Raw(user.profile_changed_at.clone()),
    }
}

pub fn map_tag(tag: &TagJson) -> TagResponseDto {
    TagResponseDto {
        id: tag.id,
        parent_id: tag.parent_id,
        name: tag.value.rsplit('/').next().unwrap_or_default().to_owned(),
        value: tag.value.clone(),
        created_at: DateValue::Raw(tag.created_at.clone()),
        updated_at: DateValue::Raw(tag.updated_at.clone()),
        color: tag.color.clone(),
    }
}

pub fn map_person(person: &PersonJson) -> PersonResponseDto {
    PersonResponseDto {
        id: person.person_group_id,
        name: person.name.clone(),
        birth_date: person.birth_date.clone(),
        thumbnail_path: person.thumbnail_path.clone(),
        is_hidden: person.is_hidden,
        is_favorite: person.is_favorite,
        color: person.color.clone(),
        updated_at: person.updated_at.clone().map(DateValue::Raw),
        other_people: Vec::new(),
        shared_by: Vec::new(),
        shared_with: Vec::new(),
    }
}

pub fn map_faces(faces: Option<&[FaceJson]>) -> Vec<PersonResponseDto> {
    let mut seen = std::collections::HashSet::new();
    faces
        .unwrap_or_default()
        .iter()
        .filter_map(|face| face.person.as_ref())
        .filter(|person| seen.insert(person.person_group_id))
        .map(map_person)
        .collect()
}

pub fn map_stack(stack: Option<&StackJson>) -> Option<AssetStackResponseDto> {
    stack.map(|stack| AssetStackResponseDto {
        id: stack.id,
        primary_asset_id: stack.primary_asset_id,
        asset_count: stack.asset_count.unwrap_or_else(|| {
            let count = stack.assets.as_ref().map_or(0, Vec::len);
            i64::try_from(count).unwrap_or(i64::MAX) + 1
        }),
    })
}

fn parse_type(asset: &AssetRow) -> AssetTypeEnum {
    asset
        .asset_type
        .as_str()
        .parse()
        .unwrap_or(AssetTypeEnum::Other)
}

fn parse_visibility(asset: &AssetRow) -> AssetVisibility {
    asset
        .visibility
        .as_str()
        .parse()
        .unwrap_or(AssetVisibility::Timeline)
}

pub fn map_asset_row(asset: &AssetRow, options: &MapAssetOptions) -> AssetResponseDto {
    map_asset_parts(asset, &AssetRelations::default(), options)
}

pub fn map_asset(entity: &AssetWithRelations, options: &MapAssetOptions) -> AssetResponseDto {
    let relations = AssetRelations {
        exif: entity.exif(),
        owner: entity.owner.as_ref().map(|json| &json.0),
        faces: entity.faces(),
        tags: entity.tags(),
        stack: entity.stack.as_ref().map(|json| &json.0),
    };
    map_asset_parts(&entity.asset, &relations, options)
}

#[derive(Debug, Clone, Copy, Default)]
pub struct AssetRelations<'a> {
    pub exif: Option<&'a ExifJson>,
    pub owner: Option<&'a UserJson>,
    pub faces: Option<&'a [FaceJson]>,
    pub tags: Option<&'a [TagJson]>,
    pub stack: Option<&'a StackJson>,
}

pub fn map_asset_parts(
    asset: &AssetRow,
    relations: &AssetRelations<'_>,
    options: &MapAssetOptions,
) -> AssetResponseDto {
    let thumbhash = asset.thumbhash.as_deref().map(bytes_to_base64);
    let original_mime_type = immich_core::mime_types::lookup(&asset.original_file_name).to_owned();
    if options.hide_metadata {
        return AssetResponseDto::Sanitized(SanitizedAssetResponseDto {
            id: asset.id,
            asset_type: parse_type(asset),
            original_mime_type,
            thumbhash,
            local_date_time: asset.local_date_time.into(),
            duration: asset.duration.map(i64::from),
            live_photo_video_id: asset.live_photo_video_id,
            has_metadata: false,
            width: asset.width.map(i64::from),
            height: asset.height.map(i64::from),
        });
    }

    let visibility = parse_visibility(asset);
    AssetResponseDto::Full(Box::new(FullAssetResponseDto {
        id: asset.id,
        created_at: asset.created_at.into(),
        owner_id: asset.owner_id,
        owner: relations
            .owner
            .filter(|_| !options.is_shared_link)
            .map(map_user),
        library_id: asset.library_id,
        asset_type: parse_type(asset),
        original_path: asset.original_path.clone(),
        original_file_name: asset.original_file_name.clone(),
        original_mime_type,
        thumbhash,
        file_created_at: asset.file_created_at.into(),
        file_modified_at: asset.file_modified_at.into(),
        local_date_time: asset.local_date_time.into(),
        updated_at: asset.updated_at.into(),
        is_favorite: options.viewer_id == Some(asset.owner_id) && asset.is_favorite,
        is_archived: visibility == AssetVisibility::Archive,
        is_trashed: asset.deleted_at.is_some(),
        visibility,
        duration: asset.duration.map(i64::from),
        exif_info: relations.exif.map(map_exif),
        live_photo_video_id: asset.live_photo_video_id,
        tags: relations
            .tags
            .map(|tags| tags.iter().map(map_tag).collect()),
        people: if options.is_shared_link {
            Vec::new()
        } else {
            map_faces(relations.faces)
        },
        checksum: bytes_to_base64(&asset.checksum),
        stack: options.with_stack.then(|| map_stack(relations.stack)),
        is_offline: asset.is_offline,
        has_metadata: true,
        duplicate_id: asset.duplicate_id,
        width: asset.width.map(i64::from),
        height: asset.height.map(i64::from),
        is_edited: asset.is_edited,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use immich_db::repos::asset::PgText;
    use serde_json::json;

    fn row() -> AssetRow {
        let date = DateTime::parse_from_rfc3339("2024-01-02T03:04:05.678901Z")
            .map(|value| value.with_timezone(&Utc))
            .expect("valid test fixture");
        AssetRow {
            id: Uuid::nil(),
            owner_id: Uuid::from_u128(1),
            asset_type: PgText("IMAGE".to_owned()),
            original_path: "/data/upload/a.jpg".to_owned(),
            file_created_at: date,
            file_modified_at: date,
            is_favorite: true,
            duration: None,
            checksum: vec![1, 2, 3],
            live_photo_video_id: None,
            updated_at: date,
            created_at: date,
            original_file_name: "a.JPG".to_owned(),
            thumbhash: None,
            is_offline: false,
            library_id: None,
            is_external: false,
            deleted_at: None,
            local_date_time: date,
            stack_id: None,
            duplicate_id: None,
            status: PgText("active".to_owned()),
            update_id: Uuid::nil(),
            visibility: PgText("archive".to_owned()),
            width: Some(10),
            height: Some(20),
            is_edited: false,
            checksum_algorithm: PgText("sha1".to_owned()),
        }
    }

    #[test]
    fn maps_full_asset() {
        let asset = row();
        let exif = ExifJson {
            date_time_original: Some("2016-09-22T21:10:29.06+00:00".to_owned()),
            f_number: Some(2.0),
            file_size_in_byte: Some(0),
            ..ExifJson::default()
        };
        let relations = AssetRelations {
            exif: Some(&exif),
            ..AssetRelations::default()
        };
        let options = MapAssetOptions::for_user(Uuid::from_u128(1)).with_stack(true);
        let value = serde_json::to_value(map_asset_parts(&asset, &relations, &options))
            .expect("valid test fixture");
        assert_eq!(value["createdAt"], json!("2024-01-02T03:04:05.678Z"));
        assert_eq!(value["checksum"], json!("AQID"));
        assert_eq!(value["originalMimeType"], json!("image/jpeg"));
        assert_eq!(value["isFavorite"], json!(true));
        assert_eq!(value["isArchived"], json!(true));
        assert_eq!(value["stack"], json!(null));
        assert_eq!(value["libraryId"], json!(null));
        assert_eq!(value["people"], json!([]));
        assert!(value.get("tags").is_none());
        assert!(value.get("owner").is_none());
        assert_eq!(
            value["exifInfo"]["dateTimeOriginal"],
            json!("2016-09-22T21:10:29.06+00:00")
        );
        assert_eq!(value["exifInfo"]["fNumber"], json!(2));
        assert_eq!(value["exifInfo"]["fileSizeInByte"], json!(null));
        assert_eq!(value["exifInfo"]["modifyDate"], json!(null));
    }

    #[test]
    fn maps_sanitized_asset() {
        let asset = row();
        let options = MapAssetOptions {
            hide_metadata: true,
            ..MapAssetOptions::default()
        };
        let value =
            serde_json::to_value(map_asset_row(&asset, &options)).expect("valid test fixture");
        let keys: Vec<&str> = value
            .as_object()
            .expect("valid test fixture")
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            keys,
            vec![
                "id",
                "type",
                "originalMimeType",
                "thumbhash",
                "localDateTime",
                "duration",
                "livePhotoVideoId",
                "hasMetadata",
                "width",
                "height"
            ]
        );
        assert_eq!(value["hasMetadata"], json!(false));
    }

    #[test]
    fn people_are_unique_by_group() {
        let person = PersonJson {
            person_group_id: Uuid::from_u128(7),
            name: "Test Person".to_owned(),
            updated_at: Some("2024-01-01T00:00:00.123456+00:00".to_owned()),
            ..PersonJson::default()
        };
        let faces = vec![
            FaceJson {
                person: Some(person.clone()),
                ..FaceJson::default()
            },
            FaceJson {
                person: Some(person),
                ..FaceJson::default()
            },
            FaceJson::default(),
        ];
        let people = map_faces(Some(&faces));
        assert_eq!(people.len(), 1);
        let value = serde_json::to_value(&people[0]).expect("valid test fixture");
        assert_eq!(
            value["updatedAt"],
            json!("2024-01-01T00:00:00.123456+00:00")
        );
        assert!(value.get("color").is_none());
    }

    #[test]
    fn stack_count_from_assets() {
        let stack = StackJson {
            assets: Some(vec![json!({}), json!({})]),
            ..StackJson::default()
        };
        assert_eq!(
            map_stack(Some(&stack))
                .expect("valid test fixture")
                .asset_count,
            3
        );
        assert_eq!(map_stack(None), None);
    }

    #[test]
    fn hex_to_base64() {
        assert_eq!(hex_or_bytes_to_base64("\\x010203"), "AQID");
    }

    #[test]
    fn tag_name_is_last_segment() {
        let tag = TagJson {
            value: "a/b/c".to_owned(),
            ..TagJson::default()
        };
        assert_eq!(map_tag(&tag).name, "c");
    }
}
