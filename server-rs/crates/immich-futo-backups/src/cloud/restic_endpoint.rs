use std::cmp::Ordering as CmpOrdering;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use futures::future::BoxFuture;
use http::Method;
use serde_json::{Map, Value, json};
use sqlx::Row;
use tokio::task::JoinHandle;

use super::proxy::ResticProxy;
use super::util::{CloudBackend, pg_text, prop, random_base64url, sha256_hex, template};
use crate::Orchestrator;
use crate::backends::YuccaBackend;
use crate::consts::REPOSITORY_DEFAULT_CLOUD_UUID;
use crate::error::{FutoError, FutoResult};
use crate::http::{HandlerResult, HttpRequest, Reply, Route, route};
use crate::js;

const RETRY_INITIAL_DELAY_MS: u64 = 5000;
const RETRY_MAX_DELAY_MS: u64 = 5 * 60 * 1000;
macro_rules! columns {
    () => {
        r#""id"::text AS "id", "name", "secretHash", "remoteId", "appendOnly", "createdAt""#
    };
}

pub struct ResticEndpointState {
    syncing: tokio::sync::Mutex<()>,
    creating: tokio::sync::Mutex<()>,
    watched: Mutex<Option<Arc<ResticProxy>>>,
    retry: Mutex<Option<JoinHandle<()>>>,
    retry_delay_ms: AtomicU64,
    stopping: AtomicBool,
}

impl Default for ResticEndpointState {
    fn default() -> Self {
        Self {
            syncing: tokio::sync::Mutex::new(()),
            creating: tokio::sync::Mutex::new(()),
            watched: Mutex::new(None),
            retry: Mutex::new(None),
            retry_delay_ms: AtomicU64::new(RETRY_INITIAL_DELAY_MS),
            stopping: AtomicBool::new(false),
        }
    }
}

impl ResticEndpointState {
    fn watched(&self) -> Option<Arc<ResticProxy>> {
        self.watched.lock().ok().and_then(|watched| watched.clone())
    }

    fn is_stopping(&self) -> bool {
        self.stopping.load(Ordering::SeqCst)
    }
}

#[derive(Clone, Debug)]
pub struct EndpointRow {
    pub id: String,
    pub name: String,
    pub secret_hash: String,
    pub remote_id: String,
    pub append_only: bool,
    pub created_at: DateTime<Utc>,
}

fn to_row(row: &sqlx::postgres::PgRow) -> FutoResult<EndpointRow> {
    Ok(EndpointRow {
        id: row.try_get("id")?,
        name: row.try_get("name")?,
        secret_hash: row.try_get("secretHash")?,
        remote_id: row.try_get("remoteId")?,
        append_only: row.try_get("appendOnly")?,
        created_at: row.try_get("createdAt")?,
    })
}

pub fn to_dto(endpoint: &EndpointRow, size_bytes: Option<Value>) -> Value {
    let mut dto = json!({
        "id": endpoint.id,
        "name": endpoint.name,
        "appendOnly": endpoint.append_only,
        "repositoryId": endpoint.remote_id,
        "createdAt": js::iso(endpoint.created_at),
    });
    if let (Some(size_bytes), Some(object)) = (size_bytes, dto.as_object_mut()) {
        object.insert("sizeBytes".to_owned(), size_bytes);
    }
    dto
}

fn strict_equals(left: Option<&Value>, right: Option<&Value>) -> bool {
    match (left, right) {
        (None, None) => true,
        (Some(Value::Object(_) | Value::Array(_)), _)
        | (_, Some(Value::Object(_) | Value::Array(_))) => false,
        (Some(left), Some(right)) => left == right,
        _ => false,
    }
}

fn locale_compare(left: &str, right: &str) -> CmpOrdering {
    left.to_lowercase()
        .cmp(&right.to_lowercase())
        .then_with(|| right.cmp(left))
}

pub fn sort_attachable(repositories: &mut [Value]) {
    repositories.sort_by(|a, b| {
        let a_this = a
            .get("thisInstance")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let b_this = b
            .get("thisInstance")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        b_this
            .cmp(&a_this)
            .then_with(|| locale_compare(&template(a.get("name")), &template(b.get("name"))))
    });
}

fn bad_gateway(message: &str) -> FutoError {
    FutoError::named_http(502, "BadGatewayException", message)
}

