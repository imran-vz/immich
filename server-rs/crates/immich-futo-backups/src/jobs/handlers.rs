use std::path::{Path, PathBuf};
use std::sync::Arc;

use futures::FutureExt;
use futures::future::BoxFuture;
use serde_json::{Map, Value, json};

use super::context::{JobContext, Transferred};
use super::state::{ExcludeInput, ExcludeLibrary, build_exclude_scopes, is_within};
use crate::Orchestrator;
use crate::backends::yucca::TrafficSource;
use crate::enums::JobName;
use crate::error::{FutoError, FutoResult};
use crate::js;
use crate::restic::{
    BackupRequest, ExcludeScope, LogFn, ResticErrorKind, RetentionPolicy,
    get_database_backup_file_name,
};
use crate::services::repository::{RepositoryRef, assert_writable, has_exclusions};

pub fn run(
    orchestrator: Orchestrator,
    name: String,
    data: Value,
    ctx: Arc<JobContext>,
) -> BoxFuture<'static, FutoResult<()>> {
    async move {
        match JobName::parse(&name) {
            Some(JobName::RepositoryBackup) => orchestrator.run_backup_job(&data, &ctx).await,
            Some(JobName::RepositoryPrune) => orchestrator.run_prune_job(&data, &ctx).await,
            Some(JobName::RepositoryRestore) => orchestrator.run_restore_job(&data, &ctx).await,
            Some(JobName::RepositoryRestoreFromPoint) => orchestrator.run_restore_from_point_job(&data, &ctx).await,
            Some(JobName::RepositorySnapshotForget) => orchestrator.run_snapshot_forget_job(&data, &ctx).await,
            Some(JobName::RepositorySyncMetrics) => orchestrator.run_sync_metrics_job(&data, &ctx).await,
            None => Err(FutoError::type_error(
                "Cannot destructure property 'handler' of 'this.handlers.get(...)' as it is undefined.",
            )),
        }
    }
    .boxed()
}

fn log_to(ctx: &Arc<JobContext>) -> LogFn {
    let ctx = ctx.clone();
    Box::new(move |event: &Value| ctx.log(event))
}

fn measure(ctx: &JobContext, traffic: Option<&TrafficSource>, key: &'static str) {
    if let Some(source) = traffic {
        let source = source.clone();
        let transferred: Transferred =
            Arc::new(move || source().and_then(|traffic| js::get_f64(&traffic, key)));
        ctx.measure_transfer(transferred);
    }
}

fn error_field(error: Option<&FutoError>) -> Option<Value> {
    error.map(crate::cloud::error_value)
}

fn data_str(data: &Value, key: &str) -> String {
    js::get_str(data, key).unwrap_or_default().to_owned()
}

fn string_list(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

async fn make_temp_dir() -> FutoResult<PathBuf> {
    const ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    loop {
        let suffix: String = rand::random::<[u8; 6]>()
            .iter()
            .map(|byte| char::from(ALPHABET[usize::from(*byte) % ALPHABET.len()]))
            .collect();
        let path = std::env::temp_dir().join(format!("yucca{suffix}"));
        match tokio::fs::create_dir(&path).await {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error.into()),
        }
    }
}

fn copy_recursive(source: &Path, destination: &Path) -> std::io::Result<()> {
    if source.to_string_lossy().ends_with(".sqlite3") {
        return Ok(());
    }
    let metadata = std::fs::symlink_metadata(source)?;
    if metadata.is_dir() {
        std::fs::create_dir_all(destination)?;
        for entry in std::fs::read_dir(source)? {
            let entry = entry?;
            copy_recursive(&entry.path(), &destination.join(entry.file_name()))?;
        }
        return Ok(());
    }
    if metadata.file_type().is_symlink() {
        let target = std::fs::read_link(source)?;
        let _ = std::fs::remove_file(destination);
        return std::os::unix::fs::symlink(target, destination);
    }
    std::fs::copy(source, destination)?;
    Ok(())
}

