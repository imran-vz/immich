use std::collections::HashSet;

use immich_core::{ApiError, ApiResult};
use immich_db::repos::tag::{self as repo, NewTag, TagAssetRow, TagRow};
use immich_openapi::{
    BulkIdErrorReason, BulkIdResponseDto, BulkIdsDto, JsDate, Permission, TagBulkAssetsDto,
    TagBulkAssetsResponseDto, TagCreateDto, TagResponseDto, TagUpdateDto, TagUpsertDto,
    TagsForAssetsResponseDto,
};
use sqlx::PgPool;
use uuid::Uuid;

use crate::access::{check_access, require_access};
use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::jobs::{self, EntityJob, JobItem};
use crate::resource::{self, ResourceEvent, paths};

pub fn map_tag(row: &TagRow) -> TagResponseDto {
    TagResponseDto {
        id: row.id,
        parent_id: row.parent_id.map(|id| id.to_string()),
        name: row.value.rsplit('/').next().unwrap_or_default().to_owned(),
        value: row.value.clone(),
        created_at: JsDate::from_utc(row.created_at),
        updated_at: JsDate::from_utc(row.updated_at),
        color: row.color.clone(),
    }
}

fn unique<T: Copy + Eq + std::hash::Hash>(items: impl IntoIterator<Item = T>) -> Vec<T> {
    let mut seen = HashSet::new();
    items
        .into_iter()
        .filter(|item| seen.insert(*item))
        .collect()
}

fn send_changed(ctx: &Ctx, auth: &Auth, path: String) {
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user_id()],
            changed: vec![path],
            deleted: vec![],
        },
    );
}

async fn find_or_fail(db: &PgPool, id: Uuid) -> ApiResult<TagRow> {
    repo::get(db, id)
        .await?
        .ok_or_else(|| ApiError::bad_request("Tag not found"))
}

async fn queue_sidecar_writes(ctx: &Ctx, asset_ids: &[Uuid]) -> ApiResult<()> {
    jobs::queue_all(
        ctx,
        asset_ids.iter().map(|id| {
            JobItem::SidecarWrite(EntityJob {
                id: *id,
                source: None,
                notify: None,
                force: None,
            })
        }),
    )
    .await
}

async fn update_tags(db: &PgPool, asset_id: Uuid) -> ApiResult<()> {
    let tags = repo::get_for_update_tags(db, asset_id).await?;
    repo::upsert_exif_tags(db, asset_id, &tags).await?;
    Ok(())
}

async fn sync_asset_tags(ctx: &Ctx, asset_ids: &[Uuid]) -> ApiResult<()> {
    if asset_ids.is_empty() {
        return Ok(());
    }
    for asset_id in asset_ids {
        update_tags(&ctx.db.api, *asset_id).await?;
    }
    queue_sidecar_writes(ctx, asset_ids).await
}

pub async fn upsert_tags(db: &PgPool, user_id: Uuid, tags: &[String]) -> ApiResult<Vec<TagRow>> {
    let mut seen = HashSet::new();
    let mut results = Vec::new();
    for tag in tags.iter().filter(|tag| seen.insert(tag.as_str())) {
        let mut parent: Option<TagRow> = None;
        for part in tag.split('/').filter(|part| !part.is_empty()) {
            let value = match &parent {
                Some(parent) => format!("{}/{part}", parent.value),
                None => part.to_owned(),
            };
            let parent_id = parent.as_ref().map(|parent| parent.id);
            parent = Some(repo::upsert_value(db, user_id, &value, parent_id).await?);
        }
        if let Some(parent) = parent {
            results.push(parent);
        }
    }
    Ok(results)
}

pub async fn get_all(ctx: &Ctx, auth: &Auth) -> ApiResult<Vec<TagResponseDto>> {
    let tags = repo::get_all(&ctx.db.api, auth.user_id()).await?;
    Ok(tags.iter().map(map_tag).collect())
}

