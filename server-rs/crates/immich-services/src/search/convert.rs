use base64::Engine;
use base64::engine::general_purpose::STANDARD_NO_PAD;
use immich_core::{ApiError, ApiResult};
use immich_db::repos::search::{
    AssetSearchOptions, Comparison, FilterBranch, IdsFilter, PatternFilter, PersonSearchRow,
    SearchFilter,
};
use immich_openapi::{AssetOrder, AssetTypeEnum, AssetVisibility, JsDate};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use uuid::Uuid;

use crate::access::require_elevated_permission;
use crate::asset::mapper::{DateValue, PersonResponseDto};
use crate::auth::Auth;
use crate::user::mapper::{avatar_color_from_str, email_to_avatar_color};

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FlatSearch {
    pub id: Option<Uuid>,
    #[serde(deserialize_with = "immich_openapi::js::double_option")]
    pub library_id: Option<Option<Uuid>>,
    pub r#type: Option<AssetTypeEnum>,
    pub is_encoded: Option<bool>,
    pub is_favorite: Option<bool>,
    pub is_motion: Option<bool>,
    pub is_offline: Option<bool>,
    pub is_not_in_album: Option<bool>,
    pub visibility: Option<AssetVisibility>,
    pub created_before: Option<JsDate>,
    pub created_after: Option<JsDate>,
    pub updated_before: Option<JsDate>,
    pub updated_after: Option<JsDate>,
    pub trashed_before: Option<JsDate>,
    pub trashed_after: Option<JsDate>,
    pub taken_before: Option<JsDate>,
    pub taken_after: Option<JsDate>,
    #[serde(deserialize_with = "immich_openapi::js::double_option")]
    pub city: Option<Option<String>>,
    #[serde(deserialize_with = "immich_openapi::js::double_option")]
    pub state: Option<Option<String>>,
    #[serde(deserialize_with = "immich_openapi::js::double_option")]
    pub country: Option<Option<String>>,
    #[serde(deserialize_with = "immich_openapi::js::double_option")]
    pub make: Option<Option<String>>,
    #[serde(deserialize_with = "immich_openapi::js::double_option")]
    pub model: Option<Option<String>>,
    #[serde(deserialize_with = "immich_openapi::js::double_option")]
    pub lens_model: Option<Option<String>>,
    #[serde(deserialize_with = "immich_openapi::js::double_option")]
    pub rating: Option<Option<i64>>,
    pub person_ids: Option<Vec<Uuid>>,
    #[serde(deserialize_with = "immich_openapi::js::double_option")]
    pub tag_ids: Option<Option<Vec<Uuid>>>,
    pub album_ids: Option<Vec<Uuid>>,
    pub ocr: Option<String>,
    pub description: Option<String>,
    pub checksum: Option<String>,
    pub original_file_name: Option<String>,
    pub original_path: Option<String>,
    pub encoded_video_path: Option<String>,
    pub with_deleted: Option<bool>,
    pub with_exif: Option<bool>,
    pub with_stacked: Option<bool>,
    pub with_people: Option<bool>,
    pub order: Option<AssetOrder>,
    pub page: Option<i64>,
    pub size: Option<i64>,
}

impl FlatSearch {
    pub fn from_dto<T: Serialize>(dto: &T) -> ApiResult<Self> {
        let value = serde_json::to_value(dto).map_err(ApiError::internal)?;
        serde_json::from_value(value).map_err(ApiError::internal)
    }

    pub fn to_options(&self) -> AssetSearchOptions {
        let date = |value: &Option<JsDate>| value.map(|date| date.0);
        AssetSearchOptions {
            id: self.id,
            checksum: self
                .checksum
                .as_deref()
                .filter(|text| !text.is_empty())
                .map(from_checksum),
            library_id: self.library_id.flatten(),
            user_ids: None,
            viewing_user_id: None,
            is_encoded: self.is_encoded,
            is_favorite: self.is_favorite,
            is_motion: self.is_motion,
            is_offline: self.is_offline,
            is_not_in_album: self.is_not_in_album,
            asset_type: self.r#type.map(AssetTypeEnum::as_str),
            visibility: None,
            with_deleted: self.with_deleted.unwrap_or(false),
            with_exif: self.with_exif.unwrap_or(false),
            with_stacked: self.with_stacked,
            with_people: self.with_people.unwrap_or(false),
            created_before: date(&self.created_before),
            created_after: date(&self.created_after),
            taken_before: date(&self.taken_before),
            taken_after: date(&self.taken_after),
            trashed_before: date(&self.trashed_before),
            trashed_after: date(&self.trashed_after),
            updated_before: date(&self.updated_before),
            updated_after: date(&self.updated_after),
            encoded_video_path: self.encoded_video_path.clone(),
            original_file_name: self.original_file_name.clone(),
            original_path: self.original_path.clone(),
            city: self.city.clone(),
            state: self.state.clone(),
            country: self.country.clone(),
            make: self.make.clone(),
            model: self.model.clone(),
            lens_model: self.lens_model.clone(),
            rating: self.rating,
            description: self.description.clone(),
            person_ids: self.person_ids.clone(),
            tag_ids: self.tag_ids.clone(),
            album_ids: self.album_ids.clone(),
            ocr: self.ocr.clone(),
        }
    }
}

