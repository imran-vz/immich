use std::process::Stdio;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::{Duration, Instant};

use tokio::process::{Child, ChildStdin, Command};

use super::MlError;

const LOG_CONTEXT: &str = "MachineLearningRepository";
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
        )
    }

    pub fn new(ttl: Duration, poll: Duration) -> Self {
        Self {
            ttl,
            poll,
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
        let running = self.spawn().await?;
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
    use super::*;

    #[tokio::test]
    async fn idle_only_without_active_leases() {
        let embedded = Arc::new(EmbeddedMl::new(
            Duration::from_secs(1),
            Duration::from_secs(1),
        ));
        assert!(embedded.idle_for().is_some());
        embedded.active.fetch_add(1, Ordering::SeqCst);
        assert!(embedded.idle_for().is_none());
        embedded.active.fetch_sub(1, Ordering::SeqCst);
        assert!(!embedded.stop().await);
        assert!(!embedded.running().await);
    }
}
