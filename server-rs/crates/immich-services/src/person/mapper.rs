use immich_db::repos::person::users::{PersonUserShareRow, ShareUserJson};
use immich_db::repos::person::{
    OtherPersonJson, PersonObject, PersonRow, PersonSharing, PersonUserJson, PersonWithSharingRow,
};
use immich_openapi::{BulkIdErrorReason, JsDate};
use serde::Serialize;
use uuid::Uuid;

use crate::asset::mapper::{DateValue, UserResponseDto};
use crate::user::mapper::{avatar_color_from_str, email_to_avatar_color};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PeopleUserResponseDto {
    #[serde(flatten)]
    pub user: UserResponseDto,
    pub role: String,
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
    #[serde(rename = "updatedAt")]
    pub updated_at: DateValue,
    #[serde(rename = "otherPeople")]
    pub other_people: Vec<OtherPersonJson>,
    #[serde(rename = "sharedBy")]
    pub shared_by: Vec<PeopleUserResponseDto>,
    #[serde(rename = "sharedWith")]
    pub shared_with: Vec<PeopleUserResponseDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PeopleResponseDto {
    pub people: Vec<PersonResponseDto>,
    #[serde(rename = "hasNextPage")]
    pub has_next_page: bool,
    pub total: i64,
    pub hidden: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PersonStatisticsResponseDto {
    pub assets: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BulkIdResponseDto {
    pub id: Uuid,
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<BulkIdErrorReason>,
}

impl BulkIdResponseDto {
    pub fn success(id: Uuid) -> Self {
        Self {
            id,
            success: true,
            error: None,
        }
    }

    pub fn failure(id: Uuid, error: BulkIdErrorReason) -> Self {
        Self {
            id,
            success: false,
            error: Some(error),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PersonUsersResponseItem {
    #[serde(rename = "personId")]
    pub person_id: Uuid,
    #[serde(rename = "sharedById")]
    pub shared_by_id: Uuid,
    #[serde(rename = "sharedWithId")]
    pub shared_with_id: Uuid,
    pub role: String,
    #[serde(rename = "sharedBy")]
    pub shared_by: UserResponseDto,
    #[serde(rename = "sharedWith")]
    pub shared_with: UserResponseDto,
}

pub fn format_date(date: chrono::NaiveDate) -> String {
    date.format("%Y-%m-%d").to_string()
}

fn map_user_fields(
    id: Uuid,
    name: &str,
    email: &str,
    avatar_color: Option<&str>,
    profile_image_path: &str,
    profile_changed_at: DateValue,
) -> UserResponseDto {
    UserResponseDto {
        id,
        email: email.to_owned(),
        name: name.to_owned(),
        profile_image_path: profile_image_path.to_owned(),
        avatar_color: avatar_color
            .and_then(avatar_color_from_str)
            .unwrap_or_else(|| email_to_avatar_color(email)),
        profile_changed_at,
    }
}

pub fn map_share_user(user: &ShareUserJson) -> UserResponseDto {
    map_user_fields(
        user.id,
        &user.name,
        &user.email,
        user.avatar_color.as_deref(),
        &user.profile_image_path,
        DateValue::Raw(user.profile_changed_at.clone()),
    )
}

pub fn map_people_user(user: &PersonUserJson) -> PeopleUserResponseDto {
    PeopleUserResponseDto {
        user: map_user_fields(
            user.id,
            &user.name,
            &user.email,
            user.avatar_color.as_deref(),
            &user.profile_image_path,
            DateValue::Raw(user.profile_changed_at.clone()),
        ),
        role: user.role.clone(),
    }
}

fn map_sharing(
    other_people: &[OtherPersonJson],
    shared_by: &[PersonUserJson],
    shared_with: &[PersonUserJson],
) -> (
    Vec<OtherPersonJson>,
    Vec<PeopleUserResponseDto>,
    Vec<PeopleUserResponseDto>,
) {
    (
        other_people.to_vec(),
        shared_by.iter().map(map_people_user).collect(),
        shared_with.iter().map(map_people_user).collect(),
    )
}

pub fn map_person_row(person: &PersonRow, sharing: Option<&PersonSharing>) -> PersonResponseDto {
    let (other_people, shared_by, shared_with) = match sharing {
        Some(sharing) => map_sharing(
            &sharing.other_people.0,
            &sharing.shared_by.0,
            &sharing.shared_with.0,
        ),
        None => (Vec::new(), Vec::new(), Vec::new()),
    };
    PersonResponseDto {
        id: person.person_group_id,
        name: person.name.clone(),
        birth_date: person.birth_date.map(format_date),
        thumbnail_path: person.thumbnail_path.clone(),
        is_hidden: person.is_hidden,
        is_favorite: person.is_favorite,
        color: person.color.clone(),
        updated_at: DateValue::Date(JsDate::from_utc(person.updated_at)),
        other_people,
        shared_by,
        shared_with,
    }
}

pub fn map_person(person: &PersonWithSharingRow) -> PersonResponseDto {
    map_person_row(&person.person, Some(&person.sharing))
}

pub fn map_person_object(person: &PersonObject) -> PersonResponseDto {
    let (other_people, shared_by, shared_with) =
        map_sharing(&person.other_people, &person.shared_by, &person.shared_with);
    PersonResponseDto {
        id: person.person_group_id,
        name: person.name.clone(),
        birth_date: person.birth_date.clone(),
        thumbnail_path: person.thumbnail_path.clone(),
        is_hidden: person.is_hidden,
        is_favorite: person.is_favorite,
        color: person.color.clone(),
        updated_at: DateValue::Raw(person.updated_at.clone()),
        other_people,
        shared_by,
        shared_with,
    }
}

pub fn map_person_users(shares: &[PersonUserShareRow]) -> Vec<PersonUsersResponseItem> {
    shares
        .iter()
        .map(|share| PersonUsersResponseItem {
            person_id: share.person_id,
            shared_by_id: share.shared_by_id,
            shared_with_id: share.shared_with_id,
            role: share.role.clone(),
            shared_by: map_share_user(&share.shared_by.0),
            shared_with: map_share_user(&share.shared_with.0),
        })
        .collect()
}
