use std::collections::{HashMap, VecDeque};
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures::future::BoxFuture;
use serde_json::Value;
use tokio::sync::Notify;
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

use crate::client_headers::client_headers;
use crate::error::{FutoError, FutoResult};
use crate::js;

const REFRESH_MARGIN_MS: i64 = 10 * 60 * 1000;
const REQUEST_TIMEOUT: Duration = Duration::from_millis(60_000);
const MAX_BACKOFF_MS: u64 = 30_000;
const ABORT_GRACE: Duration = Duration::from_millis(1000);

#[derive(Clone, Debug)]
pub struct ShipperOptions {
    pub max_buffer_bytes: usize,
    pub essential_reserve_bytes: usize,
    pub batch_bytes: usize,
    pub max_in_flight: usize,
    pub flush_interval: Duration,
    pub max_attempts: u32,
    pub finish_timeout: Duration,
}

impl Default for ShipperOptions {
    fn default() -> Self {
        Self {
            max_buffer_bytes: 64 * 1024 * 1024,
            essential_reserve_bytes: 8 * 1024 * 1024,
            batch_bytes: 4 * 1024 * 1024,
            max_in_flight: 4,
            flush_interval: Duration::from_millis(2000),
            max_attempts: 8,
            finish_timeout: Duration::from_millis(30_000),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Credentials {
    pub token: String,
    pub expires_at_ms: i64,
}

pub type RefreshFn = Arc<dyn Fn() -> BoxFuture<'static, FutoResult<Credentials>> + Send + Sync>;

#[derive(Default, Clone)]
pub struct Batch {
    pub lines: Vec<String>,
    pub bytes: usize,
}

struct InFlight {
    lines: usize,
    settled: bool,
}

#[derive(Default)]
struct State {
    current: [Batch; 2],
    sealed: [VecDeque<Batch>; 2],
    buffered_bytes: usize,
    dropped_since_last_batch: usize,
    seq: u64,
    next_id: u64,
    in_flight: HashMap<u64, InFlight>,
    finishing: bool,
    stopped: bool,
    dropped_lines: usize,
}

const ESSENTIAL: usize = 0;
const EXPENDABLE: usize = 1;

enum SendError {
    Permanent(String),
    Transient(String),
}

impl SendError {
    fn message(&self) -> &str {
        match self {
            SendError::Permanent(message) | SendError::Transient(message) => message,
        }
    }
}

struct Inner {
    url: String,
    options: ShipperOptions,
    state: Mutex<State>,
    credentials: Mutex<Credentials>,
    refresh: RefreshFn,
    refreshing: tokio::sync::Mutex<()>,
    abort: CancellationToken,
    settled: Notify,
    timer: Mutex<Option<JoinHandle<()>>>,
    sender: Option<Arc<dyn PostSender>>,
}

pub trait PostSender: Send + Sync {
    fn post(
        &self,
        url: String,
        headers: Vec<(String, String)>,
        body: Vec<u8>,
    ) -> BoxFuture<'static, Result<u16, String>>;
}

#[derive(Clone)]
pub struct SupportLogShipper {
    inner: Arc<Inner>,
}

pub fn gzip(text: &str) -> Vec<u8> {
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    let _ = encoder.write_all(text.as_bytes());
    encoder.finish().unwrap_or_default()
}

impl SupportLogShipper {
    pub fn new(
        url: String,
        credentials: Credentials,
        refresh: RefreshFn,
        options: ShipperOptions,
    ) -> Self {
        Self::with_sender(url, credentials, refresh, options, None)
    }

    pub fn with_sender(
        url: String,
        credentials: Credentials,
        refresh: RefreshFn,
        options: ShipperOptions,
        sender: Option<Arc<dyn PostSender>>,
    ) -> Self {
        let shipper = Self {
            inner: Arc::new(Inner {
                url,
                options: options.clone(),
                state: Mutex::new(State::default()),
                credentials: Mutex::new(credentials),
                refresh,
                refreshing: tokio::sync::Mutex::new(()),
                abort: CancellationToken::new(),
                settled: Notify::new(),
                timer: Mutex::new(None),
                sender,
            }),
        };
        let weak = Arc::downgrade(&shipper.inner);
        let interval = options.flush_interval;
        let timer = tokio::spawn(async move {
            let mut ticker = tokio::time::interval(interval);
            ticker.tick().await;
            loop {
                ticker.tick().await;
                let Some(inner) = weak.upgrade() else {
                    return;
                };
                SupportLogShipper { inner }.seal();
            }
        });
        if let Ok(mut current) = shipper.inner.timer.lock() {
            *current = Some(timer);
        }
        shipper
    }

    pub fn dropped_lines(&self) -> usize {
        self.inner
            .state
            .lock()
            .map(|state| state.dropped_lines)
            .unwrap_or(0)
    }

    pub fn push(&self, line: &Value, expendable: bool) {
        let json = js::stringify(line);
        let bytes = json.len() + 1;
        let limit = self.inner.options.max_buffer_bytes
            + if expendable {
                0
            } else {
                self.inner.options.essential_reserve_bytes
            };
        let should_seal = {
            let Ok(mut state) = self.inner.state.lock() else {
                return;
            };
            if state.stopped || state.buffered_bytes + bytes > limit {
                state.dropped_lines += 1;
                state.dropped_since_last_batch += 1;
                return;
            }
            let lane = if expendable { EXPENDABLE } else { ESSENTIAL };
            state.current[lane].lines.push(json);
            state.current[lane].bytes += bytes;
            state.buffered_bytes += bytes;
            state.current[lane].bytes >= self.inner.options.batch_bytes
        };
        if should_seal {
            self.seal();
        }
    }

    pub fn seal(&self) {
        if let Ok(mut state) = self.inner.state.lock() {
            for lane in [ESSENTIAL, EXPENDABLE] {
                if !state.current[lane].lines.is_empty() {
                    let batch = std::mem::take(&mut state.current[lane]);
                    state.sealed[lane].push_back(batch);
                }
            }
        }
        self.dispatch_sealed();
    }

    fn dispatch_sealed(&self) {
        loop {
            let batch = {
                let Ok(mut state) = self.inner.state.lock() else {
                    return;
                };
                let held = usize::from(state.finishing);
                let sealed = state.sealed[ESSENTIAL].len() + state.sealed[EXPENDABLE].len();
                if state.stopped
                    || state.in_flight.len() >= self.inner.options.max_in_flight
                    || sealed <= held
                {
                    return;
                }
                match state.sealed[ESSENTIAL]
                    .pop_front()
                    .or_else(|| state.sealed[EXPENDABLE].pop_front())
                {
                    Some(batch) => batch,
                    None => return,
                }
            };
            drop(self.dispatch(batch, false));
        }
    }

    fn dispatch(&self, batch: Batch, last: bool) -> JoinHandle<bool> {
        let id = {
            let Ok(mut state) = self.inner.state.lock() else {
                return tokio::spawn(async { false });
            };
            state.buffered_bytes = state.buffered_bytes.saturating_sub(batch.bytes);
            let id = state.next_id;
            state.next_id += 1;
            state.in_flight.insert(
                id,
                InFlight {
                    lines: batch.lines.len(),
                    settled: false,
                },
            );
            id
        };
        let shipper = self.clone();
        tokio::spawn(async move {
            let sent = shipper.send(&batch, id, last).await;
            if let Ok(mut state) = shipper.inner.state.lock() {
                state.in_flight.remove(&id);
            }
            shipper.dispatch_sealed();
            shipper.inner.settled.notify_waiters();
            sent
        })
    }

    fn settle(&self, id: u64, delivered: bool) {
        if let Ok(mut state) = self.inner.state.lock() {
            let mut dropped = 0;
            if let Some(in_flight) = state.in_flight.get_mut(&id) {
                if in_flight.settled {
                    return;
                }
                in_flight.settled = true;
                if !delivered {
                    dropped = in_flight.lines;
                }
            }
            state.dropped_lines += dropped;
            state.dropped_since_last_batch += dropped;
        }
    }

    async fn drain(&self) {
        loop {
            let notified = self.inner.settled.notified();
            let empty = self
                .inner
                .state
                .lock()
                .map(|state| state.in_flight.is_empty())
                .unwrap_or(true);
            if empty {
                break;
            }
            notified.await;
        }
        let last = {
            let Ok(mut state) = self.inner.state.lock() else {
                return;
            };
            if state.stopped {
                return;
            }
            state.sealed[ESSENTIAL]
                .pop_front()
                .or_else(|| state.sealed[EXPENDABLE].pop_front())
        };
        let final_sent = match last {
            Some(batch) => self.dispatch(batch, true).await.unwrap_or(false),
            None => false,
        };
        let stopped = self
            .inner
            .state
            .lock()
            .map(|state| state.stopped)
            .unwrap_or(true);
        if !final_sent && !stopped {
            let _ = self.dispatch(Batch::default(), true).await;
        }
        if let Ok(mut state) = self.inner.state.lock() {
            state.stopped = true;
        }
    }

    pub async fn finish(&self) {
        if let Ok(mut timer) = self.inner.timer.lock()
            && let Some(timer) = timer.take()
        {
            timer.abort();
        }
        if let Ok(mut state) = self.inner.state.lock() {
            state.finishing = true;
        }
        self.seal();
        let shipper = self.clone();
        let mut drained = tokio::spawn(async move { shipper.drain().await });
        let finished = tokio::time::timeout(self.inner.options.finish_timeout, &mut drained)
            .await
            .is_ok();
        if let Ok(mut state) = self.inner.state.lock() {
            state.stopped = true;
        }
        if !finished {
            self.inner.abort.cancel();
            let _ = tokio::time::timeout(ABORT_GRACE, &mut drained).await;
            let ids: Vec<u64> = self
                .inner
                .state
                .lock()
                .map(|state| state.in_flight.keys().copied().collect())
                .unwrap_or_default();
            for id in ids {
                self.settle(id, false);
            }
        }
        if let Ok(mut state) = self.inner.state.lock() {
            let lines: usize = state
                .sealed
                .iter()
                .flat_map(|lane| lane.iter())
                .map(|batch| batch.lines.len())
                .sum();
            state.dropped_lines += lines;
            state.dropped_since_last_batch += lines;
            state.sealed = [VecDeque::new(), VecDeque::new()];
        }
    }

    async fn send(&self, batch: &Batch, id: u64, last: bool) -> bool {
        let (dropped, seq) = {
            let Ok(mut state) = self.inner.state.lock() else {
                return false;
            };
            let dropped = std::mem::take(&mut state.dropped_since_last_batch);
            let seq = state.seq;
            state.seq += 1;
            (dropped, seq)
        };
        let text = if batch.lines.is_empty() {
            String::new()
        } else {
            format!("{}\n", batch.lines.join("\n"))
        };
        let body = gzip(&text);
        let max_attempts = self.inner.options.max_attempts;
        for attempt in 1..=max_attempts {
            match self.post(&body, seq, dropped, last).await {
                Ok(()) => {
                    self.settle(id, true);
                    return true;
                }
                Err(error) => {
                    let aborted = self.inner.abort.is_cancelled();
                    if aborted
                        || matches!(error, SendError::Permanent(_))
                        || attempt == max_attempts
                    {
                        tracing::warn!(
                            target: "Yucca/SupportLogShipper",
                            "Dropping support log batch {seq} ({} lines) Error: {}",
                            batch.lines.len(),
                            error.message()
                        );
                        self.settle(id, false);
                        if let Ok(mut state) = self.inner.state.lock() {
                            state.dropped_since_last_batch += dropped;
                        }
                        return false;
                    }
                    let backoff =
                        Duration::from_millis(MAX_BACKOFF_MS.min(1000 * 2u64.pow(attempt - 1)));
                    let cancelled = tokio::select! {
                        () = tokio::time::sleep(backoff) => false,
                        () = self.inner.abort.cancelled() => true,
                    };
                    if cancelled {
                        self.settle(id, false);
                        if let Ok(mut state) = self.inner.state.lock() {
                            state.dropped_since_last_batch += dropped;
                        }
                        return false;
                    }
                }
            }
        }
        false
    }

    pub fn headers(token: &str, seq: u64, dropped: usize, last: bool) -> Vec<(String, String)> {
        let mut headers: Vec<(String, String)> = client_headers()
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value))
            .collect();
        headers.push(("authorization".to_owned(), format!("Bearer {token}")));
        headers.push(("content-type".to_owned(), "application/x-ndjson".to_owned()));
        headers.push(("content-encoding".to_owned(), "gzip".to_owned()));
        headers.push(("x-batch-seq".to_owned(), seq.to_string()));
        headers.push(("x-dropped-lines".to_owned(), dropped.to_string()));
        if last {
            headers.push(("x-batch-final".to_owned(), "true".to_owned()));
        }
        headers
    }

    async fn post(
        &self,
        body: &[u8],
        seq: u64,
        dropped: usize,
        last: bool,
    ) -> Result<(), SendError> {
        let token = self.credentials().await?.token;
        let headers = Self::headers(&token, seq, dropped, last);
        let status = match &self.inner.sender {
            Some(sender) => {
                tokio::select! {
                    result = sender.post(self.inner.url.clone(), headers, body.to_vec()) => result.map_err(SendError::Transient)?,
                    () = self.inner.abort.cancelled() => return Err(SendError::Transient("This operation was aborted".to_owned())),
                }
            }
            None => {
                let mut all = super::client::node_default_headers();
                all.extend(headers);
                let http = super::client::client();
                let request = http
                    .post(&self.inner.url)
                    .headers(super::client::header_map(&all))
                    .body(body.to_vec());
                let signal = crate::restic::AbortSignal::new();
                let abort = self.inner.abort.clone();
                let watcher_signal = signal.clone();
                let watcher = tokio::spawn(async move {
                    abort.cancelled().await;
                    watcher_signal.abort(FutoError::Js {
                        name: "AbortError".to_owned(),
                        message: "This operation was aborted".to_owned(),
                    });
                });
                let response =
                    super::client::send_raw(&http, request, Some(REQUEST_TIMEOUT), Some(&signal))
                        .await;
                watcher.abort();
                response
                    .map_err(|error| SendError::Transient(error.message()))?
                    .status
            }
        };
        if (200..300).contains(&status) {
            return Ok(());
        }
        if status == 401 {
            if let Ok(mut credentials) = self.inner.credentials.lock()
                && credentials.token == token
            {
                credentials.expires_at_ms = 0;
            }
            return Err(SendError::Transient(
                "Support log token was rejected".to_owned(),
            ));
        }
        if (400..500).contains(&status) {
            return Err(SendError::Permanent(format!(
                "Support log batch rejected with HTTP {status}"
            )));
        }
        Err(SendError::Transient(format!(
            "Support log batch failed with HTTP {status}"
        )))
    }

    async fn credentials(&self) -> Result<Credentials, SendError> {
        let current = self
            .inner
            .credentials
            .lock()
            .map(|credentials| credentials.clone())
            .map_err(|_| {
                SendError::Permanent("Support log session can no longer be refreshed".to_owned())
            })?;
        if current.expires_at_ms - js::now_ms() > REFRESH_MARGIN_MS {
            return Ok(current);
        }
        let _guard = self.inner.refreshing.lock().await;
        let current = self
            .inner
            .credentials
            .lock()
            .map(|credentials| credentials.clone())
            .map_err(|_| {
                SendError::Permanent("Support log session can no longer be refreshed".to_owned())
            })?;
        if current.expires_at_ms - js::now_ms() > REFRESH_MARGIN_MS {
            return Ok(current);
        }
        match (self.inner.refresh)().await {
            Ok(refreshed) => {
                if let Ok(mut credentials) = self.inner.credentials.lock() {
                    *credentials = refreshed.clone();
                }
                Ok(refreshed)
            }
            Err(_) => {
                if let Ok(mut state) = self.inner.state.lock() {
                    state.stopped = true;
                }
                Err(SendError::Permanent(
                    "Support log session can no longer be refreshed".to_owned(),
                ))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    type RecordedPost = (Vec<(String, String)>, String);

    struct Recorder {
        posts: Mutex<Vec<RecordedPost>>,
        status: u16,
    }

    impl PostSender for Recorder {
        fn post(
            &self,
            _url: String,
            headers: Vec<(String, String)>,
            body: Vec<u8>,
        ) -> BoxFuture<'static, Result<u16, String>> {
            let mut decoder = flate2::read::GzDecoder::new(body.as_slice());
            let mut text = String::new();
            let _ = decoder.read_to_string(&mut text);
            if let Ok(mut posts) = self.posts.lock() {
                posts.push((headers, text));
            }
            let status = self.status;
            Box::pin(async move { Ok(status) })
        }
    }

    fn refresh() -> RefreshFn {
        Arc::new(|| {
            Box::pin(async {
                Ok(Credentials {
                    token: "refreshed".to_owned(),
                    expires_at_ms: js::now_ms() + 3_600_000,
                })
            })
        })
    }

    fn header<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
        headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    #[tokio::test]
    async fn ships_batches_and_a_final_marker() {
        let recorder = Arc::new(Recorder {
            posts: Mutex::new(Vec::new()),
            status: 200,
        });
        let options = ShipperOptions {
            batch_bytes: 40,
            ..ShipperOptions::default()
        };
        let shipper = SupportLogShipper::with_sender(
            "http://mock/logs".to_owned(),
            Credentials {
                token: "tok".to_owned(),
                expires_at_ms: js::now_ms() + 3_600_000,
            },
            refresh(),
            options,
            Some(recorder.clone()),
        );
        for index in 0..5 {
            shipper.push(
                &serde_json::json!({ "message": format!("line {index}") }),
                false,
            );
        }
        shipper.push(&serde_json::json!({ "message": "expendable" }), true);
        shipper.finish().await;
        let posts = recorder
            .posts
            .lock()
            .map(|posts| posts.clone())
            .unwrap_or_default();
        assert!(!posts.is_empty());
        let total: usize = posts.iter().map(|(_, text)| text.lines().count()).sum();
        assert_eq!(total, 6);
        let last = posts
            .last()
            .map(|(headers, _)| headers.clone())
            .unwrap_or_default();
        assert_eq!(header(&last, "x-batch-final"), Some("true"));
        assert_eq!(header(&last, "authorization"), Some("Bearer tok"));
        assert_eq!(header(&last, "content-type"), Some("application/x-ndjson"));
        let seqs: Vec<String> = posts
            .iter()
            .filter_map(|(headers, _)| header(headers, "x-batch-seq").map(str::to_owned))
            .collect();
        assert!(seqs.contains(&"0".to_owned()));
        assert_eq!(shipper.dropped_lines(), 0);
    }

    #[tokio::test]
    async fn sends_empty_final_batch_and_refreshes_expiring_tokens() {
        let recorder = Arc::new(Recorder {
            posts: Mutex::new(Vec::new()),
            status: 200,
        });
        let shipper = SupportLogShipper::with_sender(
            "http://mock/logs".to_owned(),
            Credentials {
                token: "old".to_owned(),
                expires_at_ms: js::now_ms(),
            },
            refresh(),
            ShipperOptions::default(),
            Some(recorder.clone()),
        );
        shipper.finish().await;
        let posts = recorder
            .posts
            .lock()
            .map(|posts| posts.clone())
            .unwrap_or_default();
        assert_eq!(posts.len(), 1);
        assert_eq!(posts[0].1, "");
        assert_eq!(
            header(&posts[0].0, "authorization"),
            Some("Bearer refreshed")
        );
        assert_eq!(header(&posts[0].0, "x-batch-final"), Some("true"));
    }

    #[tokio::test]
    async fn drops_rejected_batches() {
        let recorder = Arc::new(Recorder {
            posts: Mutex::new(Vec::new()),
            status: 400,
        });
        let shipper = SupportLogShipper::with_sender(
            "http://mock/logs".to_owned(),
            Credentials {
                token: "tok".to_owned(),
                expires_at_ms: js::now_ms() + 3_600_000,
            },
            refresh(),
            ShipperOptions::default(),
            Some(recorder.clone()),
        );
        shipper.push(&serde_json::json!({ "a": 1 }), false);
        shipper.push(&serde_json::json!({ "a": 2 }), false);
        shipper.finish().await;
        assert_eq!(shipper.dropped_lines(), 2);
    }
}
