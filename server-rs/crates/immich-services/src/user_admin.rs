use chrono::Utc;
use immich_core::crypto::{SALT_ROUNDS, hash_bcrypt};
use immich_core::{ApiError, ApiResult};
use immich_db::repos::session as session_repo;
use immich_db::repos::user::{
    self as user_repo, AssetStatsOptions, STATUS_DELETED, STATUS_REMOVING, UserAdminRow,
    UserCreate, UserFindOptions, UserListFilter, UserUpdate,
};
use immich_db::repos::user_metadata::{self, KEY_PREFERENCES};
use immich_openapi::{
    AssetStatsResponseDto, AssetVisibility, SessionResponseDto, UserAdminCreateDto,
    UserAdminDeleteDto, UserAdminResponseDto, UserAdminUpdateDto, UserPreferencesResponseDto,
    UserPreferencesUpdateDto,
};
use serde_json::Value;
use uuid::Uuid;

use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::resource::{self, ResourceEvent, paths};
use crate::session::map_session;
use crate::user::find_or_fail;
use crate::user::hooks::{on_user_signup, queue_user_delete};
use crate::user::mapper::{avatar_color_to_string, map_user_admin};
use crate::user::preferences::{
    apprise_urls, get_preferences, get_preferences_partial, map_admin_preferences,
    merge_preferences, set_path,
};

const LOG_CONTEXT: &str = "UserAdminService";

async fn hash(value: &str) -> ApiResult<String> {
    hash_bcrypt(value, SALT_ROUNDS)
        .await
        .map_err(ApiError::internal)
}

async fn send_user_update(
    ctx: &Ctx,
    id: Uuid,
    admin_path: String,
    user_path: String,
) -> ApiResult<()> {
    let admin_ids = user_repo::get_admin_ids(&ctx.db.api).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: admin_ids,
            changed: vec![admin_path],
            deleted: Vec::new(),
        },
    );
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![id],
            changed: vec![user_path],
            deleted: Vec::new(),
        },
    );
    Ok(())
}

async fn send_default_user_update(ctx: &Ctx, id: Uuid) -> ApiResult<()> {
    send_user_update(ctx, id, paths::admin_user(id), paths::my_user()).await
}

pub async fn create_user(ctx: &Ctx, mut dto: UserCreate) -> ApiResult<UserAdminRow> {
    if user_repo::get_by_email(&ctx.db.api, &dto.email)
        .await?
        .is_some()
    {
        tracing::debug!(target: LOG_CONTEXT, "User creation rejected: user already exists");
        return Err(ApiError::bad_request("Email is not available"));
    }

    let is_admin = dto.is_admin.unwrap_or(false);
    if !is_admin && user_repo::get_admin(&ctx.db.api).await?.is_none() {
        return Err(ApiError::bad_request(
            "The first registered account must the administrator.",
        ));
    }

    if let Some(password) = dto.password.as_deref().filter(|value| !value.is_empty()) {
        dto.password = Some(hash(password).await?);
    }
    if let Some(Some(label)) = &dto.storage_label
        && !label.is_empty()
    {
        dto.storage_label = Some(Some(immich_openapi::refine::sanitize_filename(label)));
    }

    dto.cluster_group_id = user_repo::create_cluster_group(&ctx.db.api).await?;
    let user = user_repo::create(&ctx.db.api, &dto).await?;

    if is_admin {
        user_repo::set_setup_complete(&ctx.db.api).await?;
    }

    immich_core::telemetry::on_user_create();
    Ok(user)
}

pub async fn search(
    ctx: &Ctx,
    _auth: &Auth,
    id: Option<Uuid>,
    with_deleted: Option<bool>,
) -> ApiResult<Vec<UserAdminResponseDto>> {
    let users = user_repo::get_list(
        &ctx.db.api,
        &UserListFilter {
            id,
            with_deleted: with_deleted.unwrap_or(false),
        },
    )
    .await?;
    Ok(users.iter().map(map_user_admin).collect())
}

