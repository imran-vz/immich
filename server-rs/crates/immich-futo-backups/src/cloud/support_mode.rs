use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use futures::future::BoxFuture;
use http::Method;
use serde_json::{Value, json};

use super::SupportSessionHandle;
use super::log_shipper::{Credentials, RefreshFn, ShipperOptions, SupportLogShipper};
use super::redaction::PathRedactor;
use super::support_session::{SupportSession, SupportStream};
use super::util::prop;
use crate::Orchestrator;
use crate::backends::YuccaBackend;
use crate::consts::{SDK_VERSION, SUPPORT_LOG_STREAMING_FEATURE};
use crate::enums::{ConfigurationKey, JobName};
use crate::error::{FutoError, FutoResult};
use crate::http::{HandlerResult, HttpRequest, Reply, Route, route};
use crate::js;

const STREAM_OPEN_TIMEOUT: Duration = Duration::from_millis(10_000);
const SUPPORT_MODE_JOBS: &[JobName] = &[
    JobName::RepositoryBackup,
    JobName::RepositoryPrune,
    JobName::RepositoryRestore,
    JobName::RepositoryRestoreFromPoint,
    JobName::RepositorySnapshotForget,
];

pub fn support_log_file_path(log_file_path: &str) -> String {
    match log_file_path.strip_suffix(".jsonl") {
        Some(stem) => format!("{stem}.support.jsonl"),
        None => log_file_path.to_owned(),
    }
}

fn expires_at_ms(value: Option<&Value>) -> i64 {
    match value {
        None => i64::MAX,
        Some(value) => js::coerce_date(value).map_or(i64::MAX, |date| date.timestamp_millis()),
    }
}

fn with_streaming_available(settings: &Value, streaming_available: bool) -> Value {
    let mut result = json!({});
    js::spread(&mut result, settings);
    if let Some(object) = result.as_object_mut() {
        object.insert(
            "streamingAvailable".to_owned(),
            Value::Bool(streaming_available),
        );
    }
    result
}

impl Orchestrator {
    pub async fn support_mode_get(&self) -> FutoResult<Value> {
        let settings = self.get_support_mode().await?;
        Ok(with_streaming_available(
            &settings,
            self.support_streaming_available().await,
        ))
    }

    pub async fn support_mode_update(&self, dto: Option<&Value>) -> FutoResult<Value> {
        let streaming_available = self.support_streaming_available().await;
        if prop(dto, "streamToFuto")?.is_some_and(|value| js::truthy(&value))
            && !streaming_available
        {
            return Err(FutoError::forbidden(
                "Streaming support logs to FUTO is not enabled for this account",
            ));
        }
        let settings = dto.cloned().unwrap_or(Value::Null);
        self.config_set(ConfigurationKey::SupportMode, &settings)
            .await?;
        Ok(with_streaming_available(&settings, streaming_available))
    }

    pub async fn begin_support_session(
        &self,
        job: &Value,
        log_file_path: &str,
    ) -> Option<Arc<dyn SupportSessionHandle>> {
        match self.support_mode_begin(job, log_file_path).await {
            Ok(session) => session.map(|session| session as Arc<dyn SupportSessionHandle>),
            Err(error) => {
                tracing::warn!(target: "Yucca/SupportModeService", "Could not start support mode for this job {error}");
                None
            }
        }
    }

