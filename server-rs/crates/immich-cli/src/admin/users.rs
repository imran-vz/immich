use chrono::{DateTime, Utc};
use immich_openapi::JsDate;
use serde_json::Value;

use super::db::UserAdminRow;
use super::inspect::JsValue;

const AVATAR_COLORS: [&str; 10] = [
    "primary", "pink", "red", "yellow", "blue", "green", "purple", "orange", "gray", "amber",
];

pub fn email_to_avatar_color(email: &str) -> &'static str {
    let sum: u64 = email.chars().map(|c| u64::from(u32::from(c))).sum();
    let index = usize::try_from(sum % AVATAR_COLORS.len() as u64).unwrap_or(0);
    AVATAR_COLORS[index]
}

fn date(value: DateTime<Utc>) -> JsValue {
    JsValue::Date(Some(JsDate::from_utc(value)))
}

fn js_date_from(value: Option<&Value>) -> JsValue {
    match value {
        Some(Value::String(text)) => JsValue::Date(JsDate::parse(text)),
        Some(Value::Number(number)) => JsValue::Date(
            number
                .as_f64()
                .filter(|millis| millis.is_finite() && millis.fract() == 0.0)
                .and_then(|millis| DateTime::from_timestamp_millis(millis as i64))
                .map(JsDate::from_utc),
        ),
        Some(Value::Null) => {
            JsValue::Date(DateTime::from_timestamp_millis(0).map(JsDate::from_utc))
        }
        _ => JsValue::Date(None),
    }
}

fn map_license(text: Option<&str>) -> JsValue {
    let Some(value) = text.and_then(|text| serde_json::from_str::<Value>(text).ok()) else {
        return JsValue::Null;
    };
    let truthy = match &value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64().is_some_and(|n| n != 0.0),
        Value::String(text) => !text.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    };
    if !truthy {
        return JsValue::Null;
    }
    let mut entries: Vec<(String, JsValue)> = match &value {
        Value::Object(map) => map
            .iter()
            .map(|(key, value)| (key.clone(), JsValue::from_json(value)))
            .collect(),
        _ => Vec::new(),
    };
    let activated_at = js_date_from(value.get("activatedAt"));
    match entries.iter_mut().find(|(key, _)| key == "activatedAt") {
        Some(entry) => entry.1 = activated_at,
        None => entries.push(("activatedAt".to_owned(), activated_at)),
    }
    JsValue::Object(entries)
}

pub fn map_user_admin(user: &UserAdminRow) -> JsValue {
    let avatar_color = user
        .avatar_color
        .clone()
        .unwrap_or_else(|| email_to_avatar_color(&user.email).to_owned());
    let entries = vec![
        ("id", JsValue::string(user.id.to_string())),
        ("email", JsValue::string(&user.email)),
        ("name", JsValue::string(&user.name)),
        (
            "profileImagePath",
            JsValue::string(&user.profile_image_path),
        ),
        ("avatarColor", JsValue::String(avatar_color)),
        (
            "profileChangedAt",
            JsValue::string(JsDate::from_utc(user.profile_changed_at).to_iso_string()),
        ),
        (
            "clusterGroupId",
            JsValue::string(user.cluster_group_id.to_string()),
        ),
        (
            "storageLabel",
            JsValue::optional_string(user.storage_label.clone()),
        ),
        (
            "shouldChangePassword",
            JsValue::Bool(user.should_change_password),
        ),
        ("isAdmin", JsValue::Bool(user.is_admin)),
        ("createdAt", date(user.created_at)),
        ("deletedAt", user.deleted_at.map_or(JsValue::Null, date)),
        ("updatedAt", date(user.updated_at)),
        (
            "oauthId",
            JsValue::string(user.oauth_id.clone().unwrap_or_default()),
        ),
        (
            "quotaSizeInBytes",
            user.quota_size_in_bytes
                .map_or(JsValue::Null, |value| JsValue::Number(value as f64)),
        ),
        (
            "quotaUsageInBytes",
            JsValue::Number(user.quota_usage_in_bytes as f64),
        ),
        ("status", JsValue::string(&user.status)),
        ("license", map_license(user.license.as_deref())),
    ];
    JsValue::Object(
        entries
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avatar_color_matches_node() {
        assert_eq!(email_to_avatar_color("admin@immich.cloud"), "orange");
        assert_eq!(email_to_avatar_color(""), "primary");
    }

    #[test]
    fn license_keeps_key_order() {
        let license = map_license(Some(
            r#"{"licenseKey": "IMCL", "activatedAt": "2025-01-02T03:04:05.678Z", "activationKey": "abc"}"#,
        ));
        assert_eq!(
            license,
            JsValue::Object(vec![
                ("licenseKey".to_owned(), JsValue::string("IMCL")),
                (
                    "activatedAt".to_owned(),
                    JsValue::Date(JsDate::parse("2025-01-02T03:04:05.678Z"))
                ),
                ("activationKey".to_owned(), JsValue::string("abc")),
            ])
        );
        assert_eq!(map_license(None), JsValue::Null);
        assert_eq!(map_license(Some("null")), JsValue::Null);
    }
}
