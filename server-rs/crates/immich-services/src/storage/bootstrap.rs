use std::io;

use immich_core::enums::{DatabaseLock, SystemMetadataKey};
use immich_core::error::{ApiError, ApiResult};
use immich_db::repos::{storage as storage_repo, system_metadata};
use serde_json::{Map, Value, json};

use super::template_service::register_config_validator;
use super::{StorageCore, StorageFolder, node_path, set_media_location};
use crate::ctx::Ctx;

const LOG_TARGET: &str = "StorageService";
const DOCS_MESSAGE: &str = "Please see https://docs.immich.app/administration/system-integrity#folder-checks for more information.";
const INCONSISTENT_MEDIA_LOCATION: &str = "Detected an inconsistent media location. For more information, see https://docs.immich.app/errors#inconsistent-media-location";

fn startup_error(message: String) -> ApiError {
    ApiError::internal(anyhow::anyhow!(message))
}

struct MountFilePaths {
    folder_path: String,
    internal_path: String,
    external_path: String,
}

fn mount_file_paths(core: &StorageCore, folder: StorageFolder) -> MountFilePaths {
    let folder_path = core.get_base_folder(folder);
    let internal_path = node_path::join([folder_path.as_str(), ".immich"]);
    MountFilePaths {
        folder_path,
        internal_path,
        external_path: format!("<UPLOAD_LOCATION>/{}/.immich", folder.as_str()),
    }
}

fn now_millis() -> Vec<u8> {
    chrono::Utc::now()
        .timestamp_millis()
        .to_string()
        .into_bytes()
}

async fn create_mount_file(core: &StorageCore, folder: StorageFolder) -> ApiResult<()> {
    let paths = mount_file_paths(core, folder);
    let result = match core.mkdir_sync(&paths.folder_path) {
        Ok(()) => core.create_file(&paths.internal_path, &now_millis()).await,
        Err(error) => Err(error),
    };
    match result {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            tracing::warn!(target: LOG_TARGET, "Found existing mount file, skipping creation");
            Ok(())
        }
        Err(error) => {
            tracing::error!(target: LOG_TARGET, "Failed to create {}: {error}", paths.internal_path);
            Err(startup_error(format!(
                "Failed to create \"{} - {DOCS_MESSAGE}\"",
                paths.external_path
            )))
        }
    }
}

async fn verify_read_access(core: &StorageCore, folder: StorageFolder) -> ApiResult<()> {
    let paths = mount_file_paths(core, folder);
    if let Err(error) = core.read_file(&paths.internal_path).await {
        tracing::error!(target: LOG_TARGET, "Failed to read ({}): {error}", paths.internal_path);
        return Err(startup_error(format!(
            "Failed to read: \"{} ({}) - {DOCS_MESSAGE}\"",
            paths.external_path, paths.internal_path
        )));
    }
    Ok(())
}

async fn verify_write_access(core: &StorageCore, folder: StorageFolder) -> ApiResult<()> {
    let paths = mount_file_paths(core, folder);
    if let Err(error) = core
        .overwrite_file(&paths.internal_path, &now_millis())
        .await
    {
        tracing::error!(target: LOG_TARGET, "Failed to write {}: {error}", paths.internal_path);
        return Err(startup_error(format!(
            "Failed to write \"{} - {DOCS_MESSAGE}\"",
            paths.external_path
        )));
    }
    Ok(())
}

fn mount_checks(flags: &mut Value) -> Option<&mut Map<String, Value>> {
    let object = flags.as_object_mut()?;
    let entry = object
        .entry("mountChecks")
        .or_insert_with(|| Value::Object(Map::new()));
    if !entry.is_object() {
        *entry = Value::Object(Map::new());
    }
    entry.as_object_mut()
}

async fn check_folders(ctx: &Ctx, core: &StorageCore, flags: &mut Value) -> ApiResult<()> {
    let mut is_updated = false;
    for folder in StorageFolder::ALL.iter().copied() {
        let checked = mount_checks(flags)
            .and_then(|checks| checks.get(folder.as_str()))
            .is_some_and(is_js_truthy);
        if !checked {
            tracing::info!(
                target: LOG_TARGET,
                "Writing initial mount file for the {} folder",
                folder.as_str()
            );
            create_mount_file(core, folder).await?;
        }
        verify_read_access(core, folder).await?;
        verify_write_access(core, folder).await?;
        if checked {
            continue;
        }
        if let Some(checks) = mount_checks(flags) {
            checks.insert(folder.as_str().to_owned(), Value::Bool(true));
        }
        is_updated = true;
    }
    if is_updated {
        system_metadata::set(&ctx.db.api, SystemMetadataKey::SystemFlags.as_str(), flags).await?;
        tracing::info!(target: LOG_TARGET, "Successfully enabled system mount folders checks");
    }
    tracing::info!(target: LOG_TARGET, "Successfully verified system mount folder checks");
    Ok(())
}

