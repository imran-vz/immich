use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::{Map, Value, json};

use crate::Orchestrator;
use crate::consts::IMMICH_DATABASE_DUMP_ALERT_FEATURE;
use crate::enums::{BootstrapStatus, JobName};
use crate::error::{FutoError, FutoResult};
use crate::js;
use crate::module_config::{ImmichIntegration, PartialDumpConfig};

#[derive(Default)]
pub struct IntegrationsState {
    configuring: AtomicBool,
}

struct HeldLock<'a>(&'a AtomicBool);

impl Drop for HeldLock<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

fn string_list(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|items| items.iter().map(js::to_string).collect())
        .unwrap_or_default()
}

fn pick_defined(dto: &Value, keys: &[&str]) -> Value {
    let mut picked = Map::new();
    for key in keys {
        if let Some(value) = dto.get(*key) {
            picked.insert((*key).to_owned(), value.clone());
        }
    }
    Value::Object(picked)
}

fn node_join(base: &str, segment: &str) -> String {
    let joined = format!("{base}/{segment}");
    let absolute = joined.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for part in joined.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if parts.last().is_some_and(|last| *last != "..") {
                    parts.pop();
                } else if !absolute {
                    parts.push("..");
                }
            }
            other => parts.push(other),
        }
    }
    let body = parts.join("/");
    if absolute {
        format!("/{body}")
    } else if body.is_empty() {
        ".".to_owned()
    } else {
        body
    }
}

impl Orchestrator {
    pub async fn integrations_on_module_config_updated(&self) {
        if self.bootstrap_state.status() == BootstrapStatus::Ready
            && let Err(error) = self.integrations_bootstrap().await
        {
            tracing::warn!(target: "Yucca/IntegrationsService", "Failed to sync Immich integration paths {error}");
        }
    }

    pub async fn integrations_bootstrap(&self) -> FutoResult<()> {
        let Some(immich) = self.config().immich_integration else {
            return Ok(());
        };
        let Some(integration) = self.integration_immich_get().await? else {
            return Ok(());
        };
        let configuration = integration.get("configuration").cloned().unwrap_or(Value::Null);
        self.sync_immich_repository_paths(js::get_str(&integration, "id").unwrap_or_default(), &configuration, &immich)
            .await
    }

    pub async fn get_integrations_config(&self) -> FutoResult<Value> {
        let immich_state = self.config().immich_integration.map(|state| {
            json!({
                "dataPath": state.data_path,
                "dataFolders": state.data_folders,
                "libraries": state.libraries,
            })
        });
        let immich_integration = self.integration_immich_get().await?;
        Ok(js::object_skip_none(vec![
            ("immichState", immich_state),
            ("immichIntegration", immich_integration),
        ]))
    }