fn base64_value(c: u8) -> Option<u32> {
    match c {
        b'A'..=b'Z' => Some(u32::from(c - b'A')),
        b'a'..=b'z' => Some(u32::from(c - b'a') + 26),
        b'0'..=b'9' => Some(u32::from(c - b'0') + 52),
        b'+' | b'-' => Some(62),
        b'/' | b'_' => Some(63),
        _ => None,
    }
}

pub fn decode_base64_lenient(text: &str) -> Vec<u8> {
    let digits: Vec<u32> = text
        .bytes()
        .take_while(|c| *c != b'=')
        .filter_map(base64_value)
        .collect();
    let mut bytes = Vec::with_capacity(digits.len() * 3 / 4);
    for chunk in digits.chunks(4) {
        let mut buffer = 0_u32;
        for (index, digit) in chunk.iter().enumerate() {
            buffer |= digit << (18 - 6 * index);
        }
        let count = match chunk.len() {
            4 => 3,
            3 => 2,
            2 => 1,
            _ => 0,
        };
        for index in 0..count {
            bytes.push(((buffer >> (16 - 8 * index)) & 0xff) as u8);
        }
    }
    bytes
}

pub fn decode_hex_lenient(text: &str) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(text.len() / 2);
    for pair in text.as_bytes().as_chunks::<2>().0 {
        let decoded = std::str::from_utf8(pair)
            .ok()
            .and_then(|pair| u8::from_str_radix(pair, 16).ok());
        match decoded {
            Some(byte) if pair.iter().all(u8::is_ascii_hexdigit) => bytes.push(byte),
            _ => break,
        }
    }
    bytes
}

pub fn from_checksum(checksum: &str) -> Vec<u8> {
    if checksum.encode_utf16().count() == 28 {
        decode_base64_lenient(checksum)
    } else {
        decode_hex_lenient(checksum)
    }
}

pub fn encode_base64url(bytes: &[u8]) -> String {
    STANDARD_NO_PAD
        .encode(bytes)
        .replace('+', "-")
        .replace('/', "_")
}

fn single<T: Clone>(value: &Option<T>) -> Option<Option<T>> {
    value.clone().map(Some)
}

macro_rules! ids_filter {
    ($value:expr) => {
        $value
            .as_ref()
            .map(|filter| IdsFilter {
                any: filter.any.clone(),
                all: filter.all.clone(),
                none: filter.none.clone(),
            })
            .unwrap_or_default()
    };
}

macro_rules! string_nullable {
    ($value:expr) => {
        $value
            .as_ref()
            .map(|filter| Comparison {
                eq: filter.eq.clone(),
                ne: filter.ne.clone(),
                any_of: filter.r#in.clone(),
                none_of: filter.not_in.clone(),
                ..Comparison::default()
            })
            .unwrap_or_default()
    };
}

macro_rules! string_pattern {
    ($value:expr) => {
        $value
            .as_ref()
            .map(|filter| PatternFilter {
                comparison: Comparison {
                    eq: filter.eq.clone(),
                    ne: filter.ne.clone(),
                    any_of: filter.r#in.clone(),
                    none_of: filter.not_in.clone(),
                    ..Comparison::default()
                },
                like: filter.like.clone(),
                not_like: filter.not_like.clone(),
                starts_with: filter.starts_with.clone(),
                ends_with: filter.ends_with.clone(),
            })
            .unwrap_or_default()
    };
}

