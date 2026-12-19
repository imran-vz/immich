use std::cmp::Ordering;

use chrono::{DateTime, Local, Utc};
use immich_core::enums::SystemMetadataKey;
use immich_db::repos::system_metadata as metadata_repo;
use immich_openapi::{ReleaseChannel, ReleaseEventV1, ReleaseType};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::ctx::Ctx;
use crate::jobs::{JobItem, JobResult, JobStatus};
use crate::system_config::get_config;
use crate::version::{SemVer, server_version};
use crate::websocket::ClientEvent;

const LOG_TARGET: &str = "VersionService";
const MIN_CHECK_INTERVAL_SECONDS: f64 = 50.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct VersionCheckMetadata {
    checked_at: String,
    release_version: String,
}

#[derive(Debug, Deserialize)]
struct VersionResponse {
    version: String,
    published_at: Option<Value>,
}

fn compare_identifier(left: &str, right: &str) -> Ordering {
    match (left.parse::<u64>(), right.parse::<u64>()) {
        (Ok(left), Ok(right)) => left.cmp(&right),
        (Ok(_), Err(_)) => Ordering::Less,
        (Err(_), Ok(_)) => Ordering::Greater,
        (Err(_), Err(_)) => left.cmp(right),
    }
}

fn compare_main(left: &SemVer, right: &SemVer) -> Ordering {
    (left.major, left.minor, left.patch).cmp(&(right.major, right.minor, right.patch))
}

fn compare_prerelease(left: &SemVer, right: &SemVer) -> Ordering {
    match (left.prerelease.is_empty(), right.prerelease.is_empty()) {
        (true, true) => return Ordering::Equal,
        (true, false) => return Ordering::Greater,
        (false, true) => return Ordering::Less,
        (false, false) => {}
    }
    for (left, right) in left.prerelease.iter().zip(&right.prerelease) {
        let ordering = compare_identifier(left, right);
        if ordering != Ordering::Equal {
            return ordering;
        }
    }
    left.prerelease.len().cmp(&right.prerelease.len())
}

fn compare(left: &SemVer, right: &SemVer) -> Ordering {
    compare_main(left, right).then_with(|| compare_prerelease(left, right))
}

pub fn is_available(server: &SemVer, release: &SemVer, include_prerelease: bool) -> bool {
    if compare(release, server) != Ordering::Greater {
        return false;
    }
    release.prerelease.is_empty()
        || include_prerelease
        || (!server.prerelease.is_empty() && compare_main(server, release) == Ordering::Equal)
}

pub fn release_type(left: &SemVer, right: &SemVer) -> Option<ReleaseType> {
    let comparison = compare(left, right);
    if comparison == Ordering::Equal {
        return None;
    }
    let (high, low) = if comparison == Ordering::Greater {
        (left, right)
    } else {
        (right, left)
    };
    let high_has_pre = !high.prerelease.is_empty();
    let low_has_pre = !low.prerelease.is_empty();
    if low_has_pre && !high_has_pre {
        if low.patch == 0 && low.minor == 0 {
            return Some(ReleaseType::Major);
        }
        if compare_main(low, high) == Ordering::Equal {
            if low.minor != 0 && low.patch == 0 {
                return Some(ReleaseType::Minor);
            }
            return Some(ReleaseType::Patch);
        }
    }
    let kind = if left.major != right.major {
        (ReleaseType::Major, ReleaseType::Premajor)
    } else if left.minor != right.minor {
        (ReleaseType::Minor, ReleaseType::Preminor)
    } else if left.patch != right.patch {
        (ReleaseType::Patch, ReleaseType::Prepatch)
    } else {
        return Some(ReleaseType::Prerelease);
    };
    Some(if high_has_pre { kind.1 } else { kind.0 })
}

fn parse_release(version: &str) -> Result<SemVer, String> {
    SemVer::parse(version).ok_or_else(|| format!("TypeError: Invalid Version: {version}"))
}

