pub mod events;
pub mod mapper;

use std::collections::HashMap;

use immich_core::{ApiError, ApiResult};
use immich_db::repos::album::{
    self as repo, AlbumAssetValue, AlbumListOptions, AlbumRow, AlbumUpdate, NewAlbum, NewAlbumUser,
};
use immich_db::repos::album_user::{self as album_user_repo, AlbumPermissionId};
use immich_db::repos::map as map_repo;
use immich_db::repos::user::{self as user_repo, UserFindOptions};
use immich_db::repos::user_metadata;
use immich_openapi::{
    AddUsersDto, AlbumStatisticsResponseDto, AlbumUserRole, AlbumsAddAssetsDto,
    AlbumsAddAssetsResponseDto, BulkIdErrorReason, BulkIdResponseDto, BulkIdsDto, CreateAlbumDto,
    GetAllAlbumsParams, MapMarkerResponseDto, Permission, UpdateAlbumDto, UpdateAlbumUserDto,
};
use uuid::Uuid;

use crate::access::{IdSet, check_access, require_access};
use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::map::map_marker;
use crate::resource::{self, ResourceEvent, paths};
use crate::user::preferences::get_preferences;

pub use events::{AlbumUpdateEvent, on_album_invite, on_album_update};
pub use mapper::{AlbumResponseDto, AlbumUserResponseDto, ContributorCountResponseDto, map_album};

const LOG_CONTEXT: &str = "AlbumService";

async fn find_or_fail(ctx: &Ctx, id: Uuid, auth_user_id: Uuid) -> ApiResult<AlbumRow> {
    repo::get_by_id(&ctx.db.api, id, Some(auth_user_id))
        .await?
        .ok_or_else(|| ApiError::bad_request("Album not found"))
}

async fn map_with_metadata(
    ctx: &Ctx,
    album: &AlbumRow,
    auth: Option<&Auth>,
) -> ApiResult<AlbumResponseDto> {
    let metadata = repo::get_metadata_for_ids(&ctx.db.api, &[album.id]).await?;
    let mut dto = map_album(album, auth);
    mapper::apply_metadata(&mut dto, metadata.first());
    Ok(dto)
}

fn send(ctx: &Ctx, user_ids: Vec<Uuid>, changed: Vec<String>, deleted: Vec<String>) {
    resource::send(
        ctx,
        ResourceEvent {
            user_ids,
            changed,
            deleted,
        },
    );
}

