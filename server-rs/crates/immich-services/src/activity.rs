use immich_core::ApiResult;
use immich_db::repos::activity::{
    self as repo, ActivityRow, ActivitySearch, AssetFilter, NewActivity,
};
use immich_db::repos::album as album_repo;
use immich_openapi::{
    ActivityCreateDto, ActivityStatisticsResponseDto, GetActivitiesParams,
    GetActivityStatisticsParams, JsDate, Permission, ReactionLevel, ReactionType,
};
use serde::Serialize;
use uuid::Uuid;

use crate::access::require_access;
use crate::asset::mapper::{UserResponseDto, map_user};
use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::resource::{self, ResourceEvent, paths};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityResponseDto {
    pub id: Uuid,
    pub asset_id: Option<Uuid>,
    pub created_at: JsDate,
    pub comment: Option<String>,
    pub r#type: ReactionType,
    pub user: UserResponseDto,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MaybeDuplicate<T> {
    pub duplicate: bool,
    pub value: T,
}

pub fn map_activity(activity: &ActivityRow) -> ActivityResponseDto {
    ActivityResponseDto {
        id: activity.id,
        asset_id: activity.asset_id,
        created_at: JsDate::from_utc(activity.created_at),
        comment: activity.comment.clone(),
        r#type: if activity.is_liked {
            ReactionType::Like
        } else {
            ReactionType::Comment
        },
        user: map_user(&activity.user.0),
    }
}

pub async fn get_all(
    ctx: &Ctx,
    auth: &Auth,
    dto: GetActivitiesParams,
) -> ApiResult<Vec<ActivityResponseDto>> {
    require_access(ctx, auth, Permission::AlbumRead, &[dto.album_id]).await?;
    let asset_id = if dto.level == Some(ReactionLevel::Album) {
        AssetFilter::Null
    } else {
        dto.asset_id.map_or(AssetFilter::Any, AssetFilter::Eq)
    };
    let activities = repo::search(
        &ctx.db.api,
        ActivitySearch {
            user_id: dto.user_id,
            album_id: Some(dto.album_id),
            asset_id,
            is_liked: dto.r#type.map(|kind| kind == ReactionType::Like),
        },
    )
    .await?;
    Ok(activities.iter().map(map_activity).collect())
}

pub async fn get_statistics(
    ctx: &Ctx,
    auth: &Auth,
    dto: GetActivityStatisticsParams,
) -> ApiResult<ActivityStatisticsResponseDto> {
    require_access(ctx, auth, Permission::AlbumRead, &[dto.album_id]).await?;
    let row = repo::get_statistics(&ctx.db.api, dto.album_id, dto.asset_id).await?;
    Ok(ActivityStatisticsResponseDto {
        comments: row.comments,
        likes: row.likes,
    })
}

pub async fn create(
    ctx: &Ctx,
    auth: &Auth,
    dto: ActivityCreateDto,
) -> ApiResult<MaybeDuplicate<ActivityResponseDto>> {
    require_access(ctx, auth, Permission::ActivityCreate, &[dto.album_id]).await?;

    let user_id = auth.user_id();
    let is_like = dto.r#type == ReactionType::Like;
    let mut activity = None;
    let mut duplicate = false;

    if is_like {
        let found = repo::search(
            &ctx.db.api,
            ActivitySearch {
                user_id: Some(user_id),
                album_id: Some(dto.album_id),
                asset_id: dto.asset_id.map_or(AssetFilter::Null, AssetFilter::Eq),
                is_liked: Some(true),
            },
        )
        .await?;
        activity = found.into_iter().next();
        duplicate = activity.is_some();
    }

    let activity = match activity {
        Some(activity) => activity,
        None => {
            let comment = if is_like {
                None
            } else {
                dto.comment.as_deref()
            };
            let created = repo::create(
                &ctx.db.api,
                &NewActivity {
                    album_id: dto.album_id,
                    user_id,
                    asset_id: dto.asset_id,
                    comment,
                    is_liked: is_like,
                },
            )
            .await?;
            let user_ids = album_repo::get_user_ids(&ctx.db.api, dto.album_id).await?;
            resource::send(
                ctx,
                ResourceEvent {
                    user_ids,
                    changed: vec![paths::activities()],
                    deleted: Vec::new(),
                },
            );
            created
        }
    };

    Ok(MaybeDuplicate {
        duplicate,
        value: map_activity(&activity),
    })
}

pub async fn delete(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<()> {
    require_access(ctx, auth, Permission::ActivityDelete, &[id]).await?;
    let Some(album_id) = repo::delete(&ctx.db.api, id).await? else {
        return Ok(());
    };

    let user_ids = album_repo::get_user_ids(&ctx.db.api, album_id).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids,
            changed: vec![paths::activities(), paths::activity_statistics()],
            deleted: Vec::new(),
        },
    );
    Ok(())
}
