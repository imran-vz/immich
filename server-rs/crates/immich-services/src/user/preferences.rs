use immich_core::ApiError;
use immich_db::repos::user_metadata::{self, KEY_PREFERENCES, UserMetadataItem};
use immich_openapi::{UserPreferencesResponseDto, UserPreferencesUpdateDto};
use serde_json::{Map, Value, json};

const GIB: i64 = 1024 * 1024 * 1024;

pub fn default_preferences() -> Value {
    json!({
        "albums": { "defaultAssetOrder": "desc" },
        "folders": { "enabled": false, "sidebarWeb": false },
        "memories": { "enabled": true, "duration": 5, "sidebarWeb": false },
        "people": {
            "enabled": true,
            "sidebarWeb": false,
            "minimumFaces": 3,
            "updateStrategy": "everyone"
        },
        "sharedLinks": { "enabled": true, "sidebarWeb": false },
        "ratings": { "enabled": false },
        "tags": { "enabled": false, "sidebarWeb": false },
        "emailNotifications": { "enabled": true, "albumInvite": true, "albumUpdate": true },
        "appriseNotifications": {
            "enabled": false,
            "albumInvite": true,
            "albumUpdate": true,
            "urls": [],
            "useServerConfig": false,
            "tag": ""
        },
        "download": { "archiveSize": GIB * 4, "includeEmbeddedVideos": false },
        "purchase": { "showSupportBadge": true, "hideBuyButtonUntil": "2022-02-12T00:00:00.000Z" },
        "cast": { "gCastEnabled": false },
        "recentlyAdded": { "sidebarWeb": false }
    })
}

fn collect_keys(value: &Value, path: &mut Vec<String>, out: &mut Vec<Vec<String>>) {
    let Value::Object(map) = value else {
        return;
    };
    for (key, child) in map {
        path.push(key.clone());
        if child.is_object() {
            collect_keys(child, path, out);
        } else {
            out.push(path.clone());
        }
        path.pop();
    }
}

pub fn keys_deep(value: &Value) -> Vec<Vec<String>> {
    let mut out = Vec::new();
    collect_keys(value, &mut Vec::new(), &mut out);
    out
}

pub fn get_path<'a>(value: &'a Value, path: &[String]) -> Option<&'a Value> {
    path.iter().try_fold(value, |current, key| current.get(key))
}

pub fn set_path(target: &mut Value, path: &[String], value: Value) {
    let Some((last, parents)) = path.split_last() else {
        return;
    };
    let mut current = target;
    for key in parents {
        if !current.is_object() {
            *current = Value::Object(Map::new());
        }
        let Value::Object(map) = current else {
            return;
        };
        let entry = map
            .entry(key.clone())
            .or_insert_with(|| Value::Object(Map::new()));
        if !entry.is_object() && !entry.is_array() {
            *entry = Value::Object(Map::new());
        }
        current = entry;
    }
    if !current.is_object() {
        *current = Value::Object(Map::new());
    }
    if let Value::Object(map) = current {
        map.insert(last.clone(), value);
    }
}

fn js_equal(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(x, y)| js_equal(x, y))
        }
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len()
                && a.iter()
                    .all(|(key, x)| b.get(key).is_some_and(|y| js_equal(x, y)))
        }
        _ => left == right,
    }
}

fn apply_deep(target: &mut Value, source: &Value) {
    for path in keys_deep(source) {
        if let Some(value) = get_path(source, &path) {
            set_path(target, &path, value.clone());
        }
    }
}

pub fn get_preferences(metadata: &[UserMetadataItem]) -> Value {
    let mut preferences = default_preferences();
    if let Some(partial) = user_metadata::find(metadata, KEY_PREFERENCES) {
        apply_deep(&mut preferences, partial);
    }
    preferences
}

pub fn get_preferences_partial(preferences: &Value) -> Value {
    let defaults = default_preferences();
    let mut partial = Value::Object(Map::new());
    for path in keys_deep(&defaults) {
        let Some(new_value) = get_path(preferences, &path) else {
            continue;
        };
        let is_empty = new_value.is_null() || new_value.as_str() == Some("");
        let equal = get_path(&defaults, &path).is_some_and(|default| js_equal(new_value, default));
        if is_empty || equal {
            continue;
        }
        set_path(&mut partial, &path, new_value.clone());
    }
    partial
}

pub fn merge_preferences(
    mut preferences: Value,
    dto: &UserPreferencesUpdateDto,
) -> Result<Value, ApiError> {
    let update = serde_json::to_value(dto).map_err(ApiError::internal)?;
    apply_deep(&mut preferences, &update);
    Ok(preferences)
}

pub fn map_preferences(preferences: &Value) -> Result<UserPreferencesResponseDto, ApiError> {
    serde_json::from_value(preferences.clone()).map_err(ApiError::internal)
}

pub fn map_admin_preferences(preferences: &Value) -> Result<UserPreferencesResponseDto, ApiError> {
    let mut dto = map_preferences(preferences)?;
    dto.apprise_notifications.urls = Vec::new();
    Ok(dto)
}

pub fn apprise_urls(preferences: &Value) -> Value {
    preferences
        .pointer("/appriseNotifications/urls")
        .cloned()
        .unwrap_or_else(|| Value::Array(Vec::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn metadata(value: Value) -> Vec<UserMetadataItem> {
        vec![UserMetadataItem {
            key: KEY_PREFERENCES.to_owned(),
            value,
        }]
    }

    #[test]
    fn defaults_map() {
        let preferences = get_preferences(&[]);
        let dto = map_preferences(&preferences).ok();
        assert!(dto.is_some());
        assert_eq!(
            preferences["download"]["archiveSize"],
            json!(4_294_967_296_i64)
        );
        assert_eq!(get_preferences_partial(&preferences), json!({}));
    }

    #[test]
    fn stored_partial_overrides() {
        let preferences = get_preferences(&metadata(
            json!({ "memories": { "enabled": false }, "appriseNotifications": { "urls": ["a"] } }),
        ));
        assert_eq!(preferences["memories"]["enabled"], json!(false));
        assert_eq!(preferences["memories"]["duration"], json!(5));
        assert_eq!(preferences["appriseNotifications"]["urls"], json!(["a"]));
        assert_eq!(
            get_preferences_partial(&preferences),
            json!({ "memories": { "enabled": false }, "appriseNotifications": { "urls": ["a"] } })
        );
    }

    #[test]
    fn partial_skips_empty_and_defaults() {
        let mut preferences = get_preferences(&[]);
        set_path(
            &mut preferences,
            &["purchase".to_owned(), "hideBuyButtonUntil".to_owned()],
            json!(""),
        );
        set_path(
            &mut preferences,
            &["download".to_owned(), "archiveSize".to_owned()],
            json!(4_294_967_296.0_f64),
        );
        set_path(
            &mut preferences,
            &["people".to_owned(), "minimumFaces".to_owned()],
            json!(5),
        );
        assert_eq!(
            get_preferences_partial(&preferences),
            json!({ "people": { "minimumFaces": 5 } })
        );
    }

    #[test]
    fn merge_dto() {
        let dto: UserPreferencesUpdateDto = serde_json::from_value(
            json!({ "download": { "archiveSize": 1234567 }, "memories": {} }),
        )
        .unwrap_or_default();
        let merged = merge_preferences(get_preferences(&[]), &dto).unwrap_or_default();
        assert_eq!(merged["download"]["archiveSize"], json!(1234567));
        assert_eq!(merged["download"]["includeEmbeddedVideos"], json!(false));
        assert_eq!(merged["memories"]["enabled"], json!(true));
    }
}