    pub async fn get_immich_backup_status(&self) -> FutoResult<Value> {
        let immich = self.config().immich_integration;
        let integration = self.integration_immich_get().await?;
        let restic_available = self.restic_is_available().await;
        let (Some(integration), Some(immich)) = (integration, immich) else {
            return Ok(json!({ "resticAvailable": restic_available }));
        };
        let integration_id = js::get_str(&integration, "id").unwrap_or_default().to_owned();
        let schedule_id = js::get_str(&integration, "scheduleId").unwrap_or_default().to_owned();
        let (repositories, backends, schedule, latest_job, database_dump, warning_ignored, warning_enabled) = futures::join!(
            self.get_repositories(),
            self.get_backends(),
            self.schedule_repo_get(&schedule_id),
            async {
                match self
                    .job_repo_active_for_repository(&integration_id, JobName::RepositoryBackup.as_str())
                    .await?
                {
                    Some(active) => Ok(Some(crate::repos::job::to_job_dto(&active))),
                    None => Ok::<_, FutoError>(
                        self.job_repo_recent(&integration_id, JobName::RepositoryBackup.as_str(), 1)
                            .await?
                            .first()
                            .map(crate::repos::job::to_job_dto),
                    ),
                }
            },
            (immich.hooks.get_immich_database_dump_config)(),
            self.has_ignored_immich_database_dump_warning(),
            self.is_cloud_feature_enabled(IMMICH_DATABASE_DUMP_ALERT_FEATURE),
        );
        let repositories = repositories?;
        let backends = backends?;
        let schedule = schedule?;
        let latest_job = latest_job?;
        let database_dump = database_dump?;
        let warning_ignored = warning_ignored?;
        let warning_enabled = warning_enabled.unwrap_or(false);
        let repository = repositories
            .iter()
            .find(|entry| js::get_str(entry, "id") == Some(integration_id.as_str()))
            .cloned();
        let primary_id = repository
            .as_ref()
            .and_then(|repository| repository.get("backends"))
            .and_then(|backends| backends.get("primary"))
            .and_then(|primary| js::get_str(primary, "id"))
            .map(str::to_owned);
        let backend = backends
            .get("backends")
            .and_then(Value::as_array)
            .and_then(|items| {
                items
                    .iter()
                    .find(|entry| primary_id.is_some() && js::get_str(entry, "id") == primary_id.as_deref())
            })
            .cloned();
        Ok(js::object_skip_none(vec![
            ("integration", Some(integration)),
            ("repository", repository),
            ("backend", backend),
            ("schedule", schedule),
            ("latestBackupJob", latest_job),
            ("databaseDump", Some(json!(database_dump))),
            ("databaseDumpWarningIgnored", Some(Value::Bool(warning_ignored))),
            ("databaseDumpWarningEnabled", Some(Value::Bool(warning_enabled))),
            ("resticAvailable", Some(Value::Bool(restic_available))),
        ]))
    }

    pub async fn configure_immich_integration(&self, dto: &Value) -> FutoResult<Value> {
        let Some(immich) = self.config().immich_integration else {
            return Err(FutoError::bad_request("Immich integration is not enabled."));
        };
        if let Some(repository_id) = dto.get("repositoryId").filter(|value| js::truthy(value))
            && self.repository_repo_get(&js::to_string(repository_id)).await?.is_none()
        {
            return Err(FutoError::not_found("Specified repository does not exist"));
        }
        self.with_immich_integration_lock(self.configure_immich_integration_locked(dto, &immich))
            .await
    }

    pub async fn with_immich_integration_lock<T>(&self, work: impl Future<Output = FutoResult<T>>) -> FutoResult<T> {
        if self.integrations.configuring.swap(true, Ordering::SeqCst) {
            return Err(FutoError::internal_exception(
                "Lock Symbol(ImmichIntegrationConfig) is already held",
            ));
        }
        let _held = HeldLock(&self.integrations.configuring);
        work.await
    }

    async fn configure_immich_integration_locked(&self, dto: &Value, immich: &ImmichIntegration) -> FutoResult<Value> {
        let existing = self.integration_immich_get().await?;
        let repository_update = pick_defined(dto, &["name", "worm", "retentionPolicy"]);
        let requested = dto
            .get("repositoryId")
            .filter(|value| !value.is_null())
            .map(js::to_string);
        let repository_id = match requested.or_else(|| {
            existing
                .as_ref()
                .and_then(|existing| js::get_str(existing, "id").map(str::to_owned))
        }) {
            Some(repository_id) if !repository_id.is_empty() => {
                self.update_repository(&repository_id, &repository_update, None).await?;
                repository_id
            }
            _ => {
                let created = self.create_repository(&repository_update, None).await?;
                created
                    .get("repository")
                    .and_then(|repository| js::get_str(repository, "id"))
                    .unwrap_or_default()
                    .to_owned()
            }
        };
        let existing_schedule = existing
            .as_ref()
            .and_then(|existing| js::get_str(existing, "scheduleId"))
            .filter(|id| !id.is_empty())
            .map(str::to_owned);
        let schedule_id = if let Some(schedule_id) = existing_schedule {
            let mut update = pick_defined(dto, &["cron", "paused"]);
            if let Some(object) = update.as_object_mut() {
                object.insert("repositories".to_owned(), json!([repository_id]));
            }
            self.apply_schedule_update(&schedule_id, &update).await?;
            schedule_id
        } else {
            let paused = dto.get("paused").filter(|value| !value.is_null()).cloned().unwrap_or(Value::Bool(false));
            let mut create = Map::new();
            create.insert("name".to_owned(), Value::String("Immich Backup".to_owned()));
            create.insert("paused".to_owned(), paused);
            if let Some(cron) = dto.get("cron") {
                create.insert("cron".to_owned(), cron.clone());
            }
            create.insert("repositories".to_owned(), json!([repository_id]));
            let created = self.create_schedule(&Value::Object(create)).await?;
            created
                .get("schedule")
                .and_then(|schedule| js::get_str(schedule, "id"))
                .unwrap_or_default()
                .to_owned()
        };
        let configuration = pick_defined(dto, &["dataFolders", "backupConfiguration", "libraries"]);
        self.integration_immich_upsert(&repository_id, &schedule_id, &configuration)
            .await?;
        self.sync_immich_repository_paths(&repository_id, &configuration, immich)
            .await?;
        self.submit_structured_log(
            "Configured Immich integration",
            json!({ "repositoryId": repository_id, "scheduleId": schedule_id }),
        );
        self.publish(json!({ "type": "IntegrationUpdate", "integrations": self.get_integrations_config().await? }));
        Ok(json!({ "repositoryId": repository_id }))
    }

