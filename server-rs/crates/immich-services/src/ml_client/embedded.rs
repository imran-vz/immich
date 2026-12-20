use std::process::Stdio;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::{Duration, Instant};

use tokio::process::{Child, ChildStdin, Command};

use super::MlError;

const LOG_CONTEXT: &str = "MachineLearningRepository";
const STATUS_TIMEOUT: Duration = Duration::from_secs(5);
const STATUS_CHECKS_PER_LIMIT: u32 = 10;
const STARTUP_TIMEOUT: Duration = Duration::from_secs(120);

static GLOBAL: LazyLock<Option<Arc<EmbeddedMl>>> = LazyLock::new(|| {
    let enabled = immich_core::env::Env::from_process().is_ok_and(|env| env.rs.ml_embedded);
    enabled.then(|| Arc::new(EmbeddedMl::from_process()))
});

fn seconds(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|value| value.trim().parse::<f64>().ok())
        .map_or(default, |value| value.max(0.0) as u64)
}

#[derive(Debug)]
struct Running {
    child: Child,
    url: String,
    _stdin: Option<ChildStdin>,
}

#[derive(Debug)]
pub struct EmbeddedMl {
    ttl: Duration,
    poll: Duration,
    limit: Duration,
    child: tokio::sync::Mutex<Option<Running>>,
    active: AtomicUsize,
    last_used: Mutex<Instant>,
    reaper: Mutex<bool>,
    http: reqwest::Client,
}

#[derive(Debug)]
pub struct Lease {
    owner: Arc<EmbeddedMl>,
    url: String,
}

impl Lease {
    pub fn url(&self) -> &str {
        &self.url
    }

    pub async fn within_limit<T>(&self, work: impl Future<Output = T>) -> Result<T, MlError> {
        let limit = self.owner.limit;
        if limit.is_zero() {
            return Ok(work.await);
        }
        let mut work = std::pin::pin!(work);
        let mut since = Instant::now();
        loop {
            let wait = limit / STATUS_CHECKS_PER_LIMIT;
            if let Ok(done) = tokio::time::timeout(wait, work.as_mut()).await {
                return Ok(done);
            }
            if self.owner.is_downloading(&self.url).await {
                since = Instant::now();
            } else if since.elapsed() >= limit {
                self.owner.abandon(&self.url).await;
                return Err(MlError::TimedOut(limit));
            }
        }
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        self.owner.touch();
        self.owner.active.fetch_sub(1, Ordering::SeqCst);
    }
}

pub async fn lease() -> Result<Option<Lease>, MlError> {
    match GLOBAL.as_ref() {
        Some(embedded) => embedded.acquire().await.map(Some),
        None => Ok(None),
    }
}

impl EmbeddedMl {
    fn from_process() -> Self {
        Self::new(
            Duration::from_secs(seconds("MACHINE_LEARNING_MODEL_TTL", 300)),
            Duration::from_secs(seconds("MACHINE_LEARNING_MODEL_TTL_POLL_S", 10).max(1)),
            Duration::from_secs(seconds("MACHINE_LEARNING_WORKER_TIMEOUT", 300)),
        )
    }

    pub fn new(ttl: Duration, poll: Duration, limit: Duration) -> Self {
        Self {
            ttl,
            poll,
            limit,
            child: tokio::sync::Mutex::new(None),
            active: AtomicUsize::new(0),
            last_used: Mutex::new(Instant::now()),
            reaper: Mutex::new(false),
            http: reqwest::Client::new(),
        }
    }

    fn touch(&self) {
        *self
            .last_used
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Instant::now();
    }

    fn idle_for(&self) -> Option<Duration> {
        if self.active.load(Ordering::SeqCst) > 0 {
            return None;
        }
        Some(
            self.last_used
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .elapsed(),
        )
    }

