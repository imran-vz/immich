use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Value, json};

use super::TrafficCounter;
use crate::Orchestrator;
use crate::cloud::client::{self, ApiOptions};
use crate::error::{FutoError, FutoResult};
use crate::js;
use crate::restic::AbortSignal;

static REVOKED_ACCESS_TOKENS: Mutex<Option<HashSet<String>>> = Mutex::new(None);
pub type TrafficSource = Arc<dyn Fn() -> Option<Value> + Send + Sync>;
const SESSION_CHECK_TIMEOUT: Duration = Duration::from_millis(10_000);
const SCHEDULE_REPORT_TIMEOUT: Duration = Duration::from_millis(30_000);

#[derive(Clone)]
pub struct YuccaBackend {
    pub configuration: Value,
    orchestrator: std::sync::Weak<crate::Inner>,
}

fn is_revoked(token: &str) -> bool {
    REVOKED_ACCESS_TOKENS
        .lock()
        .ok()
        .is_some_and(|tokens| tokens.as_ref().is_some_and(|tokens| tokens.contains(token)))
}

fn revoke(token: &str) {
    if let Ok(mut tokens) = REVOKED_ACCESS_TOKENS.lock() {
        tokens
            .get_or_insert_with(HashSet::new)
            .insert(token.to_owned());
    }
}

fn gone() -> FutoError {
    FutoError::error("The FUTO Backups orchestrator has shut down")
}

impl YuccaBackend {
    pub fn new(orchestrator: &Orchestrator, configuration: Value) -> Self {
        Self {
            configuration,
            orchestrator: orchestrator.downgrade(),
        }
    }

    pub fn orchestrator(&self) -> Option<Orchestrator> {
        Orchestrator::upgrade(&self.orchestrator)
    }

    pub fn access_token(&self) -> String {
        self.configuration
            .get("accessToken")
            .map(js::to_string)
            .unwrap_or_else(|| "undefined".to_owned())
    }

    pub async fn get_base_url(&self) -> FutoResult<String> {
        if let Some(url) = self.configuration.get("url").filter(|url| !url.is_null()) {
            return Ok(js::to_string(url));
        }
        let orchestrator = self.orchestrator().ok_or_else(gone)?;
        orchestrator.well_known.get_base_url().await
    }

    pub async fn get_request_options(&self) -> FutoResult<ApiOptions> {
        Ok(ApiOptions::with_token(
            self.get_base_url().await?,
            &self.access_token(),
        ))
    }

    async fn request<F, Fut>(&self, call: F) -> FutoResult<Value>
    where
        F: FnOnce(ApiOptions) -> Fut,
        Fut: std::future::Future<Output = FutoResult<Value>>,
    {
        if self.is_signed_out() {
            return Err(FutoError::cloud_signed_out());
        }
        let options = self.get_request_options().await?;
        match call(options).await {
            Ok(value) => Ok(value),
            Err(error) if error.is_unauthorized() => {
                self.mark_signed_out();
                Err(FutoError::cloud_signed_out())
            }
            Err(error) => Err(error),
        }
    }

    fn mark_signed_out(&self) {
        if self.is_signed_out() {
            return;
        }
        revoke(&self.access_token());
        tracing::warn!(target: "Yucca/YuccaBackend", "FUTO Backups rejected the stored session; log in again to resume backups");
    }

