use std::collections::HashMap;
use std::os::fd::OwnedFd;
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use command_fds::{CommandFdExt, FdMapping};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;
use tokio::net::unix::OwnedWriteHalf;
use tokio::sync::{OnceCell, watch};

use crate::client_headers::client_headers;
use crate::error::{FutoError, FutoResult};
use crate::js;
use crate::module_config::Throttle;

pub const RESTIC_PROXY_BIN: &str = "restic-proxy";
const RESTIC_PROXY_READY_FD: i32 = 3;
const RESTIC_PROXY_READY_TIMEOUT: Duration = Duration::from_millis(10_000);
const RESTIC_PROXY_PROGRESS_INTERVAL_MS: u64 = 1000;

pub fn unthrottled() -> Throttle {
    Throttle {
        bytes_per_sec: Value::from(0),
        quiet_hours: None,
    }
}

fn quiet_hours_text(throttle: &Throttle) -> String {
    match &throttle.quiet_hours {
        None | Some(Value::Null) => String::new(),
        Some(value) => js::to_string(value),
    }
}

fn quiet_hours_value(throttle: &Throttle) -> Value {
    match &throttle.quiet_hours {
        None | Some(Value::Null) => Value::String(String::new()),
        Some(value) => value.clone(),
    }
}

pub fn proxy_env(
    api_url: &str,
    throttle: &Throttle,
    endpoints_listen: Option<&str>,
) -> Vec<(String, String)> {
    vec![
        ("RESTIC_PROXY_API_URL".to_owned(), api_url.to_owned()),
        ("RESTIC_PROXY_PORT".to_owned(), "0".to_owned()),
        (
            "RESTIC_PROXY_READY_FD".to_owned(),
            RESTIC_PROXY_READY_FD.to_string(),
        ),
        (
            "RESTIC_PROXY_PROGRESS_INTERVAL_MS".to_owned(),
            RESTIC_PROXY_PROGRESS_INTERVAL_MS.to_string(),
        ),
        (
            "RESTIC_PROXY_THROTTLE_BYTES_PER_SEC".to_owned(),
            js::to_string(&throttle.bytes_per_sec),
        ),
        (
            "RESTIC_PROXY_THROTTLE_QUIET_HOURS".to_owned(),
            quiet_hours_text(throttle),
        ),
        (
            "RESTIC_PROXY_ENDPOINTS_LISTEN".to_owned(),
            endpoints_listen.unwrap_or_default().to_owned(),
        ),
        (
            "RESTIC_PROXY_HEADERS".to_owned(),
            client_headers()
                .into_iter()
                .map(|(name, value)| format!("{name}:{value}"))
                .collect::<Vec<_>>()
                .join(","),
        ),
    ]
}

pub fn throttle_control(throttle: &Throttle) -> String {
    js::stringify(&json!({
        "type": "throttle",
        "throttle": { "bytesPerSec": throttle.bytes_per_sec, "quietHours": quiet_hours_value(throttle) },
    }))
}

pub fn endpoints_control(session_token: &str, endpoints: &[Value]) -> String {
    js::stringify(&json!({
        "type": "endpoints",
        "endpoints": { "sessionToken": session_token, "endpoints": endpoints },
    }))
}

pub struct ResticProxy {
    pub address: String,
    pub port: Value,
    pub endpoints_port: Value,
    pid: Option<u32>,
    control: tokio::sync::Mutex<OwnedWriteHalf>,
    repositories: Mutex<Option<Value>>,
    exited: watch::Receiver<bool>,
}

impl ResticProxy {
    pub async fn is_available() -> bool {
        let path = std::env::var("PATH").unwrap_or_default();
        for directory in path.split(':') {
            let candidate = std::path::Path::new(directory).join(RESTIC_PROXY_BIN);
            if rustix::fs::access(&candidate, rustix::fs::Access::EXEC_OK).is_ok() {
                return true;
            }
        }
        false
    }