fn destructure<'a>(value: &'a Value, key: &str) -> FutoResult<Option<&'a Value>> {
    if value.is_null() {
        return Err(FutoError::type_error(format!(
            "Cannot destructure property '{key}' of '(intermediate value)' as it is null."
        )));
    }
    Ok(value.get(key))
}

fn as_array<'a>(value: Option<&'a Value>, key: &str) -> FutoResult<&'a Vec<Value>> {
    value
        .and_then(Value::as_array)
        .ok_or_else(|| FutoError::type_error(format!("{key}.map is not a function")))
}

impl Orchestrator {
    pub async fn restic_endpoint_repo_create(
        &self,
        name: Option<String>,
        secret_hash: &str,
        remote_id: Option<String>,
        append_only: Option<bool>,
    ) -> FutoResult<EndpointRow> {
        let row = sqlx::query(concat!(
            r#"INSERT INTO futo_backups_restic_endpoints ("name", "secretHash", "remoteId", "appendOnly") VALUES ($1, $2, $3, $4) RETURNING "#,
            columns!()
        ))
            .bind(name)
            .bind(secret_hash)
            .bind(remote_id)
            .bind(append_only)
            .fetch_one(&self.db)
            .await?;
        to_row(&row)
    }

    pub async fn restic_endpoint_repo_get(&self, id: &str) -> FutoResult<Option<EndpointRow>> {
        let row = sqlx::query(concat!(
            "SELECT ",
            columns!(),
            r#" FROM futo_backups_restic_endpoints WHERE "id" = $1::uuid"#
        ))
        .bind(id)
        .fetch_optional(&self.db)
        .await?;
        row.as_ref().map(to_row).transpose()
    }

    pub async fn restic_endpoint_repo_get_by_name(
        &self,
        name: Option<String>,
    ) -> FutoResult<Option<EndpointRow>> {
        let row = sqlx::query(concat!(
            "SELECT ",
            columns!(),
            r#" FROM futo_backups_restic_endpoints WHERE "name" = $1"#
        ))
        .bind(name)
        .fetch_optional(&self.db)
        .await?;
        row.as_ref().map(to_row).transpose()
    }

    pub async fn restic_endpoint_repo_get_by_remote_id(
        &self,
        remote_id: Option<String>,
    ) -> FutoResult<Option<EndpointRow>> {
        let row = sqlx::query(concat!(
            "SELECT ",
            columns!(),
            r#" FROM futo_backups_restic_endpoints WHERE "remoteId" = $1"#
        ))
        .bind(remote_id)
        .fetch_optional(&self.db)
        .await?;
        row.as_ref().map(to_row).transpose()
    }

    pub async fn restic_endpoint_repo_get_all(&self) -> FutoResult<Vec<EndpointRow>> {
        let rows = sqlx::query(concat!(
            "SELECT ",
            columns!(),
            r#" FROM futo_backups_restic_endpoints ORDER BY "createdAt""#
        ))
        .fetch_all(&self.db)
        .await?;
        rows.iter().map(to_row).collect()
    }

    pub async fn restic_endpoint_repo_update_secret_hash(
        &self,
        id: &str,
        secret_hash: &str,
    ) -> FutoResult<Option<EndpointRow>> {
        let row = sqlx::query(concat!(
            r#"UPDATE futo_backups_restic_endpoints SET "secretHash" = $2 WHERE "id" = $1::uuid RETURNING "#,
            columns!()
        )).bind(id).bind(secret_hash).fetch_optional(&self.db).await?;
        row.as_ref().map(to_row).transpose()
    }

