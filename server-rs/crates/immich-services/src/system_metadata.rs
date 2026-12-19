use immich_core::enums::SystemMetadataKey;
use immich_core::error::{ApiError, ApiResult};
use immich_db::repos::{system_metadata as metadata_repo, user as user_repo};
use immich_openapi::{
    AdminOnboardingUpdateDto, ReverseGeocodingStateResponseDto, VersionCheckStateResponseDto,
};
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

use crate::ctx::Ctx;
use crate::resource::{self, ResourceEvent};

pub async fn get_value(ctx: &Ctx, key: SystemMetadataKey) -> ApiResult<Option<Value>> {
    Ok(metadata_repo::get(&ctx.db.api, key.as_str()).await?)
}

pub async fn set_value(ctx: &Ctx, key: SystemMetadataKey, value: &Value) -> ApiResult<()> {
    Ok(metadata_repo::set(&ctx.db.api, key.as_str(), value).await?)
}

async fn with_defaults<T: DeserializeOwned>(
    ctx: &Ctx,
    key: SystemMetadataKey,
    defaults: Value,
) -> ApiResult<T> {
    let mut merged = match defaults {
        Value::Object(map) => map,
        _ => Map::new(),
    };
    if let Some(Value::Object(stored)) = get_value(ctx, key).await? {
        merged.extend(stored);
    }
    serde_json::from_value(Value::Object(merged)).map_err(ApiError::internal)
}

pub async fn get_admin_onboarding(ctx: &Ctx) -> ApiResult<AdminOnboardingUpdateDto> {
    with_defaults(
        ctx,
        SystemMetadataKey::AdminOnboarding,
        json!({ "isOnboarded": false }),
    )
    .await
}

pub async fn update_admin_onboarding(ctx: &Ctx, dto: AdminOnboardingUpdateDto) -> ApiResult<()> {
    set_value(
        ctx,
        SystemMetadataKey::AdminOnboarding,
        &json!({ "isOnboarded": dto.is_onboarded }),
    )
    .await?;
    let admin_ids = user_repo::get_admin_ids(&ctx.db.api).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: admin_ids,
            changed: vec![resource::paths::admin_onboarding()],
            deleted: Vec::new(),
        },
    );
    Ok(())
}

pub async fn get_reverse_geocoding_state(ctx: &Ctx) -> ApiResult<ReverseGeocodingStateResponseDto> {
    with_defaults(
        ctx,
        SystemMetadataKey::ReverseGeocodingState,
        json!({ "lastUpdate": null, "lastImportFileName": null }),
    )
    .await
}

pub async fn get_version_check_state(ctx: &Ctx) -> ApiResult<VersionCheckStateResponseDto> {
    with_defaults(
        ctx,
        SystemMetadataKey::VersionCheckState,
        json!({ "checkedAt": null, "releaseVersion": null }),
    )
    .await
}