    pub async fn create(
        api_url: &str,
        throttle: &Throttle,
        endpoints_listen: Option<&str>,
    ) -> FutoResult<Arc<Self>> {
        let (parent, child_end) = std::os::unix::net::UnixStream::pair()?;
        let mut command = tokio::process::Command::new(RESTIC_PROXY_BIN);
        command
            .envs(proxy_env(api_url, throttle, endpoints_listen))
            .stdin(Stdio::null())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .kill_on_drop(false);
        command
            .fd_mappings(vec![FdMapping {
                parent_fd: OwnedFd::from(child_end),
                child_fd: RESTIC_PROXY_READY_FD,
            }])
            .map_err(|error| FutoError::error(error.to_string()))?;
        let mut child = command.spawn()?;
        drop(command);
        parent.set_nonblocking(true)?;
        let stream = UnixStream::from_std(parent)?;
        let (read, write) = stream.into_split();
        let mut lines = BufReader::new(read).lines();
        let pid = child.id();
        let (exit_sender, exit_receiver) = watch::channel(false);
        let (spawn_error_sender, spawn_error_receiver) = tokio::sync::oneshot::channel::<()>();
        tokio::spawn(async move {
            let _ = child.wait().await;
            let _ = exit_sender.send(true);
            let _ = spawn_error_sender.send(());
        });
        let ready = tokio::time::timeout(RESTIC_PROXY_READY_TIMEOUT, async {
            tokio::select! {
                line = lines.next_line() => match line {
                    Ok(Some(line)) => Ok(line),
                    _ => Err(FutoError::error(format!("{RESTIC_PROXY_BIN} exited before reporting an address"))),
                },
                _ = spawn_error_receiver => Err(FutoError::error(format!("{RESTIC_PROXY_BIN} exited before reporting an address"))),
            }
        })
        .await;
        let line = match ready {
            Ok(Ok(line)) => line,
            _ => {
                kill(pid);
                return Err(FutoError::error(format!(
                    "{RESTIC_PROXY_BIN} did not report an address"
                )));
            }
        };
        let message: Value = match serde_json::from_str(&line) {
            Ok(message) => message,
            Err(_) => {
                kill(pid);
                return Err(FutoError::error(format!(
                    "{RESTIC_PROXY_BIN} did not report an address"
                )));
            }
        };
        let proxy = Arc::new(Self {
            address: message
                .get("address")
                .map(js::to_string)
                .unwrap_or_else(|| "undefined".to_owned()),
            port: message.get("port").cloned().unwrap_or(Value::Null),
            endpoints_port: message.get("endpointsPort").cloned().unwrap_or(Value::Null),
            pid,
            control: tokio::sync::Mutex::new(write),
            repositories: Mutex::new(None),
            exited: exit_receiver,
        });
        let weak = Arc::downgrade(&proxy);
        tokio::spawn(async move {
            while let Ok(Some(line)) = lines.next_line().await {
                let Some(proxy) = weak.upgrade() else {
                    return;
                };
                proxy.on_message(&line);
            }
        });
        Ok(proxy)
    }

    fn on_message(&self, line: &str) {
        let Ok(message) = serde_json::from_str::<Value>(line) else {
            return;
        };
        if js::get_str(&message, "type") == Some("progress")
            && let Some(repositories) = message
                .get("repositories")
                .filter(|value| js::truthy(value))
            && let Ok(mut current) = self.repositories.lock()
        {
            *current = Some(repositories.clone());
        }
    }

    pub fn get_traffic(&self, repository_id: &str) -> Option<Value> {
        let repositories = self.repositories.lock().ok()?.clone()?;
        Some(
            repositories
                .get(repository_id)
                .cloned()
                .unwrap_or_else(|| json!({ "uploadedBytes": 0, "downloadedBytes": 0 })),
        )
    }

    pub fn create_url(&self, repository_id: &str, access_token: &str) -> String {
        format!(
            "rest:http://{repository_id}:{access_token}@{}",
            self.address
        )
    }

    async fn write_control(&self, line: String) {
        let mut control = self.control.lock().await;
        let _ = control.write_all(format!("{line}\n").as_bytes()).await;
    }

