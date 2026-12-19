use std::path::{Component, Path, PathBuf};

use serde_json::{Value, json};

use crate::Orchestrator;
use crate::enums::{BootstrapStatus, JobName, TelemetryLevel};
use crate::error::{FutoError, FutoResult};
use crate::js;

fn normalize(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::ParentDir => {
                normalized.pop();
            }
            Component::CurDir => {}
            other => normalized.push(other.as_os_str()),
        }
    }
    normalized
}

fn node_resolve(base: &str, file: &str) -> String {
    let joined = if file.starts_with('/') {
        PathBuf::from(file)
    } else {
        let base = if base.starts_with('/') {
            PathBuf::from(base)
        } else {
            std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/")).join(base)
        };
        base.join(file)
    };
    normalize(&joined).to_string_lossy().into_owned()
}

fn node_dirname(path: &str) -> String {
    crate::services::repository::parent_dir(path)
}

impl Orchestrator {
    pub async fn onboarding_status(&self, session: Option<&Value>) -> FutoResult<Value> {
        let status = self.bootstrap_state.status();
        let configuration = self.session_cloud_configuration().await?;
        let requires_authentication = self.session_is_required(&configuration);
        let is_authenticated = session.is_some();
        if status != BootstrapStatus::Ready {
            let error = self.bootstrap_state.error().map(|error| Value::String(error.to_string()));
            return Ok(js::object_skip_none(vec![
                ("status", Some(Value::String(status.as_str().to_owned()))),
                ("error", error),
                ("hasTelemetry", Some(Value::String(TelemetryLevel::None.as_str().to_owned()))),
                ("requiresAuthentication", Some(Value::Bool(requires_authentication))),
                ("isAuthenticated", Some(Value::Bool(is_authenticated))),
                ("hasOnboardedKey", Some(Value::Bool(false))),
                ("hasBackend", Some(Value::Bool(false))),
                ("hasBackup", Some(Value::Bool(false))),
                ("hasSchedule", Some(Value::Bool(false))),
                ("hasSkippedExtraConfig", Some(Value::Bool(false))),
            ]));
        }
        let backends = self.backend_repo_get_all().await?;
        let repositories = self.repository_repo_get_all().await?;
        let schedules = self.schedule_repo_get_all().await?;
        let telemetry = if self.has_telemetry().await? {
            TelemetryLevel::Full
        } else {
            TelemetryLevel::None
        };
        Ok(js::object_skip_none(vec![
            ("status", Some(Value::String(BootstrapStatus::Ready.as_str().to_owned()))),
            ("hasTelemetry", Some(Value::String(telemetry.as_str().to_owned()))),
            ("requiresAuthentication", Some(Value::Bool(requires_authentication))),
            ("isAuthenticated", Some(Value::Bool(is_authenticated))),
            ("hasOnboardedKey", Some(Value::Bool(self.has_onboarded_key().await?))),
            ("hasBackend", Some(Value::Bool(!backends.is_empty()))),
            ("hasBackup", Some(Value::Bool(!repositories.is_empty()))),
            ("hasSchedule", Some(Value::Bool(!schedules.is_empty()))),
            ("hasSkippedExtraConfig", Some(Value::Bool(self.has_skipped_extra_config().await?))),
            ("restoreJobId", self.get_restore_job_id().await?.map(Value::String)),
        ]))
    }

    async fn get_restore_job_id(&self) -> FutoResult<Option<String>> {
        if let Some(active) = self.jobs_get_active(JobName::RepositoryRestoreFromPoint).await? {
            return Ok(js::get_str(&active, "id").map(str::to_owned));
        }
        if !self.has_restore_awaiting_continue().await? {
            return Ok(None);
        }
        let latest = self
            .job_repo_latest_by_name(JobName::RepositoryRestoreFromPoint.as_str())
            .await?;
        Ok(latest
            .filter(|job| matches!(js::get_str(job, "status"), Some("complete" | "warn")))
            .and_then(|job| js::get_str(&job, "id").map(str::to_owned)))
    }

    pub async fn continue_after_restore(&self) -> FutoResult<Value> {
        let restore = self.get_restore_awaiting_continue().await?;
        self.clear_restore_awaiting_continue().await?;
        let database_restored = restore
            .as_ref()
            .and_then(|restore| restore.get("databaseRestored"))
            .filter(|value| !value.is_null())
            .cloned()
            .unwrap_or(Value::Bool(false));
        Ok(json!({ "databaseRestored": database_restored }))
    }

    pub async fn current_recovery_key(&self) -> FutoResult<Value> {
        Ok(json!({ "recoveryKey": self.get_master_encryption_key().await? }))
    }

    pub async fn enable_telemetry_consent(&self) -> FutoResult<()> {
        self.enable_telemetry().await?;
        self.submit_structured_log("Telemetry consent granted", json!({}));
        Ok(())
    }

    pub fn report_bootstrap_error(&self) {
        let error = self
            .bootstrap_state
            .error()
            .map_or(Value::Null, |error| crate::cloud::error_value(&error));
        let data = js::object_skip_none(vec![("error", Some(error).filter(|value| !value.is_null()))]);
        self.submit_structured_log_with("Bootstrap error", data, true);
    }

    pub async fn get_file_listing(&self, path: Option<&str>) -> FutoResult<Value> {
        let path = path.unwrap_or("/").to_owned();
        let mut entries = tokio::fs::read_dir(&path).await?;
        let mut names = Vec::new();
        while let Some(entry) = entries.next_entry().await? {
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
        names.sort();
        let mut items = Vec::new();
        for name in names {
            let full = node_resolve(&path, &name);
            if let Ok(metadata) = tokio::fs::metadata(&full).await {
                items.push(json!({ "path": full, "isDirectory": metadata.is_dir() }));
            }
        }
        Ok(json!({ "parent": node_dirname(&path), "path": path, "items": items }))
    }

    pub async fn reset_orchestrator(&self) -> FutoResult<()> {
        if !self.config().development_mode {
            return Err(FutoError::bad_request("Not in development mode"));
        }
        crate::db::truncate_tables(&self.db).await?;
        self.bootstrap_application().await;
        Ok(())
    }
}
