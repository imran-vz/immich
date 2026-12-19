pub mod file_response;
pub mod hooks;
pub mod license;
pub mod mapper;
pub mod preferences;
pub mod profile_image;
pub mod storage;

use bytes::Bytes;
use chrono::Utc;
use futures::Stream;
use immich_core::{ApiError, ApiResult};
use immich_db::repos::user::{
    self as user_repo, UserAdminRow, UserFindOptions, UserListFilter, UserUpdate,
};
use immich_db::repos::user_metadata::{
    self, KEY_LICENSE, KEY_ONBOARDING, KEY_PREFERENCES, UserMetadataItem,
};
use immich_openapi::{
    CreateProfileImageResponseDto, JsDate, LicenseKeyDto, LicenseResponseDto, OnboardingDto,
    OnboardingResponseDto, UserAdminResponseDto, UserPreferencesResponseDto,
    UserPreferencesUpdateDto, UserResponseDto, UserUpdateMeDto,
};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::resource::{self, ResourceEvent, paths};
use file_response::{CacheControl, FileRequest, ImmichFileResponse};
use hooks::queue_file_delete;
use mapper::{avatar_color_to_string, map_license, map_user, map_user_admin};
use preferences::{get_preferences, get_preferences_partial, map_preferences, merge_preferences};

pub use axum::response::Response;

const LOG_CONTEXT: &str = "UserService";

pub async fn find_or_fail(
    ctx: &Ctx,
    id: Uuid,
    options: UserFindOptions,
) -> ApiResult<UserAdminRow> {
    user_repo::get(&ctx.db.api, id, options)
        .await?
        .ok_or_else(|| ApiError::bad_request("User not found"))
}

pub async fn get_metadata(ctx: &Ctx, user_id: Uuid) -> ApiResult<Vec<UserMetadataItem>> {
    Ok(user_metadata::get_metadata(&ctx.db.api, user_id).await?)
}

fn send_profile_update(ctx: &Ctx, user_id: Uuid) {
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![user_id],
            changed: vec![paths::my_user(), paths::user(user_id)],
            deleted: Vec::new(),
        },
    );
}

pub async fn search(ctx: &Ctx, auth: &Auth) -> ApiResult<Vec<UserResponseDto>> {
    let config = ctx.config.get_uncached().await;
    let public_users = config
        .pointer("/server/publicUsers")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let users = if auth.user.is_admin || public_users {
        user_repo::get_list(&ctx.db.api, &UserListFilter::default()).await?
    } else {
        user_repo::get(&ctx.db.api, auth.user.id, UserFindOptions::default())
            .await?
            .into_iter()
            .collect()
    };
    Ok(users.iter().map(map_user).collect())
}

pub async fn get_me(ctx: &Ctx, auth: &Auth) -> ApiResult<UserAdminResponseDto> {
    let user = user_repo::get(&ctx.db.api, auth.user.id, UserFindOptions::default())
        .await?
        .ok_or_else(|| ApiError::bad_request("User not found"))?;
    Ok(map_user_admin(&user))
}

pub async fn update_me(
    ctx: &Ctx,
    auth: &Auth,
    dto: UserUpdateMeDto,
) -> ApiResult<UserAdminResponseDto> {
    let user_id = auth.user.id;
    if let Some(email) = dto.email.as_deref().filter(|email| !email.is_empty()) {
        let duplicate = user_repo::get_by_email(&ctx.db.api, email).await?;
        if duplicate.is_some_and(|duplicate| duplicate.id != user_id) {
            tracing::warn!(target: LOG_CONTEXT, "Email already in use by another account");
            return Err(ApiError::bad_request("Email is not available"));
        }
    }

    let update = UserUpdate {
        email: dto.email,
        name: dto.name.map(Option::unwrap_or_default),
        avatar_color: dto
            .avatar_color
            .map(|color| color.map(avatar_color_to_string)),
        ..UserUpdate::default()
    };
    let updated = user_repo::update(&ctx.db.api, user_id, &update).await?;
    send_profile_update(ctx, user_id);
    Ok(map_user_admin(&updated))
}

