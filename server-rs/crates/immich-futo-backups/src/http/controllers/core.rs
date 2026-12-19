use futures::future::BoxFuture;
use http::header::{CONTENT_DISPOSITION, CONTENT_TYPE, HeaderValue};
use http::{Method, StatusCode};
use immich_services::file_response::{CacheControl, FileRequest, ImmichFileResponse, send_file};
use serde_json::{Value, json};

use crate::error::{FutoError, FutoResult};
use crate::http::{HandlerResult, HttpRequest, Reply, Route, route};

type Future<'a> = BoxFuture<'a, HandlerResult>;

const COOKIE_VALUE: &percent_encoding::AsciiSet = &percent_encoding::NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'!')
    .remove(b'~')
    .remove(b'*')
    .remove(b'\'')
    .remove(b'(')
    .remove(b')');

fn query_value(request: &HttpRequest, name: &str) -> Option<String> {
    request
        .query
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.clone())
}

fn required_body(request: &HttpRequest) -> FutoResult<Value> {
    request
        .body
        .clone()
        .ok_or_else(|| FutoError::type_error("Cannot read properties of undefined"))
}

fn body_object(request: &HttpRequest) -> Value {
    match request.body() {
        Value::Null => json!({}),
        other => other,
    }
}

fn get_backends(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move { Ok(Reply::Json(request.orchestrator.get_backends().await?)) })
}

fn get_usage(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move { Ok(Reply::Json(request.orchestrator.get_usage().await?)) })
}

fn get_features(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move { Ok(Reply::Json(request.orchestrator.get_features().await?)) })
}

fn create_local_backend(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let body = required_body(request)?;
        Ok(Reply::Json(
            request.orchestrator.create_local_backend(&body).await?,
        ))
    })
}

fn get_backend_references(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let id = request.param("id");
        Ok(Reply::Json(
            request.orchestrator.get_backend_references(&id).await?,
        ))
    })
}

fn delete_backend(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let id = request.param("id");
        let body = required_body(request)?;
        request
            .orchestrator
            .delete_backend(&id, &body, None)
            .await?;
        Ok(Reply::Empty)
    })
}

fn get_config(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move { Ok(Reply::Json(request.orchestrator.get_config().await?)) })
}

fn update_config(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let body = required_body(request)?;
        Ok(Reply::Json(
            request.orchestrator.update_config_dto(&body).await?,
        ))
    })
}

fn reset_orchestrator(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        request.orchestrator.reset_orchestrator().await?;
        Ok(Reply::Empty)
    })
}

fn get_file_listing(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let path = query_value(request, "path");
        Ok(Reply::Json(
            request
                .orchestrator
                .get_file_listing(path.as_deref())
                .await?,
        ))
    })
}

fn get_integrations(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        Ok(Reply::Json(
            request.orchestrator.get_integrations_config().await?,
        ))
    })
}

fn get_immich_backup_status(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        Ok(Reply::Json(
            request.orchestrator.get_immich_backup_status().await?,
        ))
    })
}

fn configure_immich_integration(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let body = required_body(request)?;
        Ok(Reply::Json(
            request
                .orchestrator
                .configure_immich_integration(&body)
                .await?,
        ))
    })
}

fn ignore_immich_database_dump_warning(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        request
            .orchestrator
            .ignore_immich_database_dump_warning()
            .await?;
        Ok(Reply::Empty)
    })
}

fn configure_immich_database_dump(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let body = body_object(request);
        request
            .orchestrator
            .configure_immich_database_dump(&body)
            .await?;
        Ok(Reply::Empty)
    })
}

fn start_immich_rollback(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let body = required_body(request)?;
        let jwt = request
            .orchestrator
            .enter_immich_maintenance_rollback(&body)
            .await?;
        let encoded = percent_encoding::utf8_percent_encode(&jwt, COOKIE_VALUE);
        request.append_cookie(&format!(
            "{}={encoded}; Path=/",
            crate::enums::IMMICH_MAINTENANCE_TOKEN_COOKIE
        ));
        Ok(Reply::Empty)
    })
}

