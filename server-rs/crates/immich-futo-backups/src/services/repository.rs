use std::collections::HashMap;

use serde_json::{Map, Value, json};

use crate::Orchestrator;
use crate::backends::Backend;
use crate::backends::yucca::TrafficSource;
use crate::enums::{BackendType, JobName, RepositoryUnreadableReason};
use crate::error::{FutoError, FutoResult};
use crate::js;
use crate::repos::backend::BackendRow;
use crate::repos::config::{Placement, to_restic_password};
use crate::repos::repository::NewRepository;
use crate::restic::{AbortSignal, ResticErrorKind, is_restic_error};

pub fn default_retention_policy() -> Value {
    json!({ "keepWithin": "60d" })
}

pub struct ResticParameters {
    pub endpoint: String,
    pub key: String,
    pub placement: Placement,
    pub traffic: Option<TrafficSource>,
}

pub enum RepositoryRef<'a> {
    Local(&'a str),
    Remote {
        backend_id: &'a str,
        remote_id: &'a str,
    },
}

pub fn assert_writable(repository: &Value) -> FutoResult<()> {
    if repository.get("restoreOnly").is_some_and(js::truthy) {
        return Err(FutoError::restore_only());
    }
    Ok(())
}

pub fn has_exclusions(dto: &Value) -> bool {
    let count = |key: &str| dto.get(key).and_then(Value::as_array).map_or(0, Vec::len);
    count("excludePaths") + count("excludePatterns") > 0
}

fn opt_string(value: Option<&Value>) -> Option<String> {
    value.filter(|value| !value.is_null()).map(js::to_string)
}

fn backends_value(
    backend_id: &str,
    backend_type: &Value,
    online: bool,
    online_first: bool,
) -> Value {
    let mut primary = Map::new();
    primary.insert("id".to_owned(), Value::String(backend_id.to_owned()));
    if online_first {
        primary.insert("online".to_owned(), Value::Bool(online));
        primary.insert("type".to_owned(), backend_type.clone());
    } else {
        primary.insert("type".to_owned(), backend_type.clone());
        primary.insert("online".to_owned(), Value::Bool(online));
    }
    json!({ "primary": Value::Object(primary), "secondary": [] })
}

pub fn map_snapshot(snapshot: &Value) -> Value {
    let mut output = Map::new();
    if let Some(object) = snapshot.as_object() {
        for (key, value) in object {
            if key != "summary" {
                output.insert(key.clone(), value.clone());
            }
        }
        if let Some(summary) = object.get("summary").filter(|summary| summary.is_object()) {
            output.insert(
                "summary".to_owned(),
                json!({
                    "filesNew": summary.get("files_new"),
                    "filesChanged": summary.get("files_changed"),
                    "filesUnmodified": summary.get("files_unmodified"),
                    "totalFiles": summary.get("total_files_processed"),
                    "totalBytes": summary.get("total_bytes_processed"),
                    "dataAdded": summary.get("data_added"),
                }),
            );
        }
    }
    Value::Object(output)
}

fn extend(target: &mut Map<String, Value>, source: &Value) {
    if let Some(source) = source.as_object() {
        for (key, value) in source {
            target.insert(key.clone(), value.clone());
        }
    }
}

pub fn parent_dir(path: &str) -> String {
    if path.is_empty() {
        return ".".to_owned();
    }
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() {
        return "/".to_owned();
    }
    match trimmed.rfind('/') {
        Some(0) => "/".to_owned(),
        Some(index) => {
            let parent = trimmed[..index].trim_end_matches('/');
            if parent.is_empty() {
                "/".to_owned()
            } else {
                parent.to_owned()
            }
        }
        None => ".".to_owned(),
    }
}

fn recovery_key_pattern(key: &str) -> bool {
    key.len() == 64
        && key
            .chars()
            .all(|character| character.is_ascii_digit() || ('a'..='f').contains(&character))
}

impl Orchestrator {
    pub async fn get_backend_or_throw(&self, backend_id: &str) -> FutoResult<BackendRow> {
        self.backend_repo_get(backend_id)
            .await?
            .ok_or_else(|| FutoError::not_found("Backend not found locally"))
    }

    pub async fn assert_exclusions_supported(&self, dto: &Value) -> FutoResult<()> {
        if has_exclusions(dto) && !self.supports_scoped_excludes().await {
            return Err(FutoError::scoped_excludes_unsupported());
        }
        Ok(())
    }

    pub async fn get_local_repository(
        &self,
        id: &str,
        configuration: Option<Value>,
        metrics: Option<Value>,
        backup_jobs: Option<Value>,
    ) -> FutoResult<Value> {
        let configuration = match configuration {
            Some(configuration) => configuration,
            None => {
                let paths = self.repository_path_get(id).await?;
                let repository = self
                    .repository_repo_get(id)
                    .await?
                    .ok_or_else(|| FutoError::not_found("Repository not found locally"))?;
                json!({
                    "paths": paths,
                    "excludePaths": repository.get("excludePaths"),
                    "excludePatterns": repository.get("excludePatterns"),
                    "retentionPolicy": repository.get("retentionPolicy"),
                    "restoreOnly": repository.get("restoreOnly"),
                })
            }
        };
        let metrics = match metrics {
            Some(metrics) => metrics,
            None => self.local_metrics_get(id).await?,
        };
        let backup_jobs = match backup_jobs {
            Some(backup_jobs) => backup_jobs,
            None => self
                .get_backup_jobs(Some(id))
                .await?
                .remove(id)
                .unwrap_or_else(|| json!({})),
        };
        let backup_state = crate::jobs::state::derive_backup_state(&backup_jobs, &metrics);
        Ok(json!({
            "metrics": metrics,
            "configuration": configuration,
            "backupState": backup_state,
        }))
    }

