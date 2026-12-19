use std::process::Stdio;
use std::time::Duration;

use tokio::process::{Child, Command};

use crate::database_backup::BackupError;

pub const HEALTH_CHECK_ENV: &str = "IMMICH_RS_HEALTH_CHECK_WORKER";
const HEALTH_CHECK_HOST: &str = "127.0.0.1";
const HEALTH_CHECK_PORT: &str = "33001";
const HEALTH_CHECK_TIMEOUT: Duration = Duration::from_secs(180);
const PING_INTERVAL: Duration = Duration::from_secs(1);

pub fn is_health_check_worker() -> bool {
    std::env::var(HEALTH_CHECK_ENV).is_ok_and(|value| value == "true")
}

fn spawn_worker() -> Result<Child, BackupError> {
    let executable = std::env::current_exe().map_err(|error| {
        BackupError::Message(format!(
            "Server health check failed, process threw: Error: {error}"
        ))
    })?;
    Command::new(executable)
        .arg("serve")
        .env("IMMICH_HOST", HEALTH_CHECK_HOST)
        .env("IMMICH_PORT", HEALTH_CHECK_PORT)
        .env("IMMICH_WORKERS_INCLUDE", "api")
        .env_remove("IMMICH_WORKERS_EXCLUDE")
        .env(HEALTH_CHECK_ENV, "true")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| {
            BackupError::Message(format!(
                "Server health check failed, process threw: Error: {error}"
            ))
        })
}

fn exit_reason(status: std::process::ExitStatus) -> String {
    use std::os::unix::process::ExitStatusExt;
    if let Some(code) = status.code() {
        return code.to_string();
    }
    match status.signal() {
        Some(1) => "SIGHUP".to_owned(),
        Some(2) => "SIGINT".to_owned(),
        Some(6) => "SIGABRT".to_owned(),
        Some(9) => "SIGKILL".to_owned(),
        Some(11) => "SIGSEGV".to_owned(),
        Some(15) => "SIGTERM".to_owned(),
        Some(other) => other.to_string(),
        None => "null".to_owned(),
    }
}

async fn ping(client: &reqwest::Client) -> bool {
    let url = format!("http://{HEALTH_CHECK_HOST}:{HEALTH_CHECK_PORT}/api/server/ping");
    client
        .get(url)
        .timeout(PING_INTERVAL * 5)
        .send()
        .await
        .is_ok_and(|response| response.status().is_success())
}

fn terminate(child: &mut Child) {
    if let Some(pid) = child
        .id()
        .and_then(|pid| rustix::process::Pid::from_raw(pid as i32))
        && rustix::process::kill_process(pid, rustix::process::Signal::TERM).is_ok()
    {
        return;
    }
    let _ = child.start_kill();
}

pub async fn check_api_health() -> Result<(), BackupError> {
    let mut child = spawn_worker()?;
    let client = reqwest::Client::new();
    let deadline = tokio::time::sleep(HEALTH_CHECK_TIMEOUT);
    tokio::pin!(deadline);
    let result = loop {
        tokio::select! {
            status = child.wait() => {
                let reason = match status {
                    Ok(status) => exit_reason(status),
                    Err(error) => error.to_string(),
                };
                break Err(BackupError::Message(format!(
                    "Server health check failed, server exited with {reason}"
                )));
            }
            () = &mut deadline => {
                break Err(BackupError::Message(
                    "Server health check failed, took too long to start.".to_owned(),
                ));
            }
            healthy = async {
                tokio::time::sleep(PING_INTERVAL).await;
                ping(&client).await
            } => {
                if healthy {
                    break Ok(());
                }
            }
        }
    };
    terminate(&mut child);
    let _ = tokio::time::timeout(Duration::from_secs(30), child.wait()).await;
    result
}