fn get_jobs(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let jobs: Vec<Value> = match query_value(request, "repositoryId") {
            Some(repository_id) => request
                .orchestrator
                .job_repo_get_all(&repository_id)
                .await?
                .iter()
                .map(crate::repos::job::to_job_dto)
                .collect(),
            None => {
                return Err(FutoError::error(
                    "UNDEFINED_VALUE: Undefined values are not allowed",
                ));
            }
        };
        Ok(Reply::Json(json!({ "jobs": jobs })))
    })
}

fn get_job(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let id = request.param("id");
        let job = request
            .orchestrator
            .jobs_get(&id)
            .await?
            .ok_or_else(|| FutoError::not_found("Job not found"))?;
        Ok(Reply::Json(job))
    })
}

fn cancel_job(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let id = request.param("id");
        request.orchestrator.jobs_cancel(&id).await?;
        Ok(Reply::Empty)
    })
}

async fn send_log(
    request: &HttpRequest,
    path: std::path::PathBuf,
    filename: String,
) -> HandlerResult {
    if tokio::fs::metadata(&path).await.is_err() {
        return Err(FutoError::not_found("Log file not found"));
    }
    let file = ImmichFileResponse {
        path: path.to_string_lossy().into_owned(),
        content_type: "application/jsonl".to_owned(),
        cache_control: CacheControl::None,
        file_name: None,
    };
    let file_request = FileRequest {
        method: &request.method,
        headers: &request.headers,
    };
    let mut response = match send_file(file_request, file).await {
        Ok(response) => response,
        Err(_) => return Err(FutoError::not_found("Log file not found")),
    };
    if let Ok(value) = HeaderValue::from_str(&format!("attachment; filename=\"{filename}\"")) {
        response.headers_mut().insert(CONTENT_DISPOSITION, value);
    }
    if response.status() != StatusCode::OK && response.status() != StatusCode::PARTIAL_CONTENT {
        return Ok(Reply::Raw(response));
    }
    response
        .headers_mut()
        .insert(CONTENT_TYPE, HeaderValue::from_static("application/jsonl"));
    Ok(Reply::Raw(response))
}

fn download_job_log(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let id = request.param("id");
        let path = request
            .orchestrator
            .jobs_get_log_file_path(&id)
            .await?
            .ok_or_else(|| FutoError::not_found("Job not found"))?;
        send_log(request, path, format!("{id}.jsonl")).await
    })
}

fn download_job_support_log(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let id = request.param("id");
        let path = request
            .orchestrator
            .jobs_get_log_file_path(&id)
            .await?
            .ok_or_else(|| FutoError::not_found("Job not found"))?;
        let support = crate::cloud::support_mode::support_log_file_path(&path.to_string_lossy());
        send_log(
            request,
            std::path::PathBuf::from(support),
            format!("{id}.support.jsonl"),
        )
        .await
    })
}

fn onboarding_status(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        Ok(Reply::Json(
            request.orchestrator.onboarding_status(None).await?,
        ))
    })
}

fn current_recovery_key(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        Ok(Reply::Json(
            request.orchestrator.current_recovery_key().await?,
        ))
    })
}

fn import_recovery_key(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let body = required_body(request)?;
        let key = body.get("recoveryKey").cloned().unwrap_or(Value::Null);
        request
            .orchestrator
            .config_set(
                crate::enums::ConfigurationKey::EncryptionKey,
                &json!({ "key": key }),
            )
            .await?;
        Ok(Reply::Empty)
    })
}

fn confirm_recovery_key(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        request.orchestrator.confirm_key_onboarded().await?;
        Ok(Reply::Empty)
    })
}

fn skip_onboarding_extra_config(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        request.orchestrator.skip_extra_config().await?;
        Ok(Reply::Empty)
    })
}

