use chrono::{DateTime, Utc};
use immich_core::{ApiError, ApiResult};
use immich_db::repos::asset::{self as asset_repo, AssetUpdate};
use immich_db::repos::asset::{AssetRow, PgText};
use immich_db::repos::stack::{self as repo, AssetJson, StackRow};
use immich_openapi::{BulkIdsDto, Permission, StackCreateDto, StackUpdateDto};
use serde::Serialize;
use uuid::Uuid;

use crate::access::require_access;
use crate::asset::mapper::{
    AssetRelations, AssetResponseDto, DateValue, MapAssetOptions, hex_or_bytes_to_base64,
    map_asset_parts,
};
use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::resource::{self, ResourceEvent, paths};
use crate::websocket::ClientEvent;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StackResponseDto {
    pub id: Uuid,
    #[serde(rename = "primaryAssetId")]
    pub primary_asset_id: Uuid,
    pub assets: Vec<AssetResponseDto>,
}

fn parse_date(value: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(value)
        .map(|date| date.with_timezone(&Utc))
        .unwrap_or_default()
}

fn to_row(asset: &AssetJson) -> AssetRow {
    AssetRow {
        id: asset.id,
        owner_id: asset.owner_id,
        asset_type: PgText(asset.asset_type.clone()),
        original_path: asset.original_path.clone(),
        file_created_at: parse_date(&asset.file_created_at),
        file_modified_at: parse_date(&asset.file_modified_at),
        is_favorite: asset.is_favorite,
        duration: asset.duration,
        checksum: Vec::new(),
        live_photo_video_id: asset.live_photo_video_id,
        updated_at: parse_date(&asset.updated_at),
        created_at: parse_date(&asset.created_at),
        original_file_name: asset.original_file_name.clone(),
        thumbhash: None,
        is_offline: asset.is_offline,
        library_id: asset.library_id,
        is_external: asset.is_external,
        deleted_at: asset.deleted_at.as_deref().map(parse_date),
        local_date_time: parse_date(&asset.local_date_time),
        stack_id: asset.stack_id,
        duplicate_id: asset.duplicate_id,
        status: PgText(asset.status.clone()),
        update_id: asset.update_id.unwrap_or_default(),
        visibility: PgText(asset.visibility.clone()),
        width: asset.width,
        height: asset.height,
        is_edited: asset.is_edited,
        checksum_algorithm: PgText(asset.checksum_algorithm.clone()),
    }
}

pub fn map_asset_json(asset: &AssetJson, options: &MapAssetOptions) -> AssetResponseDto {
    let relations = AssetRelations {
        exif: asset.exif_info.as_ref(),
        tags: asset.tags.as_deref(),
        ..AssetRelations::default()
    };
    let thumbhash = asset.thumbhash.as_deref().map(hex_or_bytes_to_base64);
    let mut dto = map_asset_parts(&to_row(asset), &relations, options);
    match &mut dto {
        AssetResponseDto::Full(full) => {
            full.created_at = DateValue::raw(&asset.created_at);
            full.file_created_at = DateValue::raw(&asset.file_created_at);
            full.file_modified_at = DateValue::raw(&asset.file_modified_at);
            full.local_date_time = DateValue::raw(&asset.local_date_time);
            full.updated_at = DateValue::raw(&asset.updated_at);
            full.checksum = hex_or_bytes_to_base64(&asset.checksum);
            full.thumbhash = thumbhash;
        }
        AssetResponseDto::Sanitized(sanitized) => {
            sanitized.local_date_time = DateValue::raw(&asset.local_date_time);
            sanitized.thumbhash = thumbhash;
        }
    }
    dto
}

pub fn map_stack(stack: &StackRow, auth: &Auth) -> StackResponseDto {
    let options = MapAssetOptions::for_auth(auth);
    let assets = &stack.assets.0;
    let primary = assets
        .iter()
        .filter(|asset| asset.id == stack.primary_asset_id);
    let others = assets
        .iter()
        .filter(|asset| asset.id != stack.primary_asset_id);
    StackResponseDto {
        id: stack.id,
        primary_asset_id: stack.primary_asset_id,
        assets: primary
            .chain(others)
            .map(|asset| map_asset_json(asset, &options))
            .collect(),
    }
}

