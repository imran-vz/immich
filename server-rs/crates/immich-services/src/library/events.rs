use std::sync::LazyLock;

use tokio::sync::broadcast;
use uuid::Uuid;

const CHANNEL_CAPACITY: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibraryEvent {
    Create(Uuid),
    Update(Uuid),
    Delete(Uuid),
}

static EVENTS: LazyLock<broadcast::Sender<LibraryEvent>> =
    LazyLock::new(|| broadcast::channel(CHANNEL_CAPACITY).0);

pub fn emit_event(event: LibraryEvent) {
    let _ = EVENTS.send(event);
}

pub fn subscribe() -> broadcast::Receiver<LibraryEvent> {
    EVENTS.subscribe()
}
