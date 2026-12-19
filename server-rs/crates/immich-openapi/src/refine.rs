use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::generated::types::{
    ActivityCreateDto, AdminConfigOAuthDto, AdminConfigUploadDto, AssetBulkUpdateDto,
    AssetEditAction, AssetEditActionItemDto, CreateAlbumDto, DateFilter, DateFilterNullable,
    EnumFilterAssetType, EnumFilterAssetVisibility, IdFilter, IdFilterNullable, IdsFilter,
    LoginCredentialDto, MaintenanceAction, MemoryCreateDto, MemoryType, MemoryUpdateDto,
    MetadataSearchDto, NumberFilter, NumberFilterNullable, PeopleUpdateItem, PeopleUsersUpsertDto,
    PersonCreateDto, PersonUpdateDto, RandomSearchDto, ReactionType, SearchFilterBranch,
    SessionCreateDto, SetMaintenanceModeDto, SharedLinkCreateDto, SharedLinkEditDto,
    SharedLinkType, SignUpDto, SmartSearchDto, StatisticsSearchDto, StringFilter,
    StringFilterNullable, StringPatternFilter, TagCreateDto, TagUpdateDto, UpdateAlbumDto,
    UpdateAssetDto, UserAdminCreateDto, UserAdminUpdateDto, UserUpdateMeDto,
};
use crate::issue::ValidationIssue;
use crate::js;
use crate::zod::{custom_issue, url_like};

pub type Hook<T> = fn(&mut T, &[String], &mut Vec<ValidationIssue>);

pub fn apply<T: DeserializeOwned + Serialize>(
    value: &mut Value,
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
    hook: Hook<T>,
) {
    let Ok(mut typed) = serde_json::from_value::<T>(value.clone()) else {
        return;
    };
    hook(&mut typed, path, issues);
    if let Ok(updated) = serde_json::to_value(&typed) {
        *value = updated;
    }
}

fn at(path: &[String], tail: &[&str]) -> Vec<String> {
    let mut out = path.to_vec();
    out.extend(tail.iter().map(|segment| (*segment).to_owned()));
    out
}

fn push(
    issues: &mut Vec<ValidationIssue>,
    path: &[String],
    tail: &[&str],
    message: impl Into<String>,
) {
    issues.push(custom_issue(&at(path, tail), message));
}

fn defined_keys<T: Serialize>(value: &T) -> Vec<String> {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::Object(map)) => map.keys().cloned().collect(),
        _ => Vec::new(),
    }
}

fn non_empty_partial<T: Serialize>(
    value: &T,
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
    keys: &str,
) {
    if defined_keys(value).is_empty() {
        push(
            issues,
            path,
            &[],
            format!("At least one of the following fields is required: {keys}"),
        );
    }
}

fn null_as_empty(field: &mut Option<Option<String>>) {
    if let Some(inner @ None) = field {
        *inner = Some(String::new());
    }
}

fn empty_to_null(field: &mut Option<Option<String>>) {
    if let Some(inner) = field
        && inner.as_deref() == Some("")
    {
        *inner = None;
    }
}

fn hex_color(field: &mut Option<Option<String>>) {
    if let Some(Some(color)) = field
        && !color.starts_with('#')
    {
        color.insert(0, '#');
    }
}

fn trim_nullable(field: &mut Option<Option<String>>) {
    if let Some(Some(text)) = field {
        *text = js::trim(text).to_owned();
    }
}

fn lowercase(text: &mut String) {
    *text = text.to_lowercase();
}

