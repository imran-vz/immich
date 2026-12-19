use std::time::Duration;

use futures::future::BoxFuture;
use http::Method;
use serde_json::{Value, json};

use super::client::{self, ApiOptions};
use crate::Orchestrator;
use crate::error::{FutoError, FutoResult};
use crate::http::{HandlerResult, HttpRequest, Reply, Route, route};
use crate::js;
use crate::restic::AbortSignal;

const ANNOUNCEMENTS_TIMEOUT: Duration = Duration::from_millis(10_000);

pub fn timeout_signal(timeout: Duration) -> AbortSignal {
    let signal = AbortSignal::new();
    let timer = signal.clone();
    tokio::spawn(async move {
        tokio::select! {
            () = timer.cancelled() => {}
            () = tokio::time::sleep(timeout) => timer.abort(client::timeout_error()),
        }
    });
    signal
}

impl Orchestrator {
    pub async fn announcements_list(&self, app: Option<String>, session: Option<&Value>) -> Value {
        let signal = timeout_signal(ANNOUNCEMENTS_TIMEOUT);
        let result: FutoResult<Value> = async {
            let backend = self.cloud_yucca_backend().await?.map(|cloud| cloud.backend);
            let signed_out = session.is_none()
                && self.session_is_required(&self.session_cloud_configuration().await?);
            let response = match backend {
                Some(backend) if !signed_out => {
                    backend.get_announcements(app, Some(signal.clone())).await?
                }
                backend => {
                    let base_url = match backend {
                        Some(backend) => backend.get_base_url().await?,
                        None => self.well_known.get_base_url().await?,
                    };
                    client::list_announcements(
                        app,
                        &ApiOptions::new(base_url).signal(Some(signal.clone())),
                    )
                    .await?
                }
            };
            if response.is_null() {
                return Err(FutoError::type_error(
                    "Cannot destructure property 'items' of '(intermediate value)' as it is null.",
                ));
            }
            let items = response.get("items").cloned();
            Ok(items.map_or_else(|| json!({}), |items| json!({ "items": items })))
        }
        .await;
        signal.abort(client::timeout_error());
        result.unwrap_or_else(|error| {
            tracing::warn!(target: "Yucca/AnnouncementService", "Failed to load FUTO Backups announcements {error}");
            json!({ "items": [] })
        })
    }
}

fn get_announcements(request: &mut HttpRequest) -> BoxFuture<'_, HandlerResult> {
    Box::pin(async move {
        let app = request.query_object().get("app").map(js::to_string);
        Ok(Reply::Json(
            request.orchestrator.announcements_list(app, None).await,
        ))
    })
}

pub fn routes() -> Vec<Route> {
    vec![route(
        Method::GET,
        "/futo-backups/announcements",
        "getAnnouncements",
        get_announcements,
    )]
}
