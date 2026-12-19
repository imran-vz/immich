use std::collections::HashSet;
use std::future::Future;

use immich_core::CorrelationId;
use uuid::Uuid;

use crate::ctx::Ctx;
use crate::websocket::{ClientEvent, ResourceEvent as ResourceEventPayload};

pub mod paths;

#[cfg(test)]
mod tests;

tokio::task_local! {
    static CORRELATION_ID: Option<CorrelationId>;
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ResourceEvent {
    pub user_ids: Vec<Uuid>,
    pub changed: Vec<String>,
    pub deleted: Vec<String>,
}

pub async fn with_correlation_id<F: Future>(id: Option<CorrelationId>, future: F) -> F::Output {
    CORRELATION_ID.scope(id, future).await
}

pub fn current_correlation_id() -> Option<CorrelationId> {
    CORRELATION_ID.try_with(Clone::clone).ok().flatten()
}

fn unique<T: Clone + Eq + std::hash::Hash>(items: &[T]) -> Vec<T> {
    let mut seen = HashSet::new();
    items
        .iter()
        .filter(|item| seen.insert(*item))
        .cloned()
        .collect()
}

pub fn to_payload(event: &ResourceEvent) -> Option<(Vec<String>, ResourceEventPayload)> {
    let changed = unique(&event.changed);
    let deleted = unique(&event.deleted);
    if event.user_ids.is_empty() || (changed.is_empty() && deleted.is_empty()) {
        return None;
    }
    let rooms = unique(&event.user_ids)
        .into_iter()
        .map(|id| id.to_string())
        .collect();
    Some((
        rooms,
        ResourceEventPayload {
            changed,
            deleted,
            correlation_id: current_correlation_id().map(|id| id.to_string()),
        },
    ))
}

pub fn send(ctx: &Ctx, event: ResourceEvent) {
    if let Some((rooms, payload)) = to_payload(&event) {
        ctx.ws
            .client_send(rooms, ClientEvent::ResourceEventV1(payload));
    }
}
