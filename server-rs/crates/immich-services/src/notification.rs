pub mod config_validate;
pub mod jobs;

use std::sync::Arc;

use immich_core::{ApiError, ApiResult};
use immich_db::repos::notification::{
    self as repo, NewNotification, NotificationRow, NotificationSearch,
};
use immich_db::repos::user::{self as user_repo, UserFindOptions};
use immich_openapi::{
    AdminConfigAppriseDto, AdminConfigServerDto, AdminConfigSmtpDto, AdminConfigSmtpTransportDto,
    AppriseTagsResponseDto, GetNotificationsParams, JsDate, NotificationCreateDto,
    NotificationDeleteAllDto, NotificationLevel, NotificationType,
    NotificationUpdateAllDto, NotificationUpdateDto, Permission, TemplateResponseDto,
    TestEmailResponseDto,
};
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use crate::access::require_access;
use crate::apprise::{self, AppriseOptions};
use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::email::{self, EmailTemplate, SendEmailOptions, SmtpOptions};
use crate::jobs::JobItem;
use crate::resource::{self, ResourceEvent, paths};
use crate::system_config::get_config;
use crate::websocket::ClientEvent;

pub(crate) const LOG_TARGET: &str = "NotificationService";

pub fn get_external_domain(server: &AdminConfigServerDto) -> String {
    if server.external_domain.is_empty() {
        "https://my.immich.app".to_owned()
    } else {
        server.external_domain.clone()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NotificationResponseDto {
    pub id: Uuid,
    #[serde(rename = "createdAt")]
    pub created_at: JsDate,
    pub level: NotificationLevel,
    pub r#type: NotificationType,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
    #[serde(rename = "readAt", skip_serializing_if = "Option::is_none")]
    pub read_at: Option<JsDate>,
}

pub fn map_notification(row: NotificationRow) -> NotificationResponseDto {
    NotificationResponseDto {
        id: row.id,
        created_at: JsDate::from_utc(row.created_at),
        level: row.level.parse().unwrap_or(NotificationLevel::Info),
        r#type: row
            .notification_type
            .parse()
            .unwrap_or(NotificationType::Custom),
        title: row.title,
        description: row.description,
        data: row.data.filter(|value| !value.is_null()),
        read_at: row.read_at.map(JsDate::from_utc),
    }
}

pub(crate) fn error_message(error: &ApiError) -> String {
    match error {
        ApiError::Http { message, .. } => message.to_string(),
        other => other.to_string(),
    }
}

pub fn smtp_options(transport: &AdminConfigSmtpTransportDto) -> SmtpOptions {
    SmtpOptions {
        host: transport.host.clone(),
        port: u16::try_from(transport.port).unwrap_or(587),
        secure: transport.secure,
        username: transport.username.clone(),
        password: transport.password.clone(),
        ignore_cert: transport.ignore_cert,
    }
}

pub(crate) async fn create_and_notify(ctx: &Ctx, notification: NewNotification) -> ApiResult<()> {
    let user_id = notification.user_id;
    let item = repo::create(&ctx.db.jobs, &notification).await?;
    ctx.ws.client_send(
        [user_id.to_string()],
        ClientEvent::OnNotification(Box::new(map_notification(item))),
    );
    Ok(())
}

pub async fn search(
    ctx: &Ctx,
    auth: &Auth,
    params: GetNotificationsParams,
) -> ApiResult<Vec<NotificationResponseDto>> {
    let filter = NotificationSearch {
        id: params.id,
        level: params.level.map(|level| level.as_str().to_owned()),
        notification_type: params.r#type.map(|kind| kind.as_str().to_owned()),
        unread: params.unread.unwrap_or(false),
    };
    let items = repo::search(&ctx.db.api, auth.user.id, &filter).await?;
    Ok(items.into_iter().map(map_notification).collect())
}

fn read_at(value: Option<Option<JsDate>>) -> ApiResult<Option<chrono::DateTime<chrono::Utc>>> {
    match value {
        Some(value) => Ok(value.map(|date| date.0)),
        None => Err(ApiError::internal(anyhow::anyhow!(
            "update \"notification\" set  where: syntax error at or near \"where\""
        ))),
    }
}

pub async fn update_all(ctx: &Ctx, auth: &Auth, dto: NotificationUpdateAllDto) -> ApiResult<()> {
    require_access(ctx, auth, Permission::NotificationUpdate, &dto.ids).await?;
    repo::update_all(&ctx.db.api, &dto.ids, read_at(dto.read_at)?).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user.id],
            changed: vec![paths::notifications()],
            deleted: Vec::new(),
        },
    );
    Ok(())
}