pub fn sanitize_filename(input: &str) -> String {
    let mut out: String = input
        .chars()
        .filter(|c| !matches!(c, '/' | '?' | '<' | '>' | '\\' | ':' | '*' | '|' | '"'))
        .filter(|c| !matches!(*c as u32, 0x00..=0x1f | 0x80..=0x9f))
        .collect();
    if !out.is_empty() && out.chars().all(|c| c == '.') {
        out.clear();
    }
    let lower = out.to_lowercase();
    let stem = lower.split('.').next().unwrap_or_default();
    let reserved = matches!(stem, "con" | "prn" | "aux" | "nul")
        || (stem.len() == 4
            && (stem.starts_with("com") || stem.starts_with("lpt"))
            && stem.as_bytes()[3].is_ascii_digit());
    if reserved {
        out.clear();
    }
    let trimmed_len = out.trim_end_matches(['.', ' ']).len();
    out.truncate(trimmed_len);
    if out.len() > 255 {
        let mut end = 255;
        while !out.is_char_boundary(end) {
            end -= 1;
        }
        out.truncate(end);
    }
    out
}

fn sanitize_storage_label(field: &mut Option<Option<String>>) {
    if let Some(Some(label)) = field {
        *label = sanitize_filename(label);
    }
}

fn person_common(name: &mut Option<Option<String>>, color: &mut Option<Option<String>>) {
    null_as_empty(name);
    hex_color(color);
}

fn latitude_longitude_together(
    latitude: Option<f64>,
    longitude: Option<f64>,
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
) {
    if latitude.is_some() != longitude.is_some() {
        push(
            issues,
            path,
            &[],
            "Latitude and longitude must be provided together",
        );
    }
}

fn deprecated_with_new_shape<T: Serialize>(
    value: &T,
    deprecated: &[&str],
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
) {
    let keys = defined_keys(value);
    let new_shape: Vec<&str> = ["filter", "orderBy", "cursor"]
        .into_iter()
        .filter(|field| keys.iter().any(|key| key == field))
        .collect();
    if new_shape.is_empty() {
        return;
    }
    let combined = new_shape.join("/");
    for field in deprecated {
        if keys.iter().any(|key| key == field) {
            push(
                issues,
                path,
                &[field],
                format!("Deprecated field {field} cannot be combined with {combined}"),
            );
        }
    }
}

pub fn user_admin_create_dto(
    value: &mut UserAdminCreateDto,
    _path: &[String],
    _issues: &mut Vec<ValidationIssue>,
) {
    lowercase(&mut value.email);
    sanitize_storage_label(&mut value.storage_label);
}

pub fn user_admin_update_dto(
    value: &mut UserAdminUpdateDto,
    _path: &[String],
    _issues: &mut Vec<ValidationIssue>,
) {
    if let Some(email) = value.email.as_mut() {
        lowercase(email);
    }
    null_as_empty(&mut value.name);
    sanitize_storage_label(&mut value.storage_label);
}

pub fn user_update_me_dto(
    value: &mut UserUpdateMeDto,
    _path: &[String],
    _issues: &mut Vec<ValidationIssue>,
) {
    if let Some(email) = value.email.as_mut() {
        lowercase(email);
    }
    null_as_empty(&mut value.name);
}

pub fn sign_up_dto(value: &mut SignUpDto, _path: &[String], _issues: &mut Vec<ValidationIssue>) {
    lowercase(&mut value.email);
}

pub fn login_credential_dto(
    value: &mut LoginCredentialDto,
    _path: &[String],
    _issues: &mut Vec<ValidationIssue>,
) {
    lowercase(&mut value.email);
}

pub fn person_create_dto(
    value: &mut PersonCreateDto,
    _path: &[String],
    _issues: &mut Vec<ValidationIssue>,
) {
    person_common(&mut value.name, &mut value.color);
}

pub fn person_update_dto(
    value: &mut PersonUpdateDto,
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
) {
    person_common(&mut value.name, &mut value.color);
    if defined_keys(value).iter().all(|key| key == "userId") {
        push(
            issues,
            path,
            &[],
            "At least one of the following fields is required: name, birthDate, isHidden, isFavorite, color, featureFaceAssetId",
        );
    }
}

