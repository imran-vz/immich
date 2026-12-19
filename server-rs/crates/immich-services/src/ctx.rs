use std::ops::Deref;
use std::sync::Arc;

use immich_core::enums::ImmichWorker;
use immich_core::env::Env;
use immich_core::events::{ClientBus, EventBus};
use immich_core::logging::LogHandle;
use immich_db::Db;

use crate::socket_gate::SocketGate;
use crate::system_config::SystemConfigProvider;
use crate::websocket::ClientEvent;

pub struct CtxParts {
    pub db: Db,
    pub env: Env,
    pub events: EventBus,
    pub ws: ClientBus<ClientEvent>,
    pub config: SystemConfigProvider,
    pub log: Option<LogHandle>,
}

#[derive(Debug)]
pub struct CtxInner {
    pub db: Db,
    pub env: Env,
    pub events: EventBus,
    pub ws: ClientBus<ClientEvent>,
    pub config: SystemConfigProvider,
    pub log: Option<LogHandle>,
    pub socket_gate: SocketGate,
}

#[derive(Debug, Clone)]
pub struct Ctx(Arc<CtxInner>);

impl Ctx {
    pub fn new(parts: CtxParts) -> Self {
        Self(Arc::new(CtxInner {
            db: parts.db,
            env: parts.env,
            events: parts.events,
            ws: parts.ws,
            config: parts.config,
            log: parts.log,
            socket_gate: SocketGate::default(),
        }))
    }

    pub fn from_db(db: Db, env: Env) -> Self {
        let events = EventBus::builder().build(&env.workers);
        Self::new(CtxParts {
            db,
            env,
            events,
            ws: ClientBus::default(),
            config: SystemConfigProvider,
            log: None,
        })
    }

    pub fn workers(&self) -> &[ImmichWorker] {
        &self.0.env.workers
    }
}

impl Deref for Ctx {
    type Target = CtxInner;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