pub async fn delete_all(ctx: &Ctx, auth: &Auth, dto: NotificationDeleteAllDto) -> ApiResult<()> {
    require_access(ctx, auth, Permission::NotificationDelete, &dto.ids).await?;
    repo::delete_all(&ctx.db.api, &dto.ids).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user.id],
            changed: Vec::new(),
            deleted: dto.ids.iter().map(paths::notification).collect(),
        },
    );
    Ok(())
}

pub async fn get(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<NotificationResponseDto> {
    require_access(ctx, auth, Permission::NotificationRead, &[id]).await?;
    let item = repo::get(&ctx.db.api, id)
        .await?
        .ok_or_else(|| ApiError::bad_request("Notification not found"))?;
    Ok(map_notification(item))
}

pub async fn update(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    dto: NotificationUpdateDto,
) -> ApiResult<NotificationResponseDto> {
    require_access(ctx, auth, Permission::NotificationUpdate, &[id]).await?;
    let item = repo::update(&ctx.db.api, id, read_at(dto.read_at)?)
        .await?
        .ok_or_else(|| ApiError::internal(anyhow::anyhow!("no result")))?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user.id],
            changed: vec![paths::notification(id)],
            deleted: Vec::new(),
        },
    );
    Ok(map_notification(item))
}

pub async fn delete(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<()> {
    require_access(ctx, auth, Permission::NotificationDelete, &[id]).await?;
    repo::delete(&ctx.db.api, id).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user.id],
            changed: Vec::new(),
            deleted: vec![paths::notification(id)],
        },
    );
    Ok(())
}

pub async fn get_apprise_tags(ctx: &Ctx) -> ApiResult<AppriseTagsResponseDto> {
    let config = get_config(ctx, false).await?;
    let apprise = &config.dto.notifications.apprise;
    if !apprise.enabled || apprise.config_id.is_empty() {
        return Ok(AppriseTagsResponseDto {
            enabled: false,
            tags: Vec::new(),
        });
    }
    match apprise::get_tags(&AppriseOptions::from(apprise)).await {
        Ok(tags) => Ok(AppriseTagsResponseDto {
            enabled: true,
            tags,
        }),
        Err(error) => {
            tracing::warn!(target: LOG_TARGET, "Unable to load Apprise tags: BadRequestException: {}", error_message(&error));
            Ok(AppriseTagsResponseDto {
                enabled: true,
                tags: Vec::new(),
            })
        }
    }
}

pub async fn create(ctx: &Ctx, dto: NotificationCreateDto) -> ApiResult<NotificationResponseDto> {
    let item = repo::create(
        &ctx.db.api,
        &NewNotification {
            user_id: dto.user_id,
            notification_type: dto
                .r#type
                .unwrap_or(NotificationType::Custom)
                .as_str()
                .to_owned(),
            level: dto
                .level
                .unwrap_or(NotificationLevel::Info)
                .as_str()
                .to_owned(),
            title: dto.title,
            description: dto.description.flatten(),
            data: dto
                .data
                .map(|data| Value::Object(data.into_iter().collect())),
            read_at: None,
        },
    )
    .await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![dto.user_id],
            changed: vec![paths::notifications()],
            deleted: Vec::new(),
        },
    );
    Ok(map_notification(item))
}