pub fn people_update_item(
    value: &mut PeopleUpdateItem,
    _path: &[String],
    _issues: &mut Vec<ValidationIssue>,
) {
    person_common(&mut value.name, &mut value.color);
}

pub fn people_users_upsert_dto(
    value: &mut PeopleUsersUpsertDto,
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
) {
    if value.person_ids.is_none() && value.r#type.is_none() {
        push(
            issues,
            path,
            &["personIds"],
            "Either personIds or type must be provided",
        );
    }
}

pub fn tag_create_dto(
    value: &mut TagCreateDto,
    _path: &[String],
    _issues: &mut Vec<ValidationIssue>,
) {
    hex_color(&mut value.color);
}

pub fn tag_update_dto(
    value: &mut TagUpdateDto,
    _path: &[String],
    _issues: &mut Vec<ValidationIssue>,
) {
    hex_color(&mut value.color);
}

pub fn update_asset_dto(
    value: &mut UpdateAssetDto,
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
) {
    null_as_empty(&mut value.description);
    latitude_longitude_together(value.latitude, value.longitude, path, issues);
}

pub fn asset_bulk_update_dto(
    value: &mut AssetBulkUpdateDto,
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
) {
    null_as_empty(&mut value.description);
    latitude_longitude_together(value.latitude, value.longitude, path, issues);
    if issues.is_empty() && value.date_time_relative.is_some() && value.date_time_original.is_some()
    {
        push(
            issues,
            path,
            &[],
            "dateTimeRelative cannot exist alongside dateTimeOriginal",
        );
    }
}

pub fn session_create_dto(
    value: &mut SessionCreateDto,
    _path: &[String],
    _issues: &mut Vec<ValidationIssue>,
) {
    null_as_empty(&mut value.device_type);
    null_as_empty(&mut value.device_os);
}

pub fn create_album_dto(
    value: &mut CreateAlbumDto,
    _path: &[String],
    _issues: &mut Vec<ValidationIssue>,
) {
    empty_to_null(&mut value.description);
}

pub fn update_album_dto(
    value: &mut UpdateAlbumDto,
    _path: &[String],
    _issues: &mut Vec<ValidationIssue>,
) {
    empty_to_null(&mut value.description);
}

pub fn shared_link_create_dto(
    value: &mut SharedLinkCreateDto,
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
) {
    trim_nullable(&mut value.slug);
    let has_assets = value.asset_ids.as_ref().is_some_and(|ids| !ids.is_empty());
    match value.r#type {
        SharedLinkType::Album => {
            if value.album_id.is_none() {
                push(issues, path, &[], "albumId is required for type ALBUM");
            }
            if has_assets {
                push(
                    issues,
                    path,
                    &[],
                    "assetIds can only be used with type INDIVIDUAL",
                );
            }
        }
        SharedLinkType::Individual => {
            if !has_assets {
                push(
                    issues,
                    path,
                    &[],
                    "assetIds are required for type INDIVIDUAL",
                );
            }
            if value.album_id.is_some() {
                push(
                    issues,
                    path,
                    &[],
                    "albumId can only be used with type ALBUM",
                );
            }
        }
    }
}

pub fn shared_link_edit_dto(
    value: &mut SharedLinkEditDto,
    _path: &[String],
    _issues: &mut Vec<ValidationIssue>,
) {
    trim_nullable(&mut value.slug);
}

pub fn activity_create_dto(
    value: &mut ActivityCreateDto,
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
) {
    if let Some(comment) = value.comment.as_mut() {
        *comment = js::trim(comment).to_owned();
    }
    let is_comment = value.r#type == ReactionType::Comment;
    if is_comment && value.comment.as_deref().is_none_or(str::is_empty) {
        push(
            issues,
            path,
            &["comment"],
            "Comment is required when type is COMMENT",
        );
    }
    if !is_comment && value.comment.is_some() {
        push(
            issues,
            path,
            &["comment"],
            "Comment must not be provided when type is not COMMENT",
        );
    }
}