fn send(ctx: &Ctx, auth: &Auth, changed: Vec<String>, deleted: Vec<String>) {
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user_id()],
            changed,
            deleted,
        },
    );
}

fn notify_stack_update(ctx: &Ctx, auth: &Auth) {
    ctx.ws.client_send(
        [auth.user_id().to_string()],
        ClientEvent::OnAssetStackUpdate(Vec::new()),
    );
}

async fn find_or_fail(ctx: &Ctx, id: Uuid) -> ApiResult<StackRow> {
    repo::get_by_id(&ctx.db.api, id)
        .await?
        .ok_or_else(|| ApiError::bad_request("Asset stack not found"))
}

pub async fn search(
    ctx: &Ctx,
    auth: &Auth,
    primary_asset_id: Option<Uuid>,
) -> ApiResult<Vec<StackResponseDto>> {
    let stacks = repo::search(&ctx.db.api, auth.user_id(), primary_asset_id).await?;
    Ok(stacks.iter().map(|stack| map_stack(stack, auth)).collect())
}

pub async fn create(ctx: &Ctx, auth: &Auth, dto: &StackCreateDto) -> ApiResult<StackResponseDto> {
    require_access(ctx, auth, Permission::AssetUpdate, &dto.asset_ids).await?;

    let mut tx = ctx.db.begin().await?;
    let stack = repo::create(&mut tx, auth.user_id(), &dto.asset_ids).await?;
    tx.commit().await?;

    send(ctx, auth, vec![paths::stacks()], Vec::new());
    notify_stack_update(ctx, auth);

    Ok(map_stack(&stack, auth))
}