fn count(len: usize) -> i64 {
    i64::try_from(len).unwrap_or(i64::MAX)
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

async fn access_order(ctx: &Ctx, auth: &Auth, allowed: IdSet) -> ApiResult<Vec<Uuid>> {
    let ids: Vec<Uuid> = allowed.into_iter().collect();
    Ok(repo::sort_asset_ids_owner_first(&ctx.db.api, auth.user_id(), &ids).await?)
}

pub async fn get_statistics(ctx: &Ctx, auth: &Auth) -> ApiResult<AlbumStatisticsResponseDto> {
    let user_id = auth.user_id();
    let db = &ctx.db.api;
    let (owned, shared, not_shared) = tokio::try_join!(
        repo::get_all_ids(db, user_id, Some(true), None),
        repo::get_all_ids(db, user_id, None, Some(true)),
        repo::get_all_ids(db, user_id, Some(true), Some(false)),
    )?;
    Ok(AlbumStatisticsResponseDto {
        owned: count(owned.len()),
        shared: count(shared.len()),
        not_shared: count(not_shared.len()),
    })
}

pub async fn get_all(
    ctx: &Ctx,
    auth: &Auth,
    dto: GetAllAlbumsParams,
) -> ApiResult<Vec<AlbumResponseDto>> {
    let owner_id = auth.user_id();
    repo::update_thumbnails(&ctx.db.api).await?;

    let albums = match dto.asset_id {
        Some(asset_id) => repo::get_by_asset_id(&ctx.db.api, owner_id, asset_id).await?,
        None => {
            repo::get_all(
                &ctx.db.api,
                owner_id,
                AlbumListOptions {
                    id: dto.id,
                    is_owned: dto.is_owned,
                    is_shared: dto.is_shared,
                    name: dto.name.as_deref(),
                },
            )
            .await?
        }
    };

    if albums.is_empty() {
        return Ok(Vec::new());
    }

    let ids: Vec<Uuid> = albums.iter().map(|album| album.id).collect();
    let metadata: HashMap<Uuid, _> = repo::get_metadata_for_ids(&ctx.db.api, &ids)
        .await?
        .into_iter()
        .map(|row| (row.album_id, row))
        .collect();

    Ok(albums
        .iter()
        .map(|album| {
            let mut dto = map_album(album, None);
            mapper::apply_metadata(&mut dto, metadata.get(&album.id));
            dto
        })
        .collect())
}

pub async fn get(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<AlbumResponseDto> {
    require_access(ctx, auth, Permission::AlbumRead, &[id]).await?;
    repo::update_thumbnails(&ctx.db.api).await?;
    let album = find_or_fail(ctx, id, auth.user_id()).await?;

    let is_shared = album.users().len() > 1 || !album.links().is_empty();

    let mut dto = map_with_metadata(ctx, &album, Some(auth)).await?;
    if is_shared && auth.shared_link.is_none() {
        let counts = repo::get_contributor_counts(&ctx.db.api, album.id).await?;
        dto.contributor_counts = Some(counts.iter().map(mapper::map_contributor_count).collect());
    }
    Ok(dto)
}

pub async fn get_contributions(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
) -> ApiResult<Vec<ContributorCountResponseDto>> {
    require_access(ctx, auth, Permission::AlbumRead, &[id]).await?;

    let rows = repo::get_contributor_counts(&ctx.db.api, id).await?;
    Ok(rows.iter().map(mapper::map_contributor_count).collect())
}

pub async fn get_map_markers(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
) -> ApiResult<Vec<MapMarkerResponseDto>> {
    require_access(ctx, auth, Permission::AlbumRead, &[id]).await?;

    if auth.is_metadata_hidden() {
        return Ok(Vec::new());
    }

    let rows = map_repo::get_album_map_markers(&ctx.db.api, id).await?;
    Ok(rows.into_iter().map(map_marker).collect())
}

pub async fn create(ctx: &Ctx, auth: &Auth, dto: CreateAlbumDto) -> ApiResult<AlbumResponseDto> {
    let auth_user_id = auth.user_id();
    let album_users: Vec<_> = dto
        .album_users
        .unwrap_or_default()
        .into_iter()
        .filter(|album_user| album_user.user_id != auth_user_id)
        .collect();

    for album_user in &album_users {
        let exists = user_repo::get(&ctx.db.api, album_user.user_id, UserFindOptions::default())
            .await?
            .is_some();
        if !exists {
            tracing::debug!(target: LOG_CONTEXT, "Album creation failed: user not found");
            return Err(ApiError::bad_request("Invalid user"));
        }
    }

    let requested_asset_ids = dto.asset_ids.unwrap_or_default();
    let allowed = check_access(ctx, auth, Permission::AssetShare, &requested_asset_ids).await?;
    let asset_ids = access_order(ctx, auth, allowed).await?;

    let metadata = user_metadata::get_metadata(&ctx.db.api, auth_user_id).await?;
    let preferences = get_preferences(&metadata);
    let order = preferences
        .pointer("/albums/defaultAssetOrder")
        .and_then(|value| value.as_str())
        .unwrap_or("desc")
        .to_owned();

    let mut users = vec![NewAlbumUser {
        user_id: auth_user_id,
        role: AlbumUserRole::Owner.as_str(),
    }];
    users.extend(album_users.iter().map(|album_user| NewAlbumUser {
        user_id: album_user.user_id,
        role: album_user.role.as_str(),
    }));

    let description = dto.description.flatten();
    let album = repo::create(
        &ctx.db.api,
        &NewAlbum {
            album_name: &dto.album_name,
            description: description.as_deref(),
            album_thumbnail_asset_id: asset_ids.first().copied(),
            order: &order,
        },
        &asset_ids,
        &users,
        auth_user_id,
    )
    .await?;

    let mut user_ids = vec![auth_user_id];
    user_ids.extend(album_users.iter().map(|album_user| album_user.user_id));
    send(ctx, user_ids, vec![paths::albums()], Vec::new());

    for album_user in &album_users {
        on_album_invite(ctx, album.id, album_user.user_id, &auth.user.name).await?;
    }

    map_with_metadata(ctx, &album, None).await
}

pub async fn update(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    dto: UpdateAlbumDto,
) -> ApiResult<AlbumResponseDto> {
    require_access(ctx, auth, Permission::AlbumUpdate, &[id]).await?;

    let album = find_or_fail(ctx, id, auth.user_id()).await?;

    if let Some(thumbnail_id) = dto.album_thumbnail_asset_id {
        let results = repo::get_asset_ids(&ctx.db.api, id, &[thumbnail_id]).await?;
        if results.is_empty() {
            return Err(ApiError::bad_request("Invalid album thumbnail"));
        }
    }

    let updated = repo::update(
        &ctx.db.api,
        album.id,
        &AlbumUpdate {
            album_name: dto.album_name.as_deref(),
            description: dto.description.as_ref().map(Option::as_deref),
            album_thumbnail_asset_id: dto.album_thumbnail_asset_id,
            is_activity_enabled: dto.is_activity_enabled,
            is_pinned: dto.is_pinned,
            order: dto.order.map(|order| order.as_str()),
            updated_at: None,
        },
        auth.user_id(),
    )
    .await?;
    send(ctx, album.user_ids(), vec![paths::album(id)], Vec::new());

    map_with_metadata(ctx, &updated, None).await
}

pub async fn delete(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<()> {
    require_access(ctx, auth, Permission::AlbumDelete, &[id]).await?;
    let album = find_or_fail(ctx, id, auth.user_id()).await?;

    repo::delete(&ctx.db.api, id).await?;
    send(
        ctx,
        album.user_ids(),
        vec![paths::album_statistics()],
        vec![paths::album(id)],
    );

    let mut groups: Vec<(Uuid, Vec<String>)> = Vec::new();
    for link in album.links() {
        let path = paths::shared_link(link.id);
        match groups
            .iter_mut()
            .find(|(user_id, _)| *user_id == link.user_id)
        {
            Some((_, links)) => links.push(path),
            None => groups.push((link.user_id, vec![path])),
        }
    }
    for (user_id, deleted) in groups {
        send(ctx, vec![user_id], Vec::new(), deleted);
    }
    Ok(())
}

async fn add_assets_to_album(
    ctx: &Ctx,
    auth: &Auth,
    album_id: Uuid,
    asset_ids: &[Uuid],
) -> ApiResult<Vec<BulkIdResponseDto>> {
    let mut existing = repo::get_asset_ids(&ctx.db.api, album_id, asset_ids).await?;
    let not_present: Vec<Uuid> = asset_ids
        .iter()
        .copied()
        .filter(|asset_id| !existing.contains(asset_id))
        .collect();
    let allowed = check_access(ctx, auth, Permission::AssetShare, &not_present).await?;

    let mut results = Vec::with_capacity(asset_ids.len());
    for asset_id in asset_ids {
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
    if !added.is_empty() {
        repo::add_asset_ids(&ctx.db.api, album_id, &added).await?;
    }
    Ok(results)
}

pub async fn add_assets(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    dto: BulkIdsDto,
) -> ApiResult<Vec<BulkIdResponseDto>> {
    let album = find_or_fail(ctx, id, auth.user_id()).await?;
    require_access(ctx, auth, Permission::AlbumAssetCreate, &[id]).await?;

    let results = add_assets_to_album(ctx, auth, id, &dto.ids).await?;

    if let Some(first_new) = results.iter().find(|result| result.success) {
        repo::update(
            &ctx.db.api,
            id,
            &AlbumUpdate {
                updated_at: Some(chrono::Utc::now()),
                album_thumbnail_asset_id: Some(
                    album.album_thumbnail_asset_id.unwrap_or(first_new.id),
                ),
                ..AlbumUpdate::default()
            },
            auth.user_id(),
        )
        .await?;

        let user_ids = album.user_ids();
        send(ctx, user_ids.clone(), vec![paths::album(id)], Vec::new());
        let recipient_ids = user_ids
            .iter()
            .copied()
            .filter(|user_id| *user_id != auth.user_id())
            .collect();
        on_album_update(
            ctx,
            &AlbumUpdateEvent {
                id,
                user_ids,
                recipient_ids,
            },
        )
        .await?;
    }

    Ok(results)
}

pub async fn add_assets_to_albums(
    ctx: &Ctx,
    auth: &Auth,
    dto: AlbumsAddAssetsDto,
) -> ApiResult<AlbumsAddAssetsResponseDto> {
    let mut results = AlbumsAddAssetsResponseDto {
        success: false,
        error: Some(BulkIdErrorReason::Duplicate),
    };

    let allowed_album_ids =
        check_access(ctx, auth, Permission::AlbumAssetCreate, &dto.album_ids).await?;
    if allowed_album_ids.is_empty() {
        results.error = Some(BulkIdErrorReason::NoPermission);
        return Ok(results);
    }

    let allowed_assets = check_access(ctx, auth, Permission::AssetShare, &dto.asset_ids).await?;
    if allowed_assets.is_empty() {
        results.error = Some(BulkIdErrorReason::NoPermission);
        return Ok(results);
    }

    let allowed_asset_ids = access_order(ctx, auth, allowed_assets).await?;
    let mut album_ids: Vec<Uuid> = Vec::with_capacity(allowed_album_ids.len());
    for album_id in &dto.album_ids {
        if allowed_album_ids.contains(album_id) && !album_ids.contains(album_id) {
            album_ids.push(*album_id);
        }
    }

    let mut values: Vec<AlbumAssetValue> = Vec::new();
    let mut events: Vec<AlbumUpdateEvent> = Vec::new();
    for album_id in album_ids {
        let existing = repo::get_asset_ids(&ctx.db.api, album_id, &allowed_asset_ids).await?;
        let not_present: Vec<Uuid> = allowed_asset_ids
            .iter()
            .copied()
            .filter(|asset_id| !existing.contains(asset_id))
            .collect();
        let Some(first) = not_present.first().copied() else {
            continue;
        };
        let album = find_or_fail(ctx, album_id, auth.user_id()).await?;
        results.error = None;
        results.success = true;

        values.extend(not_present.iter().map(|asset_id| AlbumAssetValue {
            album_id,
            asset_id: *asset_id,
        }));
        repo::update(
            &ctx.db.api,
            album_id,
            &AlbumUpdate {
                updated_at: Some(chrono::Utc::now()),
                album_thumbnail_asset_id: Some(album.album_thumbnail_asset_id.unwrap_or(first)),
                ..AlbumUpdate::default()
            },
            auth.user_id(),
        )
        .await?;
        let user_ids = album.user_ids();
        let recipient_ids = user_ids
            .iter()
            .copied()
            .filter(|user_id| *user_id != auth.user_id())
            .collect();
        events.push(AlbumUpdateEvent {
            id: album_id,
            user_ids,
            recipient_ids,
        });
    }

    repo::add_asset_ids_to_albums(&ctx.db.api, &values).await?;
    for event in &events {
        send(
            ctx,
            event.user_ids.clone(),
            vec![paths::album(event.id)],
            Vec::new(),
        );
        on_album_update(ctx, event).await?;
    }

    Ok(results)
}

pub async fn remove_assets(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    dto: BulkIdsDto,
) -> ApiResult<Vec<BulkIdResponseDto>> {
    require_access(ctx, auth, Permission::AlbumAssetDelete, &[id]).await?;

    let album = find_or_fail(ctx, id, auth.user_id()).await?;

    let can_always_remove = check_access(ctx, auth, Permission::AlbumAssetDelete, &[id]).await?;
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
    if !removed.is_empty() {
        repo::remove_asset_ids(&ctx.db.api, id, &removed).await?;

        if album
            .album_thumbnail_asset_id
            .is_some_and(|thumbnail_id| removed.contains(&thumbnail_id))
        {
            repo::update_thumbnails(&ctx.db.api).await?;
        }

        let user_ids = album.user_ids();
        send(ctx, user_ids.clone(), vec![paths::album(id)], Vec::new());
        on_album_update(
            ctx,
            &AlbumUpdateEvent {
                id,
                user_ids,
                recipient_ids: Vec::new(),
            },
        )
        .await?;
    }

    Ok(results)
}

pub async fn add_users(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    dto: AddUsersDto,
) -> ApiResult<AlbumResponseDto> {
    require_access(ctx, auth, Permission::AlbumShare, &[id]).await?;

    let album = find_or_fail(ctx, id, auth.user_id()).await?;
    let mut added_user_ids: Vec<Uuid> = Vec::new();

    for album_user in &dto.album_users {
        if album_user.role == Some(AlbumUserRole::Owner) {
            return Err(ApiError::bad_request("Cannot add another owner"));
        }

        let exists = album
            .users()
            .iter()
            .any(|existing| existing.user.id == album_user.user_id);
        if exists {
            continue;
        }

        let user =
            user_repo::get(&ctx.db.api, album_user.user_id, UserFindOptions::default()).await?;
        if user.is_none() {
            tracing::debug!(target: LOG_CONTEXT, "Adding user to album failed: user not found");
            return Err(ApiError::bad_request("Invalid user"));
        }

        album_user_repo::create(
            &ctx.db.api,
            AlbumPermissionId {
                album_id: id,
                user_id: album_user.user_id,
            },
            album_user.role.map(AlbumUserRole::as_str),
        )
        .await?;
        added_user_ids.push(album_user.user_id);
        on_album_invite(ctx, id, album_user.user_id, &auth.user.name).await?;
    }

    if !added_user_ids.is_empty() {
        let mut user_ids = album.user_ids();
        user_ids.extend(added_user_ids);
        send(
            ctx,
            user_ids,
            vec![paths::album(id), paths::album_statistics()],
            Vec::new(),
        );
    }

    let album = find_or_fail(ctx, id, auth.user_id()).await?;
    map_with_metadata(ctx, &album, None).await
}

pub async fn remove_user(ctx: &Ctx, auth: &Auth, id: Uuid, user_id: Uuid) -> ApiResult<()> {
    let album = find_or_fail(ctx, id, auth.user_id()).await?;

    let Some(existing) = album
        .users()
        .iter()
        .find(|album_user| album_user.user.id == user_id)
    else {
        return Err(ApiError::bad_request("Album not shared with user"));
    };

    let owner = AlbumUserRole::Owner.as_str();
    if existing.role == owner
        && album
            .users()
            .iter()
            .filter(|album_user| album_user.role == owner)
            .count()
            == 1
    {
        return Err(ApiError::bad_request("Cannot remove the last album owner"));
    }

    if auth.user_id() != user_id {
        require_access(ctx, auth, Permission::AlbumShare, &[id]).await?;
    }

    album_user_repo::delete(
        &ctx.db.api,
        AlbumPermissionId {
            album_id: id,
            user_id,
        },
    )
    .await?;
    send(
        ctx,
        album.user_ids(),
        vec![paths::album(id), paths::album_statistics()],
        Vec::new(),
    );
    Ok(())
}

pub async fn update_user(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    user_id: Uuid,
    dto: UpdateAlbumUserDto,
) -> ApiResult<()> {
    require_access(ctx, auth, Permission::AlbumShare, &[id]).await?;

    let album = find_or_fail(ctx, id, user_id).await?;
    let owner_id = album.users().first().map(|owner| owner.user.id);
    if owner_id == Some(user_id) {
        return Err(ApiError::bad_request("User is owner"));
    }

    album_user_repo::update(
        &ctx.db.api,
        AlbumPermissionId {
            album_id: id,
            user_id,
        },
        dto.role.as_str(),
    )
    .await?;
    send(ctx, album.user_ids(), vec![paths::album(id)], Vec::new());
    Ok(())
}
