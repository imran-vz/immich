use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;
use tokio::time::Instant;

use super::matcher::{MatchOptions, Matcher};
use crate::storage::node_path;

pub const STABILITY_THRESHOLD: Duration = Duration::from_millis(5000);
pub const POLL_INTERVAL: Duration = Duration::from_millis(1000);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchEvent {
    Add(String),
    Change(String),
    Unlink(String),
    Error(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WatchOptions {
    pub ignored: Vec<String>,
    pub stability_threshold: Duration,
    pub poll_interval: Duration,
}

impl Default for WatchOptions {
    fn default() -> Self {
        Self {
            ignored: Vec::new(),
            stability_threshold: STABILITY_THRESHOLD,
            poll_interval: POLL_INTERVAL,
        }
    }
}

pub struct FileWatcher {
    watcher: Option<RecommendedWatcher>,
    shutdown: watch::Sender<bool>,
    task: Option<JoinHandle<()>>,
}

impl std::fmt::Debug for FileWatcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FileWatcher").finish_non_exhaustive()
    }
}

impl FileWatcher {
    pub async fn start(
        paths: &[String],
        options: WatchOptions,
        events: mpsc::UnboundedSender<WatchEvent>,
    ) -> Result<Self, String> {
        let roots: Vec<String> = paths
            .iter()
            .map(|path| node_path::resolve(&[path.as_str()]))
            .collect();
        let matcher = Matcher::new(&MatchOptions {
            paths: Some(roots.clone()),
            include_hidden: true,
            exclusion_patterns: options.ignored.clone(),
            extensions: Vec::new(),
        })?;
        let aliases = roots
            .iter()
            .filter_map(|root| {
                let canonical = fs::canonicalize(root).ok()?.to_str()?.to_owned();
                (canonical != *root).then(|| (canonical, root.clone()))
            })
            .collect::<Vec<_>>();

        let (raw_tx, raw_rx) = mpsc::unbounded_channel::<notify::Result<Event>>();
        let mut watcher = notify::recommended_watcher(move |event| {
            let _ = raw_tx.send(event);
        })
        .map_err(|error| error.to_string())?;
        for root in &roots {
            if let Err(error) = watcher.watch(&PathBuf::from(root), RecursiveMode::Recursive) {
                let _ = events.send(WatchEvent::Error(error.to_string()));
            }
        }

        let scan_roots = roots.clone();
        let scan_matcher = matcher.clone();
        let known = tokio::task::spawn_blocking(move || scan_tree(&scan_roots, &scan_matcher))
            .await
            .map_err(|error| error.to_string())?;

        let (shutdown, shutdown_rx) = watch::channel(false);
        let state = WatchState {
            matcher,
            aliases,
            known,
            pending: HashMap::new(),
            options,
            events,
        };
        let task = tokio::spawn(state.run(raw_rx, shutdown_rx));
        Ok(Self {
            watcher: Some(watcher),
            shutdown,
            task: Some(task),
        })
    }

    pub async fn close(mut self) {
        self.watcher.take();
        let _ = self.shutdown.send(true);
        if let Some(task) = self.task.take() {
            let _ = task.await;
        }
    }
}