    pub async fn acquire(self: &Arc<Self>) -> Result<Lease, MlError> {
        self.active.fetch_add(1, Ordering::SeqCst);
        self.touch();
        match self.ensure_running().await {
            Ok(url) => Ok(Lease {
                owner: Arc::clone(self),
                url,
            }),
            Err(error) => {
                self.active.fetch_sub(1, Ordering::SeqCst);
                Err(error)
            }
        }
    }

    async fn ensure_running(self: &Arc<Self>) -> Result<String, MlError> {
        let mut guard = self.child.lock().await;
        if let Some(running) = guard.as_mut() {
            match running.child.try_wait() {
                Ok(None) => return Ok(running.url.clone()),
                Ok(Some(status)) => {
                    tracing::warn!(target: LOG_CONTEXT, "Embedded machine learning process exited ({status}); restarting it.");
                }
                Err(error) => {
                    tracing::warn!(target: LOG_CONTEXT, "Embedded machine learning process is unreachable ({error}); restarting it.");
                }
            }
            *guard = None;
        }
        let running = self.spawn().await.map_err(|error| {
            MlError::Response(format!(
                "Unable to start embedded machine learning: {error}"
            ))
        })?;
        let url = running.url.clone();
        *guard = Some(running);
        drop(guard);
        self.start_reaper();
        Ok(url)
    }

    async fn spawn(&self) -> Result<Running, MlError> {
        let port = std::net::TcpListener::bind(("127.0.0.1", 0))?
            .local_addr()?
            .port();
        let executable = std::env::current_exe()?;
        tracing::info!(target: LOG_CONTEXT, "Starting embedded machine learning on port {port}.");
        let mut child = Command::new(executable)
            .arg("ml")
            .arg("--exit-on-stdin-close")
            .env("IMMICH_HOST", "127.0.0.1")
            .env("IMMICH_PORT", port.to_string())
            .env("MACHINE_LEARNING_MODEL_TTL_POLL_S", "0")
            .stdin(Stdio::piped())
            .kill_on_drop(true)
            .spawn()?;
        let stdin = child.stdin.take();
        let url = format!("http://127.0.0.1:{port}/");
        let ping = format!("{url}ping");
        let started = Instant::now();
        loop {
            if let Ok(Some(status)) = child.try_wait() {
                return Err(MlError::Response(format!(
                    "Embedded machine learning process exited during startup ({status})"
                )));
            }
            let ready = self
                .http
                .get(&ping)
                .timeout(Duration::from_secs(2))
                .send()
                .await
                .is_ok_and(|response| response.status().is_success());
            if ready {
                return Ok(Running {
                    child,
                    url,
                    _stdin: stdin,
                });
            }
            if started.elapsed() > STARTUP_TIMEOUT {
                let _ = child.kill().await;
                return Err(MlError::Response(
                    "Embedded machine learning process did not become ready".to_owned(),
                ));
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }

    fn start_reaper(self: &Arc<Self>) {
        if self.ttl.is_zero() {
            return;
        }
        {
            let mut started = self.reaper.lock().unwrap_or_else(PoisonError::into_inner);
            if *started {
                return;
            }
            *started = true;
        }
        let owner = Arc::clone(self);
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(owner.poll).await;
                if owner.idle_for().is_some_and(|idle| idle > owner.ttl) && owner.stop().await {
                    tracing::info!(target: LOG_CONTEXT, "Stopped embedded machine learning due to inactivity.");
                }
            }
        });
    }

    async fn is_downloading(&self, url: &str) -> bool {
        let status = self
            .http
            .get(format!("{url}status"))
            .timeout(STATUS_TIMEOUT)
            .send()
            .await;
        match status {
            Ok(response) => response
                .json::<serde_json::Value>()
                .await
                .is_ok_and(|status| status["downloading"] == true),
            Err(_) => false,
        }
    }

    async fn abandon(&self, url: &str) {
        let mut guard = self.child.lock().await;
        if let Some(mut running) = guard.take_if(|running| running.url == url) {
            tracing::warn!(
                target: LOG_CONTEXT,
                "Embedded machine learning did not answer within {} seconds; stopping it.",
                self.limit.as_secs()
            );
            let _ = running.child.kill().await;
        }
    }

    pub async fn stop(&self) -> bool {
        let mut guard = self.child.lock().await;
        if self.active.load(Ordering::SeqCst) > 0 {
            return false;
        }
        match guard.take() {
            Some(mut running) => {
                let _ = running.child.kill().await;
                true
            }
            None => false,
        }
    }

    pub async fn running(&self) -> bool {
        let mut guard = self.child.lock().await;
        guard
            .as_mut()
            .is_some_and(|running| matches!(running.child.try_wait(), Ok(None)))
    }
}

