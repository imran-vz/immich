use crate::adapter::Req;
use immich_core::error::ApiResult;
use immich_openapi::{
    AppriseTagsResponseDto, DeleteNotificationParams, DeleteNotificationsRequest,
    GetNotificationParams, GetNotificationsParams, UpdateNotificationRequest,
    UpdateNotificationsRequest,
};
use immich_services::notification::{self, NotificationResponseDto};
use immich_services::{Auth, Ctx};

pub async fn delete_notifications(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: DeleteNotificationsRequest,
) -> ApiResult<()> {
    notification::delete_all(ctx, &auth, input.body).await
}

pub async fn get_notifications(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetNotificationsParams,
) -> ApiResult<Vec<NotificationResponseDto>> {
    notification::search(ctx, &auth, input).await
}

pub async fn update_notifications(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UpdateNotificationsRequest,
) -> ApiResult<()> {
    notification::update_all(ctx, &auth, input.body).await
}

pub async fn get_apprise_tags(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
) -> ApiResult<AppriseTagsResponseDto> {
    notification::get_apprise_tags(ctx).await
}

pub async fn delete_notification(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: DeleteNotificationParams,
) -> ApiResult<()> {
    notification::delete(ctx, &auth, input.id).await
}

pub async fn get_notification(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetNotificationParams,
) -> ApiResult<NotificationResponseDto> {
    notification::get(ctx, &auth, input.id).await
}

pub async fn update_notification(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UpdateNotificationRequest,
) -> ApiResult<NotificationResponseDto> {
    notification::update(ctx, &auth, input.params.id, input.body).await
}