pub fn memory_create_dto(
    value: &mut MemoryCreateDto,
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
) {
    if value.r#type == MemoryType::Birthday {
        if value.data.person_id.is_none() {
            push(
                issues,
                path,
                &["data", "personId"],
                "Required for birthday memories",
            );
        }
        if value.data.person_name.is_none() {
            push(
                issues,
                path,
                &["data", "personName"],
                "Required for birthday memories",
            );
        }
    }
}

pub fn memory_update_dto(
    value: &mut MemoryUpdateDto,
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
) {
    non_empty_partial(value, path, issues, "isSaved, seenAt, memoryAt");
}

pub fn set_maintenance_mode_dto(
    value: &mut SetMaintenanceModeDto,
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
) {
    let missing = value
        .restore_backup_filename
        .as_deref()
        .is_none_or(str::is_empty);
    if value.action == MaintenanceAction::RestoreDatabase && missing {
        push(
            issues,
            path,
            &["restoreBackupFilename"],
            "Backup filename is required when action is restore_database",
        );
    }
}

fn expected_keys(action: AssetEditAction) -> &'static str {
    match action {
        AssetEditAction::Crop => "x, y, width, height",
        AssetEditAction::Rotate => "angle",
        AssetEditAction::Mirror => "axis",
    }
}

pub fn asset_edit_action_item_dto(
    value: &mut AssetEditActionItemDto,
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
) {
    let schema = match value.action {
        AssetEditAction::Crop => &crate::generated::bodies::CROP_PARAMETERS,
        AssetEditAction::Rotate => &crate::generated::bodies::ROTATE_PARAMETERS,
        AssetEditAction::Mirror => &crate::generated::bodies::MIRROR_PARAMETERS,
    };
    let matches = serde_json::to_value(&value.parameters)
        .is_ok_and(|parameters| crate::zod::validate(*schema, &parameters).is_ok());
    if !matches {
        push(
            issues,
            path,
            &["parameters"],
            format!(
                "Invalid parameters for action '{}', expecting keys: {}",
                value.action,
                expected_keys(value.action)
            ),
        );
    }
}

pub fn id_filter(value: &mut IdFilter, path: &[String], issues: &mut Vec<ValidationIssue>) {
    non_empty_partial(value, path, issues, "eq, ne");
}

pub fn id_filter_nullable(
    value: &mut IdFilterNullable,
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
) {
    non_empty_partial(value, path, issues, "eq, ne");
}

pub fn ids_filter(value: &mut IdsFilter, path: &[String], issues: &mut Vec<ValidationIssue>) {
    non_empty_partial(value, path, issues, "any, all, none");
}

pub fn string_filter(value: &mut StringFilter, path: &[String], issues: &mut Vec<ValidationIssue>) {
    non_empty_partial(value, path, issues, "eq, ne, in, notIn");
}

pub fn string_filter_nullable(
    value: &mut StringFilterNullable,
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
) {
    non_empty_partial(value, path, issues, "eq, ne, in, notIn");
}

pub fn string_pattern_filter(
    value: &mut StringPatternFilter,
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
) {
    non_empty_partial(
        value,
        path,
        issues,
        "eq, ne, in, notIn, like, notLike, startsWith, endsWith",
    );
}

pub fn number_filter(value: &mut NumberFilter, path: &[String], issues: &mut Vec<ValidationIssue>) {
    non_empty_partial(value, path, issues, "eq, ne, lt, lte, gt, gte, in, notIn");
}

pub fn number_filter_nullable(
    value: &mut NumberFilterNullable,
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
) {
    non_empty_partial(value, path, issues, "eq, ne, lt, lte, gt, gte, in, notIn");
}

pub fn date_filter(value: &mut DateFilter, path: &[String], issues: &mut Vec<ValidationIssue>) {
    non_empty_partial(value, path, issues, "eq, ne, gt, gte, lt, lte");
}

