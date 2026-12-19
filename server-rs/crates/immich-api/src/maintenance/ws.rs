use std::sync::Arc;
use std::time::Duration;

use immich_services::maintenance::MaintenanceWorker;
use immich_services::maintenance::worker::{
    MaintenanceMessage, MessageTarget, PRIVATE_ROOM, PUBLIC_ROOM, STATUS_EVENT,
};
use socketioxide::extract::SocketRef;
use socketioxide::layer::SocketIoLayer;
use socketioxide::{SocketIo, TransportType};
use tokio::sync::broadcast::error::RecvError;
use tokio::task::JoinHandle;

use crate::handshakes;
use crate::ws::SOCKET_PATH;

const LOG_CONTEXT: &str = "MaintenanceWebsocketRepository";

pub fn layer(worker: &Arc<MaintenanceWorker>) -> (SocketIoLayer, SocketIo, JoinHandle<()>) {
    let (layer, io) = SocketIo::builder()
        .req_path(SOCKET_PATH)
        .transports([TransportType::Websocket])
        .ping_interval(Duration::from_secs(25))
        .ping_timeout(Duration::from_secs(20))
        .max_payload(1_000_000)
        .build_layer();
    let connect_worker = worker.clone();
    io.ns("/", async move |socket: SocketRef| {
        handle_connection(&connect_worker, socket).await;
    });
    tracing::info!(target: LOG_CONTEXT, "Initialized websocket server");
    let task = tokio::spawn(fan_out(worker.clone(), io.clone()));
    (layer, io, task)
}

async fn handle_connection(worker: &MaintenanceWorker, socket: SocketRef) {
    handshakes::complete(&socket);
    let is_authenticated = worker
        .authenticate(&socket.req_parts().headers, "GET")
        .is_ok();
    let room = if is_authenticated {
        PRIVATE_ROOM
    } else {
        PUBLIC_ROOM
    };
    socket.join(room);
    tracing::info!(target: LOG_CONTEXT, "Websocket Connect:    {} ({room})", socket.id);
    let disconnect_id = socket.id;
    socket.on_disconnect(async move || {
        tracing::info!(target: LOG_CONTEXT, "Websocket Disconnect: {disconnect_id}");
    });
    let status = worker.connect_status(is_authenticated);
    if let Err(error) = socket.emit(STATUS_EVENT, &status) {
        tracing::debug!(target: LOG_CONTEXT, "Unable to send {STATUS_EVENT}: {error}");
    }
}

async fn deliver(io: &SocketIo, message: MaintenanceMessage) {
    let result = match message.target {
        MessageTarget::Room(room) => io.to(room).emit(message.event, &message.payload).await,
        MessageTarget::Broadcast => io.emit(message.event, &message.payload).await,
    };
    if let Err(error) = result {
        tracing::debug!(target: LOG_CONTEXT, "Unable to emit {}: {error}", message.event);
    }
}

async fn fan_out(worker: Arc<MaintenanceWorker>, io: SocketIo) {
    let mut receiver = worker.subscribe();
    loop {
        match receiver.recv().await {
            Ok(message) => {
                deliver(&io, message).await;
                worker.delivered(1);
            }
            Err(RecvError::Lagged(skipped)) => {
                tracing::warn!(target: LOG_CONTEXT, "Websocket fan-out lagged, dropped {skipped} events");
                worker.delivered(usize::try_from(skipped).unwrap_or(usize::MAX));
            }
            Err(RecvError::Closed) => break,
        }
    }
}
