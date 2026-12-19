use std::sync::RwLock;

use crate::consts::SDK_VERSION;
use crate::module_config::HostInfo;

pub const SDK_VERSION_HEADER: &str = "x-sdk-version";
pub const HOST_APP_HEADER: &str = "x-host-app";
pub const HOST_VERSION_HEADER: &str = "x-host-version";

static CURRENT_HOST: RwLock<Option<HostInfo>> = RwLock::new(None);
static FETCH_USER_AGENT: RwLock<Option<String>> = RwLock::new(None);

pub fn set_fetch_user_agent(user_agent: Option<String>) {
    if let Ok(mut current) = FETCH_USER_AGENT.write() {
        *current = user_agent;
    }
}

pub fn fetch_user_agent() -> Option<String> {
    FETCH_USER_AGENT
        .read()
        .ok()
        .and_then(|user_agent| user_agent.clone())
}

pub fn apply_client_headers(host: Option<&HostInfo>) {
    if let Ok(mut current) = CURRENT_HOST.write() {
        *current = host.cloned();
    }
}

fn current_host() -> Option<HostInfo> {
    CURRENT_HOST.read().ok().and_then(|host| host.clone())
}

pub fn client_headers() -> Vec<(&'static str, String)> {
    let mut headers = vec![(SDK_VERSION_HEADER, SDK_VERSION.to_owned())];
    if let Some(host) = current_host() {
        headers.push((HOST_APP_HEADER, host.app));
        headers.push((HOST_VERSION_HEADER, host.version));
    }
    headers
}

pub fn restic_user_agent() -> String {
    let mut parts = vec![
        "restic".to_owned(),
        format!("futo-backups-sdk/{SDK_VERSION}"),
    ];
    if let Some(host) = current_host() {
        parts.push(format!("{}/{}", host.app, host.version));
    }
    parts.join(" ")
}