pub async fn create(ctx: &Ctx, dto: UserAdminCreateDto) -> ApiResult<UserAdminResponseDto> {
    let config = ctx.config.get_uncached().await;
    let oauth_enabled = config
        .pointer("/oauth/enabled")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if !oauth_enabled && dto.password.as_deref().is_none_or(str::is_empty) {
        return Err(ApiError::bad_request("password is required"));
    }

    let password = dto.password.clone();
    let user = create_user(
        ctx,
        UserCreate {
            email: dto.email,
            name: dto.name.unwrap_or_default(),
            password: dto.password,
            avatar_color: dto
                .avatar_color
                .map(|color| color.map(avatar_color_to_string)),
            pin_code: dto.pin_code,
            storage_label: dto.storage_label,
            quota_size_in_bytes: dto.quota_size_in_bytes,
            should_change_password: dto.should_change_password,
            is_admin: dto.is_admin,
            cluster_group_id: Uuid::nil(),
        },
    )
    .await?;

    let admin_ids = user_repo::get_admin_ids(&ctx.db.api).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: admin_ids,
            changed: vec![paths::admin_users()],
            deleted: Vec::new(),
        },
    );
    on_user_signup(
        ctx,
        dto.notify.unwrap_or(false),
        user.id,
        password.as_deref(),
    );

    Ok(map_user_admin(&user))
}

pub async fn get(ctx: &Ctx, _auth: &Auth, id: Uuid) -> ApiResult<UserAdminResponseDto> {
    let user = find_or_fail(ctx, id, UserFindOptions { with_deleted: true }).await?;
    Ok(map_user_admin(&user))
}

pub async fn update(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    dto: UserAdminUpdateDto,
) -> ApiResult<UserAdminResponseDto> {
    let user = find_or_fail(ctx, id, UserFindOptions::default()).await?;

    if let Some(is_admin) = dto.is_admin
        && is_admin != auth.user.is_admin
        && auth.user.id == id
    {
        return Err(ApiError::bad_request(
            "Admin status can only be changed by another admin",
        ));
    }

    if let Some(Some(quota)) = dto.quota_size_in_bytes
        && quota != 0
        && user.quota_size_in_bytes != Some(quota)
    {
        user_repo::sync_usage(&ctx.db.api, Some(id)).await?;
    }

    if let Some(email) = dto.email.as_deref().filter(|email| !email.is_empty()) {
        let duplicate = user_repo::get_by_email(&ctx.db.api, email).await?;
        if duplicate.is_some_and(|duplicate| duplicate.id != id) {
            tracing::debug!(target: LOG_CONTEXT, "Email already in use by another account");
            return Err(ApiError::bad_request("Email is not available"));
        }
    }

    if let Some(Some(label)) = dto.storage_label.as_ref()
        && !label.is_empty()
        && user_repo::get_by_storage_label(&ctx.db.api, label)
            .await?
            .is_some_and(|duplicate| duplicate != id)
    {
        return Err(ApiError::bad_request(
            "Storage label already in use by another account",
        ));
    }

    let password = match dto.password.as_deref().filter(|value| !value.is_empty()) {
        Some(password) => Some(hash(password).await?),
        None => dto.password.clone(),
    };
    let pin_code = match &dto.pin_code {
        Some(Some(pin_code)) if !pin_code.is_empty() => Some(Some(hash(pin_code).await?)),
        other => other.clone(),
    };
    let storage_label = match dto.storage_label {
        Some(Some(label)) if label.is_empty() => Some(None),
        other => other,
    };

    let updated = user_repo::update(
        &ctx.db.api,
        id,
        &UserUpdate {
            email: dto.email,
            name: dto.name.map(Option::unwrap_or_default),
            password,
            avatar_color: dto
                .avatar_color
                .map(|color| color.map(avatar_color_to_string)),
            pin_code,
            storage_label,
            quota_size_in_bytes: dto.quota_size_in_bytes,
            should_change_password: dto.should_change_password,
            is_admin: dto.is_admin,
            updated_at: Some(Utc::now()),
            ..UserUpdate::default()
        },
    )
    .await?;
    send_default_user_update(ctx, id).await?;

    Ok(map_user_admin(&updated))
}

