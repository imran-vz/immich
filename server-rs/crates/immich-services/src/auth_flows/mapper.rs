use immich_db::repos::user_auth::UserAdminRow;
use immich_openapi::js::JsDate;
use immich_openapi::{
    LoginResponseDto, UserAdminResponseDto, UserAvatarColor, UserLicense, UserStatus,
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
    let sum: u64 = email.chars().map(u64::from).sum();
    let index = usize::try_from(sum % AVATAR_COLORS.len() as u64).unwrap_or_default();
    AVATAR_COLORS[index]
}

fn metadata_value<'a>(user: &'a UserAdminRow, key: &str) -> Option<&'a Value> {
    user.metadata
        .0
        .iter()
        .find(|item| item.get("key").and_then(Value::as_str) == Some(key))
        .and_then(|item| item.get("value"))
}

fn map_license(value: &Value) -> Option<UserLicense> {
    let text = |key: &str| {
        value
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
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

pub fn map_user_admin(user: &UserAdminRow) -> UserAdminResponseDto {
    UserAdminResponseDto {
        avatar_color: user
            .avatar_color
            .as_deref()
            .and_then(|color| color.parse().ok())
            .unwrap_or_else(|| email_to_avatar_color(&user.email)),
        cluster_group_id: user.cluster_group_id,
        created_at: user.created_at.into(),
        deleted_at: user.deleted_at.map(Into::into),
        email: user.email.clone(),
        id: user.id,
        is_admin: user.is_admin,
        license: metadata_value(user, "license").and_then(map_license),
        name: Some(user.name.clone()),
        oauth_id: Some(user.oauth_id.clone().unwrap_or_default()),
        profile_changed_at: user.profile_changed_at.into(),
        profile_image_path: Some(user.profile_image_path.clone()),
        quota_size_in_bytes: user.quota_size_in_bytes,
        quota_usage_in_bytes: Some(user.quota_usage_in_bytes),
        should_change_password: user.should_change_password,
        status: user.status.parse().unwrap_or(UserStatus::Active),
        storage_label: user.storage_label.clone(),
        updated_at: user.updated_at.into(),
    }
}

pub fn map_login_response(user: &UserAdminRow, access_token: String) -> LoginResponseDto {
    let is_onboarded = metadata_value(user, "onboarding")
        .and_then(|value| value.get("isOnboarded"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    LoginResponseDto {
        access_token,
        is_admin: user.is_admin,
        is_onboarded,
        name: Some(user.name.clone()),
        profile_image_path: Some(user.profile_image_path.clone()),
        should_change_password: user.should_change_password,
        user_email: user.email.clone(),
        user_id: user.id,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avatar_colors_match_node() {
        assert_eq!(
            email_to_avatar_color("admin@immich.cloud"),
            UserAvatarColor::Orange
        );
        assert_eq!(email_to_avatar_color(""), UserAvatarColor::Primary);
    }
}
