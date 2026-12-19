use immich_core::{ApiError, ApiResult};
use immich_db::repos::partner::{self as repo, PartnerIds, PartnerRow, PartnerUserRow};
use immich_db::repos::user::{self as user_repo, UserFindOptions};
use immich_openapi::{
    PartnerCreateDto, PartnerDirection, PartnerResponseDto, PartnerUpdateDto, Permission,
    RawOrJsDate,
};
use uuid::Uuid;

use crate::access::require_access;
use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::resource::{self, ResourceEvent, paths};
use crate::user::mapper::{avatar_color_from_str, email_to_avatar_color};

const LOG_CONTEXT: &str = "PartnerService";

fn map_partner_user(user: &PartnerUserRow, in_timeline: bool) -> ApiResult<PartnerResponseDto> {
    let profile_changed_at = RawOrJsDate::Raw(user.profile_changed_at.clone());
    Ok(PartnerResponseDto {
        avatar_color: user
            .avatar_color
            .as_deref()
            .and_then(avatar_color_from_str)
            .unwrap_or_else(|| email_to_avatar_color(&user.email)),
        email: user.email.clone(),
        id: user.id,
        in_timeline: Some(in_timeline),
        name: Some(user.name.clone()),
        profile_changed_at,
        profile_image_path: Some(user.profile_image_path.clone()),
    })
}

pub fn map_partner(
    partner: &PartnerRow,
    direction: PartnerDirection,
) -> ApiResult<PartnerResponseDto> {
    let shared_user = match direction {
        PartnerDirection::SharedBy => &partner.shared_with,
        PartnerDirection::SharedWith => &partner.shared_by,
    };
    let Some(shared_user) = shared_user else {
        return Err(ApiError::internal(anyhow::anyhow!(
            "partner user is missing"
        )));
    };
    map_partner_user(&shared_user.0, partner.in_timeline)
}

pub async fn create(
    ctx: &Ctx,
    auth: &Auth,
    dto: PartnerCreateDto,
) -> ApiResult<PartnerResponseDto> {
    let shared_with_id = dto.shared_with_id;
    let ids = PartnerIds {
        shared_by_id: auth.user_id(),
        shared_with_id,
    };
    if repo::get(&ctx.db.api, ids).await?.is_some() {
        return Err(ApiError::bad_request("Partner already exists"));
    }

    if user_repo::get(&ctx.db.api, shared_with_id, UserFindOptions::default())
        .await?
        .is_none()
    {
        tracing::debug!(target: LOG_CONTEXT, "Partner creation failed: user not found");
        return Err(ApiError::bad_request("Invalid user"));
    }

    let partner = repo::create(&ctx.db.api, ids).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user_id(), shared_with_id],
            changed: vec![paths::partners()],
            deleted: vec![],
        },
    );
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![shared_with_id],
            changed: vec![paths::map_markers()],
            deleted: vec![],
        },
    );
    map_partner(&partner, PartnerDirection::SharedBy)
}

pub async fn remove(ctx: &Ctx, auth: &Auth, shared_with_id: Uuid) -> ApiResult<()> {
    let ids = PartnerIds {
        shared_by_id: auth.user_id(),
        shared_with_id,
    };
    if repo::get(&ctx.db.api, ids).await?.is_none() {
        return Err(ApiError::bad_request("Partner not found"));
    }

    repo::remove(&ctx.db.api, ids).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user_id()],
            changed: vec![paths::partners()],
            deleted: vec![],
        },
    );
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![shared_with_id],
            changed: vec![paths::partners(), paths::map_markers()],
            deleted: vec![],
        },
    );
    Ok(())
}

pub async fn search(
    ctx: &Ctx,
    auth: &Auth,
    direction: PartnerDirection,
) -> ApiResult<Vec<PartnerResponseDto>> {
    let user_id = auth.user_id();
    let partners = repo::get_all(&ctx.db.api, user_id).await?;
    partners
        .iter()
        .filter(|partner| partner.shared_by.is_some() && partner.shared_with.is_some())
        .filter(|partner| match direction {
            PartnerDirection::SharedBy => partner.shared_by_id == user_id,
            PartnerDirection::SharedWith => partner.shared_with_id == user_id,
        })
        .map(|partner| map_partner(partner, direction))
        .collect()
}

pub async fn update(
    ctx: &Ctx,
    auth: &Auth,
    shared_by_id: Uuid,
    dto: PartnerUpdateDto,
) -> ApiResult<PartnerResponseDto> {
    require_access(ctx, auth, Permission::PartnerUpdate, &[shared_by_id]).await?;
    let ids = PartnerIds {
        shared_by_id,
        shared_with_id: auth.user_id(),
    };

    let partner = repo::update(&ctx.db.api, ids, dto.in_timeline).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user_id()],
            changed: vec![paths::partners()],
            deleted: vec![],
        },
    );
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![shared_by_id],
            changed: vec![paths::partners()],
            deleted: vec![],
        },
    );
    map_partner(&partner, PartnerDirection::SharedWith)
}
