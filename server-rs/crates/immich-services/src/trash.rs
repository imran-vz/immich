use futures::TryStreamExt;
use immich_core::ApiResult;
use immich_db::repos::trash as repo;
use immich_openapi::{BulkIdsDto, Permission, TrashResponseDto};
use uuid::Uuid;

use crate::access::require_access;
use crate::asset::asset_visibility_dependent_paths;
use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::jobs::{self, AssetDeleteJob, BaseJob, JobItem};
use crate::resource::{self, ResourceEvent, paths};
use crate::websocket::ClientEvent;

const LOG_CONTEXT: &str = "TrashService";
pub const JOBS_ASSET_PAGINATION_SIZE: usize = 1000;

fn to_count(count: u64) -> i64 {
    i64::try_from(count).unwrap_or(i64::MAX)
}

fn send_changed(ctx: &Ctx, auth: &Auth, changed: Vec<String>) {
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user_id()],
            changed,
            deleted: Vec::new(),
        },
    );
}

fn restored_paths() -> Vec<String> {
    let mut changed = vec![paths::assets()];
    changed.extend(asset_visibility_dependent_paths());
    changed
}

pub async fn restore_assets(
    ctx: &Ctx,
    auth: &Auth,
    dto: &BulkIdsDto,
) -> ApiResult<TrashResponseDto> {
    let ids = &dto.ids;
    if ids.is_empty() {
        return Ok(TrashResponseDto { count: 0 });
    }

    require_access(ctx, auth, Permission::AssetDelete, ids).await?;
    let count = repo::restore_all(&ctx.db.api, ids).await?;
    if count > 0 {
        send_changed(ctx, auth, restored_paths());
    }

    ctx.ws.client_send(
        [auth.user_id().to_string()],
        ClientEvent::OnAssetRestore(ids.clone()),
    );

    tracing::info!(target: LOG_CONTEXT, "Restored {} asset(s) from trash", ids.len());

    Ok(TrashResponseDto {
        count: to_count(ids.len() as u64),
    })
}

pub async fn restore(ctx: &Ctx, auth: &Auth) -> ApiResult<TrashResponseDto> {
    let count = repo::restore(&ctx.db.api, auth.user_id()).await?;
    if count > 0 {
        send_changed(ctx, auth, restored_paths());
        tracing::info!(target: LOG_CONTEXT, "Restored {count} asset(s) from trash");
    }
    Ok(TrashResponseDto {
        count: to_count(count),
    })
}

pub async fn empty(ctx: &Ctx, auth: &Auth) -> ApiResult<TrashResponseDto> {
    let count = repo::empty(&ctx.db.api, auth.user_id()).await?;
    if count > 0 {
        send_changed(ctx, auth, vec![paths::assets()]);
        jobs::queue(ctx, JobItem::AssetEmptyTrash(BaseJob::default())).await?;
    }
    Ok(TrashResponseDto {
        count: to_count(count),
    })
}

pub async fn on_assets_delete(ctx: &Ctx) -> ApiResult<()> {
    jobs::queue(ctx, JobItem::AssetEmptyTrash(BaseJob::default())).await
}

fn delete_job(id: Uuid) -> JobItem {
    JobItem::AssetDelete(AssetDeleteJob {
        id,
        delete_on_disk: true,
        ..AssetDeleteJob::default()
    })
}

pub async fn handle_empty_trash(ctx: &Ctx) -> ApiResult<()> {
    let mut stream = repo::get_deleted_ids(&ctx.db.jobs).try_chunks(JOBS_ASSET_PAGINATION_SIZE);
    let mut count = 0;
    while let Some(ids) = stream.try_next().await.map_err(|error| error.1)? {
        count += ids.len();
        jobs::queue_in(&ctx.db.jobs, ids.into_iter().map(delete_job)).await?;
    }

    tracing::info!(target: LOG_CONTEXT, "Queued {count} asset(s) for deletion from the trash");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delete_job_deletes_on_disk() {
        let id = Uuid::from_u128(5);
        let JobItem::AssetDelete(job) = delete_job(id) else {
            panic!("expected AssetDelete");
        };
        assert_eq!(job.id, id);
        assert!(job.delete_on_disk);
        assert_eq!(job.force, None);
    }

    #[test]
    fn restored_paths_include_visibility_dependents() {
        let paths = restored_paths();
        assert_eq!(paths[0], "/assets");
        assert!(paths.contains(&"/memories".to_owned()));
    }
}
