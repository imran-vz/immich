mod ack;
mod http;
pub mod json;
mod stream;

pub use ack::{SyncAck, from_ack, to_ack};
pub use http::get_sync_stream;
pub use stream::{Disconnected, SYNC_TYPES_ORDER, SyncSink, stream};

use immich_core::{ApiError, ApiResult};
use immich_db::repos::sync_checkpoint as checkpoint_repo;
use immich_openapi::{SyncAckDeleteDto, SyncAckSetDto, SyncEntityType, SyncRequestType};
use serde::Serialize;
use uuid::Uuid;

use crate::{Auth, Ctx};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SyncAckItem {
    pub r#type: String,
    pub ack: String,
}

pub(crate) const SYNC_RESETTABLE_TYPES: &[(SyncRequestType, SyncEntityType)] =
    &[(SyncRequestType::AssetOcrV1, SyncEntityType::AssetOcrV1)];

pub(crate) fn session_or_throw(auth: &Auth) -> ApiResult<Uuid> {
    auth.session
        .as_ref()
        .map(|session| session.id)
        .ok_or_else(|| ApiError::forbidden("Sync endpoints cannot be used with API keys"))
}

pub async fn get_acks(ctx: &Ctx, auth: &Auth) -> ApiResult<Vec<SyncAckItem>> {
    let session_id = session_or_throw(auth)?;
    let rows = checkpoint_repo::get_all(&ctx.db.api, session_id).await?;
    Ok(rows
        .into_iter()
        .map(|row| SyncAckItem {
            r#type: row.r#type,
            ack: row.ack,
        })
        .collect())
}

pub async fn set_acks(ctx: &Ctx, auth: &Auth, dto: SyncAckSetDto) -> ApiResult<()> {
    let session_id = session_or_throw(auth)?;
    let mut checkpoints: Vec<checkpoint_repo::CheckpointInsert> = Vec::new();
    for ack in dto.acks {
        let parsed = from_ack(&ack);
        if parsed.r#type == SyncEntityType::SyncResetV1.as_str() {
            checkpoint_repo::reset_sync_progress(&ctx.db.api, session_id).await?;
            return Ok(());
        }
        if parsed.r#type == SyncEntityType::SyncPendingResetV1.as_str() {
            let update_id = parsed.update_id.as_deref();
            let entity = SYNC_RESETTABLE_TYPES
                .iter()
                .find(|(request, _)| Some(request.as_str()) == update_id)
                .map(|(_, entity)| *entity);
            let Some(entity) = entity else {
                return Err(ApiError::bad_request(format!(
                    "Invalid reset type: {}",
                    update_id.unwrap_or("undefined")
                )));
            };
            checkpoint_repo::delete_pending_reset(&ctx.db.api, session_id, entity.as_str()).await?;
            continue;
        }
        if !SyncEntityType::ALL
            .iter()
            .any(|entity| entity.as_str() == parsed.r#type)
        {
            return Err(ApiError::bad_request(format!(
                "Invalid ack type: {}",
                parsed.r#type
            )));
        }
        let item = checkpoint_repo::CheckpointInsert {
            session_id,
            r#type: parsed.r#type.clone(),
            ack: ack.clone(),
        };
        match checkpoints
            .iter_mut()
            .find(|existing| existing.r#type == parsed.r#type)
        {
            Some(existing) => *existing = item,
            None => checkpoints.push(item),
        }
    }
    if checkpoints.is_empty() {
        return Ok(());
    }
    checkpoint_repo::upsert_all(&ctx.db.api, &checkpoints).await?;
    Ok(())
}

pub async fn delete_acks(ctx: &Ctx, auth: &Auth, dto: SyncAckDeleteDto) -> ApiResult<()> {
    let session_id = session_or_throw(auth)?;
    let types: Option<Vec<String>> = dto
        .types
        .map(|types| types.iter().map(|item| item.as_str().to_owned()).collect());
    checkpoint_repo::delete_all(&ctx.db.api, session_id, types.as_deref()).await?;
    Ok(())
}