macro_rules! enum_filter {
    ($value:expr) => {
        $value
            .as_ref()
            .map(|filter| Comparison {
                eq: filter.eq.map(|value| Some(value.as_str())),
                ne: filter.ne.map(|value| Some(value.as_str())),
                any_of: filter
                    .r#in
                    .as_ref()
                    .map(|values| values.iter().map(|value| value.as_str()).collect()),
                none_of: filter
                    .not_in
                    .as_ref()
                    .map(|values| values.iter().map(|value| value.as_str()).collect()),
                ..Comparison::default()
            })
            .unwrap_or_default()
    };
}

macro_rules! date_filter {
    ($value:expr, $eq:expr) => {
        $value
            .as_ref()
            .map(|filter| Comparison {
                eq: $eq(&filter.eq),
                ne: $eq(&filter.ne),
                lt: filter.lt.map(|date| date.0),
                lte: filter.lte.map(|date| date.0),
                gt: filter.gt.map(|date| date.0),
                gte: filter.gte.map(|date| date.0),
                any_of: None,
                none_of: None,
            })
            .unwrap_or_default()
    };
}

macro_rules! number_filter {
    ($value:expr, $eq:expr) => {
        $value
            .as_ref()
            .map(|filter| Comparison {
                eq: $eq(&filter.eq),
                ne: $eq(&filter.ne),
                lt: filter.lt,
                lte: filter.lte,
                gt: filter.gt,
                gte: filter.gte,
                any_of: filter.r#in.clone(),
                none_of: filter.not_in.clone(),
            })
            .unwrap_or_default()
    };
}

macro_rules! string_filter {
    ($value:expr, $map:expr) => {
        $value.as_ref().map(|filter| Comparison {
            eq: filter.eq.as_deref().map(|value| Some($map(value))),
            ne: filter.ne.as_deref().map(|value| Some($map(value))),
            any_of: filter
                .r#in
                .as_ref()
                .map(|values| values.iter().map(|value| $map(value)).collect()),
            none_of: filter
                .not_in
                .as_ref()
                .map(|values| values.iter().map(|value| $map(value)).collect()),
            ..Comparison::default()
        })
    };
}

