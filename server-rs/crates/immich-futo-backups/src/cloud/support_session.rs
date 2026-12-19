use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures::future::BoxFuture;
use serde_json::{Value, json};
use tokio::io::AsyncWriteExt;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

use super::SupportSessionHandle;
use super::log_shipper::SupportLogShipper;
use super::redaction::PathRedactor;
use crate::js;
use crate::restic::ProcessObserver;

pub const SUPPORT_MODE_VERBOSITY: i64 = 2;
const DEFAULT_MAX_LOCAL_BUFFER_BYTES: usize = 16 * 1024 * 1024;
const DEFAULT_LOCAL_FINISH_TIMEOUT: Duration = Duration::from_millis(30_000);
const UNCHANGED_ITEM_PREFIX: &str = "{\"message_type\":\"verbose_status\",\"action\":\"unchanged\"";

pub struct SupportStream {
    pub session_id: Value,
    pub shipper: SupportLogShipper,
    pub redact: Option<PathRedactor>,
}

pub struct SupportSession {
    sender: Mutex<Option<mpsc::UnboundedSender<String>>>,
    writer: Mutex<Option<JoinHandle<()>>>,
    stream: Option<SupportStream>,
    queued_bytes: Arc<AtomicUsize>,
    pending_lines: Arc<AtomicUsize>,
    local_dropped_lines: Arc<AtomicUsize>,
    local_failed: Arc<AtomicBool>,
    max_local_buffer_bytes: usize,
    local_finish_timeout: Duration,
}

impl SupportSession {
    pub fn open(path: PathBuf, stream: Option<SupportStream>) -> Arc<Self> {
        let (sender, mut receiver) = mpsc::unbounded_channel::<String>();
        let queued_bytes = Arc::new(AtomicUsize::new(0));
        let pending_lines = Arc::new(AtomicUsize::new(0));
        let local_dropped_lines = Arc::new(AtomicUsize::new(0));
        let local_failed = Arc::new(AtomicBool::new(false));
        let writer = {
            let queued_bytes = queued_bytes.clone();
            let pending_lines = pending_lines.clone();
            let local_dropped_lines = local_dropped_lines.clone();
            let local_failed = local_failed.clone();
            tokio::spawn(async move {
                let mut file = match tokio::fs::File::create(&path).await {
                    Ok(file) => Some(file),
                    Err(error) => {
                        local_failed.store(true, Ordering::SeqCst);
                        tracing::warn!(
                            target: "Yucca/SupportSession",
                            "The local support log can no longer be written, recording continues without it {error}"
                        );
                        None
                    }
                };
                while let Some(line) = receiver.recv().await {
                    let bytes = line.len();
                    let written = match file.as_mut() {
                        Some(file) => file.write_all(line.as_bytes()).await.is_ok(),
                        None => false,
                    };
                    queued_bytes.fetch_sub(
                        bytes.min(queued_bytes.load(Ordering::SeqCst)),
                        Ordering::SeqCst,
                    );
                    let _ = pending_lines.try_update(Ordering::SeqCst, Ordering::SeqCst, |value| {
                        value.checked_sub(1)
                    });
                    if !written {
                        local_dropped_lines.fetch_add(1, Ordering::SeqCst);
                        if !local_failed.swap(true, Ordering::SeqCst) {
                            tracing::warn!(
                                target: "Yucca/SupportSession",
                                "The local support log can no longer be written, recording continues without it"
                            );
                        }
                    }
                }
                if let Some(mut file) = file {
                    let _ = file.flush().await;
                }
            })
        };
        Arc::new(Self {
            sender: Mutex::new(Some(sender)),
            writer: Mutex::new(Some(writer)),
            stream,
            queued_bytes,
            pending_lines,
            local_dropped_lines,
            local_failed,
            max_local_buffer_bytes: DEFAULT_MAX_LOCAL_BUFFER_BYTES,
            local_finish_timeout: DEFAULT_LOCAL_FINISH_TIMEOUT,
        })
    }

    pub fn session_id(&self) -> Value {
        self.stream
            .as_ref()
            .map_or(Value::Null, |stream| stream.session_id.clone())
    }

