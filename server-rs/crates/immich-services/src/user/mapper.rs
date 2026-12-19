use immich_db::repos::user::UserAdminRow;
use immich_db::repos::user_metadata::{self, KEY_LICENSE};
use immich_openapi::{
    JsDate, UserAdminResponseDto, UserAvatarColor, UserLicense, UserResponseDto, UserStatus,
};
use serde_json::Value;

const AVATAR_COLORS: [UserAvatarColor; 10] = [
    UserAvatarColor::Primary,
    UserAvatarColor::Pink,
    UserAvatarColor::Red,
    UserAvatarColor::Yellow,
    UserAvatarColor::Blue,
    UserAvatarColor::Green,
    UserAvatarColor::Purple,
    UserAvatarColor::Orange,
    UserAvatarColor::Gray,
    UserAvatarColor::Amber,
];

pub fn email_to_avatar_color(email: &str) -> UserAvatarColor {
    let sum: u64 = email
        .chars()
        .map(|letter| u64::from(u32::from(letter)))
        .sum();
    let index = usize::try_from(sum % AVATAR_COLORS.len() as u64).unwrap_or_default();
    AVATAR_COLORS[index]
}

pub fn avatar_color_from_str(value: &str) -> Option<UserAvatarColor> {
    serde_json::from_value(Value::String(value.to_owned())).ok()
}

pub fn avatar_color_to_string(color: UserAvatarColor) -> String {
    serde_json::to_value(color)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}

fn status_from_str(value: &str) -> UserStatus {
    serde_json::from_value(Value::String(value.to_owned())).unwrap_or(UserStatus::Active)
}

pub fn map_license(value: &Value) -> Option<UserLicense> {
    let text = |key: &str| {
        value
            .get(key)
            .and_then(Value::as_str)
            .map(str::to_owned)
            .unwrap_or_default()
    };
    let activated_at = value
        .get("activatedAt")
        .and_then(Value::as_str)
        .and_then(JsDate::parse)?;
    Some(UserLicense {
        activated_at,
        activation_key: text("activationKey"),
        license_key: text("licenseKey"),
    })
}

pub fn map_user(row: &UserAdminRow) -> UserResponseDto {
    UserResponseDto {
        avatar_color: row
            .avatar_color
            .as_deref()
            .and_then(avatar_color_from_str)
            .unwrap_or_else(|| email_to_avatar_color(&row.email)),
        email: row.email.clone(),
        id: row.id,
        name: Some(row.name.clone()),
        profile_changed_at: JsDate::from_utc(row.profile_changed_at),
        profile_image_path: Some(row.profile_image_path.clone()),
    }
}

pub fn map_user_admin(row: &UserAdminRow) -> UserAdminResponseDto {
    let user = map_user(row);
    let license = user_metadata::find(&row.metadata.0, KEY_LICENSE).and_then(map_license);
    UserAdminResponseDto {
        avatar_color: user.avatar_color,
        cluster_group_id: row.cluster_group_id,
        created_at: JsDate::from_utc(row.created_at),
        deleted_at: row.deleted_at.map(JsDate::from_utc),
        email: user.email,
        id: user.id,
        is_admin: row.is_admin,
        license,
        name: user.name,
        oauth_id: Some(row.oauth_id.clone().unwrap_or_default()),
        profile_changed_at: user.profile_changed_at,
        profile_image_path: user.profile_image_path,
        quota_size_in_bytes: row.quota_size_in_bytes,
        quota_usage_in_bytes: Some(row.quota_usage_in_bytes),
        should_change_password: row.should_change_password,
        status: status_from_str(&row.status),
        storage_label: row.storage_label.clone(),
        updated_at: JsDate::from_utc(row.updated_at),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avatar_color_from_email() {
        assert_eq!(
            email_to_avatar_color("admin@immich.cloud"),
            AVATAR_COLORS[("admin@immich.cloud".bytes().map(u64::from).sum::<u64>() % 10) as usize]
        );
        assert_eq!(email_to_avatar_color(""), UserAvatarColor::Primary);
        assert_eq!(avatar_color_to_string(UserAvatarColor::Orange), "orange");
        assert_eq!(avatar_color_from_str("amber"), Some(UserAvatarColor::Amber));
        assert_eq!(avatar_color_from_str("nope"), None);
    }
}
