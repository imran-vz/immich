use std::collections::HashMap;

use immich_core::error::{ApiError, ApiResult};
use immich_core::mime_types;
use immich_db::repos::library as repo;
use tokio::sync::{broadcast, mpsc, watch};
use tokio::task::JoinHandle;
use uuid::Uuid;

use super::LOG_TARGET;
use super::events::{self, LibraryEvent};
use super::file_watch::{FileWatcher, WatchEvent, WatchOptions};
use super::matcher::{MatchOptions, Matcher};
use super::service::find_or_fail;
use crate::ctx::Ctx;
use crate::jobs::{self, JobItem, LibraryFileJob};
use crate::system_config::{ConfigEvent, ConfigEventKind};

const WATCH_ENABLED: &str = "library.watch.enabled";

pub struct LibraryWatchService {
    shutdown: watch::Sender<bool>,
    task: Option<JoinHandle<()>>,
}

impl std::fmt::Debug for LibraryWatchService {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LibraryWatchService")
            .finish_non_exhaustive()
    }
}

impl LibraryWatchService {
    pub async fn shutdown(mut self) {
        let _ = self.shutdown.send(true);
        if let Some(task) = self.task.take() {
            let _ = task.await;
        }
    }
}

impl Drop for LibraryWatchService {
    fn drop(&mut self) {
        let _ = self.shutdown.send(true);
    }
}

pub async fn start_watching(ctx: &Ctx) -> LibraryWatchService {
    let library_events = events::subscribe();
    let config_events = ctx.config.subscribe();
    let enabled = ctx.config.config().await.bool(WATCH_ENABLED);
    let watchers = Watchers {
        ctx: ctx.clone(),
        enabled,
        active: HashMap::new(),
    };
    let (shutdown, shutdown_rx) = watch::channel(false);
    let task = tokio::spawn(run(watchers, library_events, config_events, shutdown_rx));
    LibraryWatchService {
        shutdown,
        task: Some(task),
    }
}

async fn run(
    mut watchers: Watchers,
    mut library_events: broadcast::Receiver<LibraryEvent>,
    mut config_events: broadcast::Receiver<ConfigEvent>,
    mut shutdown: watch::Receiver<bool>,
) {
    if watchers.enabled {
        watchers.watch_all().await;
    }
    loop {
        tokio::select! {
            changed = shutdown.changed() => {
                if changed.is_err() || *shutdown.borrow() {
                    break;
                }
            }
            event = library_events.recv() => match event {
                Ok(event) => watchers.on_library_event(event).await,
                Err(broadcast::error::RecvError::Lagged(_)) => {}
                Err(broadcast::error::RecvError::Closed) => break,
            },
            event = config_events.recv() => match event {
                Ok(event) => watchers.on_config_event(&event).await,
                Err(broadcast::error::RecvError::Lagged(_)) => {}
                Err(broadcast::error::RecvError::Closed) => break,
            },
        }
    }
    watchers.unwatch_all().await;
}

struct ActiveWatch {
    watcher: FileWatcher,
    forwarder: JoinHandle<()>,
}

impl ActiveWatch {
    async fn close(self) {
        self.watcher.close().await;
        let _ = self.forwarder.await;
    }
}

struct Watchers {
    ctx: Ctx,
    enabled: bool,
    active: HashMap<Uuid, ActiveWatch>,
}

impl Watchers {
    async fn on_library_event(&mut self, event: LibraryEvent) {
        let result = match event {
            LibraryEvent::Create(id) | LibraryEvent::Update(id) => self.watch(id).await.map(drop),
            LibraryEvent::Delete(id) => {
                self.unwatch(id).await;
                Ok(())
            }
        };
        if let Err(error) = result {
            tracing::error!(target: LOG_TARGET, "Unable to watch library: {error}");
        }
    }

    async fn on_config_event(&mut self, event: &ConfigEvent) {
        if event.kind != ConfigEventKind::Update {
            return;
        }
        let enabled = event.new_config.bool(WATCH_ENABLED);
        if enabled == self.enabled {
            return;
        }
        self.enabled = enabled;
        if enabled {
            self.watch_all().await;
        } else {
            self.unwatch_all().await;
        }
    }

