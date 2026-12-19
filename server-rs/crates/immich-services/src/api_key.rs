use immich_core::crypto::{hash_sha256, random_bytes_as_text};
use immich_core::{ApiError, ApiResult};
use immich_db::repos::api_key::{self as repo, ApiKeyRow, ApiKeyUpdate, ApiKeyUpdateError};
use immich_openapi::{
    ApiKeyCreateDto, ApiKeyCreateResponseDto, ApiKeyResponseDto, ApiKeyUpdateDto, Permission,
};
use uuid::Uuid;

use crate::auth::{Auth, is_granted};
use crate::ctx::Ctx;
use crate::resource::{self, ResourceEvent, paths};

const NOT_FOUND: &str = "API Key not found";
const CANNOT_GRANT: &str = "Cannot grant permissions you do not have";

pub fn map_api_key(row: &ApiKeyRow) -> ApiKeyResponseDto {
    ApiKeyResponseDto {
        id: row.id,
        name: row.name.clone(),
        created_at: row.created_at.into(),
        updated_at: row.updated_at.into(),
        permissions: row
            .permissions
            .iter()
            .filter_map(|permission| permission.parse::<Permission>().ok())
            .collect(),
    }
}

fn map_create_response(row: &ApiKeyRow, secret: String) -> ApiKeyCreateResponseDto {
    let api_key = map_api_key(row);
    ApiKeyCreateResponseDto {
        created_at: api_key.created_at,
        id: api_key.id,
        name: api_key.name.clone(),
        permissions: api_key.permissions.clone(),
        updated_at: api_key.updated_at,
        secret,
        api_key,
    }
}

fn wire(permissions: &[Permission]) -> Vec<String> {
    permissions
        .iter()
        .map(|permission| permission.as_str().to_owned())
        .collect()
}

fn can_grant(auth: &Auth, requested: &[Permission]) -> bool {
    match &auth.api_key {
        Some(api_key) => is_granted(requested, &api_key.permissions),
        None => true,
    }
}

fn update_error(error: ApiKeyUpdateError) -> ApiError {
    match error {
        ApiKeyUpdateError::Sqlx(error) => error.into(),
        ApiKeyUpdateError::EmptyUpdate => ApiError::internal(error),
    }
}

pub async fn create(
    ctx: &Ctx,
    auth: &Auth,
    dto: ApiKeyCreateDto,
) -> ApiResult<ApiKeyCreateResponseDto> {
    let token = random_bytes_as_text(32);
    let hashed = hash_sha256(&token);

    if !can_grant(auth, &dto.permissions) {
        return Err(ApiError::bad_request(CANNOT_GRANT));
    }

    let name = dto
        .name
        .as_deref()
        .filter(|name| !name.is_empty())
        .unwrap_or("API Key");
    let row = repo::create(
        &ctx.db.api,
        &hashed,
        name,
        auth.user_id(),
        &wire(&dto.permissions),
    )
    .await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user_id()],
            changed: vec![paths::api_keys()],
            deleted: vec![],
        },
    );

    Ok(map_create_response(&row, token))
}

pub async fn update(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    dto: ApiKeyUpdateDto,
) -> ApiResult<ApiKeyResponseDto> {
    if repo::get_by_id(&ctx.db.api, auth.user_id(), id)
        .await?
        .is_none()
    {
        return Err(ApiError::bad_request(NOT_FOUND));
    }

    if let Some(permissions) = &dto.permissions
        && !can_grant(auth, permissions)
    {
        return Err(ApiError::bad_request(CANNOT_GRANT));
    }

    let permissions = dto.permissions.as_deref().map(wire);
    let row = repo::update(
        &ctx.db.api,
        auth.user_id(),
        id,
        &ApiKeyUpdate {
            name: dto.name.as_deref(),
            permissions: permissions.as_deref(),
            key: None,
        },
    )
    .await
    .map_err(update_error)?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user_id()],
            changed: vec![paths::api_key(id)],
            deleted: vec![],
        },
    );

    Ok(map_api_key(&row))
}

pub async fn rotate(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<ApiKeyCreateResponseDto> {
    let Some(existing) = repo::get_by_id(&ctx.db.api, auth.user_id(), id).await? else {
        return Err(ApiError::bad_request(NOT_FOUND));
    };

    let existing_permissions: Vec<Permission> = map_api_key(&existing).permissions;
    if !can_grant(auth, &existing_permissions) {
        return Err(ApiError::bad_request(
            "Cannot rotate an API Key with permissions you do not have",
        ));
    }

    let token = random_bytes_as_text(32);
    let hashed = hash_sha256(&token);
    let row = repo::update(
        &ctx.db.api,
        auth.user_id(),
        id,
        &ApiKeyUpdate {
            key: Some(&hashed),
            ..Default::default()
        },
    )
    .await
    .map_err(update_error)?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user_id()],
            changed: vec![paths::api_key(id)],
            deleted: vec![],
        },
    );

    Ok(map_create_response(&row, token))
}

pub async fn delete(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<()> {
    if repo::get_by_id(&ctx.db.api, auth.user_id(), id)
        .await?
        .is_none()
    {
        return Err(ApiError::bad_request(NOT_FOUND));
    }

    repo::delete(&ctx.db.api, auth.user_id(), id).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user_id()],
            changed: vec![],
            deleted: vec![paths::api_key(id)],
        },
    );
    Ok(())
}

pub async fn get_mine(ctx: &Ctx, auth: &Auth) -> ApiResult<ApiKeyResponseDto> {
    let Some(api_key) = &auth.api_key else {
        return Err(ApiError::forbidden("Not authenticated with an API Key"));
    };

    match repo::get_by_id(&ctx.db.api, auth.user_id(), api_key.id).await? {
        Some(row) => Ok(map_api_key(&row)),
        None => Err(ApiError::bad_request(NOT_FOUND)),
    }
}

pub async fn get_by_id(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<ApiKeyResponseDto> {
    match repo::get_by_id(&ctx.db.api, auth.user_id(), id).await? {
        Some(row) => Ok(map_api_key(&row)),
        None => Err(ApiError::bad_request(NOT_FOUND)),
    }
}

pub async fn get_all(ctx: &Ctx, auth: &Auth) -> ApiResult<Vec<ApiKeyResponseDto>> {
    let rows = repo::get_by_user_id(&ctx.db.api, auth.user_id()).await?;
    Ok(rows.iter().map(map_api_key).collect())
}
