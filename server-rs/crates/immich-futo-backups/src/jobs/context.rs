use std::collections::HashSet;
use std::io::Write;
use std::sync::{Arc, Mutex};

use serde_json::{Map, Value, json};

use super::state::{
    Shown, UploadRate, ease_remaining, get_bytes_per_ms, hold_published_end, sample_upload_rate, start_upload_rate,
};
use crate::js;
use crate::restic::AbortSignal;

const MAX_ESTIMATED_PERCENT_DONE: f64 = 0.99;
const UNREADABLE_SOURCE_EXIT_CODE: f64 = 3.0;

pub type Transferred = Arc<dyn Fn() -> Option<f64> + Send + Sync>;

#[derive(Default)]
struct State {
    errors: Vec<String>,
    summary: Option<Value>,
    unreadable: Option<Vec<Value>>,
    support: Option<Value>,
    progress: Option<Map<String, Value>>,
    scan_finished: bool,
    expected_bytes: Option<f64>,
    rate: Option<UploadRate>,
    transferred: Option<Transferred>,
    transfer_rate: Option<UploadRate>,
    shown: Option<Shown>,
    unreadable_paths: HashSet<String>,
    progress_version: u64,
}

pub struct JobContext {
    pub signal: AbortSignal,
    writer: Mutex<Option<std::io::BufWriter<std::fs::File>>>,
    state: Mutex<State>,
}

fn number(value: Option<&Value>) -> Option<f64> {
    value.and_then(Value::as_f64)
}

impl JobContext {
    pub fn new(signal: AbortSignal, file: Option<std::fs::File>) -> Arc<Self> {
        Arc::new(Self {
            signal,
            writer: Mutex::new(file.map(std::io::BufWriter::new)),
            state: Mutex::new(State::default()),
        })
    }

    fn with_state<T>(&self, change: impl FnOnce(&mut State) -> T) -> T {
        match self.state.lock() {
            Ok(mut state) => change(&mut state),
            Err(poisoned) => change(&mut poisoned.into_inner()),
        }
    }

    fn write_line(&self, line: &str) {
        if let Ok(mut writer) = self.writer.lock()
            && let Some(writer) = writer.as_mut()
        {
            let _ = writer.write_all(line.as_bytes());
            let _ = writer.write_all(b"\n");
        }
    }

    pub fn end(&self) {
        if let Ok(mut writer) = self.writer.lock()
            && let Some(mut writer) = writer.take()
        {
            let _ = writer.flush();
        }
    }

    pub fn expect_total_bytes(&self, bytes: f64) {
        self.with_state(|state| state.expected_bytes = Some(bytes));
    }

    pub fn measure_transfer(&self, transferred: Transferred) {
        self.with_state(|state| state.transferred = Some(transferred));
    }

    pub fn note(&self, message: &str) {
        self.write_line(&js::stringify(&json!({ "message_type": "note", "message": message })));
    }

    pub fn progress(&self) -> Option<(Value, u64)> {
        self.with_state(|state| {
            state
                .progress
                .clone()
                .map(|progress| (Value::Object(progress), state.progress_version))
        })
    }

    pub fn errors(&self) -> Vec<String> {
        self.with_state(|state| state.errors.clone())
    }

    pub fn set_support(&self, support: Value) {
        self.with_state(|state| state.support = Some(support));
    }

    pub fn outcome(&self) -> Value {
        self.with_state(|state| {
            let mut outcome = Map::new();
            outcome.insert(
                "errors".to_owned(),
                Value::Array(state.errors.iter().cloned().map(Value::String).collect()),
            );
            if let Some(summary) = &state.summary {
                outcome.insert("summary".to_owned(), summary.clone());
            }
            if let Some(unreadable) = &state.unreadable {
                outcome.insert("unreadable".to_owned(), Value::Array(unreadable.clone()));
            }
            if let Some(support) = &state.support {
                outcome.insert("support".to_owned(), support.clone());
            }
            Value::Object(outcome)
        })
    }