    pub async fn restic_endpoint_repo_remove(&self, id: &str) -> FutoResult<()> {
        sqlx::query(r#"DELETE FROM futo_backups_restic_endpoints WHERE "id" = $1::uuid"#)
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn restic_endpoints_bootstrap(&self) -> FutoResult<()> {
        self.restic_endpoints_sync().await
    }

    pub async fn restic_endpoints_on_event(&self, event: &Value) -> FutoResult<()> {
        if matches!(
            js::get_str(event, "type"),
            Some("ResticEndpointsUpdate" | "BackendCreate" | "BackendDelete")
        ) {
            self.restic_endpoints_sync().await?;
        }
        Ok(())
    }

    pub async fn restic_endpoints_shutdown(&self) {
        let state = &self.cloud.restic_endpoints;
        state.stopping.store(true, Ordering::SeqCst);
        if let Some(retry) = state.retry.lock().ok().and_then(|mut retry| retry.take()) {
            retry.abort();
        }
    }

    pub async fn restic_endpoints_get(&self) -> FutoResult<Value> {
        let config = self.config().restic_endpoints;
        let endpoints = self.restic_endpoint_repo_get_all().await?;
        let sizes = self.restic_endpoints_remote_sizes().await?;
        let mut result = Map::new();
        result.insert("enabled".to_owned(), Value::Bool(config.is_some()));
        if let Some(watched) = self.cloud.restic_endpoints.watched()
            && !watched.endpoints_port.is_null()
        {
            result.insert("port".to_owned(), watched.endpoints_port.clone());
        }
        if let Some(public_url) = config.and_then(|config| config.public_url) {
            result.insert("publicUrl".to_owned(), Value::String(public_url));
        }
        result.insert(
            "endpoints".to_owned(),
            Value::Array(
                endpoints
                    .iter()
                    .map(|endpoint| to_dto(endpoint, sizes.get(&endpoint.remote_id).cloned()))
                    .collect(),
            ),
        );
        Ok(Value::Object(result))
    }

    pub async fn restic_endpoints_create(&self, dto: Option<&Value>) -> FutoResult<Value> {
        let _creating = self.cloud.restic_endpoints.creating.lock().await;
        self.restic_endpoints_create_now(dto).await
    }

    async fn restic_endpoints_create_now(&self, dto: Option<&Value>) -> FutoResult<Value> {
        let cloud = self.restic_endpoints_require_cloud().await?;
        let name = prop(dto, "name")?;
        if self
            .restic_endpoint_repo_get_by_name(pg_text(name.as_ref()))
            .await?
            .is_some()
        {
            return Err(FutoError::conflict(format!(
                "An endpoint named \"{}\" already exists",
                template(name.as_ref())
            )));
        }
        let repository_id = prop(dto, "repositoryId")?;
        let repository = match repository_id.as_ref().filter(|id| js::truthy(id)) {
            Some(id) => {
                self.restic_endpoints_attachable_repository(&cloud.backend, id)
                    .await?
            }
            None => {
                let append_only = prop(dto, "appendOnly")?;
                restic_endpoints_create_repository(
                    &cloud.backend,
                    name.as_ref(),
                    append_only.as_ref(),
                )
                .await?
            }
        };
        let secret = random_base64url(32);
        let worm = match repository.get("worm") {
            None => Some(false),
            Some(Value::Null) => None,
            Some(Value::Bool(worm)) => Some(*worm),
            Some(other) => Some(js::truthy(other)),
        };
        let endpoint = self
            .restic_endpoint_repo_create(
                pg_text(name.as_ref()),
                &sha256_hex(&secret),
                pg_text(repository.get("id")),
                worm,
            )
            .await?;
        self.submit_structured_log(
            "Created restic endpoint",
            json!({
                "endpointId": endpoint.id,
                "repositoryId": repository.get("id"),
                "appendOnly": endpoint.append_only,
                "existingRepository": repository_id.is_some(),
            }),
        );
        self.publish(json!({ "type": "ResticEndpointsUpdate" }));
        self.restic_endpoints_sync().await?;
        let size_bytes = repository
            .get("meter")
            .filter(|meter| js::truthy(meter))
            .and_then(|meter| meter.get("sizeBytes"))
            .cloned();
        Ok(json!({ "endpoint": to_dto(&endpoint, size_bytes), "secret": secret }))
    }

    pub async fn restic_endpoints_attachable_repositories(&self) -> FutoResult<Value> {
        let cloud = self.restic_endpoints_require_cloud().await?;
        let unavailable = self.restic_endpoints_unavailable_remote_ids().await?;
        let (repositories, connections, auth) = tokio::try_join!(
            cloud.backend.get_repositories(),
            cloud.backend.get_connections(),
            cloud.backend.get_auth(),
        )
        .map_err(|error| {
            tracing::error!(target: "Yucca/ResticEndpointService", "Failed to list repositories for restic endpoints {error}");
            bad_gateway("FUTO Backups could not list your repositories")
        })?;
        let repositories = destructure(&repositories, "repositories")?;
        let connections = destructure(&connections, "connections")?;
        let mut connection_names: HashMap<String, Value> = HashMap::new();
        for connection in as_array(connections, "connections")? {
            if let Some(id) = connection.get("id") {
                connection_names.insert(
                    js::stringify(id),
                    connection.get("name").cloned().unwrap_or(Value::Null),
                );
            }
        }
        let auth_connection_id = if auth.is_null() {
            return Err(FutoError::type_error(
                "Cannot read properties of null (reading 'connectionId')",
            ));
        } else {
            auth.get("connectionId")
        };
        let mut items: Vec<Value> = as_array(repositories, "repositories")?
            .iter()
            .filter(|repository| {
                repository
                    .get("id")
                    .and_then(Value::as_str)
                    .is_none_or(|id| !unavailable.contains(id))
            })
            .map(|repository| {
                let mut item = Map::new();
                for (key, value) in [
                    ("id", repository.get("id").cloned()),
                    ("name", repository.get("name").cloned()),
                    ("appendOnly", repository.get("worm").cloned()),
                    (
                        "sizeBytes",
                        Some(
                            repository
                                .get("meter")
                                .and_then(|meter| meter.get("sizeBytes"))
                                .filter(|size| !size.is_null())
                                .cloned()
                                .unwrap_or(json!(0)),
                        ),
                    ),
                    (
                        "connectionName",
                        repository
                            .get("connectionId")
                            .and_then(|id| connection_names.get(&js::stringify(id)).cloned()),
                    ),
                    ("connectionType", repository.get("connectionType").cloned()),
                    (
                        "thisInstance",
                        Some(Value::Bool(strict_equals(
                            repository.get("connectionId"),
                            auth_connection_id,
                        ))),
                    ),
                ] {
                    if let Some(value) = value {
                        item.insert(key.to_owned(), value);
                    }
                }
                Value::Object(item)
            })
            .collect();
        sort_attachable(&mut items);
        Ok(json!({ "repositories": items }))
    }

    async fn restic_endpoints_attachable_repository(
        &self,
        backend: &YuccaBackend,
        id: &Value,
    ) -> FutoResult<Value> {
        if let Some(attached) = self
            .restic_endpoint_repo_get_by_remote_id(pg_text(Some(id)))
            .await?
        {
            return Err(FutoError::conflict(format!(
                "This repository is already served by the endpoint \"{}\"",
                attached.name
            )));
        }
        let backups = self.restic_endpoints_backup_remote_ids().await?;
        if id.as_str().is_some_and(|id| backups.contains(id)) {
            return Err(FutoError::bad_request(
                "This repository holds the backups of this instance and cannot be served",
            ));
        }
        let response = backend.get_repository(&js::to_string(id)).await.map_err(|error| {
            if error.is_not_found() {
                return FutoError::not_found("Repository not found");
            }
            tracing::error!(target: "Yucca/ResticEndpointService", "Failed to look up the repository for a restic endpoint {error}");
            bad_gateway("FUTO Backups could not look up this repository")
        })?;
        repository_of(&response)
    }

    async fn restic_endpoints_unavailable_remote_ids(&self) -> FutoResult<HashSet<String>> {
        let endpoints = self.restic_endpoint_repo_get_all().await?;
        let mut unavailable = self.restic_endpoints_backup_remote_ids().await?;
        unavailable.extend(endpoints.into_iter().map(|endpoint| endpoint.remote_id));
        Ok(unavailable)
    }

    async fn restic_endpoints_backup_remote_ids(&self) -> FutoResult<HashSet<String>> {
        let repositories = self.repository_repo_get_all().await?;
        Ok(repositories
            .iter()
            .filter(|row| js::get_str(row, "backendId") == Some(REPOSITORY_DEFAULT_CLOUD_UUID))
            .filter_map(|row| js::get_str(row, "remoteId").map(str::to_owned))
            .collect())
    }

    async fn restic_endpoints_require_cloud(&self) -> FutoResult<CloudBackend> {
        if self.config().restic_endpoints.is_none() {
            return Err(FutoError::bad_request(
                "Restic endpoints are not enabled on this instance",
            ));
        }
        self.restic_endpoints_cloud().await?.ok_or_else(|| {
            FutoError::bad_request("Connect this instance to a FUTO Backups account first")
        })
    }

    async fn restic_endpoints_cloud(&self) -> FutoResult<Option<CloudBackend>> {
        Ok(self
            .cloud_yucca_backend()
            .await?
            .filter(|cloud| js::get_str(&cloud.configuration, "type") == Some("yucca")))
    }

    pub async fn restic_endpoints_rotate_secret(&self, id: &str) -> FutoResult<Value> {
        let secret = random_base64url(32);
        let Some(endpoint) = self
            .restic_endpoint_repo_update_secret_hash(id, &sha256_hex(&secret))
            .await?
        else {
            return Err(FutoError::not_found("Restic endpoint not found"));
        };
        self.submit_structured_log(
            "Rotated restic endpoint secret",
            json!({ "endpointId": id }),
        );
        self.publish(json!({ "type": "ResticEndpointsUpdate" }));
        self.restic_endpoints_revoke().await?;
        Ok(json!({ "endpoint": to_dto(&endpoint, None), "secret": secret }))
    }

    pub async fn restic_endpoints_remove(&self, id: &str) -> FutoResult<()> {
        let Some(endpoint) = self.restic_endpoint_repo_get(id).await? else {
            return Err(FutoError::not_found("Restic endpoint not found"));
        };
        self.restic_endpoint_repo_remove(id).await?;
        self.submit_structured_log(
            "Removed restic endpoint",
            json!({ "endpointId": id, "repositoryId": endpoint.remote_id }),
        );
        self.publish(json!({ "type": "ResticEndpointsUpdate" }));
        self.restic_endpoints_revoke().await
    }

    pub async fn restic_endpoints_sync(&self) -> FutoResult<()> {
        if let Err(error) = self.restic_endpoints_enqueue_push().await {
            self.restic_endpoints_fail_closed(&error).await;
        }
        Ok(())
    }

    async fn restic_endpoints_revoke(&self) -> FutoResult<()> {
        if let Err(error) = self.restic_endpoints_enqueue_push().await {
            self.restic_endpoints_fail_closed(&error).await;
            return Err(FutoError::service_unavailable(
                "The change was saved, but restic endpoints are offline until the listener can be updated",
            ));
        }
        Ok(())
    }

    async fn restic_endpoints_enqueue_push(&self) -> FutoResult<()> {
        let _syncing = self.cloud.restic_endpoints.syncing.lock().await;
        self.restic_endpoints_push().await
    }

    async fn restic_endpoints_fail_closed(&self, error: &FutoError) {
        tracing::error!(
            target: "Yucca/ResticEndpointService",
            "Failed to sync restic endpoints to restic-proxy, stopping the listener until it succeeds {error}"
        );
        self.restic_endpoints_stop_watched().await;
        self.restic_endpoints_schedule_retry();
    }

    fn restic_endpoints_schedule_retry(&self) {
        let state = &self.cloud.restic_endpoints;
        if state.is_stopping() {
            return;
        }
        let Ok(mut retry) = state.retry.lock() else {
            return;
        };
        if retry.is_some() {
            return;
        }
        let delay_ms = state.retry_delay_ms.load(Ordering::SeqCst);
        state.retry_delay_ms.store(
            delay_ms.saturating_mul(2).min(RETRY_MAX_DELAY_MS),
            Ordering::SeqCst,
        );
        let weak = self.downgrade();
        *retry = Some(tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(delay_ms)).await;
            let Some(orchestrator) = Orchestrator::upgrade(&weak) else {
                return;
            };
            if let Ok(mut retry) = orchestrator.cloud.restic_endpoints.retry.lock() {
                retry.take();
            }
            if let Err(error) = orchestrator.restic_endpoints_sync().await {
                tracing::error!(target: "Yucca/ResticEndpointService", "Failed to sync restic endpoints: {error}");
            }
        }));
    }

    async fn restic_endpoints_stop_watched(&self) {
        let proxy = self
            .cloud
            .restic_endpoints
            .watched
            .lock()
            .ok()
            .and_then(|mut watched| watched.take());
        if let Some(proxy) = proxy {
            proxy.stop().await;
        }
    }

    async fn restic_endpoints_push(&self) -> FutoResult<()> {
        let Some(config) = self.config().restic_endpoints else {
            return Ok(());
        };
        if self.cloud.restic_endpoints.is_stopping() {
            return Ok(());
        }
        let Some(cloud) = self.restic_endpoints_cloud().await? else {
            self.restic_endpoints_stop_watched().await;
            return Ok(());
        };
        if !self.proxy_pool().is_available().await {
            tracing::warn!(target: "Yucca/ResticEndpointService", "restic-proxy is not available, restic endpoints are disabled");
            return Ok(());
        }
        let base_url = match cloud.configuration.get("url").filter(|url| !url.is_null()) {
            Some(url) => js::to_string(url),
            None => self.well_known.get_base_url().await?,
        };
        let proxy = self
            .proxy_pool()
            .get_endpoints_proxy(&format!("{base_url}/api"), &config.listen)
            .await?;
        self.restic_endpoints_watch(&proxy);
        let endpoints: Vec<Value> = self
            .restic_endpoint_repo_get_all()
            .await?
            .into_iter()
            .map(|endpoint| {
                json!({ "name": endpoint.name, "secretHash": endpoint.secret_hash, "repositoryId": endpoint.remote_id })
            })
            .collect();
        proxy
            .endpoints(
                &template(cloud.configuration.get("accessToken")),
                &endpoints,
            )
            .await;
        self.cloud
            .restic_endpoints
            .retry_delay_ms
            .store(RETRY_INITIAL_DELAY_MS, Ordering::SeqCst);
        Ok(())
    }

    fn restic_endpoints_watch(&self, proxy: &Arc<ResticProxy>) {
        let state = &self.cloud.restic_endpoints;
        {
            let Ok(mut watched) = state.watched.lock() else {
                return;
            };
            if watched
                .as_ref()
                .is_some_and(|current| Arc::ptr_eq(current, proxy))
            {
                return;
            }
            *watched = Some(proxy.clone());
        }
        tracing::info!(
            target: "Yucca/ResticEndpointService",
            "Serving restic endpoints on port {}",
            template(Some(&proxy.endpoints_port))
        );
        let weak = self.downgrade();
        let proxy = proxy.clone();
        tokio::spawn(async move {
            proxy.wait_exit().await;
            let Some(orchestrator) = Orchestrator::upgrade(&weak) else {
                return;
            };
            let state = &orchestrator.cloud.restic_endpoints;
            if state.is_stopping() {
                return;
            }
            {
                let Ok(mut watched) = state.watched.lock() else {
                    return;
                };
                if !watched
                    .as_ref()
                    .is_some_and(|current| Arc::ptr_eq(current, &proxy))
                {
                    return;
                }
                watched.take();
            }
            tracing::warn!(target: "Yucca/ResticEndpointService", "restic-proxy serving restic endpoints exited, restarting it");
            orchestrator.restic_endpoints_schedule_retry();
        });
    }

    async fn restic_endpoints_remote_sizes(&self) -> FutoResult<HashMap<String, Value>> {
        let Some(cloud) = self.restic_endpoints_cloud().await? else {
            return Ok(HashMap::new());
        };
        let result: FutoResult<HashMap<String, Value>> = async {
            let response = cloud.backend.get_repositories().await?;
            let repositories = destructure(&response, "repositories")?;
            let mut sizes = HashMap::new();
            for repository in as_array(repositories, "repositories")? {
                if let Some(meter) = repository.get("meter").filter(|meter| js::truthy(meter)) {
                    let id = repository
                        .get("id")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned();
                    sizes.insert(id, meter.get("sizeBytes").cloned().unwrap_or(Value::Null));
                }
            }
            Ok(sizes)
        }
        .await;
        Ok(result.unwrap_or_else(|error| {
            if !error.is_cloud_signed_out() {
                tracing::warn!(target: "Yucca/ResticEndpointService", "Could not fetch restic endpoint repository sizes {error}");
            }
            HashMap::new()
        }))
    }
}