pub async fn delete(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    dto: UserAdminDeleteDto,
) -> ApiResult<UserAdminResponseDto> {
    let force = dto.force.unwrap_or(false);
    find_or_fail(ctx, id, UserFindOptions::default()).await?;
    if auth.user.id == id {
        return Err(ApiError::forbidden("Cannot delete your own account"));
    }

    let album_user_ids = user_repo::get_owned_album_user_ids(&ctx.db.api, id).await?;
    user_repo::soft_delete_owned_albums(&ctx.db.api, id).await?;

    let status = if force {
        STATUS_REMOVING
    } else {
        STATUS_DELETED
    };
    let user = user_repo::update(
        &ctx.db.api,
        id,
        &UserUpdate {
            status: Some(status.to_owned()),
            deleted_at: Some(Some(Utc::now())),
            ..UserUpdate::default()
        },
    )
    .await?;
    send_default_user_update(ctx, id).await?;
    immich_core::telemetry::on_user_trash();
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: album_user_ids,
            changed: vec![paths::albums()],
            deleted: Vec::new(),
        },
    );

    if force {
        queue_user_delete(ctx, user.id, force);
    }

    Ok(map_user_admin(&user))
}

pub async fn restore(ctx: &Ctx, _auth: &Auth, id: Uuid) -> ApiResult<UserAdminResponseDto> {
    find_or_fail(ctx, id, UserFindOptions { with_deleted: true }).await?;
    user_repo::restore_owned_albums(&ctx.db.api, id).await?;
    let user = user_repo::restore(&ctx.db.api, id).await?;
    send_default_user_update(ctx, id).await?;
    immich_core::telemetry::on_user_restore();
    let album_user_ids = user_repo::get_owned_album_user_ids(&ctx.db.api, id).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: album_user_ids,
            changed: vec![paths::albums()],
            deleted: Vec::new(),
        },
    );
    Ok(map_user_admin(&user))
}

pub async fn get_sessions(ctx: &Ctx, _auth: &Auth, id: Uuid) -> ApiResult<Vec<SessionResponseDto>> {
    let sessions = session_repo::get_by_user_id(&ctx.db.api, id, Utc::now()).await?;
    Ok(sessions
        .iter()
        .map(|session| map_session(session, None))
        .collect())
}

fn visibility_wire(visibility: AssetVisibility) -> Option<String> {
    serde_json::to_value(visibility)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
}

pub async fn get_statistics(
    ctx: &Ctx,
    _auth: &Auth,
    id: Uuid,
    visibility: Option<AssetVisibility>,
    is_favorite: Option<bool>,
    is_trashed: Option<bool>,
) -> ApiResult<AssetStatsResponseDto> {
    let stats = user_repo::get_asset_statistics(
        &ctx.db.api,
        id,
        &AssetStatsOptions {
            visibility: visibility.and_then(visibility_wire),
            is_favorite,
            is_trashed,
        },
    )
    .await?;
    Ok(AssetStatsResponseDto {
        images: stats.image,
        videos: stats.video,
        total: stats.audio + stats.image + stats.video + stats.other,
    })
}

pub async fn get_preferences_admin(
    ctx: &Ctx,
    _auth: &Auth,
    id: Uuid,
) -> ApiResult<UserPreferencesResponseDto> {
    find_or_fail(ctx, id, UserFindOptions { with_deleted: true }).await?;
    let metadata = user_metadata::get_metadata(&ctx.db.api, id).await?;
    map_admin_preferences(&get_preferences(&metadata))
}

pub async fn update_preferences_admin(
    ctx: &Ctx,
    _auth: &Auth,
    id: Uuid,
    dto: UserPreferencesUpdateDto,
) -> ApiResult<UserPreferencesResponseDto> {
    find_or_fail(ctx, id, UserFindOptions::default()).await?;
    let metadata = user_metadata::get_metadata(&ctx.db.api, id).await?;
    let urls = apprise_urls(&get_preferences(&metadata));
    let mut preferences = merge_preferences(get_preferences(&metadata), &dto)?;
    set_path(
        &mut preferences,
        &["appriseNotifications".to_owned(), "urls".to_owned()],
        urls,
    );

    user_metadata::upsert_metadata(
        &ctx.db.api,
        id,
        KEY_PREFERENCES,
        &get_preferences_partial(&preferences),
    )
    .await?;
    send_user_update(
        ctx,
        id,
        paths::admin_user_preferences(id),
        paths::my_preferences(),
    )
    .await?;

    map_admin_preferences(&preferences)
}