pub async fn get_my_preferences(ctx: &Ctx, auth: &Auth) -> ApiResult<UserPreferencesResponseDto> {
    let metadata = get_metadata(ctx, auth.user.id).await?;
    map_preferences(&get_preferences(&metadata))
}

pub async fn update_my_preferences(
    ctx: &Ctx,
    auth: &Auth,
    dto: UserPreferencesUpdateDto,
) -> ApiResult<UserPreferencesResponseDto> {
    let metadata = get_metadata(ctx, auth.user.id).await?;
    let updated = merge_preferences(get_preferences(&metadata), &dto)?;
    user_metadata::upsert_metadata(
        &ctx.db.api,
        auth.user.id,
        KEY_PREFERENCES,
        &get_preferences_partial(&updated),
    )
    .await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user.id],
            changed: vec![paths::my_preferences()],
            deleted: Vec::new(),
        },
    );
    map_preferences(&updated)
}

pub async fn get(ctx: &Ctx, id: Uuid) -> ApiResult<UserResponseDto> {
    let user = find_or_fail(ctx, id, UserFindOptions::default()).await?;
    Ok(map_user(&user))
}

pub async fn create_profile_image<S, O, E>(
    ctx: &Ctx,
    auth: &Auth,
    content_type: Option<&str>,
    body: S,
) -> ApiResult<CreateProfileImageResponseDto>
where
    S: Stream<Item = Result<O, E>> + Send + 'static,
    O: Into<Bytes> + 'static,
    E: Into<Box<dyn std::error::Error + Send + Sync>> + 'static,
{
    let user_id = auth.user.id;
    let Some(upload) = profile_image::receive_upload(ctx, user_id, content_type, body).await?
    else {
        return Err(ApiError::internal(anyhow::anyhow!(
            "Cannot read properties of undefined (reading 'path')"
        )));
    };

    let old_path = find_or_fail(ctx, user_id, UserFindOptions::default())
        .await?
        .profile_image_path;

    let profile_image_path =
        match profile_image::generate_profile_image(ctx, user_id, &upload).await {
            Ok(path) => path,
            Err(error) => {
                tracing::debug!(target: LOG_CONTEXT, "Unable to process profile image: {error:#}");
                queue_file_delete(ctx, vec![upload]).await?;
                return Err(ApiError::bad_request("Unable to process profile image"));
            }
        };

    let user = user_repo::update(
        &ctx.db.api,
        user_id,
        &UserUpdate {
            profile_image_path: Some(profile_image_path),
            profile_changed_at: Some(Utc::now()),
            ..UserUpdate::default()
        },
    )
    .await?;
    send_profile_update(ctx, user_id);

    let mut to_delete = vec![upload];
    if !old_path.is_empty() {
        to_delete.push(old_path);
    }
    queue_file_delete(ctx, to_delete).await?;

    Ok(CreateProfileImageResponseDto {
        profile_changed_at: JsDate::from_utc(user.profile_changed_at),
        profile_image_path: user.profile_image_path,
        user_id: user.id,
    })
}

pub async fn delete_profile_image(ctx: &Ctx, auth: &Auth) -> ApiResult<()> {
    let user = find_or_fail(ctx, auth.user.id, UserFindOptions::default()).await?;
    if user.profile_image_path.is_empty() {
        return Err(ApiError::bad_request(
            "Can't delete a missing profile Image",
        ));
    }
    user_repo::update(
        &ctx.db.api,
        auth.user.id,
        &UserUpdate {
            profile_image_path: Some(String::new()),
            profile_changed_at: Some(Utc::now()),
            ..UserUpdate::default()
        },
    )
    .await?;
    send_profile_update(ctx, auth.user.id);
    queue_file_delete(ctx, vec![user.profile_image_path]).await?;
    Ok(())
}