macro_rules! branch {
    ($b:expr) => {{
        let b = $b;
        let nullable_date =
            |value: &Option<Option<JsDate>>| value.map(|date| date.map(|date| date.0));
        let plain_date = |value: &Option<JsDate>| value.map(|date| Some(date.0));
        let nullable_number = |value: &Option<Option<f64>>| *value;
        let plain_number = |value: &Option<f64>| value.map(Some);
        FilterBranch {
            id: b
                .id
                .as_ref()
                .map(|filter| Comparison {
                    eq: single(&filter.eq),
                    ne: single(&filter.ne),
                    ..Comparison::default()
                })
                .unwrap_or_default(),
            library_id: b
                .library_id
                .as_ref()
                .map(|filter| Comparison {
                    eq: filter.eq,
                    ne: filter.ne,
                    ..Comparison::default()
                })
                .unwrap_or_default(),
            asset_type: enum_filter!(b.r#type),
            visibility: enum_filter!(b.visibility),
            is_favorite: b.is_favorite.as_ref().map(|filter| filter.eq),
            is_motion: b.is_motion.as_ref().map(|filter| filter.eq),
            is_offline: b.is_offline.as_ref().map(|filter| filter.eq),
            is_encoded: b.is_encoded.as_ref().map(|filter| filter.eq),
            has_albums: b.has_albums.as_ref().map(|filter| filter.eq),
            has_people: b.has_people.as_ref().map(|filter| filter.eq),
            has_tags: b.has_tags.as_ref().map(|filter| filter.eq),
            city: string_nullable!(b.city),
            state: string_nullable!(b.state),
            country: string_nullable!(b.country),
            make: string_nullable!(b.make),
            model: string_nullable!(b.model),
            lens_model: string_nullable!(b.lens_model),
            description: string_pattern!(b.description),
            original_file_name: string_pattern!(b.original_file_name),
            original_path: string_pattern!(b.original_path),
            ocr: b.ocr.as_ref().map(|filter| filter.matches.clone()),
            rating: number_filter!(b.rating, nullable_number),
            file_size_in_bytes: number_filter!(b.file_size_in_bytes, plain_number),
            taken_at: date_filter!(b.taken_at, plain_date),
            created_at: date_filter!(b.created_at, plain_date),
            updated_at: date_filter!(b.updated_at, plain_date),
            trashed_at: date_filter!(b.trashed_at, nullable_date),
            person_ids: ids_filter!(b.person_ids),
            tag_ids: ids_filter!(b.tag_ids),
            album_ids: ids_filter!(b.album_ids),
            checksum: string_filter!(b.checksum, from_checksum).unwrap_or_default(),
            encoded_video_path: string_filter!(b.encoded_video_path, str::to_owned),
        }
    }};
}

pub fn search_filter(filter: &immich_openapi::SearchFilter) -> SearchFilter {
    SearchFilter {
        branch: branch!(filter),
        or: filter
            .or
            .as_ref()
            .map(|branches| branches.iter().map(|branch| branch!(branch)).collect())
            .unwrap_or_default(),
    }
}

pub fn apply_locked_visibility_policy(
    auth: &Auth,
    mut filter: SearchFilter,
) -> ApiResult<SearchFilter> {
    if auth.has_elevated_permission() {
        return Ok(filter);
    }
    let locked = AssetVisibility::Locked.as_str();
    let top_decides = filter.branch.visibility.is_set();
    let can_return_locked = if top_decides {
        filter.branch.visibility.can_match(&locked)
    } else {
        filter
            .or
            .iter()
            .map(|branch| &branch.visibility)
            .filter(|condition| condition.is_set())
            .any(|condition| condition.can_match(&locked))
    };
    if can_return_locked {
        require_elevated_permission(auth)?;
    }
    if top_decides {
        return Ok(filter);
    }
    filter.branch.visibility = Comparison {
        ne: Some(Some(locked)),
        ..Comparison::default()
    };
    Ok(filter)
}

pub fn collect_album_ids(filter: &SearchFilter) -> Vec<Uuid> {
    let mut seen = std::collections::HashSet::new();
    filter
        .branches()
        .flat_map(|branch| branch.album_ids.ids())
        .copied()
        .filter(|id| seen.insert(*id))
        .collect()
}

fn map_people_user(user: &Value) -> Value {
    let Some(object) = user.as_object() else {
        return user.clone();
    };
    let field = |key: &str| object.get(key).cloned().unwrap_or(Value::Null);
    let email = object
        .get("email")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let avatar_color = object
        .get("avatarColor")
        .and_then(Value::as_str)
        .and_then(avatar_color_from_str)
        .unwrap_or_else(|| email_to_avatar_color(email));
    let mut out = Map::new();
    out.insert("id".to_owned(), field("id"));
    out.insert("email".to_owned(), field("email"));
    out.insert("name".to_owned(), field("name"));
    out.insert("profileImagePath".to_owned(), field("profileImagePath"));
    out.insert(
        "avatarColor".to_owned(),
        serde_json::to_value(avatar_color).unwrap_or(Value::Null),
    );
    out.insert("profileChangedAt".to_owned(), field("profileChangedAt"));
    out.insert("role".to_owned(), field("role"));
    Value::Object(out)
}

pub fn map_person(person: PersonSearchRow) -> PersonResponseDto {
    PersonResponseDto {
        id: person.person_group_id,
        name: person.name,
        birth_date: person
            .birth_date
            .map(|date| date.format("%Y-%m-%d").to_string()),
        thumbnail_path: person.thumbnail_path,
        is_hidden: person.is_hidden,
        is_favorite: person.is_favorite,
        color: person.color,
        updated_at: Some(DateValue::from(person.updated_at)),
        other_people: person.other_people.0,
        shared_by: person.shared_by.0.iter().map(map_people_user).collect(),
        shared_with: person.shared_with.0.iter().map(map_people_user).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::{AuthSession, AuthUser};

    fn auth(elevated: bool) -> Auth {
        Auth {
            user: AuthUser {
                id: Uuid::nil(),
                is_admin: false,
                name: String::new(),
                email: String::new(),
                quota_usage_in_bytes: 0,
                quota_size_in_bytes: None,
            },
            api_key: None,
            shared_link: None,
            session: Some(AuthSession {
                id: Uuid::nil(),
                has_elevated_permission: elevated,
                explicit: false,
            }),
        }
    }

    fn visibility(eq: Option<&'static str>, ne: Option<&'static str>) -> Comparison<&'static str> {
        Comparison {
            eq: eq.map(Some),
            ne: ne.map(Some),
            ..Comparison::default()
        }
    }

    #[test]
    fn checksum_decoding_matches_buffer() {
        assert_eq!(
            hex::encode(from_checksum("9IXBDMjj9OrQb+1YMHprZJgZ/UQ=")),
            "f485c10cc8e3f4ead06fed58307a6b649819fd44"
        );
        assert_eq!(
            hex::encode(from_checksum("f485c10cc8e3f4ead06fed58307a6b649819fd44")),
            "f485c10cc8e3f4ead06fed58307a6b649819fd44"
        );
        assert_eq!(from_checksum("abzz12"), vec![0xab]);
        assert_eq!(from_checksum("abc"), vec![0xab]);
        assert!(from_checksum("zz").is_empty());
    }

    #[test]
    fn base64url_matches_buffer() {
        assert_eq!(encode_base64url(&[0xfb, 0xff]), "-_8");
        assert_eq!(decode_base64_lenient("-_8"), vec![0xfb, 0xff]);
    }

    #[test]
    fn locked_policy_adds_ne_locked() {
        let filter =
            apply_locked_visibility_policy(&auth(false), SearchFilter::default()).expect("allowed");
        assert_eq!(filter.branch.visibility, visibility(None, Some("locked")));
    }

    #[test]
    fn locked_policy_rejects_locked_request() {
        let mut filter = SearchFilter::default();
        filter.branch.visibility = visibility(Some("locked"), None);
        assert!(apply_locked_visibility_policy(&auth(false), filter.clone()).is_err());
        assert!(apply_locked_visibility_policy(&auth(true), filter).is_ok());
    }

    #[test]
    fn locked_policy_checks_branches() {
        let mut filter = SearchFilter {
            or: vec![FilterBranch {
                visibility: visibility(None, Some("archive")),
                ..FilterBranch::default()
            }],
            ..SearchFilter::default()
        };
        assert!(apply_locked_visibility_policy(&auth(false), filter.clone()).is_err());
        filter.or[0].visibility = visibility(Some("timeline"), None);
        let filter = apply_locked_visibility_policy(&auth(false), filter).expect("allowed");
        assert_eq!(filter.branch.visibility, visibility(None, Some("locked")));
    }

    #[test]
    fn top_level_visibility_decides_alone() {
        let mut filter = SearchFilter::default();
        filter.branch.visibility = visibility(Some("archive"), None);
        filter.or = vec![FilterBranch {
            visibility: visibility(Some("locked"), None),
            ..FilterBranch::default()
        }];
        let filter = apply_locked_visibility_policy(&auth(false), filter).expect("allowed");
        assert_eq!(filter.branch.visibility, visibility(Some("archive"), None));
    }

    #[test]
    fn collects_unique_album_ids() {
        let a = Uuid::from_u128(1);
        let b = Uuid::from_u128(2);
        let mut filter = SearchFilter::default();
        filter.branch.album_ids = IdsFilter {
            any: Some(vec![a]),
            none: Some(vec![b]),
            ..IdsFilter::default()
        };
        filter.or = vec![FilterBranch {
            album_ids: IdsFilter {
                all: Some(vec![b, a]),
                ..IdsFilter::default()
            },
            ..FilterBranch::default()
        }];
        assert_eq!(collect_album_ids(&filter), vec![a, b]);
    }

    #[test]
    fn converts_openapi_filter() {
        let value = serde_json::json!({
            "city": { "eq": null },
            "type": { "in": ["IMAGE", "VIDEO"] },
            "takenAt": { "gte": "2020-01-01T00:00:00.000Z" },
            "trashedAt": { "eq": null },
            "or": [{ "isFavorite": { "eq": true } }]
        });
        let filter: immich_openapi::SearchFilter =
            serde_json::from_value(value).expect("valid filter");
        let converted = search_filter(&filter);
        assert_eq!(converted.branch.city.eq, Some(None));
        assert_eq!(
            converted.branch.asset_type.any_of,
            Some(vec!["IMAGE", "VIDEO"])
        );
        assert!(converted.branch.taken_at.gte.is_some());
        assert_eq!(converted.branch.trashed_at.eq, Some(None));
        assert_eq!(converted.or.len(), 1);
        assert_eq!(converted.or[0].is_favorite, Some(true));
    }

    #[test]
    fn flat_search_keeps_nulls() {
        let dto: immich_openapi::MetadataSearchDto = serde_json::from_value(serde_json::json!({
            "city": null,
            "tagIds": null,
            "libraryId": null,
            "make": "Canon"
        }))
        .expect("valid dto");
        let flat = FlatSearch::from_dto(&dto).expect("convertible");
        assert_eq!(flat.city, Some(None));
        assert_eq!(flat.tag_ids, Some(None));
        assert_eq!(flat.make, Some(Some("Canon".to_owned())));
        assert_eq!(flat.state, None);
        let options = flat.to_options();
        assert_eq!(options.library_id, None);
        assert_eq!(options.tag_ids, Some(None));
    }
}