impl Drop for FileWatcher {
    fn drop(&mut self) {
        let _ = self.shutdown.send(true);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum PendingKind {
    Add,
    Change,
}

#[derive(Debug, Clone, Copy)]
struct PendingWrite {
    kind: PendingKind,
    size: u64,
    changed_at: Instant,
}

struct WatchState {
    matcher: Matcher,
    aliases: Vec<(String, String)>,
    known: BTreeSet<String>,
    pending: HashMap<String, PendingWrite>,
    options: WatchOptions,
    events: mpsc::UnboundedSender<WatchEvent>,
}

impl WatchState {
    async fn run(
        mut self,
        mut raw: mpsc::UnboundedReceiver<notify::Result<Event>>,
        mut shutdown: watch::Receiver<bool>,
    ) {
        let mut ticker = tokio::time::interval(self.options.poll_interval);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            tokio::select! {
                changed = shutdown.changed() => {
                    if changed.is_err() || *shutdown.borrow() {
                        return;
                    }
                }
                event = raw.recv() => match event {
                    Some(Ok(event)) => self.on_event(event).await,
                    Some(Err(error)) => self.emit(WatchEvent::Error(error.to_string())),
                    None => return,
                },
                _ = ticker.tick() => self.on_tick(),
            }
        }
    }

    fn emit(&self, event: WatchEvent) {
        let _ = self.events.send(event);
    }

    fn unalias(&self, path: &str) -> String {
        for (canonical, root) in &self.aliases {
            if let Some(rest) = path.strip_prefix(canonical.as_str())
                && (rest.is_empty() || rest.starts_with('/'))
            {
                return format!("{root}{rest}");
            }
        }
        path.to_owned()
    }

    async fn on_event(&mut self, event: Event) {
        if matches!(event.kind, EventKind::Access(_)) {
            return;
        }
        for path in event.paths {
            let Some(path) = path.to_str() else {
                continue;
            };
            let path = self.unalias(path);
            self.reconcile(path).await;
        }
    }

    async fn reconcile(&mut self, path: String) {
        if !self.matcher.includes(&path) {
            return;
        }
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.is_file() => self.schedule(path, metadata.len()),
            Ok(metadata) if metadata.is_dir() => {
                let roots = vec![path.clone()];
                let matcher = self.matcher.clone();
                let found = tokio::task::spawn_blocking(move || scan_tree(&roots, &matcher))
                    .await
                    .unwrap_or_default();
                let prefix = format!("{path}/");
                let vanished: Vec<String> = self
                    .known
                    .range(prefix.clone()..)
                    .take_while(|known| known.starts_with(&prefix))
                    .filter(|known| !found.contains(*known))
                    .cloned()
                    .collect();
                for file in vanished {
                    self.unlink(&file);
                }
                for file in found {
                    if !self.known.contains(&file)
                        && let Ok(metadata) = fs::symlink_metadata(&file)
                    {
                        self.schedule(file, metadata.len());
                    }
                }
            }
            Ok(_) | Err(_) => self.removed(&path),
        }
    }

    fn schedule(&mut self, path: String, size: u64) {
        if self.pending.contains_key(&path) {
            return;
        }
        let kind = if self.known.contains(&path) {
            PendingKind::Change
        } else {
            PendingKind::Add
        };
        self.pending.insert(
            path,
            PendingWrite {
                kind,
                size,
                changed_at: Instant::now(),
            },
        );
    }

    fn unlink(&mut self, path: &str) {
        self.pending.remove(path);
        if self.known.remove(path) {
            self.emit(WatchEvent::Unlink(path.to_owned()));
        }
    }

    fn removed(&mut self, path: &str) {
        self.unlink(path);
        let prefix = format!("{path}/");
        let descendants: Vec<String> = self
            .known
            .range(prefix.clone()..)
            .take_while(|known| known.starts_with(&prefix))
            .cloned()
            .collect();
        for file in descendants {
            self.unlink(&file);
        }
        self.pending
            .retain(|pending, _| !pending.starts_with(&prefix));
    }

    fn on_tick(&mut self) {
        if self.pending.is_empty() {
            return;
        }
        let now = Instant::now();
        let mut ready = Vec::new();
        let mut gone = Vec::new();
        for (path, write) in &mut self.pending {
            match fs::symlink_metadata(path) {
                Ok(metadata) if metadata.is_file() => {
                    if metadata.len() != write.size {
                        write.size = metadata.len();
                        write.changed_at = now;
                    } else if now.duration_since(write.changed_at)
                        >= self.options.stability_threshold
                    {
                        ready.push((path.clone(), write.kind));
                    }
                }
                _ => gone.push(path.clone()),
            }
        }
        for path in gone {
            self.pending.remove(&path);
        }
        ready.sort();
        for (path, kind) in ready {
            self.pending.remove(&path);
            self.known.insert(path.clone());
            self.emit(match kind {
                PendingKind::Add => WatchEvent::Add(path),
                PendingKind::Change => WatchEvent::Change(path),
            });
        }
    }
}

fn scan_tree(roots: &[String], matcher: &Matcher) -> BTreeSet<String> {
    let mut files = BTreeSet::new();
    let mut stack: Vec<String> = Vec::new();
    for root in roots {
        match fs::metadata(root) {
            Ok(metadata) if metadata.is_dir() => stack.push(root.clone()),
            Ok(metadata) if metadata.is_file() && matcher.includes(root) => {
                files.insert(root.clone());
            }
            _ => {}
        }
    }
    while let Some(directory) = stack.pop() {
        let Ok(entries) = fs::read_dir(&directory) else {
            continue;
        };
        for entry in entries.flatten() {
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            let path = if directory.ends_with('/') {
                format!("{directory}{name}")
            } else {
                format!("{directory}/{name}")
            };
            if !matcher.includes(&path) {
                continue;
            }
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_dir() {
                stack.push(path);
            } else if file_type.is_file() {
                files.insert(path);
            }
        }
    }
    files
}
