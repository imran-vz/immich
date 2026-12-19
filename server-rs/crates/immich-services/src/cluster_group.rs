use immich_core::{ApiError, ApiResult};
use immich_db::repos::cluster_group::{
    self as repo, ClusterGroupRequestRow, ClusterGroupUserRow, NotificationInsert,
};
use immich_db::repos::person as person_repo;
use immich_db::repos::user::{self as user_repo, UserFindOptions};
use immich_openapi::{JsDate, NotificationLevel, NotificationType, Permission};

use crate::notification::NotificationResponseDto;
use serde::Serialize;
use uuid::Uuid;

use crate::access::require_access;
use crate::asset::mapper::{DateValue, UserResponseDto};
use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::jobs::{self, FacialRecognitionQueueAllJob, JobItem};
use crate::resource::{self, ResourceEvent, paths};
use crate::user::mapper::{avatar_color_from_str, email_to_avatar_color};
use crate::websocket::ClientEvent;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ClusterGroupRequestResponseDto {
    pub id: Uuid,
    #[serde(rename = "clusterGroupId")]
    pub cluster_group_id: Uuid,
    #[serde(rename = "userId")]
    pub user_id: Uuid,
    #[serde(rename = "createdAt")]
    pub created_at: JsDate,
}

pub fn map_cluster_group_request(
    request: &ClusterGroupRequestRow,
) -> ClusterGroupRequestResponseDto {
    ClusterGroupRequestResponseDto {
        id: request.id,
        cluster_group_id: request.cluster_group_id,
        user_id: request.user_id,
        created_at: JsDate::from_utc(request.created_at),
    }
}

pub fn map_cluster_group_user(user: &ClusterGroupUserRow) -> UserResponseDto {
    UserResponseDto {
        id: user.id,
        email: user.email.clone(),
        name: user.name.clone(),
        profile_image_path: user.profile_image_path.clone(),
        avatar_color: user
            .avatar_color
            .as_deref()
            .and_then(avatar_color_from_str)
            .unwrap_or_else(|| email_to_avatar_color(&user.email)),
        profile_changed_at: DateValue::Date(JsDate::from_utc(user.profile_changed_at)),
    }
}

struct Audience {
    member_ids: Vec<Uuid>,
    reader_ids: Vec<Uuid>,
}

async fn get_audience(ctx: &Ctx, auth: &Auth, cluster_group_id: Uuid) -> ApiResult<Audience> {
    let (members, requests) = tokio::try_join!(
        repo::get_users(&ctx.db.api, cluster_group_id, auth.user.id),
        repo::search_requests(&ctx.db.api, None, Some(cluster_group_id)),
    )?;
    let member_ids: Vec<Uuid> = members.iter().map(|member| member.id).collect();
    let mut reader_ids = member_ids.clone();
    reader_ids.extend(requests.iter().map(|request| request.user_id));
    Ok(Audience {
        member_ids,
        reader_ids,
    })
}

fn send(ctx: &Ctx, user_ids: Vec<Uuid>, changed: Vec<String>) {
    resource::send(
        ctx,
        ResourceEvent {
            user_ids,
            changed,
            deleted: Vec::new(),
        },
    );
}

async fn require_request(ctx: &Ctx, id: Uuid) -> ApiResult<ClusterGroupRequestRow> {
    repo::get_request(&ctx.db.api, id)
        .await?
        .ok_or_else(|| ApiError::bad_request("Request not found"))
}

async fn user_cluster_group_id(ctx: &Ctx, user_id: Uuid) -> ApiResult<Uuid> {
    let user = user_repo::get(&ctx.db.api, user_id, UserFindOptions::default())
        .await?
        .ok_or_else(|| ApiError::bad_request("User not found"))?;
    Ok(user.cluster_group_id)
}

pub async fn get_requests(
    ctx: &Ctx,
    auth: &Auth,
) -> ApiResult<Vec<ClusterGroupRequestResponseDto>> {
    let requests = repo::search_requests(&ctx.db.api, Some(auth.user.id), None).await?;
    Ok(requests.iter().map(map_cluster_group_request).collect())
}

pub async fn get_requests_for_group(
    ctx: &Ctx,
    auth: &Auth,
    cluster_group_id: Uuid,
) -> ApiResult<Vec<ClusterGroupRequestResponseDto>> {
    require_access(ctx, auth, Permission::ClusterGroupRead, &[cluster_group_id]).await?;
    let requests = repo::search_requests(&ctx.db.api, None, Some(cluster_group_id)).await?;
    Ok(requests.iter().map(map_cluster_group_request).collect())
}

pub async fn get_users(
    ctx: &Ctx,
    auth: &Auth,
    cluster_group_id: Uuid,
) -> ApiResult<Vec<UserResponseDto>> {
    require_access(ctx, auth, Permission::ClusterGroupRead, &[cluster_group_id]).await?;
    let users = repo::get_users(&ctx.db.api, cluster_group_id, auth.user.id).await?;
    Ok(users.iter().map(map_cluster_group_user).collect())
}