    pub fn log(&self, event: &Value) {
        self.write_line(&js::stringify(event));
        if let Some(groups) = event.as_array() {
            let count = |key: &str| {
                groups
                    .iter()
                    .map(|group| group.get(key).and_then(Value::as_array).map_or(0, Vec::len))
                    .sum::<usize>()
            };
            let summary = json!({ "type": "prune", "kept": count("keep"), "removed": count("remove") });
            self.with_state(|state| state.summary = Some(summary));
            return;
        }
        match js::get_str(event, "message_type").unwrap_or_default() {
            "status" => self.with_state(|state| Self::on_status(state, event)),
            "summary" => self.with_state(|state| Self::on_summary(state, event)),
            "error" => {
                let message = event
                    .get("error")
                    .and_then(|error| js::get_str(error, "message"))
                    .or_else(|| js::get_str(event, "message"))
                    .unwrap_or("Unknown error")
                    .to_owned();
                let item = js::get_str(event, "item").filter(|item| !item.is_empty()).map(str::to_owned);
                let during = js::get_str(event, "during").unwrap_or_default();
                self.with_state(|state| match item {
                    Some(item) if during == "scan" || during == "archival" => {
                        if state.unreadable_paths.insert(item.clone()) {
                            state
                                .unreadable
                                .get_or_insert_with(Vec::new)
                                .push(json!({ "path": item, "message": message }));
                        }
                    }
                    Some(item) => state.errors.push(format!("{item}: {message}")),
                    None => state.errors.push(message),
                });
            }
            "exit_error" => self.with_state(|state| {
                let code = number(event.get("code"));
                if code == Some(UNREADABLE_SOURCE_EXIT_CODE) && !state.unreadable_paths.is_empty() {
                    return;
                }
                state.errors.push(format!(
                    "restic exited with code {}: {}",
                    event.get("code").map(js::to_string).unwrap_or_else(|| "undefined".to_owned()),
                    event.get("message").map(js::to_string).unwrap_or_else(|| "undefined".to_owned())
                ));
            }),
            "raw" => self.with_state(|state| {
                state
                    .errors
                    .push(event.get("message").map(js::to_string).unwrap_or_else(|| "undefined".to_owned()));
            }),
            _ => {}
        }
    }

    fn on_status(state: &mut State, event: &Value) {
        let bytes_done = number(event.get("bytes_done")).or_else(|| number(event.get("bytes_restored")));
        let total_bytes_field = number(event.get("total_bytes"));
        let expected = if event.get("total_bytes").is_none() { state.expected_bytes } else { None };
        let outgrown = expected.is_some_and(|expected| bytes_done.unwrap_or(0.0) >= expected);
        let total_bytes = if outgrown { None } else { expected.or(total_bytes_field) };
        state.scan_finished = state.scan_finished
            || expected.is_some()
            || event.get("seconds_remaining").is_some()
            || event.get("bytes_restored").is_some();
        let mut percent_done = number(event.get("percent_done")).unwrap_or(f64::NAN).min(1.0);
        if let Some(expected) = expected {
            percent_done = if outgrown {
                MAX_ESTIMATED_PERCENT_DONE
            } else {
                (bytes_done.unwrap_or(0.0) / expected).min(MAX_ESTIMATED_PERCENT_DONE)
            };
        }
        let estimated_end_at = Self::estimate_end(state, bytes_done, total_bytes);
        let bytes_per_second = Self::sample_bytes_per_second(state);
        let mut progress = Map::new();
        progress.insert("percentDone".to_owned(), js::num(percent_done));
        progress.insert("scanning".to_owned(), Value::Bool(!state.scan_finished));
        if let Some(end) = estimated_end_at {
            progress.insert("estimatedEndAt".to_owned(), Value::String(end));
        }
        if let Some(rate) = bytes_per_second {
            progress.insert("bytesPerSecond".to_owned(), js::num(rate));
        }
        if let Some(done) = bytes_done {
            progress.insert("bytesDone".to_owned(), js::num(done));
        }
        if let Some(total) = total_bytes {
            progress.insert("totalBytes".to_owned(), js::num(total));
        }
        progress.insert(
            "currentFiles".to_owned(),
            event
                .get("current_files")
                .filter(|files| !files.is_null())
                .cloned()
                .unwrap_or_else(|| json!([])),
        );
        if state.progress.as_ref() != Some(&progress) {
            state.progress = Some(progress);
            state.progress_version += 1;
        }
    }