impl Orchestrator {
    async fn local_repository_or_throw(&self, repository_id: &str) -> FutoResult<Value> {
        let repository = self
            .repository_repo_get(repository_id)
            .await?
            .ok_or_else(|| FutoError::not_found("Repository not found locally"))?;
        assert_writable(&repository)?;
        Ok(repository)
    }

    async fn run_backup_job(&self, data: &Value, ctx: &Arc<JobContext>) -> FutoResult<()> {
        let repository_id = data_str(data, "repositoryId");
        let resumed = data
            .get("resumed")
            .filter(|value| !value.is_null())
            .cloned();
        self.submit_structured_log(
            "Running backup",
            js::object_skip_none(vec![
                ("repositoryId", Some(Value::String(repository_id.clone()))),
                ("resumed", resumed.clone()),
            ]),
        );
        if resumed.as_ref().is_some_and(js::truthy) {
            ctx.note("Resumed after interruption");
        }
        let repository = self.local_repository_or_throw(&repository_id).await?;
        let backend_id = data_str(&repository, "backendId");
        let remote_id = data_str(&repository, "remoteId");
        let retention_policy = repository
            .get("retentionPolicy")
            .filter(|value| !value.is_null())
            .cloned();
        let exclude_paths = string_list(repository.get("excludePaths"));
        let exclude_patterns = string_list(repository.get("excludePatterns"));
        let row = self.get_backend_or_throw(&backend_id).await?;
        let backend = row.backend()?.clone();
        backend.verify_session(Some(&ctx.signal)).await?;
        let parameters = self
            .get_restic_parameters(RepositoryRef::Local(&repository_id))
            .await?;
        measure(ctx, parameters.traffic.as_ref(), "uploadedBytes");
        let paths = self.repository_path_get(&repository_id).await?;
        if paths.is_empty() {
            return Err(FutoError::error("Missing configuration paths"));
        }
        let start_time = js::now_ms();
        if backend.is_metrics_capable() {
            backend.submit_metric_backup_start(&remote_id)?;
        }
        let mut prune_queued = false;
        let result = self
            .backup_body(
                &repository_id,
                &parameters,
                &paths,
                &exclude_paths,
                &exclude_patterns,
                retention_policy.as_ref(),
                ctx,
                &mut prune_queued,
            )
            .await;
        let error = result.err();
        let finalise = async {
            let last_backup_status = super::get_task_status(error.as_ref());
            #[allow(clippy::cast_precision_loss)]
            let last_backup_duration = (js::now_ms() - start_time) as f64;
            let mut additional = Map::new();
            additional.insert("lastBackup".to_owned(), Value::String(js::now_iso()));
            additional.insert(
                "lastBackupStatus".to_owned(),
                Value::String(last_backup_status.to_owned()),
            );
            additional.insert(
                "lastBackupDuration".to_owned(),
                js::num(last_backup_duration),
            );
            self.update_local_metrics(&repository_id, Some(additional), None, None)
                .await;
            if last_backup_status != "cancelled"
                && last_backup_status != "incomplete"
                && !prune_queued
            {
                self.jobs_queue(
                    JobName::RepositorySyncMetrics,
                    json!({ "repositoryId": repository_id }),
                )
                .await?;
            }
            self.submit_structured_log(
                "Backup finished",
                js::object_skip_none(vec![
                    ("repositoryId", Some(Value::String(repository_id.clone()))),
                    (
                        "lastBackupStatus",
                        Some(Value::String(last_backup_status.to_owned())),
                    ),
                    ("error", error_field(error.as_ref())),
                ]),
            );
            if backend.is_metrics_capable() {
                backend.submit_metric_backup_end(
                    &remote_id,
                    last_backup_status,
                    last_backup_duration,
                )?;
            }
            Ok::<(), FutoError>(())
        }
        .await;
        if let Err(finalise_error) = finalise {
            self.submit_structured_log(
                "Failed to finalise backup",
                json!({ "repositoryId": repository_id, "error": crate::cloud::error_value(&finalise_error) }),
            );
        }
        match error {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    #[allow(clippy::too_many_arguments)]
    async fn backup_body(
        &self,
        repository_id: &str,
        parameters: &crate::services::repository::ResticParameters,
        paths: &[String],
        exclude_paths: &[String],
        exclude_patterns: &[String],
        retention_policy: Option<&Value>,
        ctx: &Arc<JobContext>,
        prune_queued: &mut bool,
    ) -> FutoResult<()> {
        let mut warnings: Vec<FutoError> = Vec::new();
        let mut tags: Vec<String> = Vec::new();
        let config = self.config();
        let state_path = config.state_path.to_string_lossy().into_owned();
        let cache_path = config
            .cache_path
            .as_ref()
            .map(|path| path.to_string_lossy().into_owned());
        let integration = self.integration_immich_get().await?;
        let integration_id = integration
            .as_ref()
            .and_then(|value| js::get_str(value, "id"));
        let paths_include_state = paths.iter().any(|path| is_within(&state_path, path));
        let is_integration = integration_id == Some(repository_id);
        let dump_database = is_integration || paths_include_state;
        let libraries = match (&config.immich_integration, &integration) {
            (Some(state), Some(integration)) if is_integration => {
                let selected = string_list(
                    integration
                        .get("configuration")
                        .and_then(|configuration| configuration.get("libraries")),
                );
                state
                    .libraries
                    .iter()
                    .filter(|library| selected.iter().any(|id| id == "all" || *id == library.id))
                    .map(|library| ExcludeLibrary {
                        paths: library.import_paths.clone(),
                        patterns: library.exclusion_patterns.clone(),
                    })
                    .collect()
            }
            _ => Vec::new(),
        };
        let scoped_excludes = self.supports_scoped_excludes().await;
        if !scoped_excludes
            && has_exclusions(
                &json!({ "excludePaths": exclude_paths, "excludePatterns": exclude_patterns }),
            )
        {
            return Err(FutoError::scoped_excludes_unsupported());
        }
        let exclude_scopes: Vec<ExcludeScope> = build_exclude_scopes(ExcludeInput {
            paths,
            exclude_paths,
            exclude_patterns,
            libraries,
            cache_path,
            included_state_path: paths_include_state.then(|| state_path.clone()),
            skip_known_directories: scoped_excludes,
        })
        .into_iter()
        .map(|(paths, patterns)| ExcludeScope { paths, patterns })
        .collect();
        if let Some(hooks) = config.database_hooks.as_ref().filter(|_| dump_database) {
            self.submit_structured_log(
                "Creating database backup",
                json!({ "repositoryId": repository_id }),
            );
            match (hooks.dump)(ctx.signal.token()).await {
                Ok(file_name) => {
                    tags.push(format!("{}={file_name}", hooks.tag_name));
                    self.submit_structured_log(
                        "Created database backup",
                        json!({ "repositoryId": repository_id }),
                    );
                }
                Err(error) => {
                    self.submit_structured_log(
                        "Failed to create database backup",
                        json!({ "repositoryId": repository_id, "error": crate::cloud::error_value(&error) }),
                    );
                    warnings.push(FutoError::error(format!("Database dump failed: {error}")));
                }
            }
        }
        self.restic_unlock_all(&parameters.endpoint, &parameters.key, &parameters.placement)
            .await?;
        let parent = self
            .find_parent_snapshot(repository_id, parameters, ctx)
            .await?;
        let previous_bytes = parent
            .as_ref()
            .and_then(|(_, total)| *total)
            .filter(|total| *total != 0);
        if let Some(previous_bytes) = previous_bytes {
            #[allow(clippy::cast_precision_loss)]
            ctx.expect_total_bytes(previous_bytes as f64);
        }
        let summary = match self
            .restic_backup(BackupRequest {
                repository: &parameters.endpoint,
                password: &parameters.key,
                placement: &parameters.placement,
                paths: paths.to_vec(),
                log: Some(log_to(ctx)),
                signal: Some(ctx.signal.clone()),
                tags,
                parent: parent.map(|(id, _)| id),
                total_known: previous_bytes.is_some(),
                exclude_scopes,
            })
            .await
        {
            Ok(summary) => summary,
            Err(FutoError::Restic(error))
                if error.kind == ResticErrorKind::CouldNotReadSourceData =>
            {
                warnings.push(FutoError::Restic(error));
                None
            }
            Err(error) => return Err(error),
        };
        self.submit_structured_log(
            "Finished backup to primary backend",
            js::object_skip_none(vec![
                (
                    "repositoryId",
                    Some(Value::String(repository_id.to_owned())),
                ),
                ("summary", summary),
            ]),
        );
        if let Some(cleanup) = config
            .database_hooks
            .as_ref()
            .and_then(|hooks| hooks.cleanup.clone())
            .filter(|_| dump_database)
            && let Err(error) = cleanup().await
        {
            self.submit_structured_log(
                "Failed to clean up database backups",
                json!({ "repositoryId": repository_id, "error": crate::cloud::error_value(&error) }),
            );
            warnings.push(FutoError::error(format!(
                "Database backup cleanup failed: {error}"
            )));
        }
        if retention_policy.is_some_and(js::truthy) && warnings.is_empty() {
            self.jobs_queue(
                JobName::RepositoryPrune,
                json!({ "repositoryId": repository_id }),
            )
            .await?;
            *prune_queued = true;
        }
        if !warnings.is_empty() {
            return Err(FutoError::Warnings(warnings));
        }
        Ok(())
    }

    async fn find_parent_snapshot(
        &self,
        repository_id: &str,
        parameters: &crate::services::repository::ResticParameters,
        ctx: &JobContext,
    ) -> FutoResult<Option<(String, Option<i64>)>> {
        let Some((snapshot_id, total_bytes)) = self.job_repo_last_backup(repository_id).await?
        else {
            return Ok(None);
        };
        match self
            .restic_snapshot(
                &parameters.endpoint,
                &parameters.key,
                &parameters.placement,
                &snapshot_id,
                Some(ctx.signal.clone()),
            )
            .await
        {
            Ok(snapshots) => {
                if snapshots
                    .iter()
                    .any(|snapshot| js::get_str(snapshot, "id") == Some(&snapshot_id))
                {
                    return Ok(Some((snapshot_id, total_bytes)));
                }
                self.submit_structured_log(
                    "Previous snapshot no longer exists, choosing the parent by paths",
                    json!({ "repositoryId": repository_id, "snapshotId": snapshot_id }),
                );
            }
            Err(error) => {
                ctx.signal.check()?;
                self.submit_structured_log(
                    "Failed to look up the previous snapshot, choosing the parent by paths",
                    json!({
                        "repositoryId": repository_id,
                        "snapshotId": snapshot_id,
                        "error": crate::cloud::error_value(&error),
                    }),
                );
            }
        }
        Ok(None)
    }

    async fn run_prune_job(&self, data: &Value, ctx: &Arc<JobContext>) -> FutoResult<()> {
        let repository_id = data_str(data, "repositoryId");
        let repository = self.local_repository_or_throw(&repository_id).await?;
        let Some(retention_policy) = repository
            .get("retentionPolicy")
            .filter(|value| !value.is_null())
            .cloned()
        else {
            return Err(FutoError::error(
                "No retention policy configured for this repository",
            ));
        };
        self.submit_structured_log(
            "Running repository prune",
            json!({ "repositoryId": repository_id, "retentionPolicy": retention_policy }),
        );
        let parameters = self
            .get_restic_parameters(RepositoryRef::Local(&repository_id))
            .await?;
        let result = async {
            self.restic_unlock_all(&parameters.endpoint, &parameters.key, &parameters.placement)
                .await?;
            let groups = self
                .restic_forget_by_policy(
                    &parameters.endpoint,
                    &parameters.key,
                    &parameters.placement,
                    &RetentionPolicy::from_value(&retention_policy),
                    Some(ctx.signal.clone()),
                )
                .await?;
            ctx.log(&groups.unwrap_or(Value::Null));
            self.restic_prune(
                &parameters.endpoint,
                &parameters.key,
                &parameters.placement,
                Some(ctx.signal.clone()),
            )
            .await?;
            Ok::<(), FutoError>(())
        }
        .await;
        let error = result.err();
        self.jobs_queue(
            JobName::RepositorySyncMetrics,
            json!({ "repositoryId": repository_id }),
        )
        .await?;
        self.submit_structured_log(
            "Finished repository prune",
            js::object_skip_none(vec![
                ("repositoryId", Some(Value::String(repository_id.clone()))),
                ("error", error_field(error.as_ref())),
            ]),
        );
        match error {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    async fn run_restore_job(&self, data: &Value, ctx: &Arc<JobContext>) -> FutoResult<()> {
        let repository_id = data_str(data, "repositoryId");
        let snapshot_id = data_str(data, "snapshotId");
        self.submit_structured_log(
            "Running repository snapshot restore",
            json!({ "repositoryId": repository_id, "snapshotId": snapshot_id }),
        );
        let parameters = self
            .get_restic_parameters(RepositoryRef::Local(&repository_id))
            .await?;
        measure(ctx, parameters.traffic.as_ref(), "downloadedBytes");
        let options = data.get("options").cloned().unwrap_or(Value::Null);
        let result = if options.is_null() {
            Err(FutoError::type_error(
                "Cannot destructure property 'include' of 'undefined' as it is undefined.",
            ))
        } else {
            let include = options
                .get("include")
                .filter(|value| !value.is_null())
                .map(|value| string_list(Some(value)));
            let target = js::get_str(&options, "target").map(str::to_owned);
            self.restic_restore(
                &parameters.endpoint,
                &parameters.key,
                &parameters.placement,
                &snapshot_id,
                include,
                target,
                Some(log_to(ctx)),
                Some(ctx.signal.clone()),
            )
            .await
        };
        let (summary, error) = match result {
            Ok(summary) => (summary, None),
            Err(error) => (None, Some(error)),
        };
        self.submit_structured_log(
            "Finished repository snapshot restore",
            js::object_skip_none(vec![
                ("repositoryId", Some(Value::String(repository_id.clone()))),
                ("snapshotId", Some(Value::String(snapshot_id.clone()))),
                ("summary", summary),
                ("error", error_field(error.as_ref())),
            ]),
        );
        match error {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    async fn run_restore_from_point_job(
        &self,
        data: &Value,
        ctx: &Arc<JobContext>,
    ) -> FutoResult<()> {
        let repository_id = data_str(data, "repositoryId");
        let snapshot_id = data_str(data, "snapshotId");
        let backend_id = data_str(data, "backendId");
        self.submit_structured_log(
            "Running repository restore from point",
            json!({ "repositoryId": repository_id, "snapshotId": snapshot_id, "backendId": backend_id }),
        );
        let parameters = self
            .get_restic_parameters(RepositoryRef::Remote {
                backend_id: &backend_id,
                remote_id: &repository_id,
            })
            .await?;
        measure(ctx, parameters.traffic.as_ref(), "downloadedBytes");
        let options = data.get("options").cloned().unwrap_or(Value::Null);
        let mut summary = None;
        let result = async {
            if options.is_null() {
                return Err(FutoError::type_error(
                    "Cannot read properties of undefined (reading 'include')",
                ));
            }
            let include = options
                .get("include")
                .filter(|value| !value.is_null())
                .map(|value| string_list(Some(value)));
            summary = self
                .restic_restore(
                    &parameters.endpoint,
                    &parameters.key,
                    &parameters.placement,
                    &snapshot_id,
                    include,
                    None,
                    Some(log_to(ctx)),
                    Some(ctx.signal.clone()),
                )
                .await?;
            let mut database_restored = false;
            if let Some(yucca_config) = options.get("yuccaConfig").filter(|value| js::truthy(value))
            {
                let yucca_config = js::to_string(yucca_config);
                let target = make_temp_dir().await?;
                self.restic_restore(
                    &parameters.endpoint,
                    &parameters.key,
                    &parameters.placement,
                    &snapshot_id,
                    Some(vec![yucca_config.clone()]),
                    Some(target.to_string_lossy().into_owned()),
                    Some(log_to(ctx)),
                    Some(ctx.signal.clone()),
                )
                .await?;
                let state_path = self.config().state_path;
                let restored_state = target.join(yucca_config.trim_start_matches('/'));
                tokio::task::spawn_blocking(move || copy_recursive(&restored_state, &state_path))
                    .await
                    .map_err(FutoError::internal)??;
                if let Some(hooks) = self.config().database_hooks {
                    let snapshots = self
                        .restic_snapshot(
                            &parameters.endpoint,
                            &parameters.key,
                            &parameters.placement,
                            &snapshot_id,
                            Some(ctx.signal.clone()),
                        )
                        .await?;
                    let tags = snapshots.first().and_then(|snapshot| snapshot.get("tags"));
                    if let Some(file_name) = get_database_backup_file_name(tags, &hooks.tag_name) {
                        let restore = hooks.restore.clone();
                        self.with_leadership_paused(restore(file_name)).await?;
                        database_restored = true;
                        self.jobs_persist_running().await?;
                        self.bootstrap_application().await;
                    }
                }
            }
            self.config_set_restore_awaiting_continue(database_restored)
                .await?;
            Ok::<(), FutoError>(())
        }
        .await;
        let error = result.err();
        self.submit_structured_log(
            "Finished repository restore from point",
            js::object_skip_none(vec![
                ("repositoryId", Some(Value::String(repository_id.clone()))),
                ("snapshotId", Some(Value::String(snapshot_id.clone()))),
                ("summary", summary),
                ("error", error_field(error.as_ref())),
            ]),
        );
        match error {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    async fn run_snapshot_forget_job(&self, data: &Value, ctx: &Arc<JobContext>) -> FutoResult<()> {
        let repository_id = data_str(data, "repositoryId");
        let snapshot_id = data_str(data, "snapshotId");
        self.submit_structured_log(
            "Running repository snapshot forget",
            json!({ "repositoryId": repository_id, "snapshotId": snapshot_id }),
        );
        self.local_repository_or_throw(&repository_id).await?;
        let parameters = self
            .get_restic_parameters(RepositoryRef::Local(&repository_id))
            .await?;
        let result = async {
            self.restic_unlock_all(&parameters.endpoint, &parameters.key, &parameters.placement)
                .await?;
            self.restic_forget(
                &parameters.endpoint,
                &parameters.key,
                &parameters.placement,
                &snapshot_id,
                true,
                Some(ctx.signal.clone()),
            )
            .await?;
            Ok::<(), FutoError>(())
        }
        .await;
        let error = result.err();
        self.submit_structured_log(
            "Finished repository snapshot forget",
            js::object_skip_none(vec![
                ("repositoryId", Some(Value::String(repository_id.clone()))),
                ("snapshotId", Some(Value::String(snapshot_id.clone()))),
                ("error", error_field(error.as_ref())),
            ]),
        );
        if let Some(error) = error {
            return Err(error);
        }
        self.jobs_queue(
            JobName::RepositorySyncMetrics,
            json!({ "repositoryId": repository_id }),
        )
        .await?;
        Ok(())
    }

    async fn run_sync_metrics_job(&self, data: &Value, ctx: &Arc<JobContext>) -> FutoResult<()> {
        let repository_id = data_str(data, "repositoryId");
        let parameters = self
            .get_restic_parameters(RepositoryRef::Local(&repository_id))
            .await?;
        self.update_local_metrics(
            &repository_id,
            None,
            Some(&parameters),
            Some(ctx.signal.clone()),
        )
        .await;
        ctx.signal.check()
    }
}
