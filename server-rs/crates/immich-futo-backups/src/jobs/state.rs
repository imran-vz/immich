use std::path::{Component, Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::backends::local::resolve_path;
use crate::js;

const HALF_LIFE_MS: f64 = 10.0 * 60_000.0;
const WARM_UP_MS: f64 = 10_000.0;
const CORRECTION_HALF_LIFE_MS: f64 = 60_000.0;
const DEADBAND_MS: f64 = 30_000.0;
const DEADBAND_SHARE: f64 = 0.03;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UploadRate {
    pub bytes: f64,
    pub duration: f64,
    pub last_bytes: f64,
    pub last_at: f64,
    pub moving: bool,
}

pub fn start_upload_rate(bytes: f64, at: f64) -> UploadRate {
    UploadRate {
        bytes: 0.0,
        duration: 0.0,
        last_bytes: bytes,
        last_at: at,
        moving: false,
    }
}

pub fn sample_upload_rate(rate: UploadRate, bytes: f64, at: f64) -> UploadRate {
    if !rate.moving {
        return UploadRate {
            last_bytes: bytes,
            last_at: at,
            moving: bytes > rate.last_bytes,
            ..rate
        };
    }
    let elapsed = at - rate.last_at;
    let decay = 0.5_f64.powf(elapsed / HALF_LIFE_MS);
    UploadRate {
        bytes: rate.bytes * decay + bytes - rate.last_bytes,
        duration: rate.duration * decay + elapsed,
        last_bytes: bytes,
        last_at: at,
        moving: true,
    }
}

pub fn get_bytes_per_ms(rate: &UploadRate) -> Option<f64> {
    (rate.duration >= WARM_UP_MS && rate.bytes > 0.0).then(|| rate.bytes / rate.duration)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shown {
    pub remaining: f64,
    pub at: f64,
}

pub fn ease_remaining(shown: Option<Shown>, remaining: f64, now: f64) -> Shown {
    let Some(shown) = shown else {
        return Shown {
            remaining: remaining.max(0.0),
            at: now,
        };
    };
    let elapsed = now - shown.at;
    let counted = shown.remaining - elapsed;
    let eased = counted + (remaining - counted) * (1.0 - 0.5_f64.powf(elapsed / CORRECTION_HALF_LIFE_MS));
    Shown {
        remaining: eased.max(0.0),
        at: now,
    }
}

pub fn hold_published_end(published: Option<&str>, shown: Shown) -> Option<String> {
    let end = shown.at + shown.remaining;
    let published_at = published
        .and_then(js::parse_date)
        .map_or(0.0, |date| date.timestamp_millis() as f64);
    let deadband = DEADBAND_MS.max(shown.remaining * DEADBAND_SHARE);
    if published_at > shown.at && (end - published_at).abs() <= deadband {
        return published.map(str::to_owned);
    }
    if !end.is_finite() {
        return None;
    }
    #[allow(clippy::cast_possible_truncation)]
    js::from_ms(end.trunc() as i64).map(js::iso)
}

fn date_ms(value: Option<&Value>) -> Option<f64> {
    value
        .and_then(Value::as_str)
        .and_then(js::parse_date)
        .map(|date| date.timestamp_millis() as f64)
}

fn to_run_from_job(job: Option<&Value>) -> Option<Value> {
    let job = job?;
    let status = js::get_str(job, "status")?;
    if !matches!(status, "complete" | "warn" | "failed" | "cancelled" | "incomplete") {
        return None;
    }
    let start = job.get("start").filter(|start| js::truthy(start))?;
    let at = job.get("end").filter(|end| !end.is_null()).unwrap_or(start);
    let duration = match (date_ms(Some(at)), date_ms(Some(start))) {
        (Some(at), Some(start)) => js::num(at - start),
        _ => Value::Null,
    };
    Some(json!({ "jobId": job.get("id"), "status": status, "at": at, "duration": duration }))
}

fn to_run_from_metrics(metrics: &Value) -> Option<Value> {
    let last_backup = metrics.get("lastBackup").filter(|value| js::truthy(value))?;
    let mut run = Map::new();
    run.insert(
        "status".to_owned(),
        metrics
            .get("lastBackupStatus")
            .filter(|value| !value.is_null())
            .cloned()
            .unwrap_or_else(|| Value::String("complete".to_owned())),
    );
    run.insert("at".to_owned(), last_backup.clone());
    if let Some(duration) = metrics.get("lastBackupDuration").filter(|value| !value.is_null()) {
        run.insert("duration".to_owned(), duration.clone());
    }
    Some(Value::Object(run))
}

fn newest(a: Option<Value>, b: Option<Value>) -> Option<Value> {
    match (&a, &b) {
        (None, _) => b,
        (Some(first), Some(second)) => {
            let first_at = date_ms(first.get("at")).unwrap_or(f64::NAN);
            let second_at = date_ms(second.get("at")).unwrap_or(f64::NAN);
            if second_at > first_at { b } else { a }
        }
        (Some(_), None) => a,
    }
}

pub fn derive_backup_state(jobs: &Value, metrics: &Value) -> Value {
    let last = newest(to_run_from_job(jobs.get("lastFinished")), to_run_from_metrics(metrics));
    let active = jobs.get("active");
    let mut state = Map::new();
    match active.and_then(|active| js::get_str(active, "status")) {
        Some("running") => {
            let active = active.cloned().unwrap_or(Value::Null);
            state.insert("state".to_owned(), Value::String("running".to_owned()));
            state.insert("jobId".to_owned(), active.get("id").cloned().unwrap_or(Value::Null));
            if let Some(since) = active.get("start").filter(|value| !value.is_null()) {
                state.insert("since".to_owned(), since.clone());
            }
            if let Some(progress) = active.get("progress").filter(|value| !value.is_null()) {
                state.insert("progress".to_owned(), progress.clone());
            }
        }
        Some("queued") => {
            let active = active.cloned().unwrap_or(Value::Null);
            state.insert("state".to_owned(), Value::String("queued".to_owned()));
            state.insert("jobId".to_owned(), active.get("id").cloned().unwrap_or(Value::Null));
            if let Some(since) = active.get("queuedAt").filter(|value| !value.is_null()) {
                state.insert("since".to_owned(), since.clone());
            }
        }
        _ => {
            let status = last
                .as_ref()
                .and_then(|last| last.get("status"))
                .filter(|status| !status.is_null())
                .cloned()
                .unwrap_or_else(|| Value::String("never".to_owned()));
            state.insert("state".to_owned(), status);
        }
    }
    if let Some(last) = last {
        state.insert("last".to_owned(), last);
    }
    Value::Object(state)
}

pub const RESUME_BASE_DELAY_MS: f64 = 60_000.0;
pub const RESUME_MAX_DELAY_MS: f64 = 60.0 * 60_000.0;
pub const RESUME_HISTORY_LIMIT: i64 = 20;
const RESUME_PROGRESS_MS: f64 = 10.0 * 60_000.0;

pub fn get_resume_delay(history: &[Value]) -> f64 {
    let mut stalled = 0;
    for job in history {
        if js::get_str(job, "status") != Some("incomplete") {
            break;
        }
        if !job.get("start").is_some_and(js::truthy) {
            continue;
        }
        let ran_for = match (date_ms(job.get("start")), date_ms(job.get("end"))) {
            (Some(start), Some(end)) => end - start,
            _ => 0.0,
        };
        if ran_for >= RESUME_PROGRESS_MS {
            break;
        }
        stalled += 1;
    }
    (RESUME_BASE_DELAY_MS * 2_f64.powi(stalled)).min(RESUME_MAX_DELAY_MS)
}

const KNOWN_CACHE_DIRECTORIES: &[&str] = &[
    "restic-cache",
    ".cache/restic",
    "Library/Caches/restic",
    "Library/Caches/FUTO Backups",
    "futo-backups-cache",
];
const KNOWN_STATE_DIRECTORIES: &[&str] = &[".yucca", "futo-backups-data", "Library/Application Support/FUTO Backups"];

pub fn escape_glob(path: &str) -> String {
    let mut output = String::with_capacity(path.len());
    for character in path.chars() {
        if matches!(character, '\\' | '*' | '?' | '[' | ']' | '{' | '}' | ',') {
            output.push('\\');
        }
        output.push(character);
    }
    output
}

fn at_any_depth(path: &str) -> String {
    format!("**/{}", escape_glob(path))
}

pub fn to_exclude_pattern(pattern: &str) -> String {
    let trimmed = pattern.trim();
    let mut trimmed = trimmed.to_owned();
    if trimmed.chars().count() > 1 {
        let first: String = trimmed.chars().take(1).collect();
        let rest: String = trimmed.chars().skip(1).collect();
        let rest = rest.trim_end_matches('/');
        trimmed = format!("{first}{rest}");
    }
    if trimmed.is_empty() || Path::new(&trimmed).is_absolute() || trimmed.starts_with("**") {
        return trimmed;
    }
    format!("**/{trimmed}")
}

fn relative(from: &Path, to: &Path) -> PathBuf {
    let from: Vec<Component> = from.components().collect();
    let to: Vec<Component> = to.components().collect();
    let common = from.iter().zip(to.iter()).take_while(|(a, b)| a == b).count();
    let mut output = PathBuf::new();
    for _ in common..from.len() {
        output.push("..");
    }
    for component in &to[common..] {
        output.push(component.as_os_str());
    }
    output
}

pub fn is_within(path: &str, root: &str) -> bool {
    let from_root = relative(&resolve_path(root), &resolve_path(path));
    let text = from_root.to_string_lossy();
    text != ".." && !text.starts_with("../") && !from_root.is_absolute()
}

fn names_path_or_ancestor(directory: &str, path: &str) -> bool {
    format!("{}/", resolve_path(path).to_string_lossy())
        .to_lowercase()
        .contains(&format!("/{}/", directory.to_lowercase()))
}

fn outermost(roots: &[String]) -> Vec<String> {
    let mut unique: Vec<String> = Vec::new();
    for root in roots {
        let resolved = resolve_path(root).to_string_lossy().into_owned();
        if !unique.contains(&resolved) {
            unique.push(resolved);
        }
    }
    unique
        .iter()
        .filter(|root| !unique.iter().any(|other| other != *root && is_within(root, other)))
        .cloned()
        .collect()
}

pub struct ExcludeLibrary {
    pub paths: Vec<String>,
    pub patterns: Vec<String>,
}

pub struct ExcludeInput<'a> {
    pub paths: &'a [String],
    pub exclude_paths: &'a [String],
    pub exclude_patterns: &'a [String],
    pub libraries: Vec<ExcludeLibrary>,
    pub cache_path: Option<String>,
    pub included_state_path: Option<String>,
    pub skip_known_directories: bool,
}

pub fn build_exclude_scopes(input: ExcludeInput<'_>) -> Vec<(Vec<String>, Vec<String>)> {
    let mut configured: Vec<String> = input
        .exclude_paths
        .iter()
        .map(|path| escape_glob(&resolve_path(path).to_string_lossy()))
        .collect();
    configured.extend(
        input
            .exclude_patterns
            .iter()
            .map(|pattern| to_exclude_pattern(pattern))
            .filter(|pattern| !pattern.is_empty()),
    );
    let keeps_state = |directory: &str| {
        input
            .included_state_path
            .as_deref()
            .is_none_or(|state| !names_path_or_ancestor(directory, state))
    };
    let mut known = Vec::new();
    if input.skip_known_directories {
        for directory in KNOWN_CACHE_DIRECTORIES.iter().chain(KNOWN_STATE_DIRECTORIES) {
            if keeps_state(directory) {
                known.push(at_any_depth(directory));
            }
        }
        if let Some(cache_path) = input.cache_path.as_deref().filter(|path| !path.is_empty()) {
            let state_contains_cache = input
                .included_state_path
                .as_deref()
                .is_some_and(|state| is_within(state, cache_path));
            if !state_contains_cache {
                known.push(escape_glob(&resolve_path(cache_path).to_string_lossy()));
            }
        }
    }
    let mut everywhere = configured;
    everywhere.extend(known);
    let library_roots: Vec<&String> = input.libraries.iter().flat_map(|library| library.paths.iter()).collect();
    let outside: Vec<String> = input
        .paths
        .iter()
        .filter(|path| !library_roots.iter().any(|root| is_within(path, root)))
        .cloned()
        .collect();
    let outside_libraries = outermost(&outside);
    let excluded_roots = |roots: &[String]| -> Vec<String> {
        roots
            .iter()
            .filter(|root| input.exclude_paths.iter().any(|excluded| is_within(root, excluded)))
            .map(|root| escape_glob(&resolve_path(root).to_string_lossy()))
            .collect()
    };
    let mut scopes = Vec::new();
    if !everywhere.is_empty() {
        scopes.push((outside_libraries, everywhere.clone()));
    }
    for library in &input.libraries {
        let mut patterns = library.patterns.clone();
        patterns.extend(everywhere.iter().cloned());
        patterns.extend(excluded_roots(&library.paths));
        scopes.push((library.paths.clone(), patterns));
    }
    scopes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exclude_patterns() {
        assert_eq!(to_exclude_pattern(" node_modules/ "), "**/node_modules");
        assert_eq!(to_exclude_pattern("/abs/path/"), "/abs/path");
        assert_eq!(to_exclude_pattern("**/x"), "**/x");
        assert_eq!(to_exclude_pattern("/"), "/");
        assert_eq!(escape_glob("/a*b[c]"), "/a\\*b\\[c\\]");
    }

    #[test]
    fn within() {
        assert!(is_within("/data/backups", "/data"));
        assert!(is_within("/data", "/data"));
        assert!(!is_within("/other", "/data"));
        assert!(!is_within("/database", "/data"));
    }

    #[test]
    fn resume_delay() {
        assert!((get_resume_delay(&[]) - 60_000.0).abs() < f64::EPSILON);
        let history = vec![
            json!({ "status": "incomplete", "start": "2026-01-01T00:00:00.000Z", "end": "2026-01-01T00:01:00.000Z" }),
            json!({ "status": "incomplete", "start": "2026-01-01T00:00:00.000Z", "end": "2026-01-01T00:01:00.000Z" }),
        ];
        assert!((get_resume_delay(&history) - 240_000.0).abs() < f64::EPSILON);
    }
}
