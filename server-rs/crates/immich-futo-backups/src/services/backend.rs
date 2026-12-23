use serde_json::{Value, json};

use crate::Orchestrator;
use crate::backends::Backend;
use crate::consts::REPOSITORY_DEFAULT_CLOUD_UUID;
use crate::enums::BackendType;
use crate::error::{FutoError, FutoResult};
use crate::js;

pub fn error_json(error: &FutoError) -> Value {
    match error {
        FutoError::Upstream(upstream) => json!({ "status": upstream.status, "data": upstream.data, "headers": {} }),
        FutoError::Http(_) => json!({
            "response": error.response_body().unwrap_or(Value::Null),
            "status": error.status(),
            "options": {},
            "message": error.message(),
            "name": error.name(),
        }),
        FutoError::Warnings(errors) => json!({ "errors": errors.iter().map(error_json).collect::<Vec<_>>() }),
        _ => json!({}),
    }
}

impl Orchestrator {
    pub async fn get_backends(&self) -> FutoResult<Value> {
        let rows = self.backend_repo_get_all().await?;
        let checks = rows.iter().map(|row| async move {
            let backend = row.backend()?;
            let status = match backend {
                Backend::Yucca(yucca) => yucca
                    .get_auth()
                    .await
                    .map(|auth| auth.get("email").cloned().filter(|email| !email.is_null())),
                other => other.check_online().await.map(|()| None),
            };
            let web_url = match backend {
                Backend::Yucca(yucca) => yucca.get_base_url().await.ok(),
                _ => None,
            };
            Ok::<_, FutoError>((status, web_url, backend.is_signed_out()))
        });
        let results = futures::future::join_all(checks).await;
        let mut backends = Vec::new();
        for (row, result) in rows.iter().zip(results) {
            let (status, web_url, signed_out) = result?;
            let configuration = &row.configuration;
            let kind = js::get_str(configuration, "type").unwrap_or_default();
            let description = if kind == BackendType::Yucca.as_str() {
                configuration
                    .get("url")
                    .filter(|url| js::truthy(url))
                    .cloned()
                    .unwrap_or_else(|| Value::String("FUTO Backups".to_owned()))
            } else if kind == BackendType::Local.as_str() {
                configuration.get("path").cloned().unwrap_or(Value::Null)
            } else {
                configuration.get("endpoint").cloned().unwrap_or(Value::Null)
            };
            let (email, error) = match status {
                Ok(email) => (email, None),
                Err(error) => (None, Some(error_json(&error))),
            };
            backends.push(js::object_skip_none(vec![
                ("id", Some(Value::String(row.id.clone()))),
                ("type", configuration.get("type").cloned()),
                ("description", Some(description).filter(|value| !value.is_null())),
                ("isOnline", Some(Value::Bool(error.is_none()))),
                ("signedOut", Some(Value::Bool(signed_out))),
                ("error", error),
                ("email", email),
                ("webUrl", web_url.map(Value::String)),
            ]));
        }
        Ok(json!({ "backends": backends }))
    }

    pub async fn is_cloud_feature_enabled(&self, feature: &str) -> FutoResult<bool> {
        let features = self.get_features().await?;
        Ok(features
            .get("features")
            .and_then(|features| features.get(feature))
            == Some(&Value::Bool(true)))
    }

    pub async fn get_features(&self) -> FutoResult<Value> {
        let cloud = self.backend_repo_get(REPOSITORY_DEFAULT_CLOUD_UUID).await?;
        match cloud.and_then(|row| row.backend) {
            Some(Backend::Yucca(yucca)) => Ok(json!({ "features": yucca.get_features().await? })),
            _ => Ok(json!({ "features": {} })),
        }
    }

    pub async fn get_usage(&self) -> FutoResult<Value> {
        let cloud = self.backend_repo_get(REPOSITORY_DEFAULT_CLOUD_UUID).await?;
        let Some(Backend::Yucca(yucca)) = cloud.and_then(|row| row.backend) else {
            return Ok(json!({ "billableBytes": 0 }));
        };
        let connections = yucca.get_connections().await?;
        let total = connections
            .get("connections")
            .and_then(Value::as_array)
            .map_or(0.0, |items| {
                items
                    .iter()
                    .map(|item| js::get_f64(item, "billableBytes").unwrap_or(f64::NAN))
                    .sum()
            });
        Ok(json!({ "billableBytes": js::num(total) }))
    }

    pub async fn create_local_backend(&self, dto: &Value) -> FutoResult<Value> {
        let mut configuration = serde_json::Map::new();
        configuration.insert("type".to_owned(), Value::String(BackendType::Local.as_str().to_owned()));
        if let Some(path) = dto.get("path") {
            configuration.insert("path".to_owned(), path.clone());
        }
        let row = self
            .backend_repo_update(&js::uuid_v4(), &Value::Object(configuration))
            .await?;
        let backend = js::object_skip_none(vec![
            ("type", Some(Value::String(BackendType::Local.as_str().to_owned()))),
            ("id", Some(Value::String(row.id.clone()))),
            ("description", dto.get("path").cloned()),
            ("isOnline", Some(Value::Bool(true))),
        ]);
        self.submit_structured_log(
            "Created backend",
            json!({ "backendId": row.id, "type": BackendType::Local.as_str() }),
        );
        self.publish(json!({ "type": "BackendCreate", "backend": backend }));
        Ok(json!({ "backend": backend }))
    }

    pub async fn get_backend_references(&self, id: &str) -> FutoResult<Value> {
        let (_, _, references, _) = self.collect_references(id).await?;
        Ok(references)
    }

    pub async fn delete_backend(&self, id: &str, dto: &Value, session: Option<&Value>) -> FutoResult<()> {
        self.with_immich_integration_lock(self.delete_backend_locked(id, dto, session))
            .await
    }

