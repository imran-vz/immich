use crate::adapter::Req;
use axum::response::Response;
use http::StatusCode;
use immich_core::error::ApiResult;
use immich_openapi::{
    CreateNotificationRequest, GetNotificationTemplateAdminRequest,
    PreviewNotificationTemplateAdminRequest, SendTestAppriseAdminRequest,
    SendTestEmailAdminRequest, TemplateResponseDto, TestEmailResponseDto,
};
use immich_services::notification::{self, NotificationResponseDto};
use immich_services::{Auth, Ctx};

pub async fn create_notification(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: CreateNotificationRequest,
) -> ApiResult<NotificationResponseDto> {
    notification::create(ctx, input.body).await
}

pub async fn get_notification_template_admin(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: GetNotificationTemplateAdminRequest,
) -> ApiResult<TemplateResponseDto> {
    notification::get_template(ctx, &input.params.name, &input.body.template).await
}

pub async fn preview_notification_template_admin(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: PreviewNotificationTemplateAdminRequest,
) -> ApiResult<Response> {
    let template =
        notification::get_template(ctx, input.params.name.as_str(), &input.body.template).await?;
    Ok(crate::express::text(
        StatusCode::OK,
        "text/html; charset=utf-8",
        template.html,
    ))
}

pub async fn send_test_apprise_admin(
    _ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: SendTestAppriseAdminRequest,
) -> ApiResult<()> {
    notification::send_test_apprise(&input.body).await
}

pub async fn send_test_email_admin(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: SendTestEmailAdminRequest,
) -> ApiResult<TestEmailResponseDto> {
    notification::send_test_email(ctx, auth.user.id, input.body).await
}