    pub async fn create_repository(
        &self,
        dto: &Value,
        backend_id: Option<String>,
    ) -> FutoResult<Value> {
        self.assert_exclusions_supported(dto).await?;
        let backend_id = match backend_id {
            Some(id) => id,
            None => {
                let backends = self.backend_repo_get_all().await?;
                backends
                    .first()
                    .map(|backend| backend.id.clone())
                    .ok_or_else(|| {
                        FutoError::type_error("Cannot read properties of undefined (reading 'id')")
                    })?
            }
        };
        let row = self.get_backend_or_throw(&backend_id).await?;
        let backend = row.backend()?;
        let remote = backend.create_repository(dto).await?;
        let remote = remote.get("repository").cloned().unwrap_or(Value::Null);
        let id = js::uuid_v4();
        let remote_id = remote.get("id").map(js::to_string).unwrap_or_default();
        let endpoint = backend.get_restic_endpoint(&remote_id).await?;
        let placement = Placement {
            site_code: opt_string(remote.get("siteCode")),
            storage_cluster_code: opt_string(remote.get("storageClusterCode")),
        };
        let key = self
            .derive_encryption_key(&format!("repository-{remote_id}"), None)
            .await?;
        self.restic_init(&endpoint, &to_restic_password(&key), &placement)
            .await?;
        let retention_policy = match dto.get("retentionPolicy") {
            None => default_retention_policy(),
            Some(value) => value.clone(),
        };
        let exclude_paths = dto
            .get("excludePaths")
            .filter(|value| !value.is_null())
            .cloned()
            .unwrap_or_else(|| json!([]));
        let exclude_patterns = dto
            .get("excludePatterns")
            .filter(|value| !value.is_null())
            .cloned()
            .unwrap_or_else(|| json!([]));
        let to_strings = |value: &Value| {
            value
                .as_array()
                .map(|items| items.iter().map(js::to_string).collect::<Vec<_>>())
                .unwrap_or_default()
        };
        self.repository_repo_create_with_id(
            &id,
            NewRepository {
                remote_id: remote_id.clone(),
                name: opt_string(remote.get("name")),
                backend_id: backend_id.clone(),
                retention_policy: Some(retention_policy.clone()).filter(|value| !value.is_null()),
                site_code: placement.site_code.clone(),
                storage_cluster_code: placement.storage_cluster_code.clone(),
                password: None,
                restore_only: None,
                exclude_paths: Some(to_strings(&exclude_paths)),
                exclude_patterns: Some(to_strings(&exclude_patterns)),
            },
        )
        .await?;
        let paths = dto
            .get("paths")
            .filter(|value| !value.is_null())
            .cloned()
            .unwrap_or_else(|| json!([]));
        for path in paths.as_array().cloned().unwrap_or_default() {
            self.repository_path_create(&id, &js::to_string(&path))
                .await?;
        }
        let local = self
            .get_local_repository(
                &id,
                Some(json!({
                    "paths": paths,
                    "excludePaths": exclude_paths,
                    "excludePatterns": exclude_patterns,
                    "retentionPolicy": retention_policy,
                    "restoreOnly": false,
                })),
                None,
                None,
            )
            .await?;
        let mut repository = Map::new();
        extend(&mut repository, &local);
        extend(&mut repository, &remote);
        repository.insert("id".to_owned(), Value::String(id.clone()));
        repository.insert(
            "backends".to_owned(),
            backends_value(
                &backend_id,
                &row.configuration
                    .get("type")
                    .cloned()
                    .unwrap_or(Value::Null),
                true,
                true,
            ),
        );
        let repository = Value::Object(repository);
        self.submit_structured_log(
            "Created repository",
            json!({ "repositoryId": remote_id, "backendId": backend_id }),
        );
        self.publish(json!({ "type": "RepositoryCreate", "repository": repository }));
        Ok(json!({ "repository": repository }))
    }