    async fn delete_backend_locked(&self, id: &str, dto: &Value, session: Option<&Value>) -> FutoResult<()> {
        let (backend, repositories, references, integration) = self.collect_references(id).await?;
        let delete_data = dto.get("deleteData").is_some_and(js::truthy);
        let detach_schedules = dto.get("detachSchedules").is_some_and(js::truthy);
        let detach_immich_integration = dto.get("detachImmichIntegration").is_some_and(js::truthy);
        if backend.is_yucca() && session.and_then(|session| session.get("apiKeyId")).is_some_and(js::truthy) {
            return Err(FutoError::forbidden(
                "Sign in to FUTO Backups to unlink the account; an API key cannot",
            ));
        }
        let references_immich_integration = references.get("immichIntegration") == Some(&Value::Bool(true));
        if references_immich_integration && !detach_immich_integration {
            return Err(FutoError::conflict(
                "The Immich integration backs up to this backend; move it to another backend first",
            ));
        }
        let immich_schedule_id = integration
            .as_ref()
            .filter(|_| references_immich_integration)
            .and_then(|integration| integration.get("scheduleId"))
            .cloned();
        let schedules = references
            .get("schedules")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        if !schedules.is_empty() && !detach_schedules {
            let names: Vec<String> = schedules
                .iter()
                .map(|schedule| format!("\"{}\"", js::to_string(schedule.get("name").unwrap_or(&Value::Null))))
                .collect();
            return Err(FutoError::conflict(format!(
                "Backend is used by backup schedules {}; detach them first",
                names.join(", ")
            )));
        }
        if delete_data && references.get("canDeleteData") != Some(&Value::Bool(true)) {
            return Err(FutoError::bad_request("This backend cannot delete repository data"));
        }
        if self.jobs_is_restoring_from_backend(id).await? {
            return Err(FutoError::conflict(
                "A restore from this backend is in progress; wait for it to finish",
            ));
        }
        if let Some(schedule_id) = immich_schedule_id.as_ref().filter(|schedule_id| js::truthy(schedule_id)) {
            self.integration_immich_delete().await?;
            self.remove_schedule(&js::to_string(schedule_id)).await?;
            self.publish(json!({ "type": "IntegrationUpdate", "integrations": self.get_integrations_config().await? }));
        }
        let repository_ids: Vec<String> = repositories
            .iter()
            .filter_map(|repository| js::get_str(repository, "id").map(str::to_owned))
            .collect();
        for schedule_ref in &schedules {
            let schedule_id = js::get_str(schedule_ref, "id").unwrap_or_default().to_owned();
            let Some(schedule) = self.schedule_repo_get(&schedule_id).await? else {
                continue;
            };
            let remaining: Vec<Value> = schedule
                .get("repositories")
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter(|id| !repository_ids.iter().any(|removed| Some(removed.as_str()) == id.as_str()))
                        .cloned()
                        .collect()
                })
                .unwrap_or_default();
            self.apply_schedule_update(&schedule_id, &json!({ "repositories": remaining }))
                .await?;
        }
        for repository in &repositories {
            let repository_id = js::get_str(repository, "id").unwrap_or_default().to_owned();
            self.jobs_cancel_all(&repository_id).await?;
            if delete_data {
                backend
                    .delete_repository(js::get_str(repository, "remoteId").unwrap_or_default())
                    .await?;
            }
            self.delete_repository(&repository_id).await?;
        }
        self.backend_repo_delete(id).await?;
        if let Backend::Yucca(yucca) = &backend
            && let Err(error) = yucca.logout().await
        {
            self.submit_structured_log("Unlink logout failed", json!({ "error": crate::cloud::error_value(&error) }));
        }
        self.submit_structured_log(
            "Deleted backend",
            json!({
                "backendId": id,
                "repositories": repositories.len(),
                "detachedSchedules": schedules.len(),
                "detachedImmichIntegration": immich_schedule_id.is_some(),
                "deleteData": dto.get("deleteData"),
            }),
        );
        self.publish(json!({ "type": "BackendDelete", "backendId": id }));
        Ok(())
    }

    async fn collect_references(&self, id: &str) -> FutoResult<(Backend, Vec<Value>, Value, Option<Value>)> {
        let row = self
            .backend_repo_get(id)
            .await?
            .ok_or_else(|| FutoError::not_found("Backend not found"))?;
        let backend = row.backend()?.clone();
        let repositories = self.repository_repo_get_by_backend(id).await?;
        let repository_ids: Vec<String> = repositories
            .iter()
            .filter_map(|repository| js::get_str(repository, "id").map(str::to_owned))
            .collect();
        let mut schedules = self.schedule_repo_get_by_repositories(&repository_ids).await?;
        let integration = self.integration_immich_get().await?;
        let immich_integration = integration
            .as_ref()
            .and_then(|integration| js::get_str(integration, "id"))
            .is_some_and(|integration_id| repository_ids.iter().any(|id| id == integration_id));
        if immich_integration {
            let integration_schedule = integration.as_ref().and_then(|integration| integration.get("scheduleId"));
            schedules.retain(|schedule| schedule.get("id") != integration_schedule);
        }
        let references = json!({
            "repositories": repositories
                .iter()
                .map(|repository| json!({
                    "id": repository.get("id"),
                    "name": repository.get("name").filter(|name| !name.is_null()).cloned().unwrap_or_else(|| Value::String("Unknown".to_owned())),
                }))
                .collect::<Vec<_>>(),
            "schedules": schedules,
            "immichIntegration": immich_integration,
            "canDeleteData": backend.is_delete_capable(),
        });
        Ok((backend, repositories, references, integration))
    }
}