fn as_notification(
    channel: ReleaseChannel,
    metadata: &VersionCheckMetadata,
) -> Result<ReleaseEventV1, String> {
    let server = server_version();
    let release = parse_release(&metadata.release_version)?;
    Ok(ReleaseEventV1 {
        is_available: is_available(
            server,
            &release,
            channel == ReleaseChannel::ReleaseCandidate,
        ),
        checked_at: metadata.checked_at.clone(),
        server_version: server.to_response(),
        release_version: release.to_response(),
        r#type: release_type(server, &release),
    })
}

fn now_iso() -> String {
    Utc::now().format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

fn locale_string(published_at: Option<&Value>) -> String {
    let parsed = match published_at {
        Some(Value::String(text)) => DateTime::parse_from_rfc3339(text).ok(),
        _ => None,
    };
    match parsed {
        Some(date) => date
            .with_timezone(&Local)
            .format("%-m/%-d/%Y, %-I:%M:%S %p")
            .to_string(),
        None => "Invalid Date".to_owned(),
    }
}

async fn fetch_latest_release(
    ctx: &Ctx,
    channel: ReleaseChannel,
) -> Result<VersionResponse, String> {
    let mut url =
        reqwest::Url::parse(ctx.env.version_check_url).map_err(|error| error.to_string())?;
    url.query_pairs_mut().append_pair(
        "channel",
        match channel {
            ReleaseChannel::Stable => "stable",
            ReleaseChannel::ReleaseCandidate => "rc",
        },
    );
    let response = reqwest::get(url).await.map_err(|error| error.to_string())?;
    let status = response.status();
    if !status.is_success() {
        let body = response.text().await.unwrap_or_default();
        return Err(format!(
            "Version check request failed with status {}: {body}",
            status.as_u16()
        ));
    }
    response.json().await.map_err(|error| error.to_string())
}

fn elapsed_seconds(checked_at: &str) -> Option<f64> {
    let last = DateTime::parse_from_rfc3339(checked_at).ok()?;
    let elapsed = Utc::now().signed_duration_since(last.with_timezone(&Utc));
    Some(elapsed.num_milliseconds() as f64 / 1000.0)
}

async fn run_version_check(ctx: &Ctx) -> Result<JobStatus, String> {
    if !ctx.env.is_production() {
        return Ok(JobStatus::Skipped);
    }
    tracing::debug!(target: LOG_TARGET, "Running version check");

    let config = get_config(ctx, true)
        .await
        .map_err(|error| error.to_string())?;
    let check = &config.dto.new_version_check;
    if !check.enabled {
        return Ok(JobStatus::Skipped);
    }

    let state = metadata_repo::get(&ctx.db.jobs, SystemMetadataKey::VersionCheckState.as_str())
        .await
        .map_err(|error| error.to_string())?;
    let checked_at = state
        .as_ref()
        .and_then(|state| state.get("checkedAt"))
        .and_then(Value::as_str)
        .filter(|checked_at| !checked_at.is_empty());
    if let Some(elapsed) = checked_at.and_then(elapsed_seconds)
        && elapsed < MIN_CHECK_INTERVAL_SECONDS
    {
        return Ok(JobStatus::Skipped);
    }

    let release = fetch_latest_release(ctx, check.channel)
        .await
        .map_err(|cause| format!("Error: Failed to fetch latest release ({cause})"))?;
    let metadata = VersionCheckMetadata {
        checked_at: now_iso(),
        release_version: release.version.clone(),
    };
    let value = serde_json::to_value(&metadata).map_err(|error| error.to_string())?;
    metadata_repo::set(
        &ctx.db.jobs,
        SystemMetadataKey::VersionCheckState.as_str(),
        &value,
    )
    .await
    .map_err(|error| error.to_string())?;

    let notification = as_notification(check.channel, &metadata)?;
    if notification.is_available {
        tracing::info!(
            target: LOG_TARGET,
            "Found {}, released at {}",
            release.version,
            locale_string(release.published_at.as_ref())
        );
        ctx.ws
            .client_broadcast(ClientEvent::OnNewRelease(Box::new(notification)));
    }
    Ok(JobStatus::Success)
}

pub async fn handle_version_check(ctx: Ctx, _item: JobItem) -> JobResult {
    match run_version_check(&ctx).await {
        Ok(status) => Ok(status),
        Err(error) => {
            tracing::warn!(target: LOG_TARGET, "Unable to run version check: {error}");
            Ok(JobStatus::Failed)
        }
    }
}

pub async fn on_websocket_connect(ctx: &Ctx, user_id: Uuid) {
    let config = match get_config(ctx, true).await {
        Ok(config) => config,
        Err(error) => {
            tracing::warn!(target: LOG_TARGET, "Unable to load config: {error}");
            return;
        }
    };
    let check = &config.dto.new_version_check;
    if !check.enabled {
        return;
    }
    let state = match metadata_repo::get(&ctx.db.api, SystemMetadataKey::VersionCheckState.as_str())
        .await
    {
        Ok(Some(state)) => state,
        Ok(None) => return,
        Err(error) => {
            tracing::warn!(target: LOG_TARGET, "Unable to load version check state: {error}");
            return;
        }
    };
    let metadata = match serde_json::from_value::<VersionCheckMetadata>(state) {
        Ok(metadata) => metadata,
        Err(error) => {
            tracing::warn!(target: LOG_TARGET, "Invalid version check state: {error}");
            return;
        }
    };
    match as_notification(check.channel, &metadata) {
        Ok(notification) => {
            ctx.ws.client_send(
                [user_id.to_string()],
                ClientEvent::OnNewRelease(Box::new(notification)),
            );
        }
        Err(error) => {
            tracing::warn!(target: LOG_TARGET, "Unable to send release notification: {error}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn version(value: &str) -> SemVer {
        SemVer::parse(value).unwrap_or(SemVer {
            major: -1,
            minor: -1,
            patch: -1,
            prerelease: Vec::new(),
        })
    }

    #[test]
    fn availability_matches_semver_intersects() {
        let cases = [
            ("1.2.3", "1.2.4", false, true),
            ("1.2.3", "1.2.3", false, false),
            ("1.2.3", "1.2.2", false, false),
            ("1.2.3", "1.3.0-rc.1", false, false),
            ("1.2.3", "1.3.0-rc.1", true, true),
            ("1.3.0-rc.1", "1.3.0-rc.2", false, true),
            ("1.3.0-rc.1", "1.3.0", false, true),
            ("1.3.0-rc.1", "1.4.0-rc.1", false, false),
            ("1.3.0-rc.10", "1.3.0-rc.9", true, false),
            ("2.0.0", "10.0.0", false, true),
        ];
        for (server, release, include, expected) in cases {
            assert_eq!(
                is_available(&version(server), &version(release), include),
                expected,
                "{server} -> {release}"
            );
        }
    }

    #[test]
    fn release_type_matches_semver_diff() {
        let cases = [
            ("1.2.3", "1.2.3", None),
            ("1.2.3", "2.0.0", Some(ReleaseType::Major)),
            ("1.2.3", "1.3.0", Some(ReleaseType::Minor)),
            ("1.2.3", "1.2.4", Some(ReleaseType::Patch)),
            ("1.2.3", "1.3.0-rc.1", Some(ReleaseType::Preminor)),
            ("1.2.3", "2.0.0-rc.1", Some(ReleaseType::Premajor)),
            ("1.2.3", "1.2.4-rc.1", Some(ReleaseType::Prepatch)),
            ("1.3.0-rc.1", "1.3.0-rc.2", Some(ReleaseType::Prerelease)),
            ("1.3.0-rc.1", "1.3.0", Some(ReleaseType::Minor)),
            ("1.0.0-rc.1", "1.0.0", Some(ReleaseType::Major)),
            ("1.3.1-rc.1", "1.3.1", Some(ReleaseType::Patch)),
            ("1.3.0-rc.1", "1.4.0", Some(ReleaseType::Minor)),
            ("2.0.0", "1.9.0", Some(ReleaseType::Major)),
        ];
        for (left, right, expected) in cases {
            assert_eq!(
                release_type(&version(left), &version(right)),
                expected,
                "{left} -> {right}"
            );
        }
    }
}