pub async fn create_request(
    ctx: &Ctx,
    auth: &Auth,
    cluster_group_id: Uuid,
    user_id: Uuid,
) -> ApiResult<(bool, ClusterGroupRequestResponseDto)> {
    require_access(
        ctx,
        auth,
        Permission::ClusterGroupRequestCreate,
        &[cluster_group_id],
    )
    .await?;

    if user_id == auth.user.id {
        return Err(ApiError::bad_request(
            "Cannot request to join your own cluster group",
        ));
    }

    user_repo::get(&ctx.db.api, user_id, UserFindOptions::default())
        .await?
        .ok_or_else(|| ApiError::bad_request("User not found"))?;

    let created = repo::create_request(&ctx.db.api, cluster_group_id, user_id)
        .await?
        .ok_or_else(|| ApiError::bad_request("Request not found"))?;

    if created.is_inserted {
        let audience = get_audience(ctx, auth, cluster_group_id).await?;
        send(
            ctx,
            audience.reader_ids,
            vec![paths::cluster_group_requests_for_group(cluster_group_id)],
        );
        send(ctx, vec![user_id], vec![paths::cluster_group_requests()]);
        notify_cluster_group_request(ctx, cluster_group_id, user_id, &auth.user.name).await?;
    }

    Ok((
        !created.is_inserted,
        map_cluster_group_request(&created.request),
    ))
}

pub async fn notify_cluster_group_request(
    ctx: &Ctx,
    cluster_group_id: Uuid,
    user_id: Uuid,
    sender_name: &str,
) -> ApiResult<()> {
    let data = serde_json::json!({ "clusterGroupId": cluster_group_id });
    let item = repo::create_notification(
        &ctx.db.api,
        &NotificationInsert {
            user_id,
            notification_type: NotificationType::ClusterGroupRequest.as_str().to_owned(),
            level: NotificationLevel::Info.as_str().to_owned(),
            title: "Cluster Group Request".to_owned(),
            description: format!("{sender_name} asked you to join their cluster group"),
            data: data.to_string(),
        },
    )
    .await?;
    let dto = NotificationResponseDto {
        id: item.id,
        created_at: JsDate::from_utc(item.created_at),
        level: NotificationLevel::Info,
        r#type: NotificationType::ClusterGroupRequest,
        title: item.title,
        description: item.description,
        data: item.data.filter(|value| !value.is_null()),
        read_at: item.read_at.map(JsDate::from_utc),
    };
    ctx.ws.client_send(
        [user_id.to_string()],
        ClientEvent::OnNotification(Box::new(dto)),
    );
    Ok(())
}

pub async fn accept_request(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<()> {
    require_access(ctx, auth, Permission::ClusterGroupRequestRead, &[id]).await?;

    let request = require_request(ctx, id).await?;
    let old_cluster_group_id = user_cluster_group_id(ctx, auth.user.id).await?;
    let old_group = get_audience(ctx, auth, old_cluster_group_id).await?;
    let new_group = get_audience(ctx, auth, request.cluster_group_id).await?;

    person_repo::reassign_cluster(&ctx.db.api, auth.user.id, request.cluster_group_id).await?;
    repo::set_user_cluster_group_id(&ctx.db.api, auth.user.id, request.cluster_group_id).await?;
    repo::delete_request(&ctx.db.api, request.id).await?;

    send(
        ctx,
        old_group.reader_ids,
        vec![paths::cluster_group(old_cluster_group_id)],
    );
    send(ctx, old_group.member_ids, vec![paths::people()]);
    send(
        ctx,
        new_group.reader_ids,
        vec![paths::cluster_group(request.cluster_group_id)],
    );
    send(
        ctx,
        vec![auth.user.id],
        vec![paths::cluster_group_requests(), paths::my_user()],
    );
    Ok(())
}

pub async fn delete_request(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<()> {
    require_access(ctx, auth, Permission::ClusterGroupRequestDelete, &[id]).await?;
    let request = require_request(ctx, id).await?;
    let audience = get_audience(ctx, auth, request.cluster_group_id).await?;

    repo::delete_request(&ctx.db.api, id).await?;
    send(
        ctx,
        audience.reader_ids,
        vec![paths::cluster_group_requests_for_group(
            request.cluster_group_id,
        )],
    );
    send(
        ctx,
        vec![request.user_id],
        vec![paths::cluster_group_requests()],
    );
    Ok(())
}

pub async fn regenerate_people(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<()> {
    require_access(ctx, auth, Permission::ClusterGroupAdmin, &[id]).await?;
    jobs::queue(
        ctx,
        JobItem::FacialRecognitionQueueAll(FacialRecognitionQueueAllJob {
            force: Some(true),
            nightly: None,
            cluster_group_id: Some(id),
        }),
    )
    .await
}

pub async fn leave(ctx: &Ctx, auth: &Auth, cluster_group_id: Uuid) -> ApiResult<()> {
    require_access(
        ctx,
        auth,
        Permission::ClusterGroupLeave,
        &[cluster_group_id],
    )
    .await?;

    if !repo::has_other_members(&ctx.db.api, cluster_group_id, auth.user.id).await? {
        return Err(ApiError::bad_request(
            "Cannot leave a cluster group without any other members",
        ));
    }

    let old_group = get_audience(ctx, auth, cluster_group_id).await?;
    let new_cluster_group_id = repo::create(&ctx.db.api).await?;
    person_repo::reassign_cluster(&ctx.db.api, auth.user.id, new_cluster_group_id).await?;
    repo::set_user_cluster_group_id(&ctx.db.api, auth.user.id, new_cluster_group_id).await?;

    send(
        ctx,
        old_group.reader_ids,
        vec![paths::cluster_group(cluster_group_id)],
    );
    send(ctx, old_group.member_ids, vec![paths::people()]);
    send(ctx, vec![auth.user.id], vec![paths::my_user()]);
    Ok(())
}