#[cfg(test)]
mod tests {
    use axum::Router;
    use axum::routing::{get, post};

    use super::*;

    const LIMIT: Duration = Duration::from_millis(500);

    async fn embedded_with(app: Router) -> Arc<EmbeddedMl> {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let url = format!("http://{}/", listener.local_addr().expect("address"));
        tokio::spawn(async move { axum::serve(listener, app).await });
        let mut child = Command::new("sleep")
            .arg("60")
            .stdin(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .expect("child");
        let stdin = child.stdin.take();
        let embedded = EmbeddedMl::new(Duration::ZERO, Duration::from_secs(1), LIMIT);
        *embedded.child.lock().await = Some(Running {
            child,
            url,
            _stdin: stdin,
        });
        Arc::new(embedded)
    }

    fn status(downloading: bool) -> Router {
        Router::new().route(
            "/status",
            get(move || async move { format!("{{\"downloading\":{downloading}}}") }),
        )
    }

    #[tokio::test]
    async fn idle_only_without_active_leases() {
        let embedded = Arc::new(EmbeddedMl::new(
            Duration::from_secs(1),
            Duration::from_secs(1),
            LIMIT,
        ));
        assert!(embedded.idle_for().is_some());
        embedded.active.fetch_add(1, Ordering::SeqCst);
        assert!(embedded.idle_for().is_none());
        embedded.active.fetch_sub(1, Ordering::SeqCst);
        assert!(!embedded.stop().await);
        assert!(!embedded.running().await);
    }

    #[tokio::test]
    async fn a_frozen_process_is_stopped_after_the_limit() {
        let embedded = embedded_with(status(false).route(
            "/predict",
            post(|| async {
                tokio::time::sleep(Duration::from_secs(60)).await;
            }),
        ))
        .await;
        let lease = embedded.acquire().await.expect("lease");
        let started = Instant::now();
        let client = crate::ml_client::MlClient::new();
        let error = client
            .predict_embedded(
                &lease,
                &crate::ml_client::ModelPayload::Text("x".to_owned()),
                &serde_json::json!({}),
            )
            .await
            .expect_err("must time out");
        assert!(matches!(error, MlError::TimedOut(LIMIT)), "{error:?}");
        assert!(error.is_outage());
        assert!(started.elapsed() >= LIMIT);
        assert!(started.elapsed() < LIMIT * 6);
        assert!(!embedded.running().await);
    }

    #[tokio::test]
    async fn downloading_a_model_does_not_count_towards_the_limit() {
        let embedded = embedded_with(status(true)).await;
        let lease = embedded.acquire().await.expect("lease");
        let result = lease
            .within_limit(async {
                tokio::time::sleep(LIMIT * 3).await;
                "loaded"
            })
            .await;
        assert_eq!(result.ok(), Some("loaded"));
        assert!(embedded.running().await);
    }

    #[tokio::test]
    async fn abandoning_an_old_process_leaves_its_replacement_alone() {
        let embedded = embedded_with(status(false)).await;
        embedded.abandon("http://127.0.0.1:1/").await;
        assert!(embedded.running().await);
    }
}