pub fn date_filter_nullable(
    value: &mut DateFilterNullable,
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
) {
    non_empty_partial(value, path, issues, "eq, ne, gt, gte, lt, lte");
}

pub fn enum_filter_asset_type(
    value: &mut EnumFilterAssetType,
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
) {
    non_empty_partial(value, path, issues, "eq, ne, in, notIn");
}

pub fn enum_filter_asset_visibility(
    value: &mut EnumFilterAssetVisibility,
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
) {
    non_empty_partial(value, path, issues, "eq, ne, in, notIn");
}

pub fn search_filter_branch(
    value: &mut SearchFilterBranch,
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
) {
    if defined_keys(value).is_empty() {
        push(
            issues,
            path,
            &[],
            "At least one filter condition is required",
        );
    }
}

pub fn random_search_dto(
    value: &mut RandomSearchDto,
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
) {
    deprecated_with_new_shape(value, RandomSearchDto::DEPRECATED_FIELDS, path, issues);
}

pub fn metadata_search_dto(
    value: &mut MetadataSearchDto,
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
) {
    for field in [&mut value.description, &mut value.original_file_name] {
        if let Some(text) = field.as_mut() {
            *text = js::trim(text).to_owned();
        }
    }
    deprecated_with_new_shape(value, MetadataSearchDto::DEPRECATED_FIELDS, path, issues);
}

pub fn statistics_search_dto(
    value: &mut StatisticsSearchDto,
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
) {
    deprecated_with_new_shape(value, StatisticsSearchDto::DEPRECATED_FIELDS, path, issues);
}

pub fn smart_search_dto(
    value: &mut SmartSearchDto,
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
) {
    deprecated_with_new_shape(value, SmartSearchDto::DEPRECATED_FIELDS, path, issues);
}

pub fn admin_config_o_auth_dto(
    value: &mut AdminConfigOAuthDto,
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
) {
    if issues.is_empty()
        && value.mobile_override_enabled
        && !value.mobile_redirect_uri.is_empty()
        && !url_like(&value.mobile_redirect_uri)
    {
        push(
            issues,
            path,
            &[],
            "Mobile redirect URI must be an empty string or a valid URL",
        );
    }
}

pub fn admin_config_upload_dto(
    value: &mut AdminConfigUploadDto,
    path: &[String],
    issues: &mut Vec<ValidationIssue>,
) {
    let max_size = value.max_size.unwrap_or(i64::MAX);
    let max_append = value.max_append_size.unwrap_or(i64::MAX);
    let min_append = value.min_append_size.unwrap_or(0);
    if !(value.min_size <= max_size && min_append <= max_append.min(max_size)) {
        push(
            issues,
            path,
            &[],
            "Minimum upload sizes must not exceed the maximum sizes",
        );
    }
}

pub mod fields {
    use std::collections::HashSet;

    use chrono::{NaiveDate, Utc};
    use serde_json::Value;

    use crate::issue::ValidationIssue;
    use crate::js;
    use crate::zod::{custom_issue, url_like};

    fn fail(issues: &mut Vec<ValidationIssue>, path: &[String], message: &str) {
        issues.push(custom_issue(path, message));
    }