pub async fn get(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<TagResponseDto> {
    require_access(ctx, auth, Permission::TagRead, &[id]).await?;
    let tag = find_or_fail(&ctx.db.api, id).await?;
    Ok(map_tag(&tag))
}

pub async fn get_all_for_assets(
    ctx: &Ctx,
    auth: &Auth,
    asset_ids: &[Uuid],
) -> ApiResult<Vec<TagsForAssetsResponseDto>> {
    require_access(ctx, auth, Permission::AssetUpdate, asset_ids).await?;
    let rows = repo::get_ids_for_assets(&ctx.db.api, asset_ids).await?;
    Ok(rows
        .into_iter()
        .map(|row| TagsForAssetsResponseDto {
            tag_id: row.tag_id,
            asset_ids: Some(row.asset_ids),
        })
        .collect())
}

pub async fn create(ctx: &Ctx, auth: &Auth, dto: TagCreateDto) -> ApiResult<TagResponseDto> {
    let mut parent = None;
    if let Some(parent_id) = dto.parent_id.flatten() {
        require_access(ctx, auth, Permission::TagRead, &[parent_id]).await?;
        parent = Some(
            repo::get(&ctx.db.api, parent_id)
                .await?
                .ok_or_else(|| ApiError::bad_request("Tag not found"))?,
        );
    }

    let user_id = auth.user_id();
    let value = match &parent {
        Some(parent) => format!("{}/{}", parent.value, dto.name),
        None => dto.name.clone(),
    };
    if repo::get_by_value(&ctx.db.api, user_id, &value)
        .await?
        .is_some()
    {
        return Err(ApiError::bad_request("A tag with that name already exists"));
    }

    let color = dto.color.flatten();
    let tag = repo::create(
        &ctx.db.api,
        NewTag {
            user_id,
            value: &value,
            color: color.as_deref(),
            parent_id: parent.as_ref().map(|parent| parent.id),
        },
    )
    .await?;
    send_changed(ctx, auth, paths::tags());

    Ok(map_tag(&tag))
}

pub async fn update(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    dto: TagUpdateDto,
) -> ApiResult<TagResponseDto> {
    require_access(ctx, auth, Permission::TagUpdate, &[id]).await?;

    let existing = find_or_fail(&ctx.db.api, id).await?;
    let value = match dto.name.as_deref().filter(|name| !name.is_empty()) {
        Some(name) => match existing.value.rsplit_once('/') {
            Some((prefix, _)) => format!("{prefix}/{name}"),
            None => name.to_owned(),
        },
        None => existing.value.clone(),
    };

    let asset_ids = if value == existing.value {
        Vec::new()
    } else {
        repo::get_asset_ids_by_tag_id(&ctx.db.api, id).await?
    };
    let color = dto.color.as_ref().map(|color| color.as_deref());
    let tag = repo::update(&ctx.db.api, id, &value, color).await?;
    sync_asset_tags(ctx, &asset_ids).await?;
    send_changed(ctx, auth, paths::tag(id));

    Ok(map_tag(&tag))
}

pub async fn upsert(ctx: &Ctx, auth: &Auth, dto: TagUpsertDto) -> ApiResult<Vec<TagResponseDto>> {
    let tags = upsert_tags(&ctx.db.api, auth.user_id(), &dto.tags).await?;
    if !tags.is_empty() {
        send_changed(ctx, auth, paths::tags());
    }
    Ok(tags.iter().map(map_tag).collect())
}

pub async fn remove(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<()> {
    require_access(ctx, auth, Permission::TagDelete, &[id]).await?;

    let asset_ids = repo::get_asset_ids_by_tag_id(&ctx.db.api, id).await?;
    repo::delete(&ctx.db.api, id).await?;
    sync_asset_tags(ctx, &asset_ids).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user_id()],
            changed: vec![],
            deleted: vec![paths::tag(id)],
        },
    );
    Ok(())
}

async fn check_bulk_access(
    ctx: &Ctx,
    auth: &Auth,
    dto: &TagBulkAssetsDto,
) -> ApiResult<(Vec<Uuid>, Vec<Uuid>)> {
    let (tag_ids, asset_ids) = tokio::try_join!(
        check_access(ctx, auth, Permission::TagAsset, &dto.tag_ids),
        check_access(ctx, auth, Permission::AssetUpdate, &dto.asset_ids),
    )?;
    let ordered = |ids: &[Uuid], allowed: &HashSet<Uuid>| {
        unique(ids.iter().copied().filter(|id| allowed.contains(id)))
    };
    Ok((
        ordered(&dto.tag_ids, &tag_ids),
        ordered(&dto.asset_ids, &asset_ids),
    ))
}

