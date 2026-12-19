use std::collections::HashMap;
use std::fmt;
use std::future::Future;
use std::sync::Arc;

use futures::future::BoxFuture;
use tokio::sync::broadcast;
use uuid::Uuid;

use crate::enums::ImmichWorker;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppRestartEvent {
    pub is_maintenance_mode: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssetCreateEvent {
    pub asset_id: Uuid,
    pub owner_id: Uuid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssetTagEvent {
    pub asset_id: Uuid,
    pub user_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetMetadataExtractedEvent {
    pub asset_id: Uuid,
    pub user_id: Uuid,
    pub source: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssetOcrExtractedEvent {
    pub asset_id: Uuid,
    pub user_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Event {
    AppBootstrap,
    AppShutdown,
    AppRestart(AppRestartEvent),
    AssetCreate(AssetCreateEvent),
    AssetTag(AssetTagEvent),
    AssetMetadataExtracted(AssetMetadataExtractedEvent),
    AssetOcrExtracted(AssetOcrExtractedEvent),
}

impl Event {
    pub fn asset_create(asset_id: Uuid, owner_id: Uuid) -> Self {
        Event::AssetCreate(AssetCreateEvent { asset_id, owner_id })
    }

    pub fn asset_tag(asset_id: Uuid, user_id: Uuid) -> Self {
        Event::AssetTag(AssetTagEvent { asset_id, user_id })
    }

    pub fn asset_metadata_extracted(
        asset_id: Uuid,
        user_id: Uuid,
        source: Option<impl serde::Serialize>,
    ) -> Self {
        let source = source
            .and_then(|source| serde_json::to_value(source).ok())
            .and_then(|source| source.as_str().map(str::to_owned));
        Event::AssetMetadataExtracted(AssetMetadataExtractedEvent {
            asset_id,
            user_id,
            source,
        })
    }

    pub fn asset_ocr_extracted(asset_id: Uuid, user_id: Uuid) -> Self {
        Event::AssetOcrExtracted(AssetOcrExtractedEvent { asset_id, user_id })
    }

    pub fn name(&self) -> EventName {
        match self {
            Event::AppBootstrap => EventName::AppBootstrap,
            Event::AppShutdown => EventName::AppShutdown,
            Event::AppRestart(_) => EventName::AppRestart,
            Event::AssetCreate(_) => EventName::AssetCreate,
            Event::AssetTag(_) => EventName::AssetTag,
            Event::AssetMetadataExtracted(_) => EventName::AssetMetadataExtracted,
            Event::AssetOcrExtracted(_) => EventName::AssetOcrExtracted,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum EventName {
    AppBootstrap,
    AppShutdown,
    AppRestart,
    AssetCreate,
    AssetTag,
    AssetMetadataExtracted,
    AssetOcrExtracted,
}

impl EventName {
    pub const fn as_str(self) -> &'static str {
        match self {
            EventName::AppBootstrap => "AppBootstrap",
            EventName::AppShutdown => "AppShutdown",
            EventName::AppRestart => "AppRestart",
            EventName::AssetCreate => "AssetCreate",
            EventName::AssetTag => "AssetTag",
            EventName::AssetMetadataExtracted => "AssetMetadataExtracted",
            EventName::AssetOcrExtracted => "AssetOcrExtracted",
        }
    }
}

impl fmt::Display for EventName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

pub type HandlerResult = anyhow::Result<()>;
pub type HandlerFn = Arc<dyn Fn(Arc<Event>) -> BoxFuture<'static, HandlerResult> + Send + Sync>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandlerOptions {
    pub priority: i32,
    pub server: bool,
    pub workers: Option<Vec<ImmichWorker>>,
    pub label: String,
}

impl HandlerOptions {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            priority: 0,
            server: false,
            workers: None,
            label: label.into(),
        }
    }

    pub fn priority(mut self, priority: i32) -> Self {
        self.priority = priority;
        self
    }

    pub fn server(mut self, server: bool) -> Self {
        self.server = server;
        self
    }

    pub fn workers(mut self, workers: impl Into<Vec<ImmichWorker>>) -> Self {
        self.workers = Some(workers.into());
        self
    }
}

#[derive(Clone)]
struct Registration {
    event: EventName,
    options: HandlerOptions,
    handler: HandlerFn,
}

#[derive(Debug, thiserror::Error)]
#[error("{label} failed handling {event}: {source:#}")]
pub struct EventError {
    pub event: EventName,
    pub label: String,
    #[source]
    pub source: anyhow::Error,
}

#[derive(Default, Clone)]
pub struct EventBusBuilder {
    registrations: Vec<Registration>,
}

impl EventBusBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn on<F, Fut>(&mut self, event: EventName, options: HandlerOptions, handler: F) -> &mut Self
    where
        F: Fn(Arc<Event>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = HandlerResult> + Send + 'static,
    {
        let handler: HandlerFn = Arc::new(move |event| Box::pin(handler(event)));
        self.registrations.push(Registration {
            event,
            options,
            handler,
        });
        self
    }

    pub fn build(&self, active_workers: &[ImmichWorker]) -> EventBus {
        let mut items: Vec<Registration> = self
            .registrations
            .iter()
            .filter(|item| match &item.options.workers {
                None => true,
                Some(workers) => workers.iter().any(|worker| active_workers.contains(worker)),
            })
            .cloned()
            .collect();
        items.sort_by_key(|item| item.options.priority);

        let mut handlers: HashMap<EventName, Vec<Registration>> = HashMap::new();
        for item in items {
            handlers.entry(item.event).or_default().push(item);
        }
        EventBus {
            handlers: Arc::new(handlers),
        }
    }
}

#[derive(Clone, Default)]
pub struct EventBus {
    handlers: Arc<HashMap<EventName, Vec<Registration>>>,
}

impl fmt::Debug for EventBus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let labels: Vec<(&str, &str)> = self
            .handlers
            .values()
            .flatten()
            .map(|item| (item.event.as_str(), item.options.label.as_str()))
            .collect();
        f.debug_struct("EventBus")
            .field("handlers", &labels)
            .finish()
    }
}

impl EventBus {
    pub fn builder() -> EventBusBuilder {
        EventBusBuilder::new()
    }

    pub async fn emit(&self, event: Event) -> Result<(), EventError> {
        self.dispatch(event, false).await
    }

    pub async fn on_server_event(&self, event: Event) -> Result<(), EventError> {
        self.dispatch(event, true).await
    }

    pub fn labels(&self, event: EventName) -> Vec<String> {
        self.handlers
            .get(&event)
            .map(|items| {
                items
                    .iter()
                    .map(|item| item.options.label.clone())
                    .collect()
            })
            .unwrap_or_default()
    }

    async fn dispatch(&self, event: Event, server: bool) -> Result<(), EventError> {
        let name = event.name();
        let Some(items) = self.handlers.get(&name) else {
            return Ok(());
        };
        let event = Arc::new(event);
        for item in items {
            if server && !item.options.server {
                continue;
            }
            (item.handler)(event.clone())
                .await
                .map_err(|source| EventError {
                    event: name,
                    label: item.options.label.clone(),
                    source,
                })?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientTarget {
    Rooms(Vec<String>),
    Broadcast,
}

#[derive(Debug, Clone)]
pub struct ClientMessage<T> {
    pub target: ClientTarget,
    pub payload: T,
}

#[derive(Debug, Clone)]
pub struct ClientBus<T> {
    sender: broadcast::Sender<ClientMessage<T>>,
}

pub const DEFAULT_CLIENT_BUS_CAPACITY: usize = 1024;

impl<T: Clone + Send + 'static> Default for ClientBus<T> {
    fn default() -> Self {
        Self::new(DEFAULT_CLIENT_BUS_CAPACITY)
    }
}

impl<T: Clone + Send + 'static> ClientBus<T> {
    pub fn new(capacity: usize) -> Self {
        let (sender, _) = broadcast::channel(capacity.max(1));
        Self { sender }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<ClientMessage<T>> {
        self.sender.subscribe()
    }

    pub fn pending(&self) -> usize {
        self.sender.len()
    }

    pub fn client_send(
        &self,
        rooms: impl IntoIterator<Item = impl Into<String>>,
        payload: T,
    ) -> usize {
        let rooms = rooms.into_iter().map(Into::into).collect();
        self.send(ClientMessage {
            target: ClientTarget::Rooms(rooms),
            payload,
        })
    }

    pub fn client_broadcast(&self, payload: T) -> usize {
        self.send(ClientMessage {
            target: ClientTarget::Broadcast,
            payload,
        })
    }

    fn send(&self, message: ClientMessage<T>) -> usize {
        self.sender.send(message).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    fn recorder() -> (Arc<Mutex<Vec<String>>>, EventBusBuilder) {
        (Arc::new(Mutex::new(Vec::new())), EventBus::builder())
    }

    fn push(log: &Arc<Mutex<Vec<String>>>, value: &str) {
        if let Ok(mut guard) = log.lock() {
            guard.push(value.to_owned());
        }
    }

    fn entries(log: &Arc<Mutex<Vec<String>>>) -> Vec<String> {
        log.lock().map(|guard| guard.clone()).unwrap_or_default()
    }

    #[tokio::test]
    async fn runs_handlers_in_priority_order() {
        let (log, mut builder) = recorder();
        for (label, priority) in [
            ("config", 100),
            ("database", -200),
            ("default-a", 0),
            ("storage", -195),
            ("default-b", 0),
        ] {
            let log = log.clone();
            builder.on(
                EventName::AppBootstrap,
                HandlerOptions::new(label).priority(priority),
                move |_| {
                    let log = log.clone();
                    async move {
                        push(&log, label);
                        Ok(())
                    }
                },
            );
        }
        let bus = builder.build(&[ImmichWorker::Api]);
        assert!(bus.emit(Event::AppBootstrap).await.is_ok());
        assert_eq!(
            entries(&log),
            vec!["database", "storage", "default-a", "default-b", "config"]
        );
    }

    #[tokio::test]
    async fn server_events_only_reach_server_handlers() {
        let (log, mut builder) = recorder();
        for (label, server) in [("local", false), ("remote", true)] {
            let log = log.clone();
            builder.on(
                EventName::AppRestart,
                HandlerOptions::new(label).server(server),
                move |event| {
                    let log = log.clone();
                    async move {
                        if let Event::AppRestart(restart) = event.as_ref() {
                            push(&log, &format!("{label}:{}", restart.is_maintenance_mode));
                        }
                        Ok(())
                    }
                },
            );
        }
        let bus = builder.build(&[ImmichWorker::Api]);
        let event = Event::AppRestart(AppRestartEvent {
            is_maintenance_mode: true,
        });
        assert!(bus.on_server_event(event.clone()).await.is_ok());
        assert_eq!(entries(&log), vec!["remote:true"]);
        assert!(bus.emit(event).await.is_ok());
        assert_eq!(
            entries(&log),
            vec!["remote:true", "local:true", "remote:true"]
        );
    }

    #[tokio::test]
    async fn filters_by_worker_and_stops_on_error() {
        let (log, mut builder) = recorder();
        let first = log.clone();
        builder.on(
            EventName::AppShutdown,
            HandlerOptions::new("microservices-only").workers([ImmichWorker::Microservices]),
            move |_| {
                let log = first.clone();
                async move {
                    push(&log, "microservices-only");
                    Ok(())
                }
            },
        );
        builder.on(
            EventName::AppShutdown,
            HandlerOptions::new("failing"),
            |_| async { Err(anyhow::anyhow!("nope")) },
        );
        let last = log.clone();
        builder.on(
            EventName::AppShutdown,
            HandlerOptions::new("after").priority(1),
            move |_| {
                let log = last.clone();
                async move {
                    push(&log, "after");
                    Ok(())
                }
            },
        );
        let bus = builder.build(&[ImmichWorker::Api]);
        assert_eq!(bus.labels(EventName::AppShutdown), vec!["failing", "after"]);
        let error = bus
            .emit(Event::AppShutdown)
            .await
            .err()
            .map(|error| error.label);
        assert_eq!(error.as_deref(), Some("failing"));
        assert!(entries(&log).is_empty());
    }

    #[tokio::test]
    async fn client_bus_fans_out() {
        let bus: ClientBus<&'static str> = ClientBus::default();
        let mut first = bus.subscribe();
        let mut second = bus.subscribe();
        assert_eq!(bus.client_send(["user-1"], "on_asset_update"), 2);
        let received = first
            .recv()
            .await
            .ok()
            .map(|message| (message.target, message.payload));
        assert_eq!(
            received,
            Some((
                ClientTarget::Rooms(vec!["user-1".into()]),
                "on_asset_update"
            ))
        );
        assert!(second.recv().await.is_ok());
        drop(first);
        drop(second);
        assert_eq!(bus.client_broadcast("on_config_update"), 0);
    }
}
