use immich_core::ApiResult;
use immich_openapi::JobName;
use uuid::Uuid;

use crate::ctx::Ctx;
use crate::jobs::{self, JobItem, NotifyAlbumInviteJob, NotifyAlbumUpdateJob};
use crate::websocket::ClientEvent;

pub const ALBUM_UPDATE_EMAIL_DELAY_MS: u64 = 300_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlbumUpdateEvent {
    pub id: Uuid,
    pub user_ids: Vec<Uuid>,
    pub recipient_ids: Vec<Uuid>,
}

pub async fn on_album_update(ctx: &Ctx, event: &AlbumUpdateEvent) -> ApiResult<()> {
    for user_id in &event.user_ids {
        ctx.ws
            .client_send([user_id.to_string()], ClientEvent::OnAlbumUpdate(event.id));
    }

    for recipient_id in &event.recipient_ids {
        jobs::remove_job(
            ctx,
            JobName::NotifyAlbumUpdate,
            &format!("{}/{recipient_id}", event.id),
        )
        .await?;
        jobs::queue(
            ctx,
            JobItem::NotifyAlbumUpdate(NotifyAlbumUpdateJob {
                id: event.id,
                recipient_id: *recipient_id,
                delay: Some(ALBUM_UPDATE_EMAIL_DELAY_MS),
                ..NotifyAlbumUpdateJob::default()
            }),
        )
        .await?;
    }
    Ok(())
}

pub async fn on_album_invite(
    ctx: &Ctx,
    id: Uuid,
    user_id: Uuid,
    sender_name: &str,
) -> ApiResult<()> {
    jobs::queue(
        ctx,
        JobItem::NotifyAlbumInvite(NotifyAlbumInviteJob {
            id,
            recipient_id: user_id,
            sender_name: sender_name.to_owned(),
            ..NotifyAlbumInviteJob::default()
        }),
    )
    .await
}