async fn after_asset_tag_change(ctx: &Ctx, auth: &Auth, asset_ids: &[Uuid]) -> ApiResult<()> {
    for asset_id in asset_ids {
        update_tags(&ctx.db.api, *asset_id).await?;
        queue_sidecar_writes(ctx, &[*asset_id]).await?;
    }
    if !asset_ids.is_empty() {
        send_changed(ctx, auth, paths::tags());
    }
    Ok(())
}

pub async fn bulk_tag_assets(
    ctx: &Ctx,
    auth: &Auth,
    dto: TagBulkAssetsDto,
) -> ApiResult<TagBulkAssetsResponseDto> {
    let (tag_ids, asset_ids) = check_bulk_access(ctx, auth, &dto).await?;
    let items: Vec<TagAssetRow> = tag_ids
        .iter()
        .flat_map(|tag_id| {
            asset_ids.iter().map(|asset_id| TagAssetRow {
                tag_id: *tag_id,
                asset_id: *asset_id,
            })
        })
        .collect();

    let results = repo::upsert_asset_ids(&ctx.db.api, &items).await?;
    let changed = unique(results.iter().map(|item| item.asset_id));
    after_asset_tag_change(ctx, auth, &changed).await?;
    for asset_id in &changed { ctx.events.emit(immich_core::events::Event::asset_tag(*asset_id, auth.user_id())).await.map_err(immich_core::ApiError::internal)?; }

    Ok(TagBulkAssetsResponseDto {
        count: i64::try_from(changed.len()).unwrap_or(i64::MAX),
    })
}

pub async fn bulk_untag_assets(
    ctx: &Ctx,
    auth: &Auth,
    dto: TagBulkAssetsDto,
) -> ApiResult<TagBulkAssetsResponseDto> {
    let (tag_ids, asset_ids) = check_bulk_access(ctx, auth, &dto).await?;

    let results = repo::delete_asset_ids(&ctx.db.api, &tag_ids, &asset_ids).await?;
    let changed = unique(results.iter().map(|item| item.asset_id));
    after_asset_tag_change(ctx, auth, &changed).await?;

    Ok(TagBulkAssetsResponseDto {
        count: i64::try_from(changed.len()).unwrap_or(i64::MAX),
    })
}

fn bulk_result(id: Uuid, error: Option<BulkIdErrorReason>) -> BulkIdResponseDto {
    BulkIdResponseDto {
        id,
        success: error.is_none(),
        error,
        error_message: None,
    }
}

fn successful_ids(results: &[BulkIdResponseDto]) -> Vec<Uuid> {
    results
        .iter()
        .filter(|result| result.success)
        .map(|result| result.id)
        .collect()
}

pub async fn add_assets(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    dto: BulkIdsDto,
) -> ApiResult<Vec<BulkIdResponseDto>> {
    require_access(ctx, auth, Permission::TagAsset, &[id]).await?;

    let mut existing = repo::get_asset_ids(&ctx.db.api, id, &dto.ids).await?;
    let not_present: Vec<Uuid> = dto
        .ids
        .iter()
        .copied()
        .filter(|asset_id| !existing.contains(asset_id))
        .collect();
    let allowed = check_access(ctx, auth, Permission::AssetUpdate, &not_present).await?;

    let mut results = Vec::with_capacity(dto.ids.len());
    for asset_id in &dto.ids {
        if existing.contains(asset_id) {
            results.push(bulk_result(*asset_id, Some(BulkIdErrorReason::Duplicate)));
            continue;
        }
        if !allowed.contains(asset_id) {
            results.push(bulk_result(
                *asset_id,
                Some(BulkIdErrorReason::NoPermission),
            ));
            continue;
        }
        existing.insert(*asset_id);
        results.push(bulk_result(*asset_id, None));
    }

    let added = successful_ids(&results);
    repo::add_asset_ids(&ctx.db.api, id, &added).await?;

    for asset_id in &added {
        update_tags(&ctx.db.api, *asset_id).await?;
        queue_sidecar_writes(ctx, &[*asset_id]).await?;
        ctx.events.emit(immich_core::events::Event::asset_tag(*asset_id, auth.user_id())).await.map_err(immich_core::ApiError::internal)?;
    }
    if !added.is_empty() {
        send_changed(ctx, auth, paths::tag(id));
    }

    Ok(results)
}