    fn submit<F, Fut>(&self, failure: &'static str, call: F)
    where
        F: FnOnce(ApiOptions) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = FutoResult<Value>> + Send,
    {
        let backend = self.clone();
        tokio::spawn(async move {
            if let Err(error) = backend.request(call).await
                && !error.is_cloud_signed_out()
            {
                tracing::error!(target: "Yucca/YuccaBackend", "{failure} {error}");
            }
        });
    }

    pub fn is_signed_out(&self) -> bool {
        is_revoked(&self.access_token())
    }

    pub async fn verify_session(&self, signal: Option<&AbortSignal>) -> FutoResult<()> {
        let outer = signal.cloned();
        let inner = outer.clone();
        let result = self
            .request(|options| async move {
                client::get_auth(&options.timeout(SESSION_CHECK_TIMEOUT).signal(inner)).await
            })
            .await;
        match result {
            Ok(_) => Ok(()),
            Err(error) if error.is_cloud_signed_out() => Err(error),
            Err(_) => match outer {
                Some(signal) if signal.aborted() => Err(signal.reason()),
                _ => Ok(()),
            },
        }
    }

    pub async fn check_online(&self) -> FutoResult<()> {
        self.get_auth().await.map(|_| ())
    }

    pub async fn get_features(&self) -> FutoResult<Value> {
        let auth = self.get_auth().await?;
        Ok(auth.get("features").cloned().unwrap_or(Value::Null))
    }

    pub async fn create_support_log_session(
        &self,
        dto: &Value,
        timeout: Duration,
    ) -> FutoResult<Value> {
        let dto = dto.clone();
        self.request(|options| async move {
            client::create_support_log_session(&dto, &options.timeout(timeout)).await
        })
        .await
    }

    pub async fn refresh_support_log_session_token(&self, id: &str) -> FutoResult<Value> {
        let id = id.to_owned();
        self.request(|options| async move {
            client::refresh_support_log_session_token(&id, &options).await
        })
        .await
    }

    pub async fn create_repository(&self, dto: &Value) -> FutoResult<Value> {
        let dto = dto.clone();
        self.request(|options| async move { client::create_repository(&dto, &options).await })
            .await
    }

    pub async fn update_repository(&self, id: &str, dto: &Value) -> FutoResult<Value> {
        let (id, dto) = (id.to_owned(), dto.clone());
        self.request(|options| async move { client::update_repository(&id, &dto, &options).await })
            .await
    }

    pub async fn get_repository(&self, id: &str) -> FutoResult<Value> {
        let id = id.to_owned();
        self.request(|options| async move { client::get_repository(&id, &options).await })
            .await
    }

    pub async fn get_repositories(&self) -> FutoResult<Value> {
        self.request(|options| async move { client::get_repositories(&options).await })
            .await
    }

    pub async fn get_auth(&self) -> FutoResult<Value> {
        self.request(|options| async move { client::get_auth(&options).await })
            .await
    }

    pub async fn logout(&self) -> FutoResult<()> {
        if self.is_signed_out() {
            return Ok(());
        }
        let options = self.get_request_options().await?;
        let mut headers = client::node_default_headers();
        for (name, value) in crate::client_headers::client_headers() {
            headers.push((name.to_owned(), value));
        }
        headers.push((
            "cookie".to_owned(),
            format!(
                "{}={}",
                crate::enums::CookieName::YuccaAccessToken.as_str(),
                self.access_token()
            ),
        ));
        let http = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap_or_default();
        let request = http
            .get(format!("{}/api/auth/logout", options.base_url))
            .headers(client::header_map(&headers));
        let response = client::send_raw(&http, request, None, None).await?;
        if response.status >= 400 {
            return Err(FutoError::error(format!(
                "Logout failed with status {}",
                response.status
            )));
        }
        Ok(())
    }

    pub async fn get_announcements(
        &self,
        app: Option<String>,
        signal: Option<AbortSignal>,
    ) -> FutoResult<Value> {
        if self.is_signed_out() {
            let options = ApiOptions::new(self.get_base_url().await?).signal(signal);
            return client::list_announcements(app, &options).await;
        }
        self.request(|options| async move {
            client::list_announcements(app, &options.signal(signal)).await
        })
        .await
    }

    pub async fn get_connections(&self) -> FutoResult<Value> {
        self.request(|options| async move { client::list_connections(&options).await })
            .await
    }

    pub async fn get_billing(&self) -> FutoResult<Value> {
        self.request(|options| async move { client::get_billing(&options).await })
            .await
    }

    pub async fn get_billing_countries(&self) -> FutoResult<Value> {
        self.request(|options| async move { client::get_billing_countries(&options).await })
            .await
    }

    pub async fn start_checkout(&self, dto: &Value) -> FutoResult<Value> {
        let dto = dto.clone();
        self.request(|options| async move { client::start_billing_checkout(&dto, &options).await })
            .await
    }

    pub async fn create_subscription(&self, dto: &Value) -> FutoResult<Value> {
        let dto = dto.clone();
        self.request(
            |options| async move { client::create_billing_subscription(&dto, &options).await },
        )
        .await
    }

    pub async fn confirm_subscription(&self, dto: &Value) -> FutoResult<Value> {
        let dto = dto.clone();
        self.request(
            |options| async move { client::confirm_billing_subscription(&dto, &options).await },
        )
        .await
    }

    pub async fn start_payment_method(&self) -> FutoResult<Value> {
        self.request(|options| async move { client::start_billing_payment_method(&options).await })
            .await
    }

    pub async fn replace_payment_method(&self, dto: &Value) -> FutoResult<Value> {
        let dto = dto.clone();
        self.request(|options| async move {
            client::replace_billing_payment_method(&dto, &options).await
        })
        .await
    }

    pub async fn finish_payment_method(&self, dto: &Value) -> FutoResult<Value> {
        let dto = dto.clone();
        self.request(|options| async move {
            client::finish_billing_payment_method(&dto, &options).await
        })
        .await
    }

    pub async fn create_ticket(&self, dto: &Value) -> FutoResult<Value> {
        let dto = dto.clone();
        self.request(|options| async move { client::create_ticket(&dto, &options).await })
            .await
    }

    pub async fn get_restic_endpoint(&self, id: &str) -> FutoResult<String> {
        if self.is_signed_out() {
            return Err(FutoError::cloud_signed_out());
        }
        let request_options = self.get_request_options().await?;
        if let Some(orchestrator) = self.orchestrator()
            && orchestrator.proxy_pool().is_available().await
        {
            match orchestrator
                .cloud
                .proxy_pool
                .get_proxy(&format!("{}/api", request_options.base_url))
                .await
            {
                Ok(proxy) => return Ok(proxy.create_url(id, &self.access_token())),
                Err(error) => {
                    tracing::warn!(target: "Yucca/YuccaBackend", "Falling back to a direct restic URL {error}");
                }
            }
        }
        let id = id.to_owned();
        let response = self
            .request(|options| async move { client::create_restic_url(&id, &options).await })
            .await?;
        Ok(response
            .get("url")
            .map(js::to_string)
            .unwrap_or_else(|| "undefined".to_owned()))
    }

    pub async fn get_traffic_source(&self, id: &str) -> FutoResult<Option<TrafficSource>> {
        let options = self.get_request_options().await?;
        let Some(orchestrator) = self.orchestrator() else {
            return Ok(None);
        };
        let Some(proxy) = orchestrator
            .cloud
            .proxy_pool
            .find_proxy(&format!("{}/api", options.base_url))
            .await
        else {
            return Ok(None);
        };
        let id = id.to_owned();
        let source: TrafficSource = Arc::new(move || proxy.get_traffic(&id));
        Ok(Some(source))
    }

    pub async fn get_traffic_counter(&self, id: &str) -> FutoResult<Option<TrafficCounter>> {
        let Some(source) = self.get_traffic_source(id).await? else {
            return Ok(None);
        };
        let counter: TrafficCounter = Arc::new(move || {
            source().and_then(|traffic| traffic.get("uploadedBytes").and_then(Value::as_f64))
        });
        Ok(Some(counter))
    }

    pub fn submit_metric_backup_start(&self, id: &str) {
        let id = id.to_owned();
        self.submit(
            "Failed to submit backup start metric",
            move |options| async move { client::submit_metric_backup_start(&id, &options).await },
        );
    }

    pub fn submit_metric_backup_end(&self, id: &str, status: &str, duration_ms: f64) {
        let id = id.to_owned();
        let body = json!({ "durationMs": js::num(duration_ms), "status": status });
        self.submit("Failed to submit backup end metric", move |options| async move {
            client::submit_metric_backup_end(&id, &body, &options).await
        });
    }

    pub fn submit_metric_repository_size(&self, id: &str, size: f64) {
        let id = id.to_owned();
        let body = json!({ "sizeBytes": js::num(size) });
        self.submit(
            "Failed to submit repository size metric",
            move |options| async move {
                client::submit_metric_repository_size(&id, &body, &options).await
            },
        );
    }

    pub async fn report_schedule(&self, id: &str, schedule: &Value) -> FutoResult<()> {
        let (id, schedule) = (id.to_owned(), schedule.clone());
        self.request(|options| async move {
            client::update_repository_schedule(
                &id,
                &schedule,
                &options.timeout(SCHEDULE_REPORT_TIMEOUT),
            )
            .await
        })
        .await
        .map(|_| ())
    }

    pub fn submit_structured_log(&self, summary: &str, data: Value) {
        let body = json!({ "summary": summary, "data": data });
        self.submit("Failed to submit log", move |options| async move {
            client::submit_structured_log(&body, &options).await
        });
    }
}