    fn strings(value: Option<&Value>) -> Vec<&str> {
        value
            .and_then(Value::as_array)
            .map(|items| items.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default()
    }

    fn has_duplicates<T: Eq + std::hash::Hash>(items: impl IntoIterator<Item = T>) -> bool {
        let mut seen = HashSet::new();
        !items.into_iter().all(|item| seen.insert(item))
    }

    pub fn rating(value: Option<&Value>, path: &[String], issues: &mut Vec<ValidationIssue>) {
        if value.and_then(Value::as_f64) == Some(0.0) {
            fail(
                issues,
                path,
                "Rating must be -1 (rejected), 1–5 (starred), or null (unrated); 0 is not valid",
            );
        }
    }

    pub fn apprise_tag(value: Option<&Value>, path: &[String], issues: &mut Vec<ValidationIssue>) {
        if value
            .and_then(Value::as_str)
            .is_some_and(|tag| tag.to_lowercase() == "all")
        {
            fail(issues, path, "Tag cannot be \"all\"");
        }
    }

    pub fn library_paths(
        value: Option<&Value>,
        path: &[String],
        issues: &mut Vec<ValidationIssue>,
    ) {
        if value.is_none() {
            return;
        }
        let items = strings(value);
        if items.iter().any(|item| js::trim(item).is_empty()) {
            fail(issues, path, "Array items must not be empty");
        }
        if has_duplicates(items) {
            fail(issues, path, "Array must have unique items");
        }
    }

    pub fn unique_items(value: Option<&Value>, path: &[String], issues: &mut Vec<ValidationIssue>) {
        if value.is_some() && has_duplicates(strings(value)) {
            fail(issues, path, "Items must be unique");
        }
    }

    pub fn birth_date(value: Option<&Value>, path: &[String], issues: &mut Vec<ValidationIssue>) {
        let Some(text) = value
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
        else {
            return;
        };
        let today = Utc::now().date_naive();
        if NaiveDate::parse_from_str(text, "%Y-%m-%d").is_ok_and(|date| date > today) {
            fail(issues, path, "Birth date cannot be in the future");
        }
    }

    pub fn rotate_angle(value: Option<&Value>, path: &[String], issues: &mut Vec<ValidationIssue>) {
        let valid = value
            .and_then(Value::as_f64)
            .is_some_and(|angle| [0.0, 90.0, 180.0, 270.0].contains(&angle));
        if !valid {
            fail(
                issues,
                path,
                "Angle must be one of the following values: 0, 90, 180, 270",
            );
        }
    }

    pub fn unique_edit_actions(
        value: Option<&Value>,
        path: &[String],
        issues: &mut Vec<ValidationIssue>,
    ) {
        let Some(edits) = value.and_then(Value::as_array) else {
            return;
        };
        let keys = edits.iter().map(|edit| {
            let action = edit
                .get("action")
                .and_then(Value::as_str)
                .unwrap_or_default();
            if action == "mirror" {
                let parameters = edit.get("parameters").cloned().unwrap_or(Value::Null);
                format!(
                    "mirror-{}",
                    serde_json::to_string(&parameters).unwrap_or_default()
                )
            } else {
                action.to_owned()
            }
        });
        if has_duplicates(keys) {
            fail(issues, path, "Duplicate edit actions are not allowed");
        }
    }

    fn empty_or_url(
        value: Option<&Value>,
        path: &[String],
        issues: &mut Vec<ValidationIssue>,
        message: &str,
    ) {
        if let Some(text) = value.and_then(Value::as_str)
            && !text.is_empty()
            && !url_like(text)
        {
            fail(issues, path, message);
        }
    }

    pub fn apprise_url(value: Option<&Value>, path: &[String], issues: &mut Vec<ValidationIssue>) {
        empty_or_url(
            value,
            path,
            issues,
            "Apprise URL must be an empty string or a valid URL",
        );
    }

    pub fn issuer_url(value: Option<&Value>, path: &[String], issues: &mut Vec<ValidationIssue>) {
        empty_or_url(
            value,
            path,
            issues,
            "Issuer URL must be an empty string or a valid URL",
        );
    }

    pub fn account_management_url(
        value: Option<&Value>,
        path: &[String],
        issues: &mut Vec<ValidationIssue>,
    ) {
        empty_or_url(
            value,
            path,
            issues,
            "Account management URL must be an empty string or a valid URL",
        );
    }

    pub fn end_session_endpoint(
        value: Option<&Value>,
        path: &[String],
        issues: &mut Vec<ValidationIssue>,
    ) {
        empty_or_url(
            value,
            path,
            issues,
            "endSessionEndpoint must be an empty string or a valid URL",
        );
    }
}

pub mod params {
    use chrono::NaiveDate;