    async fn watch_all(&mut self) {
        let libraries = match repo::get_all(&self.ctx.db.jobs, false).await {
            Ok(libraries) => libraries,
            Err(error) => {
                tracing::error!(target: LOG_TARGET, "Unable to load libraries to watch: {error}");
                return;
            }
        };
        for library in libraries {
            if let Err(error) = self.watch(library.id).await {
                tracing::error!(target: LOG_TARGET, "Unable to watch library {}: {error}", library.id);
            }
        }
    }

    async fn unwatch_all(&mut self) {
        let ids: Vec<Uuid> = self.active.keys().copied().collect();
        for id in ids {
            self.unwatch(id).await;
        }
    }

    async fn unwatch(&mut self, id: Uuid) {
        if let Some(active) = self.active.remove(&id) {
            active.close().await;
        }
    }

    async fn watch(&mut self, id: Uuid) -> ApiResult<bool> {
        if !self.enabled {
            return Ok(false);
        }

        self.unwatch(id).await;

        let library = find_or_fail(&self.ctx, id).await?;
        if library.import_paths.is_empty() {
            return Ok(false);
        }

        tracing::info!(
            target: LOG_TARGET,
            "Starting to watch library {} with import path(s) {}",
            library.id,
            library.import_paths.join(",")
        );

        let matcher = Matcher::new(&MatchOptions {
            paths: Some(
                library
                    .import_paths
                    .iter()
                    .filter(|path| path.starts_with('/'))
                    .cloned()
                    .collect(),
            ),
            include_hidden: false,
            exclusion_patterns: library.exclusion_patterns.clone(),
            extensions: mime_types::get_supported_file_extensions(),
        })
        .map_err(|error| ApiError::internal(anyhow::anyhow!(error)))?;

        let (sender, receiver) = mpsc::unbounded_channel();
        let watcher = FileWatcher::start(
            &library.import_paths,
            WatchOptions {
                ignored: library.exclusion_patterns.clone(),
                ..WatchOptions::default()
            },
            sender,
        )
        .await
        .map_err(|error| ApiError::internal(anyhow::anyhow!(error)))?;

        let forwarder = tokio::spawn(forward(self.ctx.clone(), library.id, matcher, receiver));
        self.active.insert(id, ActiveWatch { watcher, forwarder });
        Ok(true)
    }
}

async fn forward(
    ctx: Ctx,
    library_id: Uuid,
    matcher: Matcher,
    mut receiver: mpsc::UnboundedReceiver<WatchEvent>,
) {
    while let Some(event) = receiver.recv().await {
        let result = match event {
            WatchEvent::Add(path) => on_file(&ctx, library_id, &matcher, "add", path).await,
            WatchEvent::Change(path) => on_file(&ctx, library_id, &matcher, "change", path).await,
            WatchEvent::Unlink(path) => {
                tracing::debug!(target: LOG_TARGET, "File unlink event received for {path} in library {library_id}");
                jobs::queue(
                    &ctx,
                    JobItem::LibraryOfflineAssets(LibraryFileJob {
                        library_id,
                        paths: vec![path],
                    }),
                )
                .await
            }
            WatchEvent::Error(error) => {
                tracing::error!(target: LOG_TARGET, "Library watcher for library {library_id} encountered error: {error}");
                Ok(())
            }
        };
        if let Err(error) = result {
            tracing::error!(target: LOG_TARGET, "{error}");
        }
    }
}

async fn on_file(
    ctx: &Ctx,
    library_id: Uuid,
    matcher: &Matcher,
    event: &str,
    path: String,
) -> ApiResult<()> {
    if !matcher.includes(&path) {
        tracing::trace!(target: LOG_TARGET, "Ignoring file {event} event for {path} in library {library_id}");
        return Ok(());
    }
    tracing::debug!(target: LOG_TARGET, "File {event} event received for {path} in library {library_id}");
    jobs::queue(
        ctx,
        JobItem::LibrarySyncFiles(LibraryFileJob {
            library_id,
            paths: vec![path],
        }),
    )
    .await
}