pub async fn get_profile_image(
    ctx: &Ctx,
    request: FileRequest<'_>,
    id: Uuid,
) -> ApiResult<Response> {
    let user = user_repo::get(&ctx.db.api, id, UserFindOptions::default()).await?;
    let Some(user) = user.filter(|user| !user.profile_image_path.is_empty()) else {
        tracing::debug!(target: LOG_CONTEXT, "User or profile image not found");
        return Err(ApiError::status(http::StatusCode::NOT_FOUND));
    };
    let content_type = storage::lookup(&user.profile_image_path).to_owned();
    file_response::send_file(
        request,
        ImmichFileResponse {
            path: user.profile_image_path,
            content_type,
            cache_control: CacheControl::None,
            file_name: None,
        },
    )
    .await
}

pub async fn get_license(ctx: &Ctx, auth: &Auth) -> ApiResult<LicenseResponseDto> {
    let metadata = get_metadata(ctx, auth.user.id).await?;
    let license = user_metadata::find(&metadata, KEY_LICENSE)
        .ok_or_else(|| ApiError::status(http::StatusCode::NOT_FOUND))?;
    let license = map_license(license)
        .ok_or_else(|| ApiError::internal(anyhow::anyhow!("Invalid license activation date")))?;
    Ok(LicenseResponseDto {
        activated_at: license.activated_at,
        activation_key: license.activation_key,
        license_key: license.license_key,
    })
}

pub async fn delete_license(ctx: &Ctx, auth: &Auth) -> ApiResult<()> {
    user_metadata::delete_metadata(&ctx.db.api, auth.user.id, KEY_LICENSE).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user.id],
            changed: vec![paths::my_license()],
            deleted: Vec::new(),
        },
    );
    Ok(())
}

pub async fn set_license(
    ctx: &Ctx,
    auth: &Auth,
    license: LicenseKeyDto,
) -> ApiResult<LicenseResponseDto> {
    if !license.license_key.starts_with("IMCL-") && !license.license_key.starts_with("IMSV-") {
        return Err(ApiError::bad_request("Invalid license key"));
    }

    let keys = &ctx.env.license_public_key;
    let is_client_license_valid =
        license::verify_sha256(&license.license_key, &license.activation_key, keys.client);
    let is_server_license_valid =
        license::verify_sha256(&license.license_key, &license.activation_key, keys.server);
    if !is_client_license_valid && !is_server_license_valid {
        return Err(ApiError::bad_request("Invalid license key"));
    }

    let activated_at = JsDate::now();
    user_metadata::upsert_metadata(
        &ctx.db.api,
        auth.user.id,
        KEY_LICENSE,
        &json!({
            "licenseKey": license.license_key,
            "activationKey": license.activation_key,
            "activatedAt": activated_at.to_iso_string(),
        }),
    )
    .await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user.id],
            changed: vec![paths::my_license()],
            deleted: Vec::new(),
        },
    );

    Ok(LicenseResponseDto {
        activated_at,
        activation_key: license.activation_key,
        license_key: license.license_key,
    })
}

pub async fn get_onboarding(ctx: &Ctx, auth: &Auth) -> ApiResult<OnboardingResponseDto> {
    let metadata = get_metadata(ctx, auth.user.id).await?;
    let is_onboarded = user_metadata::find(&metadata, KEY_ONBOARDING)
        .and_then(|value| value.get("isOnboarded"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    Ok(OnboardingResponseDto { is_onboarded })
}

pub async fn delete_onboarding(ctx: &Ctx, auth: &Auth) -> ApiResult<()> {
    user_metadata::delete_metadata(&ctx.db.api, auth.user.id, KEY_ONBOARDING).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user.id],
            changed: vec![paths::my_onboarding()],
            deleted: Vec::new(),
        },
    );
    Ok(())
}

pub async fn set_onboarding(
    ctx: &Ctx,
    auth: &Auth,
    onboarding: OnboardingDto,
) -> ApiResult<OnboardingResponseDto> {
    user_metadata::upsert_metadata(
        &ctx.db.api,
        auth.user.id,
        KEY_ONBOARDING,
        &json!({ "isOnboarded": onboarding.is_onboarded }),
    )
    .await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user.id],
            changed: vec![paths::my_onboarding()],
            deleted: Vec::new(),
        },
    );
    Ok(OnboardingResponseDto {
        is_onboarded: onboarding.is_onboarded,
    })
}