    use super::push;
    use crate::generated::params::{
        GetMyCalendarHeatmapParams, GetTimeBucketParams, GetTimeBucketsParams,
        GetUserCalendarHeatmapAdminParams, ReverseGeocodeParams,
    };
    use crate::issue::ValidationIssue;
    use crate::js;
    use crate::zod::{too_big, too_small};

    fn range(value: f64, limit: f64, field: &str, issues: &mut Vec<ValidationIssue>) {
        let path = vec![field.to_owned()];
        if value < -limit {
            issues.push(too_small(&path, "number", -limit, true, false));
        } else if value > limit {
            issues.push(too_big(&path, "number", limit, true, false));
        }
    }

    fn bbox(value: Option<&str>, issues: &mut Vec<ValidationIssue>) {
        let Some(value) = value else {
            return;
        };
        let parts: Vec<&str> = value.split(',').collect();
        if parts.len() != 4 {
            push(
                issues,
                &[],
                &["bbox"],
                "bbox must have 4 comma-separated numbers: west,south,east,north",
            );
            return;
        }
        let numbers: Vec<f64> = parts
            .iter()
            .map(|part| js::string_to_number(part))
            .collect();
        if numbers.iter().any(|number| number.is_nan()) {
            push(issues, &[], &["bbox"], "bbox parts must be valid numbers");
            return;
        }
        let names = ["west", "south", "east", "north"];
        let limits = [180.0, 90.0, 180.0, 90.0];
        let before = issues.len();
        for ((name, limit), number) in names.iter().zip(limits).zip(&numbers) {
            let path = vec!["bbox".to_owned(), (*name).to_owned()];
            if *number < -limit {
                issues.push(too_small(&path, "number", -limit, true, false));
            } else if *number > limit {
                issues.push(too_big(&path, "number", limit, true, false));
            }
        }
        if issues.len() == before && numbers[3] < numbers[1] {
            push(
                issues,
                &[],
                &["bbox", "north"],
                "North latitude must be greater than or equal to south latitude",
            );
        }
    }

    fn date_order(from: Option<&str>, to: Option<&str>, issues: &mut Vec<ValidationIssue>) {
        let parse = |value: Option<&str>| {
            value.and_then(|text| NaiveDate::parse_from_str(text, "%Y-%m-%d").ok())
        };
        if let (Some(from), Some(to)) = (parse(from), parse(to))
            && from > to
        {
            push(issues, &[], &["from"], "from must be before to");
        }
    }

    pub fn reverse_geocode(value: &mut ReverseGeocodeParams, issues: &mut Vec<ValidationIssue>) {
        range(value.lat, 90.0, "lat", issues);
        range(value.lon, 180.0, "lon", issues);
    }

    pub fn get_time_buckets(value: &mut GetTimeBucketsParams, issues: &mut Vec<ValidationIssue>) {
        bbox(value.bbox.as_deref(), issues);
    }

    pub fn get_time_bucket(value: &mut GetTimeBucketParams, issues: &mut Vec<ValidationIssue>) {
        bbox(value.bbox.as_deref(), issues);
    }

    pub fn get_my_calendar_heatmap(
        value: &mut GetMyCalendarHeatmapParams,
        issues: &mut Vec<ValidationIssue>,
    ) {
        date_order(value.from.as_deref(), value.to.as_deref(), issues);
    }

    pub fn get_user_calendar_heatmap_admin(
        value: &mut GetUserCalendarHeatmapAdminParams,
        issues: &mut Vec<ValidationIssue>,
    ) {
        date_order(value.from.as_deref(), value.to.as_deref(), issues);
    }
}