pub async fn get(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<StackResponseDto> {
    require_access(ctx, auth, Permission::StackRead, &[id]).await?;
    let stack = find_or_fail(ctx, id).await?;
    Ok(map_stack(&stack, auth))
}

pub async fn update(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    dto: &StackUpdateDto,
) -> ApiResult<StackResponseDto> {
    require_access(ctx, auth, Permission::StackUpdate, &[id]).await?;
    let stack = find_or_fail(ctx, id).await?;
    if let Some(primary_asset_id) = dto.primary_asset_id
        && stack
            .assets
            .0
            .iter()
            .all(|asset| asset.id != primary_asset_id)
    {
        return Err(ApiError::bad_request("Primary asset must be in the stack"));
    }

    let updated = repo::update(&ctx.db.api, id, dto.primary_asset_id).await?;
    send(ctx, auth, vec![paths::stack(id)], Vec::new());
    notify_stack_update(ctx, auth);

    Ok(map_stack(&updated, auth))
}

pub async fn delete(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<()> {
    require_access(ctx, auth, Permission::StackDelete, &[id]).await?;
    repo::delete(&ctx.db.api, id).await?;
    send(ctx, auth, Vec::new(), vec![paths::stack(id)]);
    notify_stack_update(ctx, auth);
    Ok(())
}

pub async fn delete_all(ctx: &Ctx, auth: &Auth, dto: &BulkIdsDto) -> ApiResult<()> {
    require_access(ctx, auth, Permission::StackDelete, &dto.ids).await?;
    repo::delete_all(&ctx.db.api, &dto.ids).await?;
    send(
        ctx,
        auth,
        Vec::new(),
        dto.ids.iter().map(paths::stack).collect(),
    );
    notify_stack_update(ctx, auth);
    Ok(())
}

pub async fn remove_asset(ctx: &Ctx, auth: &Auth, stack_id: Uuid, asset_id: Uuid) -> ApiResult<()> {
    require_access(ctx, auth, Permission::StackUpdate, &[stack_id]).await?;

    let stack = repo::get_for_asset_removal(&ctx.db.api, asset_id).await?;
    let Some(stack) = stack.filter(|stack| stack.id == Some(stack_id)) else {
        return Err(ApiError::bad_request("Asset not in stack"));
    };
    if stack.primary_asset_id == Some(asset_id) {
        return Err(ApiError::bad_request("Cannot remove stack's primary asset"));
    }

    asset_repo::update(
        &ctx.db.api,
        asset_id,
        &AssetUpdate {
            stack_id: Some(None),
            ..AssetUpdate::default()
        },
    )
    .await?;
    send(ctx, auth, vec![paths::stack(stack_id)], Vec::new());
    notify_stack_update(ctx, auth);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn asset_json() -> AssetJson {
        serde_json::from_value(json!({
            "id": "5f9d2a0e-4c9e-4c46-a3b6-8a8e5e6a1c11",
            "ownerId": "6f9d2a0e-4c9e-4c46-a3b6-8a8e5e6a1c11",
            "type": "IMAGE",
            "originalPath": "/data/a.jpg",
            "fileCreatedAt": "2024-01-02T03:04:05.678901+00:00",
            "fileModifiedAt": "2024-01-02T03:04:05+00:00",
            "isFavorite": true,
            "duration": null,
            "checksum": "\\x010203",
            "livePhotoVideoId": null,
            "updatedAt": "2024-01-02T03:04:05.1+00:00",
            "createdAt": "2024-01-02T03:04:05.12+00:00",
            "originalFileName": "a.jpg",
            "thumbhash": "\\x0a0b",
            "isOffline": false,
            "libraryId": null,
            "isExternal": false,
            "deletedAt": null,
            "localDateTime": "2024-01-02T03:04:05+00:00",
            "stackId": null,
            "duplicateId": null,
            "status": "active",
            "updateId": "7f9d2a0e-4c9e-4c46-a3b6-8a8e5e6a1c11",
            "visibility": "timeline",
            "width": 10,
            "height": 20,
            "isEdited": false,
            "checksumAlgorithm": "sha1",
            "exifInfo": { "make": "Canon", "dateTimeOriginal": "2016-09-22T21:10:29.06+00:00" }
        }))
        .expect("valid test fixture")
    }

    #[test]
    fn maps_raw_dates_and_hex() {
        let asset = asset_json();
        let options = MapAssetOptions::for_user(asset.owner_id);
        let value =
            serde_json::to_value(map_asset_json(&asset, &options)).expect("valid test fixture");
        assert_eq!(
            value["fileCreatedAt"],
            json!("2024-01-02T03:04:05.678901+00:00")
        );
        assert_eq!(value["createdAt"], json!("2024-01-02T03:04:05.12+00:00"));
        assert_eq!(value["checksum"], json!("AQID"));
        assert_eq!(value["thumbhash"], json!("Cgs="));
        assert_eq!(value["isFavorite"], json!(true));
        assert_eq!(value["exifInfo"]["make"], json!("Canon"));
        assert!(value.get("tags").is_none());
        assert!(value.get("stack").is_none());
    }

    #[test]
    fn primary_asset_comes_first() {
        let first = asset_json();
        let mut second = asset_json();
        second.id = Uuid::from_u128(9);
        let stack = StackRow {
            id: Uuid::from_u128(1),
            primary_asset_id: second.id,
            owner_id: first.owner_id,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            update_id: Uuid::nil(),
            assets: sqlx::types::Json(vec![first.clone(), second.clone()]),
        };
        let auth = Auth {
            user: crate::auth::AuthUser {
                id: first.owner_id,
                is_admin: false,
                name: "user".into(),
                email: "user@immich.cloud".into(),
                quota_usage_in_bytes: 0,
                quota_size_in_bytes: None,
            },
            api_key: None,
            shared_link: None,
            session: None,
        };
        let dto = map_stack(&stack, &auth);
        let ids: Vec<Uuid> = dto.assets.iter().map(AssetResponseDto::id).collect();
        assert_eq!(ids, vec![second.id, first.id]);
        assert_eq!(dto.primary_asset_id, second.id);
    }
}
