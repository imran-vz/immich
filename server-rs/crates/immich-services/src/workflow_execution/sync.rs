use immich_db::repos::plugin::{self as repo, NewPlugin, NewPluginMethod};
use serde_json::Value;

use crate::ctx::Ctx;
use crate::plugin::manifest::{self, Issue};

const LOG_TARGET: &str = "WorkflowExecutionService";

pub async fn import_folders(ctx: &Ctx, install_folder: &str) {
    let mut entries = match tokio::fs::read_dir(install_folder).await {
        Ok(entries) => entries,
        Err(error) => {
            tracing::error!(target: LOG_TARGET, "Failed to import plugins folder {install_folder}: {error}");
            return;
        }
    };
    loop {
        let entry = match entries.next_entry().await {
            Ok(Some(entry)) => entry,
            Ok(None) => break,
            Err(error) => {
                tracing::error!(target: LOG_TARGET, "Failed to import plugins folder {install_folder}: {error}");
                return;
            }
        };
        let is_dir = entry.file_type().await.is_ok_and(|kind| kind.is_dir());
        if !is_dir {
            continue;
        }
        let folder = format!("{install_folder}/{}", entry.file_name().to_string_lossy());
        import_folder(ctx, &folder, false).await;
    }
}

pub async fn import_folder(ctx: &Ctx, folder: &str, force: bool) {
    if let Err(error) = try_import_folder(ctx, folder, force).await {
        tracing::warn!(target: LOG_TARGET, "Failed to import plugin from {folder}: {error:#}");
    }
}

fn join(folder: &str, path: &str) -> String {
    let folder = folder.trim_end_matches('/');
    format!("{folder}/{path}")
}

async fn try_import_folder(ctx: &Ctx, folder: &str, force: bool) -> anyhow::Result<()> {
    let manifest_path = join(folder, "manifest.json");
    let bytes = tokio::fs::read(&manifest_path).await?;
    let contents = String::from_utf8_lossy(&bytes).into_owned();
    let sha256hash = immich_core::crypto::hash_sha256(contents.as_bytes()).to_vec();

    if !force && let Some(found) = repo::get_by_hash(&ctx.db.api, &sha256hash).await? {
        tracing::info!(
            target: LOG_TARGET,
            "Plugin up to date (name={}@{}, hash={}",
            found.name,
            found.version,
            hex::encode(&sha256hash)
        );
        return Ok(());
    }

    let value: Value = serde_json::from_str(&contents)?;
    let manifest = match manifest::parse(&value) {
        Ok(manifest) => manifest,
        Err(issues) => {
            tracing::warn!(target: LOG_TARGET, "Invalid plugin manifest at {manifest_path}:\n{}", Issue::render(&issues));
            return Ok(());
        }
    };

    let existing = repo::get_by_name(&ctx.db.api, &manifest.name).await?;
    let wasm_path = format!("{folder}/{}", manifest.wasm_path);
    let wasm_bytes = tokio::fs::read(&wasm_path).await?;
    let methods: Vec<NewPluginMethod> = manifest
        .methods
        .iter()
        .map(|method| NewPluginMethod {
            name: method.name.clone(),
            title: method.title.clone(),
            description: method.description.clone(),
            types: method.types.clone(),
            host_functions: method.host_functions,
            allowed_hosts: method.allowed_hosts.clone(),
            schema: method.schema.clone(),
            ui_hints: method.ui_hints.clone(),
        })
        .collect();
    let plugin = repo::upsert(
        &ctx.db.api,
        &NewPlugin {
            enabled: true,
            name: manifest.name.clone(),
            title: manifest.title.clone(),
            description: manifest.description.clone(),
            author: manifest.author.clone(),
            version: manifest.version.clone(),
            templates: manifest.templates.clone(),
            wasm_bytes,
            sha256hash,
        },
        &methods,
    )
    .await?;

    match existing {
        Some(existing) => tracing::info!(
            target: LOG_TARGET,
            "Upgraded plugin {} ({} methods) from {} to {} ",
            manifest.name,
            plugin.methods.len(),
            existing.version,
            manifest.version
        ),
        None => tracing::info!(
            target: LOG_TARGET,
            "Imported plugin {}@{} ({} methods) from {folder}",
            manifest.name,
            manifest.version,
            plugin.methods.len()
        ),
    }
    Ok(())
}