fn repository_of(response: &Value) -> FutoResult<Value> {
    Ok(destructure(response, "repository")?
        .cloned()
        .unwrap_or(Value::Null))
}

async fn restic_endpoints_create_repository(
    backend: &YuccaBackend,
    name: Option<&Value>,
    append_only: Option<&Value>,
) -> FutoResult<Value> {
    let mut dto = Map::new();
    if let Some(name) = name {
        dto.insert("name".to_owned(), name.clone());
    }
    if let Some(append_only) = append_only {
        dto.insert("worm".to_owned(), append_only.clone());
    }
    let response = backend.create_repository(&Value::Object(dto)).await.map_err(|error| {
        tracing::error!(target: "Yucca/ResticEndpointService", "Failed to create the repository for a restic endpoint {error}");
        bad_gateway("FUTO Backups could not create a repository for this endpoint")
    })?;
    repository_of(&response)
}

fn get_restic_endpoints(request: &mut HttpRequest) -> BoxFuture<'_, HandlerResult> {
    Box::pin(async move {
        Ok(Reply::Json(
            request.orchestrator.restic_endpoints_get().await?,
        ))
    })
}

fn get_restic_endpoint_repositories(request: &mut HttpRequest) -> BoxFuture<'_, HandlerResult> {
    Box::pin(async move {
        Ok(Reply::Json(
            request
                .orchestrator
                .restic_endpoints_attachable_repositories()
                .await?,
        ))
    })
}