pub async fn remove_assets(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    dto: BulkIdsDto,
) -> ApiResult<Vec<BulkIdResponseDto>> {
    require_access(ctx, auth, Permission::TagAsset, &[id]).await?;

    let can_always_remove = check_access(ctx, auth, Permission::TagDelete, &[id]).await?;
    let mut existing = repo::get_asset_ids(&ctx.db.api, id, &dto.ids).await?;
    let allowed = if can_always_remove.contains(&id) {
        existing.clone()
    } else {
        let existing_ids: Vec<Uuid> = existing.iter().copied().collect();
        check_access(ctx, auth, Permission::AssetShare, &existing_ids).await?
    };

    let mut results = Vec::with_capacity(dto.ids.len());
    for asset_id in &dto.ids {
        if !existing.contains(asset_id) {
            results.push(bulk_result(*asset_id, Some(BulkIdErrorReason::NotFound)));
            continue;
        }
        if !allowed.contains(asset_id) {
            results.push(bulk_result(
                *asset_id,
                Some(BulkIdErrorReason::NoPermission),
            ));
            continue;
        }
        existing.remove(asset_id);
        results.push(bulk_result(*asset_id, None));
    }

    let removed = successful_ids(&results);
    repo::remove_asset_ids(&ctx.db.api, id, &removed).await?;

    for asset_id in &removed {
        update_tags(&ctx.db.api, *asset_id).await?;
        queue_sidecar_writes(ctx, &[*asset_id]).await?;
    }
    if !removed.is_empty() {
        send_changed(ctx, auth, paths::tag(id));
    }

    Ok(results)
}

pub async fn handle_tag_cleanup(ctx: &Ctx) -> ApiResult<()> {
    let deleted = repo::delete_empty_tags(&ctx.db.api).await?;
    if deleted > 0 {
        tracing::info!(target: "TagRepository", "Deleted {deleted} empty tags");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};

    use super::*;

    fn row(value: &str, parent_id: Option<Uuid>, color: Option<&str>) -> TagRow {
        let date = Utc.with_ymd_and_hms(2024, 1, 2, 3, 4, 5).unwrap();
        TagRow {
            id: Uuid::nil(),
            value: value.to_owned(),
            created_at: date,
            updated_at: date,
            color: color.map(str::to_owned),
            parent_id,
        }
    }

    #[test]
    fn map_tag_uses_last_segment_as_name() {
        let parent = Uuid::from_u128(1);
        let dto = map_tag(&row("a/b/c", Some(parent), Some("#fff")));
        assert_eq!(dto.name, "c");
        assert_eq!(dto.value, "a/b/c");
        assert_eq!(dto.parent_id.as_deref(), Some(parent.to_string().as_str()));
        assert_eq!(dto.color.as_deref(), Some("#fff"));
    }

    #[test]
    fn map_tag_serializes_like_node() -> Result<(), serde_json::Error> {
        let json = serde_json::to_value(map_tag(&row("root", None, None)))?;
        assert_eq!(
            json,
            serde_json::json!({
                "id": Uuid::nil(),
                "name": "root",
                "value": "root",
                "createdAt": "2024-01-02T03:04:05.000Z",
                "updatedAt": "2024-01-02T03:04:05.000Z",
            })
        );
        Ok(())
    }

    #[test]
    fn map_tag_handles_trailing_slash_values() {
        assert_eq!(map_tag(&row("a/", None, None)).name, "");
    }

    #[test]
    fn unique_keeps_first_occurrence_order() {
        let a = Uuid::from_u128(1);
        let b = Uuid::from_u128(2);
        assert_eq!(unique([b, a, b, a]), vec![b, a]);
    }
}