    fn on_summary(state: &mut State, event: &Value) {
        let mut progress = state.progress.clone().unwrap_or_default();
        if let Some(total) = event.get("total_bytes_processed") {
            progress.insert("bytesDone".to_owned(), total.clone());
            progress.insert("totalBytes".to_owned(), total.clone());
        }
        progress.insert("percentDone".to_owned(), json!(1));
        progress.insert("scanning".to_owned(), Value::Bool(false));
        progress.remove("estimatedEndAt");
        progress.remove("bytesPerSecond");
        progress.insert("currentFiles".to_owned(), json!([]));
        state.progress = Some(progress);
        state.progress_version += 1;
        if state.summary.is_none() {
            let summary = if event.get("files_new").is_some() {
                let mut summary = Map::new();
                summary.insert("type".to_owned(), json!("backup"));
                for (key, source) in [
                    ("filesNew", "files_new"),
                    ("filesChanged", "files_changed"),
                    ("totalFilesProcessed", "total_files_processed"),
                    ("totalBytesProcessed", "total_bytes_processed"),
                    ("dataAdded", "data_added"),
                    ("snapshotId", "snapshot_id"),
                ] {
                    if let Some(value) = event.get(source) {
                        summary.insert(key.to_owned(), value.clone());
                    }
                }
                Value::Object(summary)
            } else {
                json!({
                    "type": "restore",
                    "filesRestored": event.get("files_restored").filter(|value| !value.is_null()).cloned().unwrap_or(json!(0)),
                    "filesSkipped": event.get("files_skipped").filter(|value| !value.is_null()).cloned().unwrap_or(json!(0)),
                    "bytesRestored": event.get("bytes_restored").filter(|value| !value.is_null()).cloned().unwrap_or(json!(0)),
                })
            };
            state.summary = Some(summary);
        }
    }

    fn estimate_end(state: &mut State, bytes_done: Option<f64>, total_bytes: Option<f64>) -> Option<String> {
        #[allow(clippy::cast_precision_loss)]
        let now = js::now_ms() as f64;
        let previous = state
            .progress
            .as_ref()
            .and_then(|progress| progress.get("estimatedEndAt"))
            .and_then(Value::as_str)
            .map(str::to_owned);
        let Some(bytes_done) = bytes_done.filter(|_| state.scan_finished) else {
            state.rate = None;
            state.shown = None;
            return None;
        };
        let rate = match state.rate {
            Some(rate) if bytes_done >= rate.last_bytes => rate,
            _ => {
                state.rate = Some(start_upload_rate(bytes_done, now));
                state.shown = None;
                return None;
            }
        };
        let rate = sample_upload_rate(rate, bytes_done, now);
        state.rate = Some(rate);
        let Some(total_bytes) = total_bytes else {
            state.shown = None;
            return None;
        };
        let Some(bytes_per_ms) = get_bytes_per_ms(&rate) else {
            return previous;
        };
        let shown = ease_remaining(state.shown, (total_bytes - bytes_done).max(0.0) / bytes_per_ms, now);
        state.shown = Some(shown);
        hold_published_end(previous.as_deref(), shown)
    }

    fn sample_bytes_per_second(state: &mut State) -> Option<f64> {
        let transferred = state.transferred.as_ref().and_then(|transferred| transferred());
        if let Some(transferred) = transferred {
            #[allow(clippy::cast_precision_loss)]
            let now = js::now_ms() as f64;
            state.transfer_rate = Some(match state.transfer_rate {
                Some(rate) if transferred >= rate.last_bytes => sample_upload_rate(rate, transferred, now),
                _ => start_upload_rate(transferred, now),
            });
        }
        let rate = state.transfer_rate.or(state.rate)?;
        get_bytes_per_ms(&rate).map(|bytes_per_ms| js::round(bytes_per_ms * 1000.0))
    }
}