    async fn support_mode_begin(
        &self,
        job: &Value,
        log_file_path: &str,
    ) -> FutoResult<Option<Arc<SupportSession>>> {
        let name = js::get_str(job, "name").and_then(JobName::parse);
        if !name.is_some_and(|name| SUPPORT_MODE_JOBS.contains(&name)) {
            return Ok(None);
        }
        let Some(settings) = self.consume_support_mode_run().await? else {
            return Ok(None);
        };
        let local_path = PathBuf::from(support_log_file_path(log_file_path));
        if let Some(parent) = local_path
            .parent()
            .filter(|parent| parent != &Path::new(""))
        {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|error| FutoError::error(error.to_string()))?;
        }
        let stream = if js::opt_truthy(settings.get("streamToFuto")) {
            self.support_open_stream(job, &settings).await
        } else {
            None
        };
        Ok(Some(SupportSession::open(local_path, stream)))
    }

    async fn support_open_stream(&self, job: &Value, settings: &Value) -> Option<SupportStream> {
        let job_id = super::util::template(job.get("id"));
        let backend = match self.cloud_signed_in_backend().await {
            Ok(Some(backend)) => backend,
            Ok(None) => {
                tracing::warn!(
                    target: "Yucca/SupportModeService",
                    "Support logs for job {job_id} stay local: no FUTO account is signed in"
                );
                return None;
            }
            Err(error) => {
                tracing::warn!(
                    target: "Yucca/SupportModeService",
                    "Support logs for job {job_id} stay local: could not open a streaming session {error}"
                );
                return None;
            }
        };
        let mut dto = serde_json::Map::new();
        for (key, value) in [
            ("jobId", job.get("id").cloned()),
            ("jobName", job.get("name").cloned()),
            ("includesPaths", settings.get("includePaths").cloned()),
            ("clientVersion", Some(Value::String(SDK_VERSION.to_owned()))),
        ] {
            if let Some(value) = value {
                dto.insert(key.to_owned(), value);
            }
        }
        let session = match backend
            .create_support_log_session(&Value::Object(dto), STREAM_OPEN_TIMEOUT)
            .await
        {
            Ok(session) => session,
            Err(error) => {
                tracing::warn!(
                    target: "Yucca/SupportModeService",
                    "Support logs for job {job_id} stay local: could not open a streaming session {error}"
                );
                return None;
            }
        };
        let session_id = session.get("id").cloned().unwrap_or(Value::Null);
        let url = super::util::template(session.get("url"));
        let credentials = Credentials {
            token: super::util::template(session.get("token")),
            expires_at_ms: expires_at_ms(session.get("expiresAt")),
        };
        let refresh_id = super::util::template(session.get("id"));
        let refresh: RefreshFn = Arc::new(move || {
            let backend: YuccaBackend = backend.clone();
            let id = refresh_id.clone();
            Box::pin(async move {
                let refreshed = backend.refresh_support_log_session_token(&id).await?;
                Ok(Credentials {
                    token: super::util::template(refreshed.get("token")),
                    expires_at_ms: expires_at_ms(refreshed.get("expiresAt")),
                })
            })
        });
        let shipper = SupportLogShipper::new(url, credentials, refresh, ShipperOptions::default());
        let redact = if js::opt_truthy(settings.get("includePaths")) {
            None
        } else {
            Some(PathRedactor::random())
        };
        Some(SupportStream {
            session_id,
            shipper,
            redact,
        })
    }

    async fn support_streaming_available(&self) -> bool {
        let result: FutoResult<bool> = async {
            let Some(backend) = self.cloud_signed_in_backend().await? else {
                return Ok(false);
            };
            let features = backend.get_features().await?;
            if features.is_null() {
                return Err(FutoError::type_error(format!(
                    "Cannot read properties of undefined (reading '{SUPPORT_LOG_STREAMING_FEATURE}')"
                )));
            }
            Ok(features.get(SUPPORT_LOG_STREAMING_FEATURE) == Some(&Value::Bool(true)))
        }
        .await;
        result.unwrap_or_else(|error| {
            tracing::warn!(
                target: "Yucca/SupportModeService",
                "Could not determine whether support log streaming is available {error}"
            );
            false
        })
    }
}

fn get_support_mode(request: &mut HttpRequest) -> BoxFuture<'_, HandlerResult> {
    Box::pin(async move { Ok(Reply::Json(request.orchestrator.support_mode_get().await?)) })
}

fn update_support_mode(request: &mut HttpRequest) -> BoxFuture<'_, HandlerResult> {
    Box::pin(async move {
        let body = request.body.clone();
        Ok(Reply::Json(
            request
                .orchestrator
                .support_mode_update(body.as_ref())
                .await?,
        ))
    })
}

pub fn routes() -> Vec<Route> {
    vec![
        route(
            Method::GET,
            "/futo-backups/support-mode",
            "getSupportMode",
            get_support_mode,
        ),
        route(
            Method::PUT,
            "/futo-backups/support-mode",
            "updateSupportMode",
            update_support_mode,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derives_support_log_path() {
        assert_eq!(
            support_log_file_path("/state/logs/job.jsonl"),
            "/state/logs/job.support.jsonl"
        );
        assert_eq!(
            support_log_file_path("/state/logs/job.log"),
            "/state/logs/job.log"
        );
    }

    #[test]
    fn merges_streaming_availability() {
        assert_eq!(
            with_streaming_available(&json!({ "remainingRuns": 2, "streamToFuto": false }), true),
            json!({ "remainingRuns": 2, "streamToFuto": false, "streamingAvailable": true })
        );
    }
}