fn create_restic_endpoint(request: &mut HttpRequest) -> BoxFuture<'_, HandlerResult> {
    Box::pin(async move {
        let body = request.body.clone();
        Ok(Reply::Json(
            request
                .orchestrator
                .restic_endpoints_create(body.as_ref())
                .await?,
        ))
    })
}

fn rotate_restic_endpoint_secret(request: &mut HttpRequest) -> BoxFuture<'_, HandlerResult> {
    Box::pin(async move {
        let id = request.param("id");
        Ok(Reply::Json(
            request
                .orchestrator
                .restic_endpoints_rotate_secret(&id)
                .await?,
        ))
    })
}

fn remove_restic_endpoint(request: &mut HttpRequest) -> BoxFuture<'_, HandlerResult> {
    Box::pin(async move {
        let id = request.param("id");
        request.orchestrator.restic_endpoints_remove(&id).await?;
        Ok(Reply::Empty)
    })
}

pub fn routes() -> Vec<Route> {
    vec![
        route(
            Method::GET,
            "/futo-backups/restic-endpoint",
            "getResticEndpoints",
            get_restic_endpoints,
        ),
        route(
            Method::GET,
            "/futo-backups/restic-endpoint/repositories",
            "getResticEndpointRepositories",
            get_restic_endpoint_repositories,
        ),
        route(
            Method::POST,
            "/futo-backups/restic-endpoint",
            "createResticEndpoint",
            create_restic_endpoint,
        ),
        route(
            Method::POST,
            "/futo-backups/restic-endpoint/:id/secret",
            "rotateResticEndpointSecret",
            rotate_restic_endpoint_secret,
        ),
        route(
            Method::DELETE,
            "/futo-backups/restic-endpoint/:id",
            "removeResticEndpoint",
            remove_restic_endpoint,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_this_instance_first_then_by_name() {
        let mut items = vec![
            json!({ "name": "beta", "thisInstance": false }),
            json!({ "name": "Alpha", "thisInstance": false }),
            json!({ "name": "zeta", "thisInstance": true }),
        ];
        sort_attachable(&mut items);
        let names: Vec<&str> = items
            .iter()
            .filter_map(|item| item["name"].as_str())
            .collect();
        assert_eq!(names, ["zeta", "Alpha", "beta"]);
    }

    #[test]
    fn builds_endpoint_dto() {
        let endpoint = EndpointRow {
            id: "e".to_owned(),
            name: "n".to_owned(),
            secret_hash: "h".to_owned(),
            remote_id: "r".to_owned(),
            append_only: true,
            created_at: js::from_ms(0).unwrap_or_default(),
        };
        assert_eq!(
            to_dto(&endpoint, None),
            json!({ "id": "e", "name": "n", "appendOnly": true, "repositoryId": "r", "createdAt": "1970-01-01T00:00:00.000Z" })
        );
        assert_eq!(to_dto(&endpoint, Some(json!(5)))["sizeBytes"], json!(5));
    }

    #[test]
    fn compares_like_strict_equality() {
        assert!(strict_equals(None, None));
        assert!(strict_equals(Some(&json!("a")), Some(&json!("a"))));
        assert!(!strict_equals(Some(&json!("a")), None));
        assert!(!strict_equals(Some(&json!({})), Some(&json!({}))));
    }
}