    pub fn record_line(&self, line: Value) {
        self.record_locally(&line);
        if let Some(stream) = &self.stream {
            let is_stdout = js::get_str(&line, "stream") == Some("stdout");
            let message = js::get_str(&line, "message").unwrap_or_default().to_owned();
            let expendable = is_stdout && message.starts_with(UNCHANGED_ITEM_PREFIX);
            let shipped = match &stream.redact {
                Some(redactor) => {
                    let mut redacted = line.clone();
                    if let Some(object) = redacted.as_object_mut() {
                        object.insert(
                            "message".to_owned(),
                            Value::String(redactor.redact(&message)),
                        );
                    }
                    redacted
                }
                None => line,
            };
            stream.shipper.push(&shipped, expendable);
        }
    }

    fn record_locally(&self, line: &Value) {
        if self.local_failed.load(Ordering::SeqCst) {
            self.local_dropped_lines.fetch_add(1, Ordering::SeqCst);
            return;
        }
        if self.queued_bytes.load(Ordering::SeqCst) > self.max_local_buffer_bytes {
            self.local_dropped_lines.fetch_add(1, Ordering::SeqCst);
            return;
        }
        let text = format!("{}\n", js::stringify(line));
        let bytes = text.len();
        let sent = self
            .sender
            .lock()
            .ok()
            .and_then(|sender| sender.as_ref().map(|sender| sender.send(text).is_ok()))
            .unwrap_or(false);
        if sent {
            self.pending_lines.fetch_add(1, Ordering::SeqCst);
            self.queued_bytes.fetch_add(bytes, Ordering::SeqCst);
        } else {
            self.local_dropped_lines.fetch_add(1, Ordering::SeqCst);
        }
    }

    pub async fn finish_session(&self) -> Value {
        if let Some(stream) = &self.stream {
            stream.shipper.finish().await;
        }
        self.end_local().await;
        let mut result = serde_json::Map::new();
        if let Some(stream) = &self.stream {
            result.insert("sessionId".to_owned(), stream.session_id.clone());
        }
        result.insert(
            "droppedLines".to_owned(),
            json!(
                self.stream
                    .as_ref()
                    .map_or(0, |stream| stream.shipper.dropped_lines())
            ),
        );
        result.insert(
            "localDroppedLines".to_owned(),
            json!(self.local_dropped_lines.load(Ordering::SeqCst)),
        );
        Value::Object(result)
    }

    async fn end_local(&self) {
        if let Ok(mut sender) = self.sender.lock() {
            sender.take();
        }
        let writer = self.writer.lock().ok().and_then(|mut writer| writer.take());
        let Some(mut writer) = writer else {
            return;
        };
        if tokio::time::timeout(self.local_finish_timeout, &mut writer)
            .await
            .is_err()
        {
            tracing::warn!(
                target: "Yucca/SupportSession",
                "The local support log did not finish writing in time, discarding what is still queued"
            );
            writer.abort();
            let pending = self.pending_lines.swap(0, Ordering::SeqCst);
            self.local_dropped_lines
                .fetch_add(pending, Ordering::SeqCst);
        }
    }
}

impl ProcessObserver for SupportSession {
    fn verbosity(&self) -> i64 {
        SUPPORT_MODE_VERBOSITY
    }

    fn record(&self, stream: &str, command: &str, line: &str) {
        self.record_line(json!({
            "time": js::now_iso(),
            "stream": stream,
            "command": command,
            "message": line,
        }));
    }
}

impl SupportSessionHandle for SupportSession {
    fn finish(self: Arc<Self>) -> BoxFuture<'static, Value> {
        Box::pin(async move { self.finish_session().await })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn records_lines_locally() {
        let directory = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
        let path = directory.path().join("job.support.jsonl");
        let session = SupportSession::open(path.clone(), None);
        session.record("stdout", "backup", "{\"message_type\":\"status\"}");
        session.record("stderr", "backup", "warning");
        let result = session.clone().finish().await;
        assert_eq!(result, json!({ "droppedLines": 0, "localDroppedLines": 0 }));
        let text = std::fs::read_to_string(path).unwrap_or_default();
        let lines: Vec<Value> = text
            .lines()
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0]["stream"], "stdout");
        assert_eq!(lines[1]["message"], "warning");
        assert_eq!(lines[1]["command"], "backup");
    }
}