    pub async fn repository_repo_create_with_id(
        &self,
        id: &str,
        repository: NewRepository,
    ) -> FutoResult<()> {
        sqlx::query(
            r#"INSERT INTO futo_backups_repositories ("id", "remoteId", "name", "backendId", "retentionPolicy", "siteCode", "storageClusterCode", "password", "restoreOnly", "excludePaths", "excludePatterns")
               VALUES ($1::uuid, $2, $3, $4::uuid, $5, $6, $7, $8, coalesce($9, false), coalesce($10, '{}'::text[]), coalesce($11, '{}'::text[]))"#,
        )
        .bind(id)
        .bind(repository.remote_id)
        .bind(repository.name)
        .bind(repository.backend_id)
        .bind(repository.retention_policy)
        .bind(repository.site_code)
        .bind(repository.storage_cluster_code)
        .bind(repository.password)
        .bind(repository.restore_only)
        .bind(repository.exclude_paths)
        .bind(repository.exclude_patterns)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn get_repositories(&self) -> FutoResult<Vec<Value>> {
        let backends = self.backend_repo_get_all().await?;
        let mut repositories = Vec::new();
        let types: HashMap<String, Value> = backends
            .iter()
            .map(|backend| {
                (
                    backend.id.clone(),
                    backend
                        .configuration
                        .get("type")
                        .cloned()
                        .unwrap_or(Value::Null),
                )
            })
            .collect();
        let mut remote_repositories: Vec<(String, Vec<(String, Value)>)> = Vec::new();
        for row in &backends {
            let mut list = Vec::new();
            let result = match &row.backend {
                Some(backend) => backend.get_repositories().await,
                None => Err(FutoError::type_error(
                    "Cannot read properties of undefined (reading 'getRepositories')",
                )),
            };
            match result {
                Ok(value) => {
                    for repository in value
                        .get("repositories")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default()
                    {
                        let id = repository.get("id").map(js::to_string).unwrap_or_default();
                        if let Some(existing) = list
                            .iter_mut()
                            .find(|(key, _): &&mut (String, Value)| *key == id)
                        {
                            existing.1 = repository;
                        } else {
                            list.push((id, repository));
                        }
                    }
                }
                Err(error) => {
                    if !error.is_cloud_signed_out() {
                        tracing::error!(target: "Yucca/RepositoryService", "Backend {} threw {error}", row.id);
                    }
                }
            }
            remote_repositories.push((row.id.clone(), list));
        }
        let local_repositories = self.repository_repo_get_all().await?;
        let local_paths = self.repository_path_get_all().await?;
        let local_metrics = self.local_metrics_get_all().await?;
        let mut backup_jobs = self.get_backup_jobs(None).await?;
        for local in &local_repositories {
            let id = js::get_str(local, "id").unwrap_or_default().to_owned();
            let remote_id = js::get_str(local, "remoteId")
                .unwrap_or_default()
                .to_owned();
            let backend_id = js::get_str(local, "backendId")
                .unwrap_or_default()
                .to_owned();
            let configuration = json!({
                "paths": local_paths
                    .iter()
                    .filter(|entry| js::get_str(entry, "repositoryId") == Some(id.as_str()))
                    .filter_map(|entry| entry.get("path").cloned())
                    .collect::<Vec<_>>(),
                "excludePaths": local.get("excludePaths"),
                "excludePatterns": local.get("excludePatterns"),
                "retentionPolicy": local.get("retentionPolicy"),
                "restoreOnly": local.get("restoreOnly"),
            });
            let metrics = local_metrics.get(&id).cloned();
            let jobs = backup_jobs.remove(&id).unwrap_or_else(|| json!({}));
            let remote_list = remote_repositories
                .iter_mut()
                .find(|(backend, _)| *backend == backend_id)
                .map(|(_, list)| list);
            let Some(remote_list) = remote_list else {
                return Err(FutoError::type_error(
                    "Cannot read properties of undefined (reading 'remoteId')",
                ));
            };
            let backend_type = types.get(&backend_id).cloned().unwrap_or(Value::Null);
            let remote_index = remote_list.iter().position(|(key, _)| *key == remote_id);
            if let Some(index) = remote_index {
                let remote = remote_list[index].1.clone();
                let name = local.get("name").cloned().unwrap_or(Value::Null);
                let site = local.get("siteCode").cloned().unwrap_or(Value::Null);
                let cluster = local
                    .get("storageClusterCode")
                    .cloned()
                    .unwrap_or(Value::Null);
                let remote_field = |key: &str| remote.get(key).cloned().unwrap_or(Value::Null);
                if remote_field("name") != name
                    || remote_field("siteCode") != site
                    || remote_field("storageClusterCode") != cluster
                {
                    let mut patch = Map::new();
                    patch.insert("name".to_owned(), remote_field("name"));
                    patch.insert("siteCode".to_owned(), remote_field("siteCode"));
                    patch.insert(
                        "storageClusterCode".to_owned(),
                        remote_field("storageClusterCode"),
                    );
                    self.repository_repo_update(&id, &patch).await?;
                }
                let mut repository = Map::new();
                extend(&mut repository, &remote);
                repository.insert("id".to_owned(), Value::String(id.clone()));
                let local_repository = self
                    .get_local_repository(&id, Some(configuration), metrics, Some(jobs))
                    .await?;
                extend(&mut repository, &local_repository);
                repository.insert(
                    "backends".to_owned(),
                    backends_value(&backend_id, &backend_type, true, false),
                );
                repositories.push(Value::Object(repository));
                remote_list.remove(index);
            } else {
                let mut repository = Map::new();
                repository.insert("id".to_owned(), Value::String(id.clone()));
                repository.insert(
                    "name".to_owned(),
                    local
                        .get("name")
                        .filter(|name| !name.is_null())
                        .cloned()
                        .unwrap_or_else(|| Value::String("Unknown".to_owned())),
                );
                repository.insert("worm".to_owned(), Value::Bool(false));
                repository.insert(
                    "siteCode".to_owned(),
                    local.get("siteCode").cloned().unwrap_or(Value::Null),
                );
                repository.insert(
                    "storageClusterCode".to_owned(),
                    local
                        .get("storageClusterCode")
                        .cloned()
                        .unwrap_or(Value::Null),
                );
                let local_repository = self
                    .get_local_repository(&id, Some(configuration), metrics, Some(jobs))
                    .await?;
                extend(&mut repository, &local_repository);
                repository.insert(
                    "backends".to_owned(),
                    backends_value(&backend_id, &backend_type, false, false),
                );
                repositories.push(Value::Object(repository));
            }
        }
        for (backend_id, list) in remote_repositories {
            let backend_type = types.get(&backend_id).cloned().unwrap_or(Value::Null);
            for (_, remote) in list {
                let mut repository = Map::new();
                extend(&mut repository, &remote);
                repository.insert(
                    "backends".to_owned(),
                    backends_value(&backend_id, &backend_type, true, false),
                );
                repositories.push(Value::Object(repository));
            }
        }
        Ok(repositories)
    }

    pub fn is_importable(&self, repository: &Value, backend_type: &str) -> bool {
        self.config().immich_integration.is_none()
            || backend_type != BackendType::Yucca.as_str()
            || js::get_str(repository, "connectionType") == Some("immich")
    }

    pub async fn inspect_repositories(&self, backend_id: Option<&str>) -> FutoResult<Value> {
        let repositories = self.get_repositories().await?;
        let list: Vec<Value> = repositories
            .into_iter()
            .filter(|repository| {
                let primary = repository
                    .get("backends")
                    .and_then(|backends| backends.get("primary"));
                repository.get("configuration").is_none()
                    && primary.is_some()
                    && backend_id.filter(|id| !id.is_empty()).is_none_or(|id| {
                        primary.and_then(|primary| js::get_str(primary, "id")) == Some(id)
                    })
                    && self.is_importable(
                        repository,
                        primary
                            .and_then(|primary| js::get_str(primary, "type"))
                            .unwrap_or_default(),
                    )
            })
            .collect();
        let snapshots = futures::future::join_all(list.iter().map(|repository| async move {
            let primary = repository
                .get("backends")
                .and_then(|backends| backends.get("primary"))
                .cloned()
                .unwrap_or(Value::Null);
            let backend_id = js::get_str(&primary, "id").unwrap_or_default().to_owned();
            let remote_id = repository.get("id").map(js::to_string).unwrap_or_default();
            let parameters = self
                .get_restic_parameters(RepositoryRef::Remote {
                    backend_id: &backend_id,
                    remote_id: &remote_id,
                })
                .await?;
            self.restic_snapshots(&parameters.endpoint, &parameters.key, &parameters.placement)
                .await
        }))
        .await;
        let repositories: Vec<Value> = list
            .into_iter()
            .zip(snapshots)
            .map(|(repository, snapshots)| {
                let mut output = repository.as_object().cloned().unwrap_or_default();
                if let Ok(snapshots) = snapshots {
                    output.insert(
                        "snapshots".to_owned(),
                        Value::Array(snapshots.iter().map(map_snapshot).collect()),
                    );
                }
                Value::Object(output)
            })
            .collect();
        Ok(json!({ "repositories": repositories }))
    }

    pub async fn update_repository(
        &self,
        id: &str,
        dto: &Value,
        backend_id: Option<String>,
    ) -> FutoResult<Value> {
        self.assert_exclusions_supported(dto).await?;
        let (backend_id, remote_id) = match backend_id {
            Some(backend_id) => (backend_id, id.to_owned()),
            None => {
                let local = self
                    .repository_repo_get(id)
                    .await?
                    .ok_or_else(|| FutoError::not_found("Repository not found locally"))?;
                (
                    js::get_str(&local, "backendId")
                        .unwrap_or_default()
                        .to_owned(),
                    js::get_str(&local, "remoteId")
                        .unwrap_or_default()
                        .to_owned(),
                )
            }
        };
        let row = self.get_backend_or_throw(&backend_id).await?;
        let backend = row.backend()?;
        let name_set = dto.get("name").is_some_and(js::truthy);
        let worm_set = dto.get("worm").is_some();
        let remote = if name_set || worm_set {
            backend.update_repository(&remote_id, dto).await?
        } else {
            backend.get_repository(&remote_id).await?
        };
        let remote = remote.get("repository").cloned().unwrap_or(Value::Null);
        if let Some(paths) = dto.get("paths").filter(|paths| js::truthy(paths)) {
            let current = self.repository_path_get(id).await?;
            let requested: Vec<String> = match paths {
                Value::Array(items) => items.iter().map(js::to_string).collect(),
                Value::String(text) => text
                    .chars()
                    .map(|character| character.to_string())
                    .collect(),
                _ => Vec::new(),
            };
            let mut requested_unique: Vec<String> = Vec::new();
            for path in requested {
                if !requested_unique.contains(&path) {
                    requested_unique.push(path);
                }
            }
            let mut current_unique: Vec<String> = Vec::new();
            for path in current {
                if !current_unique.contains(&path) {
                    current_unique.push(path);
                }
            }
            for path in current_unique
                .iter()
                .filter(|path| !requested_unique.contains(path))
            {
                self.repository_path_delete(id, path).await?;
            }
            for path in requested_unique
                .iter()
                .filter(|path| !current_unique.contains(path))
            {
                self.repository_path_create(id, path).await?;
            }
        }
        let previous = self.repository_repo_get(id).await?;
        let mut patch = Map::new();
        patch.insert(
            "name".to_owned(),
            remote.get("name").cloned().unwrap_or(Value::Null),
        );
        for key in [
            "retentionPolicy",
            "restoreOnly",
            "excludePaths",
            "excludePatterns",
        ] {
            if let Some(value) = dto.get(key) {
                patch.insert(key.to_owned(), value.clone());
            }
        }
        if patch.get("name").is_some_and(Value::is_null) && remote.get("name").is_none() {
            patch.remove("name");
        }
        self.repository_repo_update(id, &patch).await?;
        let metrics = self.local_metrics_get(id).await?;
        let mut repository = Map::new();
        extend(&mut repository, &remote);
        repository.insert("id".to_owned(), Value::String(id.to_owned()));
        let local = self
            .get_local_repository(id, None, Some(metrics), None)
            .await?;
        extend(&mut repository, &local);
        repository.insert(
            "backends".to_owned(),
            backends_value(
                &backend_id,
                &row.configuration
                    .get("type")
                    .cloned()
                    .unwrap_or(Value::Null),
                true,
                false,
            ),
        );
        let repository = Value::Object(repository);
        self.submit_structured_log("Updated repository", json!({ "repositoryId": id }));
        self.publish(
            json!({ "type": "RepositoryUpdate", "repositoryId": id, "repository": repository }),
        );
        if let Some(restore_only) = dto.get("restoreOnly")
            && Some(restore_only)
                != previous
                    .as_ref()
                    .and_then(|previous| previous.get("restoreOnly"))
        {
            self.on_restore_only_changed(id, js::truthy(restore_only))
                .await?;
        }
        Ok(json!({ "repository": repository }))
    }

    pub async fn delete_repository(&self, id: &str) -> FutoResult<()> {
        self.jobs_cancel_all(id).await?;
        self.repository_repo_delete(id).await?;
        self.submit_structured_log("Deleted repository", json!({ "repositoryId": id }));
        self.publish(json!({ "type": "RepositoryDelete", "repositoryId": id }));
        Ok(())
    }

    pub async fn sync_deletion(&self, id: &str) -> FutoResult<Value> {
        let Some(local) = self.repository_repo_get(id).await? else {
            return Ok(json!({ "deleted": true }));
        };
        let row = self
            .get_backend_or_throw(js::get_str(&local, "backendId").unwrap_or_default())
            .await?;
        match row
            .backend()?
            .get_repository(js::get_str(&local, "remoteId").unwrap_or_default())
            .await
        {
            Ok(_) => return Ok(json!({ "deleted": false })),
            Err(error) if !error.is_not_found() => return Err(error),
            Err(_) => {}
        }
        self.delete_repository(id).await?;
        Ok(json!({ "deleted": true }))
    }

    pub async fn get_restic_parameters(
        &self,
        repository: RepositoryRef<'_>,
    ) -> FutoResult<ResticParameters> {
        let mut local_id = None;
        let mut password = None;
        let mut site_code = None;
        let mut storage_cluster_code = None;
        let (backend_id, remote_id) = match repository {
            RepositoryRef::Local(id) => {
                let local = self
                    .repository_repo_get(id)
                    .await?
                    .ok_or_else(|| FutoError::not_found("Repository not found locally"))?;
                local_id = js::get_str(&local, "id").map(str::to_owned);
                site_code = opt_string(local.get("siteCode"));
                storage_cluster_code = opt_string(local.get("storageClusterCode"));
                password = opt_string(local.get("password"));
                (
                    js::get_str(&local, "backendId")
                        .unwrap_or_default()
                        .to_owned(),
                    js::get_str(&local, "remoteId")
                        .unwrap_or_default()
                        .to_owned(),
                )
            }
            RepositoryRef::Remote {
                backend_id,
                remote_id,
            } => (backend_id.to_owned(), remote_id.to_owned()),
        };
        let row = self.get_backend_or_throw(&backend_id).await?;
        let backend: &Backend = row.backend()?;
        let empty = |value: &Option<String>| value.as_deref().is_none_or(str::is_empty);
        if (empty(&site_code) || empty(&storage_cluster_code))
            && js::get_str(&row.configuration, "type") == Some(BackendType::Yucca.as_str())
        {
            let remote = backend.get_repository(&remote_id).await?;
            let remote = remote.get("repository").cloned().unwrap_or(Value::Null);
            site_code = opt_string(remote.get("siteCode"));
            storage_cluster_code = opt_string(remote.get("storageClusterCode"));
            if let Some(local_id) = &local_id {
                let mut patch = Map::new();
                patch.insert(
                    "siteCode".to_owned(),
                    remote.get("siteCode").cloned().unwrap_or(Value::Null),
                );
                patch.insert(
                    "storageClusterCode".to_owned(),
                    remote
                        .get("storageClusterCode")
                        .cloned()
                        .unwrap_or(Value::Null),
                );
                self.repository_repo_update(local_id, &patch).await?;
            }
        }
        let endpoint = backend.get_restic_endpoint(&remote_id).await?;
        let key = match password {
            Some(password) => password,
            None => to_restic_password(
                &self
                    .derive_encryption_key(&format!("repository-{remote_id}"), None)
                    .await?,
            ),
        };
        let traffic = backend.get_traffic_source(&remote_id).await?;
        Ok(ResticParameters {
            endpoint,
            key,
            placement: Placement {
                site_code,
                storage_cluster_code,
            },
            traffic,
        })
    }

    pub async fn update_local_metrics(
        &self,
        id: &str,
        additional: Option<Map<String, Value>>,
        restic_parameters: Option<&ResticParameters>,
        signal: Option<AbortSignal>,
    ) {
        let mut metrics = additional.unwrap_or_default();
        let result = async {
            if let Some(parameters) = restic_parameters {
                match self
                    .restic_stats(
                        &parameters.endpoint,
                        &parameters.key,
                        &parameters.placement,
                        signal,
                    )
                    .await
                {
                    Ok(stats) => {
                        metrics.insert(
                            "sizeBytes".to_owned(),
                            stats
                                .and_then(|stats| stats.get("total_size").cloned())
                                .unwrap_or(Value::Null),
                        );
                    }
                    Err(error) => self.submit_structured_log(
                        "Failed to read repository stats",
                        json!({ "repositoryId": id, "error": crate::cloud::error_value(&error) }),
                    ),
                }
            }
            if metrics.is_empty() {
                return Ok(());
            }
            let updated = self.local_metrics_save(id, &metrics).await?;
            self.publish(json!({
                "type": "RepositoryUpdate",
                "repositoryId": id,
                "repository": { "metrics": updated },
            }));
            if let Some(size) = metrics
                .get("sizeBytes")
                .filter(|size| js::truthy(size))
                .and_then(Value::as_f64)
            {
                let Some(repository) = self.repository_repo_get(id).await? else {
                    return Ok(());
                };
                let row = self
                    .get_backend_or_throw(js::get_str(&repository, "backendId").unwrap_or_default())
                    .await?;
                let backend = row.backend()?;
                if backend.is_metrics_capable() {
                    backend.submit_metric_repository_size(
                        js::get_str(&repository, "remoteId").unwrap_or_default(),
                        size,
                    )?;
                }
            }
            Ok::<(), FutoError>(())
        }
        .await;
        if let Err(error) = result {
            self.submit_structured_log(
                "Failed to update repository metrics",
                json!({ "repositoryId": id, "error": crate::cloud::error_value(&error) }),
            );
        }
    }

    pub async fn get_writable_repository(&self, id: &str) -> FutoResult<Value> {
        let repository = self
            .repository_repo_get(id)
            .await?
            .ok_or_else(|| FutoError::not_found("Repository not found locally"))?;
        assert_writable(&repository)?;
        Ok(repository)
    }

    pub async fn create_backup(&self, id: &str) -> FutoResult<Value> {
        self.get_writable_repository(id).await?;
        let paths = self.repository_path_get(id).await?;
        if paths.is_empty() {
            return Err(FutoError::bad_request("Missing configuration paths"));
        }
        let job_id = self
            .jobs_queue(JobName::RepositoryBackup, json!({ "repositoryId": id }))
            .await?;
        Ok(json!({ "jobId": job_id }))
    }

    pub async fn prune_repository(&self, id: &str) -> FutoResult<Value> {
        let repository = self.get_writable_repository(id).await?;
        if !repository.get("retentionPolicy").is_some_and(js::truthy) {
            return Err(FutoError::bad_request(
                "No retention policy configured for this repository",
            ));
        }
        let job_id = self
            .jobs_queue(JobName::RepositoryPrune, json!({ "repositoryId": id }))
            .await?;
        Ok(json!({ "jobId": job_id }))
    }

    pub async fn check_import_repository(&self, id: &str, backend_id: &str) -> FutoResult<Value> {
        let parameters = self
            .get_restic_parameters(RepositoryRef::Remote {
                backend_id,
                remote_id: id,
            })
            .await?;
        match self
            .restic_snapshots(&parameters.endpoint, &parameters.key, &parameters.placement)
            .await
        {
            Ok(_) => Ok(json!({ "readable": true })),
            Err(error) if is_restic_error(&error, ResticErrorKind::WrongPassword) => Ok(json!({
                "readable": false,
                "reason": RepositoryUnreadableReason::WrongKey.as_str(),
            })),
            Err(error) if is_restic_error(&error, ResticErrorKind::RepositoryDoesNotExist) => {
                Ok(json!({
                    "readable": false,
                    "reason": RepositoryUnreadableReason::NotARepository.as_str(),
                }))
            }
            Err(error) => {
                tracing::warn!(target: "Yucca/RepositoryService", "Import check could not read repository {id} {error}");
                Ok(json!({
                    "readable": false,
                    "reason": RepositoryUnreadableReason::Unknown.as_str(),
                }))
            }
        }
    }

    pub async fn import_repository(
        &self,
        id: &str,
        backend_id: &str,
        dto: &Value,
    ) -> FutoResult<Value> {
        self.submit_structured_log(
            "Running repository import",
            json!({ "repositoryId": id, "backendId": backend_id, "withKey": dto.get("key").is_some() }),
        );
        let result = self.import_repository_inner(id, backend_id, dto).await;
        match &result {
            Ok(_) => self.submit_structured_log(
                "Finished repository import",
                json!({ "repositoryId": id, "backendId": backend_id }),
            ),
            Err(error) => self.submit_structured_log(
                "Finished repository import",
                json!({ "repositoryId": id, "backendId": backend_id, "error": crate::cloud::error_value(error) }),
            ),
        }
        result
    }

    async fn import_repository_inner(
        &self,
        id: &str,
        backend_id: &str,
        dto: &Value,
    ) -> FutoResult<Value> {
        let row = self.get_backend_or_throw(backend_id).await?;
        let backend = row.backend()?;
        let backend_type = js::get_str(&row.configuration, "type")
            .unwrap_or_default()
            .to_owned();
        let remote = backend.get_repository(id).await?;
        let remote = remote.get("repository").cloned().unwrap_or(Value::Null);
        if !self.is_importable(&remote, &backend_type) {
            return Err(FutoError::bad_request(
                "Immich can only import Immich backups",
            ));
        }
        let local_id = js::uuid_v4();
        let remote_id = remote.get("id").map(js::to_string).unwrap_or_default();
        let endpoint = backend.get_restic_endpoint(&remote_id).await?;
        let placement = Placement {
            site_code: opt_string(remote.get("siteCode")),
            storage_cluster_code: opt_string(remote.get("storageClusterCode")),
        };
        let password = match dto.get("key").filter(|key| js::truthy(key)) {
            Some(key) => Some(
                self.find_password(&endpoint, &placement, &remote_id, &js::to_string(key))
                    .await?,
            ),
            None => None,
        };
        let key = match &password {
            Some(password) => password.clone(),
            None => to_restic_password(
                &self
                    .derive_encryption_key(&format!("repository-{remote_id}"), None)
                    .await?,
            ),
        };
        if password.is_none() {
            self.restic_key_list(&endpoint, &key, &placement).await?;
        }
        let mut paths = Value::Array(Vec::new());
        match self.restic_snapshots(&endpoint, &key, &placement).await {
            Ok(mut snapshots) => {
                snapshots.sort_by_key(|snapshot| {
                    std::cmp::Reverse(
                        js::get_str(snapshot, "time")
                            .and_then(js::parse_date)
                            .map_or(0, |date| date.timestamp_millis()),
                    )
                });
                match snapshots.first() {
                    Some(snapshot) => paths = snapshot.get("paths").cloned().unwrap_or(Value::Null),
                    None => self.submit_structured_log(
                        "Failed to infer backup paths during import",
                        json!({
                            "repositoryId": id,
                            "backendId": backend_id,
                            "error": crate::cloud::error_value(&FutoError::type_error("Cannot read properties of undefined (reading 'paths')")),
                        }),
                    ),
                }
            }
            Err(error) => self.submit_structured_log(
                "Failed to infer backup paths during import",
                json!({ "repositoryId": id, "backendId": backend_id, "error": crate::cloud::error_value(&error) }),
            ),
        }
        let restore_only = dto
            .get("restoreOnly")
            .filter(|value| !value.is_null())
            .cloned()
            .unwrap_or(Value::Bool(false));
        self.repository_repo_create_with_id(
            &local_id,
            NewRepository {
                remote_id: remote_id.clone(),
                name: opt_string(remote.get("name")),
                backend_id: backend_id.to_owned(),
                retention_policy: Some(default_retention_policy()),
                site_code: placement.site_code.clone(),
                storage_cluster_code: placement.storage_cluster_code.clone(),
                password: password.clone(),
                restore_only: Some(js::truthy(&restore_only)),
                exclude_paths: None,
                exclude_patterns: None,
            },
        )
        .await?;
        let local = self
            .get_local_repository(
                &local_id,
                Some(json!({
                    "paths": paths,
                    "excludePaths": [],
                    "excludePatterns": [],
                    "retentionPolicy": default_retention_policy(),
                    "restoreOnly": restore_only,
                })),
                None,
                None,
            )
            .await?;
        let mut repository = Map::new();
        extend(&mut repository, &local);
        extend(&mut repository, &remote);
        repository.insert("id".to_owned(), Value::String(local_id));
        repository.insert(
            "backends".to_owned(),
            backends_value(
                backend_id,
                &row.configuration
                    .get("type")
                    .cloned()
                    .unwrap_or(Value::Null),
                true,
                true,
            ),
        );
        let repository = Value::Object(repository);
        self.publish(json!({ "type": "RepositoryCreate", "repository": repository }));
        Ok(json!({ "repository": repository }))
    }

    async fn find_password(
        &self,
        endpoint: &str,
        placement: &Placement,
        remote_id: &str,
        key: &str,
    ) -> FutoResult<String> {
        let mut candidates = vec![key.to_owned()];
        let recovery_key: String = key
            .chars()
            .filter(|character| !character.is_whitespace())
            .collect::<String>()
            .to_lowercase();
        if recovery_key_pattern(&recovery_key) {
            let derived = self
                .derive_encryption_key(&format!("repository-{remote_id}"), Some(&recovery_key))
                .await?;
            candidates.insert(0, to_restic_password(&derived));
        }
        for candidate in candidates {
            match self.restic_key_list(endpoint, &candidate, placement).await {
                Ok(_) => return Ok(candidate),
                Err(error) if is_restic_error(&error, ResticErrorKind::WrongPassword) => {}
                Err(error) => return Err(error),
            }
        }
        Err(FutoError::bad_request(
            "This key does not open the repository",
        ))
    }

    pub async fn reconfigure_repository_primary_backend(
        &self,
        id: &str,
        dto: &Value,
    ) -> FutoResult<Value> {
        let local = self
            .repository_repo_get(id)
            .await?
            .ok_or_else(|| FutoError::not_found("Repository not found locally"))?;
        let backend_id = dto
            .get("backendId")
            .map(js::to_string)
            .unwrap_or_else(|| "undefined".to_owned());
        let row = self.get_backend_or_throw(&backend_id).await?;
        let backend = row.backend()?;
        let mut name = match local.get("name").filter(|name| !name.is_null()) {
            Some(name) => name.clone(),
            None => Value::String(if self.config().immich_integration.is_some() {
                "Immich".to_owned()
            } else {
                "Restored Repository".to_owned()
            }),
        };
        let local_backend_id = js::get_str(&local, "backendId")
            .unwrap_or_default()
            .to_owned();
        let local_remote_id = js::get_str(&local, "remoteId")
            .unwrap_or_default()
            .to_owned();
        let previous_name = async {
            let previous = self.get_backend_or_throw(&local_backend_id).await?;
            let remote = previous.backend()?.get_repository(&local_remote_id).await?;
            Ok::<Value, FutoError>(
                remote
                    .get("repository")
                    .and_then(|repository| repository.get("name"))
                    .cloned()
                    .unwrap_or(Value::Null),
            )
        }
        .await;
        match previous_name {
            Ok(previous) => name = previous,
            Err(error) => tracing::warn!(
                target: "Yucca/RepositoryService",
                "Could not read the name of repository {local_remote_id} from backend {local_backend_id} {error}"
            ),
        }
        let remote = backend
            .create_repository(&json!({ "name": name, "worm": false }))
            .await?;
        let remote = remote.get("repository").cloned().unwrap_or(Value::Null);
        let remote_id = remote.get("id").map(js::to_string).unwrap_or_default();
        let endpoint = backend.get_restic_endpoint(&remote_id).await?;
        let placement = Placement {
            site_code: opt_string(remote.get("siteCode")),
            storage_cluster_code: opt_string(remote.get("storageClusterCode")),
        };
        let key = self
            .derive_encryption_key(&format!("repository-{remote_id}"), None)
            .await?;
        self.restic_init(&endpoint, &to_restic_password(&key), &placement)
            .await?;
        let mut patch = Map::new();
        patch.insert("remoteId".to_owned(), Value::String(remote_id));
        patch.insert(
            "name".to_owned(),
            remote.get("name").cloned().unwrap_or(Value::Null),
        );
        patch.insert("backendId".to_owned(), Value::String(backend_id.clone()));
        patch.insert(
            "siteCode".to_owned(),
            remote.get("siteCode").cloned().unwrap_or(Value::Null),
        );
        patch.insert(
            "storageClusterCode".to_owned(),
            remote
                .get("storageClusterCode")
                .cloned()
                .unwrap_or(Value::Null),
        );
        patch.insert("password".to_owned(), Value::Null);
        patch.insert("restoreOnly".to_owned(), Value::Bool(false));
        self.repository_repo_update(id, &patch).await?;
        let mut repository = Map::new();
        extend(
            &mut repository,
            &self.get_local_repository(id, None, None, None).await?,
        );
        extend(&mut repository, &remote);
        repository.insert(
            "backends".to_owned(),
            backends_value(
                &backend_id,
                &row.configuration
                    .get("type")
                    .cloned()
                    .unwrap_or(Value::Null),
                true,
                true,
            ),
        );
        repository.remove("id");
        let repository_value = Value::Object(repository.clone());
        self.publish(json!({ "type": "RepositoryUpdate", "repositoryId": id, "repository": repository_value }));
        let mut output = Map::new();
        output.insert("id".to_owned(), Value::String(id.to_owned()));
        for (key, value) in repository {
            output.insert(key, value);
        }
        Ok(json!({ "repository": Value::Object(output) }))
    }

    pub async fn get_snapshots(&self, id: &str) -> FutoResult<Value> {
        let parameters = self.get_restic_parameters(RepositoryRef::Local(id)).await?;
        let snapshots = self
            .restic_snapshots(&parameters.endpoint, &parameters.key, &parameters.placement)
            .await?;
        Ok(json!({ "snapshots": snapshots.iter().map(map_snapshot).collect::<Vec<_>>() }))
    }

    pub async fn get_snapshot(&self, repository_id: &str, snapshot_id: &str) -> FutoResult<Value> {
        let parameters = self
            .get_restic_parameters(RepositoryRef::Local(repository_id))
            .await?;
        let snapshots = self
            .restic_snapshot(
                &parameters.endpoint,
                &parameters.key,
                &parameters.placement,
                snapshot_id,
                None,
            )
            .await?;
        let snapshot = snapshots.first().ok_or_else(|| {
            FutoError::type_error(
                "Cannot destructure property 'summary' of 'undefined' as it is undefined.",
            )
        })?;
        Ok(json!({ "snapshot": map_snapshot(snapshot) }))
    }

    pub async fn restore_snapshot(
        &self,
        repository_id: &str,
        snapshot_id: &str,
        dto: &Value,
    ) -> FutoResult<Value> {
        let repository = self.repository_repo_get(repository_id).await?;
        let restore_only = repository
            .as_ref()
            .and_then(|repository| repository.get("restoreOnly"))
            .is_some_and(js::truthy);
        let target_empty = dto
            .get("target")
            .and_then(Value::as_str)
            .is_none_or(|target| target.trim().is_empty());
        if restore_only && dto.is_null() {
            return Err(FutoError::type_error(
                "Cannot read properties of undefined (reading 'target')",
            ));
        }
        if restore_only && target_empty {
            return Err(FutoError::bad_request(
                "Choose a folder to restore a restore-only repository into",
            ));
        }
        self.queue_restore(repository_id, snapshot_id, dto.clone())
            .await
    }

    pub async fn restore_snapshot_in_place(
        &self,
        repository_id: &str,
        snapshot_id: &str,
    ) -> FutoResult<Value> {
        self.queue_restore(repository_id, snapshot_id, json!({}))
            .await
    }

    async fn queue_restore(
        &self,
        repository_id: &str,
        snapshot_id: &str,
        options: Value,
    ) -> FutoResult<Value> {
        let job_id = self
            .jobs_queue(
                JobName::RepositoryRestore,
                js::object_skip_none(vec![
                    (
                        "repositoryId",
                        Some(Value::String(repository_id.to_owned())),
                    ),
                    ("snapshotId", Some(Value::String(snapshot_id.to_owned()))),
                    (
                        "options",
                        Some(options).filter(|options| !options.is_null()),
                    ),
                ]),
            )
            .await?;
        Ok(json!({ "jobId": job_id }))
    }

    pub async fn restore_from_point(
        &self,
        repository_id: &str,
        snapshot_id: &str,
        backend_id: &str,
        dto: &Value,
    ) -> FutoResult<Value> {
        let job_id = self
            .jobs_queue_unless_active(
                JobName::RepositoryRestoreFromPoint,
                js::object_skip_none(vec![
                    (
                        "repositoryId",
                        Some(Value::String(repository_id.to_owned())),
                    ),
                    ("snapshotId", Some(Value::String(snapshot_id.to_owned()))),
                    ("backendId", Some(Value::String(backend_id.to_owned()))),
                    (
                        "options",
                        Some(dto.clone()).filter(|options| !options.is_null()),
                    ),
                ]),
            )
            .await?;
        match job_id {
            Some(job_id) => Ok(json!({ "jobId": job_id })),
            None => Err(FutoError::bad_request("A restore is already in progress")),
        }
    }

    pub async fn forget_snapshot(&self, id: &str, snapshot_id: &str) -> FutoResult<()> {
        self.get_writable_repository(id).await?;
        let job_id = self
            .jobs_queue(
                JobName::RepositorySnapshotForget,
                json!({ "repositoryId": id, "snapshotId": snapshot_id }),
            )
            .await?;
        self.jobs_wait(&job_id).await?;
        Ok(())
    }

    pub async fn get_snapshot_listing(
        &self,
        id: &str,
        snapshot_id: &str,
        dto: &Value,
    ) -> FutoResult<Value> {
        let path = dto
            .get("path")
            .filter(|path| !path.is_null())
            .map_or_else(|| "/".to_owned(), js::to_string);
        let result = async {
            let parameters = self.get_restic_parameters(RepositoryRef::Local(id)).await?;
            let files = self
                .restic_ls(
                    &parameters.endpoint,
                    &parameters.key,
                    &parameters.placement,
                    snapshot_id,
                    &path,
                )
                .await?;
            let items: Vec<Value> = files
                .iter()
                .filter(|file| js::get_str(file, "message_type") == Some("node"))
                .filter(|file| js::get_str(file, "path") != Some(path.as_str()))
                .map(|file| {
                    json!({
                        "path": file.get("path"),
                        "isDirectory": js::get_str(file, "type") == Some("dir"),
                    })
                })
                .collect();
            Ok::<Value, FutoError>(
                json!({ "parent": parent_dir(&path), "path": path, "items": items }),
            )
        }
        .await;
        if let Err(error) = &result {
            self.submit_structured_log(
                "Failed to get repository snapshot listing",
                json!({ "repositoryId": id, "snapshotId": snapshot_id, "error": crate::cloud::error_value(error) }),
            );
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dirname_matches_node() {
        assert_eq!(parent_dir("/"), "/");
        assert_eq!(parent_dir("/data"), "/");
        assert_eq!(parent_dir("/data/backups"), "/data");
        assert_eq!(parent_dir("/data/backups/"), "/data");
        assert_eq!(parent_dir("data"), ".");
    }
}