    pub async fn configure_immich_database_dump(&self, dto: &Value) -> FutoResult<()> {
        let Some(immich) = self.config().immich_integration else {
            return Err(FutoError::bad_request("Immich integration is not enabled."));
        };
        let partial = PartialDumpConfig {
            enabled: dto.get("enabled").cloned(),
            keep_last_amount: dto.get("keepLastAmount").cloned(),
        };
        (immich.hooks.configure_immich_database_dump)(partial).await
    }

    pub async fn enter_immich_maintenance_rollback(&self, dto: &Value) -> FutoResult<String> {
        let Some(immich) = self.config().immich_integration else {
            return Err(FutoError::bad_request("Immich integration is not enabled."));
        };
        let field = |key: &str| dto.get(key).filter(|value| !value.is_null()).map(js::to_string);
        (immich.hooks.enter_maintenance_rollback)(
            field("repositoryId").unwrap_or_default(),
            field("snapshotId").unwrap_or_default(),
            field("backupFileName"),
        )
        .await
    }

    async fn sync_immich_repository_paths(
        &self,
        repository_id: &str,
        configuration: &Value,
        immich: &ImmichIntegration,
    ) -> FutoResult<()> {
        let new_paths = self.get_immich_backup_paths(configuration, immich)?;
        let current_paths = self.repository_path_get(repository_id).await?;
        for path in current_paths.iter().filter(|path| !new_paths.contains(path)) {
            self.repository_path_delete(repository_id, path).await?;
        }
        for path in new_paths.iter().filter(|path| !current_paths.contains(path)) {
            self.repository_path_create(repository_id, path).await?;
        }
        Ok(())
    }

    fn get_immich_backup_paths(&self, configuration: &Value, immich: &ImmichIntegration) -> FutoResult<Vec<String>> {
        let mut paths: Vec<String> = Vec::new();
        let data_folders = configuration
            .get("dataFolders")
            .and_then(Value::as_array)
            .ok_or_else(|| FutoError::type_error("config.dataFolders is not iterable"))?;
        for folder in data_folders.iter().map(js::to_string) {
            if immich.data_folders.contains(&folder) {
                paths.push(node_join(&immich.data_path, &folder));
            }
        }
        if configuration.get("backupConfiguration").is_some_and(js::truthy) {
            paths.push(self.config().state_path.to_string_lossy().into_owned());
        }
        let selected = string_list(configuration.get("libraries"));
        for library in &immich.libraries {
            if selected.iter().any(|id| id == "all" || *id == library.id) {
                paths.extend(library.import_paths.iter().cloned());
            }
        }
        let mut unique: Vec<String> = Vec::new();
        for path in paths {
            if !unique.contains(&path) {
                unique.push(path);
            }
        }
        Ok(unique)
    }
}
