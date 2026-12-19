use http::Method;
use serde_json::{Map, Value, json};

use super::util::{js_error_name, js_error_string};
use crate::Orchestrator;
use crate::backends::Backend;
use crate::consts::{REPOSITORY_DEFAULT_CLOUD_UUID, SDK_VERSION};
use crate::enums::ConfigurationKey;
use crate::error::{FutoError, FutoResult};

pub fn error_value(error: &FutoError) -> Value {
    json!({
        "type": js_error_name(error),
        "message": error.message(),
        "stack": js_error_string(error),
    })
}

fn structured_payload(data: Value, host: Option<(String, String)>) -> Value {
    let mut payload = match data {
        Value::Object(map) => map,
        Value::Array(items) => items
            .into_iter()
            .enumerate()
            .map(|(index, item)| (index.to_string(), item))
            .collect(),
        Value::String(text) => text
            .chars()
            .enumerate()
            .map(|(index, item)| (index.to_string(), Value::String(item.to_string())))
            .collect(),
        _ => Map::new(),
    };
    payload.insert("version".to_owned(), Value::String(SDK_VERSION.to_owned()));
    if let Some((app, version)) = host {
        payload.insert("hostApp".to_owned(), Value::String(app));
        payload.insert("hostVersion".to_owned(), Value::String(version));
    }
    Value::Object(payload)
}

impl Orchestrator {
    pub fn submit_structured_log(&self, summary: &str, data: Value) {
        self.submit_structured_log_with(summary, data, false);
    }

    pub fn submit_structured_log_with(&self, summary: &str, data: Value, force: bool) {
        tracing::debug!(target: "Yucca/TelemetryService", "{summary} {data}");
        let orchestrator = self.clone();
        let summary = summary.to_owned();
        tokio::spawn(async move {
            if let Err(error) = orchestrator
                .submit_structured_log_impl(&summary, data, force)
                .await
            {
                tracing::warn!(target: "Yucca/TelemetryService", "Failed to submit structured log {summary} {error}");
            }
        });
    }

    async fn submit_structured_log_impl(
        &self,
        summary: &str,
        data: Value,
        force: bool,
    ) -> FutoResult<()> {
        if !force && !self.config_has(ConfigurationKey::Telemetry).await? {
            return Ok(());
        }
        let orchestrator = self.clone();
        let summary = summary.to_owned();
        tokio::spawn(async move {
            let submitted = match orchestrator
                .backend_repo_get(REPOSITORY_DEFAULT_CLOUD_UUID)
                .await
            {
                Ok(Some(row)) => {
                    let host = orchestrator
                        .config()
                        .host
                        .map(|host| (host.app, host.version));
                    match Backend::create(&orchestrator, &row.configuration) {
                        Some(backend) => {
                            backend.submit_structured_log(&summary, structured_payload(data, host))
                        }
                        None => Err(FutoError::error("Unknown backend type")),
                    }
                }
                Ok(None) => Err(FutoError::error("No production backend configured")),
                Err(error) => Err(error),
            };
            if submitted.is_err() {
                tracing::warn!(
                    target: "Yucca/TelemetryService",
                    "No production backend configured, skipping structured log. {summary}"
                );
            }
        });
        Ok(())
    }

    pub fn submit_request_error(&self, method: &Method, path: &str, error: &FutoError) {
        self.submit_structured_log(
            "Unhandled request error",
            json!({ "method": method.as_str(), "path": path, "error": error_value(error) }),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_structured_payload() {
        let payload = structured_payload(
            json!({ "repositoryId": "r", "error": error_value(&FutoError::not_found("Missing")) }),
            Some(("immich".to_owned(), "2.0.0".to_owned())),
        );
        assert_eq!(
            payload,
            json!({
                "repositoryId": "r",
                "error": { "type": "NotFoundException", "message": "Missing", "stack": "NotFoundException: Missing" },
                "version": SDK_VERSION,
                "hostApp": "immich",
                "hostVersion": "2.0.0",
            })
        );
        assert_eq!(
            structured_payload(Value::Null, None),
            json!({ "version": SDK_VERSION })
        );
    }
}
