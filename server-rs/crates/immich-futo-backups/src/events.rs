use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};
use socketioxide::SocketIo;
use socketioxide::extract::SocketRef;
use socketioxide::layer::SocketIoLayer;
use socketioxide::TransportType;
use sqlx::PgPool;
use sqlx::postgres::PgListener;
use tokio_util::sync::CancellationToken;

use crate::Orchestrator;
use crate::js;
use crate::module_config::WsHandshake;

pub const SOCKET_PATH: &str = "/api/futo-backups/socket.io";
const CHANNEL: &str = "futo_backups_events";
const MAX_NOTIFY_BYTES: usize = 7900;
const CHUNK_LENGTH: usize = 7000;
const PARTIAL_TTL_MS: i64 = 60_000;

#[derive(Default)]
pub struct Gateway {
    io: OnceLock<SocketIo>,
}

impl Gateway {
    pub fn emit(&self, event: &Value) {
        if let Some(io) = self.io.get() {
            let name = js::stringify(event);
            let io = io.clone();
            tokio::spawn(async move {
                let _ = io.emit(name, &[0u8; 0]).await;
            });
        }
    }
}

impl Orchestrator {
    pub fn publish(&self, event: Value) {
        self.gateway.emit(&event);
        let sink = self.internal_events.lock().ok().and_then(|sink| sink.clone());
        if let Some(sink) = sink {
            sink(event);
        }
    }

    pub fn emit_event(&self, event: Value) {
        self.gateway.emit(&event);
    }

    pub fn socket_layer(&self) -> SocketIoLayer {
        let (layer, io) = SocketIo::builder()
            .req_path(SOCKET_PATH)
            .transports([TransportType::Websocket])
            .ping_interval(Duration::from_secs(25))
            .ping_timeout(Duration::from_secs(20))
            .max_payload(1_000_000)
            .build_layer();
        let weak = self.downgrade();
        io.ns("/", async move |socket: SocketRef| {
            let Some(orchestrator) = Orchestrator::upgrade(&weak) else {
                let _ = socket.disconnect();
                return;
            };
            let parts = socket.req_parts();
            let handshake = WsHandshake {
                headers: parts.headers.clone(),
                method: parts.method.clone(),
            };
            let allowed = match orchestrator.config().authenticate {
                Some(authenticate) => authenticate(handshake).await.unwrap_or(false),
                None => !orchestrator.config().require_ws_auth,
            };
            if !allowed {
                let _ = socket.disconnect();
            }
        });
        let _ = self.gateway.io.set(io);
        layer
    }

    pub async fn on_cluster_event(&self, event: Value) {
        self.emit_event(event.clone());
        let results = futures::join!(
            self.jobs_on_event(&event),
            self.schedules_on_event(&event),
            self.config_on_event(&event),
            self.restic_endpoints_on_event(&event),
        );
        let event_type = js::get_str(&event, "type").unwrap_or_default().to_owned();
        for result in [results.0, results.1, results.2, results.3] {
            if let Err(error) = result {
                tracing::warn!(target: "Yucca/YuccaService", "Failed to apply {event_type} from another instance {error}");
            }
        }
    }

    pub async fn reconcile_cluster(&self) {
        let results = futures::join!(
            self.jobs_reconcile(),
            self.schedules_reconcile(),
            self.config_reload(),
            self.restic_endpoints_sync(),
        );
        for result in [results.0, results.1, results.2, results.3] {
            if let Err(error) = result {
                tracing::warn!(target: "Yucca/YuccaService", "Failed to reconcile with the other instances {error}");
            }
        }
    }
}

struct Partial {
    chunks: HashMap<u64, String>,
    expires_at: i64,
}

pub struct PostgresEventBus {
    pool: PgPool,
    origin: String,
    partials: Mutex<HashMap<String, Partial>>,
    publishing: tokio::sync::Mutex<()>,
    stop: CancellationToken,
}

impl PostgresEventBus {
    pub fn new(pool: PgPool) -> std::sync::Arc<Self> {
        std::sync::Arc::new(Self {
            pool,
            origin: js::uuid_v4(),
            partials: Mutex::new(HashMap::new()),
            publishing: tokio::sync::Mutex::new(()),
            stop: CancellationToken::new(),
        })
    }

    pub fn publish(self: &std::sync::Arc<Self>, event: Value) {
        let bus = self.clone();
        tokio::spawn(async move {
            let _guard = bus.publishing.lock().await;
            if let Err(error) = bus.send(&event).await {
                tracing::warn!(
                    target: "Yucca/PostgresEventBus",
                    "Failed to publish {} to the other instances {error}",
                    js::get_str(&event, "type").unwrap_or_default()
                );
            }
        });
    }