fn is_js_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64().is_some_and(|n| n != 0.0 && !n.is_nan()),
        Value::String(text) => !text.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

async fn verify_mounts(ctx: &Ctx, core: &StorageCore) -> ApiResult<()> {
    let key = SystemMetadataKey::SystemFlags.as_str();
    let mut flags = system_metadata::get(&ctx.db.api, key)
        .await?
        .filter(is_js_truthy)
        .unwrap_or_else(|| json!({ "mountChecks": {} }));
    if let Some(object) = flags.as_object_mut()
        && !object.get("mountChecks").is_some_and(is_js_truthy)
    {
        object.insert("mountChecks".to_owned(), Value::Object(Map::new()));
    }
    tracing::info!(
        target: LOG_TARGET,
        "Verifying system mount folder checks, current state: {}",
        serde_json::to_string(&flags).unwrap_or_default()
    );
    if let Err(error) = check_folders(ctx, core, &mut flags).await {
        if ctx.env.storage.ignore_mount_check_errors {
            tracing::error!(target: LOG_TARGET, "{error}");
            tracing::warn!(target: LOG_TARGET, "Ignoring mount folder errors");
        } else {
            return Err(error);
        }
    }
    Ok(())
}

pub fn escape_source_regex(source: &str) -> String {
    let mut out = String::from("^");
    for character in source.chars() {
        if matches!(
            character,
            '-' | '['
                | ']'
                | '{'
                | '}'
                | '('
                | ')'
                | '*'
                | '+'
                | '?'
                | '.'
                | ','
                | '\\'
                | '^'
                | '$'
                | '|'
                | '#'
        ) || is_js_whitespace(character)
        {
            out.push('\\');
        }
        out.push(character);
    }
    out
}

fn is_js_whitespace(character: char) -> bool {
    (character.is_whitespace() && character != '\u{85}') || character == '\u{feff}'
}

pub async fn migrate_file_paths(ctx: &Ctx, source: &str, target: &str) -> ApiResult<()> {
    let source = source.strip_suffix('/').unwrap_or(source);
    let target = target.strip_suffix('/').unwrap_or(target);
    storage_repo::migrate_file_paths(&ctx.db.api, &escape_source_regex(source), target).await?;
    Ok(())
}

async fn verify_media_location(ctx: &Ctx, core: &StorageCore) -> ApiResult<()> {
    let current = core.media_location().to_owned();
    let samples = storage_repo::get_file_samples(&ctx.db.api).await?;
    let key = SystemMetadataKey::MediaLocation.as_str();
    let saved = system_metadata::get(&ctx.db.api, key)
        .await?
        .and_then(|value| {
            value
                .get("location")
                .and_then(Value::as_str)
                .map(str::to_owned)
        });
    if let Some(path) = samples.first() {
        let mut previous = saved.clone().unwrap_or_default();
        if previous.is_empty()
            && ctx
                .env
                .storage
                .media_location
                .as_deref()
                .is_some_and(|location| !location.is_empty())
        {
            previous = current.clone();
        }
        if previous.is_empty() {
            previous = if path.starts_with("upload/") {
                "upload".to_owned()
            } else {
                "/usr/src/app/upload".to_owned()
            };
        }
        if previous != current {
            tracing::info!(
                target: LOG_TARGET,
                "Media location changed (from={previous}, to={current})"
            );
            if !path.starts_with(&previous) {
                return Err(startup_error(INCONSISTENT_MEDIA_LOCATION.to_owned()));
            }
            tracing::warn!(
                target: LOG_TARGET,
                "Detected a change to media location, performing an automatic migration of file paths from {previous} to {current}, this may take awhile"
            );
            migrate_file_paths(ctx, &previous, &current).await?;
        }
    }
    if saved.as_deref() != Some(current.as_str()) {
        system_metadata::set(&ctx.db.api, key, &json!({ "location": current })).await?;
    }
    Ok(())
}

pub async fn on_bootstrap(ctx: &Ctx) -> ApiResult<()> {
    set_media_location(ctx.env.detect_media_location());
    register_config_validator(ctx);
    bootstrap_with(ctx, &StorageCore::from_ctx(ctx)).await
}

pub async fn bootstrap_with(ctx: &Ctx, core: &StorageCore) -> ApiResult<()> {
    ctx.db
        .with_lock(DatabaseLock::SystemFileMounts, || verify_mounts(ctx, core))
        .await?;
    ctx.db
        .with_lock(DatabaseLock::MediaLocation, || {
            verify_media_location(ctx, core)
        })
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_like_node() {
        assert_eq!(
            escape_source_regex("/usr/src/app/upload"),
            "^/usr/src/app/upload"
        );
        assert_eq!(
            escape_source_regex("/mnt/my photos (2).x+y"),
            "^/mnt/my\\ photos\\ \\(2\\)\\.x\\+y"
        );
    }
}