fn enable_telemetry(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        request.orchestrator.enable_telemetry_consent().await?;
        Ok(Reply::Empty)
    })
}

fn continue_after_restore(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        Ok(Reply::Json(
            request.orchestrator.continue_after_restore().await?,
        ))
    })
}

fn report_error(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        request.orchestrator.report_bootstrap_error();
        Ok(Reply::Empty)
    })
}

fn create_repository(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let body = required_body(request)?;
        let backend = query_value(request, "backend");
        Ok(Reply::Json(
            request
                .orchestrator
                .create_repository(&body, backend)
                .await?,
        ))
    })
}

fn get_repositories(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let repositories = request.orchestrator.get_repositories().await?;
        Ok(Reply::Json(json!({ "repositories": repositories })))
    })
}

fn inspect_repositories(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let backend = query_value(request, "backend");
        Ok(Reply::Json(
            request
                .orchestrator
                .inspect_repositories(backend.as_deref())
                .await?,
        ))
    })
}

fn update_repository(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let id = request.param("id");
        let body = required_body(request)?;
        let backend = query_value(request, "backend");
        Ok(Reply::Json(
            request
                .orchestrator
                .update_repository(&id, &body, backend)
                .await?,
        ))
    })
}

fn delete_repository(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let id = request.param("id");
        request.orchestrator.delete_repository(&id).await?;
        Ok(Reply::Empty)
    })
}

fn sync_repository_deletion(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let id = request.param("id");
        Ok(Reply::Json(request.orchestrator.sync_deletion(&id).await?))
    })
}

fn create_backup(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let id = request.param("id");
        Ok(Reply::Json(request.orchestrator.create_backup(&id).await?))
    })
}

fn check_import_repository(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let id = request.param("id");
        let backend = query_value(request, "backend").unwrap_or_default();
        Ok(Reply::Json(
            request
                .orchestrator
                .check_import_repository(&id, &backend)
                .await?,
        ))
    })
}

fn import_repository(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let id = request.param("id");
        let backend = query_value(request, "backend").unwrap_or_default();
        let body = required_body(request)?;
        Ok(Reply::Json(
            request
                .orchestrator
                .import_repository(&id, &backend, &body)
                .await?,
        ))
    })
}

fn reconfigure_repository_primary_backend(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let id = request.param("id");
        if request.body.is_none() {
            request
                .orchestrator
                .repository_repo_get(&id)
                .await?
                .ok_or_else(|| FutoError::not_found("Repository not found locally"))?;
        }
        let body = required_body(request)?;
        Ok(Reply::Json(
            request
                .orchestrator
                .reconfigure_repository_primary_backend(&id, &body)
                .await?,
        ))
    })
}

fn get_snapshots(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let id = request.param("id");
        Ok(Reply::Json(request.orchestrator.get_snapshots(&id).await?))
    })
}

fn prune_repository(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let id = request.param("id");
        Ok(Reply::Json(
            request.orchestrator.prune_repository(&id).await?,
        ))
    })
}

fn restore_snapshot(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let id = request.param("id");
        let snapshot = request.param("snapshot");
        let body = request.body();
        Ok(Reply::Json(
            request
                .orchestrator
                .restore_snapshot(&id, &snapshot, &body)
                .await?,
        ))
    })
}

fn restore_from_point(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let id = request.param("id");
        let snapshot = request.param("snapshot");
        let backend = query_value(request, "backend").unwrap_or_default();
        let body = request.body();
        Ok(Reply::Json(
            request
                .orchestrator
                .restore_from_point(&id, &snapshot, &backend, &body)
                .await?,
        ))
    })
}

fn forget_snapshot(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let id = request.param("id");
        let snapshot = request.param("snapshot");
        request.orchestrator.forget_snapshot(&id, &snapshot).await?;
        Ok(Reply::Empty)
    })
}