pub async fn send_test_email(
    ctx: &Ctx,
    user_id: Uuid,
    dto: AdminConfigSmtpDto,
) -> ApiResult<TestEmailResponseDto> {
    let user = user_repo::get(
        &ctx.db.api,
        user_id,
        UserFindOptions {
            with_deleted: false,
        },
    )
    .await?
    .ok_or_else(|| ApiError::internal(anyhow::anyhow!("User not found")))?;
    let smtp = smtp_options(&dto.transport);
    if let Err(error) = email::smtp::verify(&smtp).await {
        return Err(ApiError::bad_request(format!(
            "Failed to verify SMTP configuration: {error}"
        )));
    }
    let config = get_config(ctx, false).await?;
    let rendered = EmailTemplate::Test {
        base_url: get_external_domain(&config.dto.server),
        display_name: user.name.clone(),
    }
    .render("")?;
    let response = email::smtp::send(&SendEmailOptions {
        from: dto.from.clone(),
        to: user.email.clone(),
        subject: "Test email from Immich".to_owned(),
        html: rendered.html,
        text: rendered.text,
        image_attachments: Vec::new(),
        smtp,
    })
    .await
    .map_err(|error| ApiError::internal(anyhow::anyhow!(error)))?;
    Ok(TestEmailResponseDto {
        message_id: response.message_id,
    })
}

pub async fn send_test_apprise(dto: &AdminConfigAppriseDto) -> ApiResult<()> {
    match apprise::verify(&AppriseOptions::from(dto)).await {
        Ok(()) => Ok(()),
        Err(error) => Err(ApiError::bad_request(format!(
            "Apprise check failed: {}",
            error_message(&error)
        ))),
    }
}

pub async fn get_template(
    ctx: &Ctx,
    name: &str,
    custom_template: &str,
) -> ApiResult<TemplateResponseDto> {
    let config = get_config(ctx, false).await?;
    let base_url = get_external_domain(&config.dto.server);
    let templates = &config.dto.templates.email;
    let pick = |fallback: &str| {
        if custom_template.is_empty() {
            fallback.to_owned()
        } else {
            custom_template.to_owned()
        }
    };
    let html = match name {
        "welcome" => {
            EmailTemplate::Welcome {
                base_url,
                display_name: "John Doe".to_owned(),
                username: "john@doe.com".to_owned(),
                password: Some("thisIsAPassword123".to_owned()),
            }
            .render(&pick(&templates.welcome_template))?
            .html
        }
        "album-update" => {
            EmailTemplate::AlbumUpdate {
                base_url,
                album_id: "1".to_owned(),
                album_name: "Favorite Photos".to_owned(),
                recipient_name: "Jane Doe".to_owned(),
                cid: None,
            }
            .render(&pick(&templates.album_invite_template))?
            .html
        }
        "album-invite" => {
            EmailTemplate::AlbumInvite {
                base_url,
                album_id: "1".to_owned(),
                album_name: "John Doe's Favorites".to_owned(),
                sender_name: "John Doe".to_owned(),
                recipient_name: "Jane Doe".to_owned(),
                cid: None,
            }
            .render(&pick(&templates.album_invite_template))?
            .html
        }
        _ => String::new(),
    };
    Ok(TemplateResponseDto {
        name: name.to_owned(),
        html,
    })
}

pub async fn on_job_error(ctx: Ctx, item: JobItem, error: Arc<str>) {
    if !matches!(item, JobItem::DatabaseBackup(_)) {
        return;
    }
    let admin = match user_repo::get_admin(&ctx.db.jobs).await {
        Ok(Some(admin)) => admin,
        Ok(None) => return,
        Err(error) => {
            tracing::error!(target: LOG_TARGET, "Unable to load admin user: {error}");
            return;
        }
    };
    let name = item.name().as_str();
    let notification = NewNotification {
        user_id: admin.id,
        notification_type: NotificationType::JobFailed.as_str().to_owned(),
        level: NotificationLevel::Error.as_str().to_owned(),
        title: "Job Failed".to_owned(),
        description: Some(format!("Job {name} failed with error: {error}")),
        data: None,
        read_at: None,
    };
    if let Err(error) = create_and_notify(&ctx, notification).await {
        tracing::error!(target: LOG_TARGET, "Unable to create job failure notification: {error}");
    }
}