    pub async fn throttle(&self, throttle: &Throttle) {
        self.write_control(throttle_control(throttle)).await;
    }

    pub async fn endpoints(&self, session_token: &str, endpoints: &[Value]) {
        self.write_control(endpoints_control(session_token, endpoints))
            .await;
    }

    pub fn has_exited(&self) -> bool {
        *self.exited.borrow()
    }

    pub async fn wait_exit(&self) {
        let mut exited = self.exited.clone();
        let _ = exited.wait_for(|exited| *exited).await;
    }

    pub async fn stop(&self) {
        if self.has_exited() {
            return;
        }
        kill(self.pid);
        self.wait_exit().await;
    }
}

fn kill(pid: Option<u32>) {
    if let Some(pid) = pid.and_then(|pid| i32::try_from(pid).ok())
        && let Some(pid) = rustix::process::Pid::from_raw(pid)
    {
        let _ = rustix::process::kill_process(pid, rustix::process::Signal::TERM);
    }
}

type Slot = Arc<OnceCell<Arc<ResticProxy>>>;

#[derive(Default)]
pub struct ProxyPool {
    pool: Arc<Mutex<HashMap<String, Slot>>>,
    available: OnceCell<bool>,
    throttle: Mutex<Option<Throttle>>,
    throttle_initialized: std::sync::atomic::AtomicBool,
}

impl ProxyPool {
    pub fn set_throttle(&self, throttle: Option<Throttle>) {
        if let Ok(mut current) = self.throttle.lock() {
            *current = throttle;
            self.throttle_initialized
                .store(true, std::sync::atomic::Ordering::SeqCst);
        }
    }

    pub fn init_throttle(&self, throttle: impl FnOnce() -> Option<Throttle>) {
        if !self
            .throttle_initialized
            .load(std::sync::atomic::Ordering::SeqCst)
        {
            self.set_throttle(throttle());
        }
    }

    pub fn throttle(&self) -> Throttle {
        self.throttle
            .lock()
            .ok()
            .and_then(|throttle| throttle.clone())
            .unwrap_or_else(unthrottled)
    }

    pub async fn is_available(&self) -> bool {
        *self.available.get_or_init(ResticProxy::is_available).await
    }

    pub async fn get_proxy(&self, api_url: &str) -> FutoResult<Arc<ResticProxy>> {
        let throttle = self.throttle();
        let api_url_owned = api_url.to_owned();
        self.spawn(api_url, move || async move {
            ResticProxy::create(&api_url_owned, &throttle, None).await
        })
        .await
    }

    pub async fn get_endpoints_proxy(
        &self,
        api_url: &str,
        endpoints_listen: &str,
    ) -> FutoResult<Arc<ResticProxy>> {
        let throttle = self.throttle();
        let api_url_owned = api_url.to_owned();
        let listen = endpoints_listen.to_owned();
        self.spawn(&format!("endpoints:{endpoints_listen}"), move || async move {
            ResticProxy::create(&api_url_owned, &throttle, Some(&listen)).await
        })
        .await
    }

    pub async fn find_proxy(&self, api_url: &str) -> Option<Arc<ResticProxy>> {
        let slot = self.pool.lock().ok()?.get(api_url).cloned()?;
        slot.get_or_try_init(|| async { Err::<Arc<ResticProxy>, ()>(()) })
            .await
            .ok()
            .cloned()
    }

