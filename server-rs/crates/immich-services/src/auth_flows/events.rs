use std::time::Duration;

use uuid::Uuid;

use crate::ctx::Ctx;
use crate::websocket::ClientEvent;

const SESSION_DELETE_DELAY: Duration = Duration::from_millis(500);

pub fn session_deleted(ctx: &Ctx, session_id: Uuid) {
    let ctx = ctx.clone();
    tokio::spawn(async move {
        tokio::time::sleep(SESSION_DELETE_DELAY).await;
        ctx.ws.client_send(
            [session_id.to_string()],
            ClientEvent::OnSessionDelete(session_id),
        );
    });
}