fn get_snapshot_listing(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let id = request.param("id");
        let snapshot = request.param("snapshot");
        let query = request.query_object();
        Ok(Reply::Json(
            request
                .orchestrator
                .get_snapshot_listing(&id, &snapshot, &query)
                .await?,
        ))
    })
}

fn create_schedule(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let body = required_body(request)?;
        Ok(Reply::Json(
            request.orchestrator.create_schedule(&body).await?,
        ))
    })
}

fn get_schedules(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move { Ok(Reply::Json(request.orchestrator.get_schedules().await?)) })
}

fn update_schedule(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let id = request.param("id");
        let body = required_body(request)?;
        Ok(Reply::Json(
            request.orchestrator.update_schedule(&id, &body).await?,
        ))
    })
}

fn remove_schedule(request: &mut HttpRequest) -> Future<'_> {
    Box::pin(async move {
        let id = request.param("id");
        request.orchestrator.remove_schedule(&id).await?;
        Ok(Reply::Empty)
    })
}

pub fn routes() -> Vec<Route> {
    vec![
        route(
            Method::GET,
            "/futo-backups/backend",
            "getBackends",
            get_backends,
        ),
        route(
            Method::GET,
            "/futo-backups/backend/usage",
            "getUsage",
            get_usage,
        ),
        route(
            Method::GET,
            "/futo-backups/backend/features",
            "getFeatures",
            get_features,
        ),
        route(
            Method::POST,
            "/futo-backups/backend/local",
            "createLocalBackend",
            create_local_backend,
        ),
        route(
            Method::GET,
            "/futo-backups/backend/:id/references",
            "getBackendReferences",
            get_backend_references,
        ),
        route(
            Method::DELETE,
            "/futo-backups/backend/:id",
            "deleteBackend",
            delete_backend,
        )
        .status(204),
        route(Method::GET, "/futo-backups/config", "getConfig", get_config),
        route(
            Method::PUT,
            "/futo-backups/config",
            "updateConfig",
            update_config,
        ),
        route(
            Method::POST,
            "/futo-backups/debug/reset",
            "resetOrchestrator",
            reset_orchestrator,
        ),
        route(
            Method::GET,
            "/futo-backups/fs",
            "getFileListing",
            get_file_listing,
        ),
        route(
            Method::GET,
            "/futo-backups/integrations",
            "getIntegrations",
            get_integrations,
        ),
        route(
            Method::GET,
            "/futo-backups/integrations/immich/status",
            "getImmichBackupStatus",
            get_immich_backup_status,
        ),
        route(
            Method::POST,
            "/futo-backups/integrations/immich",
            "configureImmichIntegration",
            configure_immich_integration,
        ),
        route(
            Method::POST,
            "/futo-backups/integrations/immich/database-dump/ignore-warning",
            "ignoreImmichDatabaseDumpWarning",
            ignore_immich_database_dump_warning,
        ),
        route(
            Method::POST,
            "/futo-backups/integrations/immich/database-dump",
            "configureImmichDatabaseDump",
            configure_immich_database_dump,
        ),
        route(
            Method::POST,
            "/futo-backups/integrations/immich/rollback",
            "startImmichRollback",
            start_immich_rollback,
        ),
        route(Method::GET, "/futo-backups/jobs", "getJobs", get_jobs),
        route(Method::GET, "/futo-backups/jobs/:id", "getJob", get_job),
        route(
            Method::DELETE,
            "/futo-backups/jobs/:id",
            "cancelJob",
            cancel_job,
        )
        .status(204),
        route(
            Method::GET,
            "/futo-backups/jobs/:id/download",
            "downloadJobLog",
            download_job_log,
        ),
        route(
            Method::GET,
            "/futo-backups/jobs/:id/support-log/download",
            "downloadJobSupportLog",
            download_job_support_log,
        ),
        route(
            Method::GET,
            "/futo-backups/onboarding",
            "onboardingStatus",
            onboarding_status,
        ),
        route(
            Method::GET,
            "/futo-backups/onboarding/recovery-key",
            "currentRecoveryKey",
            current_recovery_key,
        ),
        route(
            Method::PUT,
            "/futo-backups/onboarding/recovery-key",
            "importRecoveryKey",
            import_recovery_key,
        ),
        route(
            Method::POST,
            "/futo-backups/onboarding/recovery-key",
            "confirmRecoveryKey",
            confirm_recovery_key,
        ),
        route(
            Method::POST,
            "/futo-backups/onboarding/skip",
            "skipOnboardingExtraConfig",
            skip_onboarding_extra_config,
        ),
        route(
            Method::POST,
            "/futo-backups/onboarding/telemetry",
            "enableTelemetry",
            enable_telemetry,
        ),
        route(
            Method::POST,
            "/futo-backups/onboarding/restore/continue",
            "continueAfterRestore",
            continue_after_restore,
        ),
        route(
            Method::POST,
            "/futo-backups/onboarding/report-error",
            "reportError",
            report_error,
        ),
        route(
            Method::POST,
            "/futo-backups/repository",
            "createRepository",
            create_repository,
        ),
        route(
            Method::GET,
            "/futo-backups/repository",
            "getRepositories",
            get_repositories,
        ),
        route(
            Method::GET,
            "/futo-backups/repository/inspect",
            "inspectRepositories",
            inspect_repositories,
        ),
        route(
            Method::PATCH,
            "/futo-backups/repository/:id",
            "updateRepository",
            update_repository,
        ),
        route(
            Method::DELETE,
            "/futo-backups/repository/:id",
            "deleteRepository",
            delete_repository,
        ),
        route(
            Method::POST,
            "/futo-backups/repository/:id/sync-deletion",
            "syncRepositoryDeletion",
            sync_repository_deletion,
        ),
        route(
            Method::POST,
            "/futo-backups/repository/:id",
            "createBackup",
            create_backup,
        ),
        route(
            Method::GET,
            "/futo-backups/repository/:id/import",
            "checkImportRepository",
            check_import_repository,
        ),
        route(
            Method::POST,
            "/futo-backups/repository/:id/import",
            "importRepository",
            import_repository,
        ),
        route(
            Method::PUT,
            "/futo-backups/repository/:id/backend",
            "reconfigureRepositoryPrimaryBackend",
            reconfigure_repository_primary_backend,
        ),
        route(
            Method::GET,
            "/futo-backups/repository/:id/snapshots",
            "getSnapshots",
            get_snapshots,
        ),
        route(
            Method::POST,
            "/futo-backups/repository/:id/snapshots/prune",
            "pruneRepository",
            prune_repository,
        ),
        route(
            Method::POST,
            "/futo-backups/repository/:id/snapshots/:snapshot",
            "restoreSnapshot",
            restore_snapshot,
        ),
        route(
            Method::POST,
            "/futo-backups/repository/:id/snapshots/:snapshot/restore-from-point",
            "restoreFromPoint",
            restore_from_point,
        ),
        route(
            Method::DELETE,
            "/futo-backups/repository/:id/snapshots/:snapshot",
            "forgetSnapshot",
            forget_snapshot,
        ),
        route(
            Method::GET,
            "/futo-backups/repository/:id/snapshots/:snapshot/listing",
            "getSnapshotListing",
            get_snapshot_listing,
        ),
        route(
            Method::POST,
            "/futo-backups/schedule",
            "createSchedule",
            create_schedule,
        ),
        route(
            Method::GET,
            "/futo-backups/schedule",
            "getSchedules",
            get_schedules,
        ),
        route(
            Method::PATCH,
            "/futo-backups/schedule/:id",
            "updateSchedule",
            update_schedule,
        ),
        route(
            Method::DELETE,
            "/futo-backups/schedule/:id",
            "removeSchedule",
            remove_schedule,
        ),
    ]
}