    async fn spawn<F, Fut>(&self, key: &str, create: F) -> FutoResult<Arc<ResticProxy>>
    where
        F: FnOnce() -> Fut,
        Fut: std::future::Future<Output = FutoResult<Arc<ResticProxy>>>,
    {
        let slot = {
            let mut pool = self
                .pool
                .lock()
                .map_err(|_| FutoError::error("restic-proxy pool is unavailable"))?;
            pool.entry(key.to_owned()).or_default().clone()
        };
        let mut created = false;
        let result = slot
            .get_or_try_init(|| async {
                created = true;
                create().await
            })
            .await
            .cloned();
        match result {
            Ok(proxy) => {
                if created {
                    let pool = Arc::downgrade(&self.pool);
                    let watched = proxy.clone();
                    let key = key.to_owned();
                    let slot = slot.clone();
                    tokio::spawn(async move {
                        watched.wait_exit().await;
                        if let Some(pool) = pool.upgrade()
                            && let Ok(mut pool) = pool.lock()
                            && pool
                                .get(&key)
                                .is_some_and(|current| Arc::ptr_eq(current, &slot))
                        {
                            pool.remove(&key);
                        }
                    });
                }
                Ok(proxy)
            }
            Err(error) => {
                if let Ok(mut pool) = self.pool.lock()
                    && pool
                        .get(key)
                        .is_some_and(|current| Arc::ptr_eq(current, &slot))
                {
                    pool.remove(key);
                }
                Err(error)
            }
        }
    }

    pub fn running(&self) -> Vec<Arc<ResticProxy>> {
        self.pool
            .lock()
            .map(|pool| {
                pool.values()
                    .filter_map(|slot| slot.get().cloned())
                    .collect()
            })
            .unwrap_or_default()
    }

    pub async fn on_module_config_update(&self, throttle: Option<Throttle>) {
        self.set_throttle(throttle);
        let throttle = self.throttle();
        for proxy in self.running() {
            proxy.throttle(&throttle).await;
        }
    }

    pub async fn shutdown(&self) {
        for proxy in self.running() {
            proxy.stop().await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_proxy_env() {
        let throttle = Throttle {
            bytes_per_sec: Value::from(1024),
            quiet_hours: Some(Value::from("22:00-06:00")),
        };
        let env = proxy_env("https://cloud.test/api", &throttle, Some("0.0.0.0:8000"));
        let find = |name: &str| {
            env.iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.clone())
        };
        assert_eq!(
            find("RESTIC_PROXY_API_URL").as_deref(),
            Some("https://cloud.test/api")
        );
        assert_eq!(find("RESTIC_PROXY_PORT").as_deref(), Some("0"));
        assert_eq!(find("RESTIC_PROXY_READY_FD").as_deref(), Some("3"));
        assert_eq!(
            find("RESTIC_PROXY_PROGRESS_INTERVAL_MS").as_deref(),
            Some("1000")
        );
        assert_eq!(
            find("RESTIC_PROXY_THROTTLE_BYTES_PER_SEC").as_deref(),
            Some("1024")
        );
        assert_eq!(
            find("RESTIC_PROXY_THROTTLE_QUIET_HOURS").as_deref(),
            Some("22:00-06:00")
        );
        assert_eq!(
            find("RESTIC_PROXY_ENDPOINTS_LISTEN").as_deref(),
            Some("0.0.0.0:8000")
        );
        assert!(
            find("RESTIC_PROXY_HEADERS")
                .is_some_and(|headers| headers.starts_with("x-sdk-version:"))
        );
        let unthrottled_env = proxy_env("u", &unthrottled(), None);
        let find = |name: &str| {
            unthrottled_env
                .iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.clone())
        };
        assert_eq!(
            find("RESTIC_PROXY_THROTTLE_BYTES_PER_SEC").as_deref(),
            Some("0")
        );
        assert_eq!(
            find("RESTIC_PROXY_THROTTLE_QUIET_HOURS").as_deref(),
            Some("")
        );
        assert_eq!(find("RESTIC_PROXY_ENDPOINTS_LISTEN").as_deref(), Some(""));
    }

    #[test]
    fn builds_control_messages() {
        assert_eq!(
            throttle_control(&unthrottled()),
            "{\"type\":\"throttle\",\"throttle\":{\"bytesPerSec\":0,\"quietHours\":\"\"}}"
        );
        assert_eq!(
            endpoints_control(
                "tok",
                &[json!({"name":"a","secretHash":"h","repositoryId":"r"})]
            ),
            "{\"type\":\"endpoints\",\"endpoints\":{\"sessionToken\":\"tok\",\"endpoints\":[{\"name\":\"a\",\"secretHash\":\"h\",\"repositoryId\":\"r\"}]}}"
        );
    }
}
