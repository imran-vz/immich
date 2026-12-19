use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

use axum::extract::Request;
use immich_services::socket_gate::SocketGate;
use socketioxide::extract::SocketRef;
use uuid::Uuid;

use crate::interim::Interim;

type Pending = Arc<Mutex<HashMap<Uuid, Interim>>>;

fn lock(pending: &Pending) -> MutexGuard<'_, HashMap<Uuid, Interim>> {
    match pending.lock() {
        Ok(pending) => pending,
        Err(poisoned) => poisoned.into_inner(),
    }
}

struct Handshake {
    id: Uuid,
    pending: Pending,
}

impl Handshake {
    fn complete(&self) {
        lock(&self.pending).remove(&self.id);
    }
}

impl Drop for Handshake {
    fn drop(&mut self) {
        self.complete();
    }
}

#[derive(Clone)]
pub struct Handshakes {
    gate: SocketGate,
    pending: Pending,
}

impl Handshakes {
    pub fn new(gate: SocketGate) -> Self {
        Self {
            gate,
            pending: Pending::default(),
        }
    }

    pub fn is_refusing(&self) -> bool {
        self.gate.is_closed()
    }

    pub fn refuse_new(&self) {
        self.gate.close();
    }

    pub fn track(&self, request: &mut Request) {
        let Some(interim) = request.extensions().get::<Interim>().cloned() else {
            return;
        };
        let id = Uuid::new_v4();
        lock(&self.pending).insert(id, interim);
        request.extensions_mut().insert(Arc::new(Handshake {
            id,
            pending: self.pending.clone(),
        }));
    }

    pub fn abort_pending(&self) {
        for (_, interim) in lock(&self.pending).drain() {
            interim.abort();
        }
    }
}

pub fn complete(socket: &SocketRef) {
    if let Some(handshake) = socket.req_parts().extensions.get::<Arc<Handshake>>() {
        handshake.complete();
    }
}