    async fn send(&self, event: &Value) -> Result<(), sqlx::Error> {
        let payload = js::stringify(&json!({ "origin": self.origin, "event": event }));
        if payload.len() <= MAX_NOTIFY_BYTES {
            sqlx::query("SELECT pg_notify($1, $2)")
                .bind(CHANNEL)
                .bind(payload)
                .execute(&self.pool)
                .await?;
            return Ok(());
        }
        let data = STANDARD.encode(js::stringify(event));
        let id = js::uuid_v4();
        let chunks: Vec<&str> = data
            .as_bytes()
            .chunks(CHUNK_LENGTH)
            .map(|chunk| std::str::from_utf8(chunk).unwrap_or_default())
            .collect();
        let parts = chunks.len();
        let mut tx = self.pool.begin().await?;
        for (part, chunk) in chunks.into_iter().enumerate() {
            let message = js::stringify(&json!({
                "origin": self.origin,
                "id": id,
                "part": part,
                "parts": parts,
                "data": chunk,
            }));
            sqlx::query("SELECT pg_notify($1, $2)")
                .bind(CHANNEL)
                .bind(message)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await
    }

    fn receive(&self, payload: &str) -> Option<Value> {
        let envelope: Value = match serde_json::from_str(payload) {
            Ok(envelope) => envelope,
            Err(error) => {
                tracing::warn!(target: "Yucca/PostgresEventBus", "Dropped an unreadable event from another instance {error}");
                return None;
            }
        };
        if js::get_str(&envelope, "origin") == Some(self.origin.as_str()) {
            return None;
        }
        if let Some(event) = envelope.as_object().and_then(|object| object.get("event")) {
            return Some(event.clone());
        }
        self.assemble(&envelope)
    }

    fn assemble(&self, envelope: &Value) -> Option<Value> {
        let id = js::get_str(envelope, "id")?.to_owned();
        let part = envelope.get("part").and_then(Value::as_u64)?;
        let parts = envelope.get("parts").and_then(Value::as_u64)?;
        let data = js::get_str(envelope, "data")?.to_owned();
        let now = js::now_ms();
        let mut partials = self.partials.lock().ok()?;
        partials.retain(|_, partial| partial.expires_at >= now);
        let partial = partials.entry(id.clone()).or_insert_with(|| Partial {
            chunks: HashMap::new(),
            expires_at: now + PARTIAL_TTL_MS,
        });
        partial.chunks.entry(part).or_insert(data);
        if (partial.chunks.len() as u64) < parts {
            return None;
        }
        let partial = partials.remove(&id)?;
        let mut joined = String::new();
        for index in 0..parts {
            joined.push_str(partial.chunks.get(&index).map(String::as_str).unwrap_or_default());
        }
        let decoded = STANDARD.decode(joined).ok()?;
        match serde_json::from_slice(&decoded) {
            Ok(event) => Some(event),
            Err(error) => {
                tracing::warn!(target: "Yucca/PostgresEventBus", "Dropped an unreadable event from another instance {error}");
                None
            }
        }
    }

    pub async fn listen(self: &std::sync::Arc<Self>, orchestrator: &Orchestrator, reconcile_interval: Duration) {
        let weak = orchestrator.downgrade();
        let stop = self.stop.clone();
        let reconcile_weak = weak.clone();
        tokio::spawn(async move {
            let mut ticker = tokio::time::interval(reconcile_interval);
            ticker.tick().await;
            loop {
                tokio::select! {
                    () = stop.cancelled() => return,
                    _ = ticker.tick() => {}
                }
                let Some(orchestrator) = Orchestrator::upgrade(&reconcile_weak) else {
                    return;
                };
                orchestrator.reconcile_cluster().await;
            }
        });
        let bus = self.clone();
        tokio::spawn(async move {
            let mut subscribed = false;
            loop {
                let mut listener = match PgListener::connect_with(&bus.pool).await {
                    Ok(listener) => listener,
                    Err(_) => {
                        tokio::select! {
                            () = bus.stop.cancelled() => return,
                            () = tokio::time::sleep(Duration::from_secs(1)) => continue,
                        }
                    }
                };
                if listener.listen(CHANNEL).await.is_err() {
                    tokio::time::sleep(Duration::from_secs(1)).await;
                    continue;
                }
                if subscribed && let Some(orchestrator) = Orchestrator::upgrade(&weak) {
                    tokio::spawn(async move { orchestrator.reconcile_cluster().await });
                }
                subscribed = true;
                loop {
                    let notification = tokio::select! {
                        () = bus.stop.cancelled() => return,
                        notification = listener.try_recv() => notification,
                    };
                    match notification {
                        Ok(Some(notification)) => {
                            if let Some(event) = bus.receive(notification.payload())
                                && let Some(orchestrator) = Orchestrator::upgrade(&weak)
                            {
                                tokio::spawn(async move { orchestrator.on_cluster_event(event).await });
                            }
                        }
                        Ok(None) | Err(_) => break,
                    }
                }
            }
        });
    }

    pub fn stop(&self) {
        self.stop.cancel();
    }
}
