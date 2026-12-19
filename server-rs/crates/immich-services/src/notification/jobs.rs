use immich_core::{ApiError, ApiResult};
use immich_db::repos::album::{self as album_repo, AlbumRow};
use immich_db::repos::notification::{self as repo, NewNotification};
use immich_db::repos::user::{self as user_repo, UserAdminRow, UserFindOptions};
use immich_openapi::{NotificationLevel, NotificationType};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{LOG_TARGET, create_and_notify, get_external_domain, smtp_options};
use crate::apprise::{self, AppriseOptions};
use crate::ctx::Ctx;
use crate::email::{self, EmailTemplate, SendEmailOptions};
use crate::jobs::{
    AppriseJob, AppriseType, EmailImageAttachment, EmailJob, JobItem, JobResult, JobStatus,
};
use crate::system_config::get_config;
use crate::user::preferences::get_preferences;

const ALBUM_THUMBNAIL_CID: &str = "album-thumbnail";

fn flag(preferences: &Value, pointer: &str) -> bool {
    preferences
        .pointer(pointer)
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

fn text<'a>(preferences: &'a Value, pointer: &str) -> &'a str {
    preferences
        .pointer(pointer)
        .and_then(Value::as_str)
        .unwrap_or_default()
}

fn urls(preferences: &Value) -> Vec<String> {
    preferences
        .pointer("/appriseNotifications/urls")
        .and_then(Value::as_array)
        .map(|urls| {
            urls.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn unexpected(item: &JobItem) -> ApiError {
    ApiError::internal(anyhow::anyhow!(
        "Unexpected job payload for {}",
        item.name().as_str()
    ))
}

async fn get_user(ctx: &Ctx, id: Uuid) -> ApiResult<Option<UserAdminRow>> {
    Ok(user_repo::get(
        &ctx.db.jobs,
        id,
        UserFindOptions {
            with_deleted: false,
        },
    )
    .await?)
}

async fn album_thumbnail_attachment(
    ctx: &Ctx,
    album: &AlbumRow,
) -> ApiResult<Option<EmailImageAttachment>> {
    let Some(asset_id) = album.album_thumbnail_asset_id else {
        return Ok(None);
    };
    let files = repo::get_album_thumbnail_files(&ctx.db.jobs, asset_id, "thumbnail").await?;
    let [path] = files.as_slice() else {
        return Ok(None);
    };
    Ok(Some(EmailImageAttachment {
        filename: format!(
            "album-thumbnail{}",
            immich_core::mime_types::get_filename_extension(path)
        ),
        path: path.clone(),
        cid: ALBUM_THUMBNAIL_CID.to_owned(),
    }))
}

fn describe_album(is_invite: bool, album_name: &str, sender_name: &str) -> (&'static str, String) {
    if is_invite {
        (
            "Shared Album Invitation",
            format!("{sender_name} shared an album ({album_name}) with you"),
        )
    } else {
        (
            "Shared Album Update",
            format!("New media has been added to the album ({album_name})"),
        )
    }
}

async fn send_album_local_notification(
    ctx: &Ctx,
    album: &AlbumRow,
    user_id: Uuid,
    is_invite: bool,
    sender_name: &str,
) -> ApiResult<()> {
    let (title, description) = describe_album(is_invite, &album.album_name, sender_name);
    create_and_notify(
        ctx,
        NewNotification {
            user_id,
            notification_type: if is_invite {
                NotificationType::AlbumInvite
            } else {
                NotificationType::AlbumUpdate
            }
            .as_str()
            .to_owned(),
            level: if is_invite {
                NotificationLevel::Success
            } else {
                NotificationLevel::Info
            }
            .as_str()
            .to_owned(),
            title: title.to_owned(),
            description: Some(description),
            data: Some(Value::String(json!({ "albumId": album.id }).to_string())),
            read_at: None,
        },
    )
    .await
}

async fn queue_album_apprise(
    ctx: &Ctx,
    album: &AlbumRow,
    recipient: &UserAdminRow,
    is_invite: bool,
    sender_name: &str,
) -> ApiResult<()> {
    let config = get_config(ctx, false).await?;
    let apprise = &config.dto.notifications.apprise;
    let preferences = get_preferences(&recipient.metadata.0);
    let use_server_config = flag(&preferences, "/appriseNotifications/useServerConfig")
        && !apprise.config_id.is_empty();
    let missing_target = if use_server_config {
        text(&preferences, "/appriseNotifications/tag").is_empty()
    } else {
        urls(&preferences).is_empty()
    };
    let wanted = if is_invite {
        flag(&preferences, "/appriseNotifications/albumInvite")
    } else {
        flag(&preferences, "/appriseNotifications/albumUpdate")
    };
    if !apprise.enabled
        || !flag(&preferences, "/appriseNotifications/enabled")
        || missing_target
        || !wanted
    {
        return Ok(());
    }
    let (title, description) = describe_album(is_invite, &album.album_name, sender_name);
    crate::jobs::queue(
        ctx,
        JobItem::SendApprise(AppriseJob {
            recipient_id: recipient.id,
            title: title.to_owned(),
            body: format!(
                "{description}\n{}/albums/{}",
                get_external_domain(&config.dto.server),
                album.id
            ),
            kind: None,
        }),
    )
    .await
}

pub async fn handle_user_signup(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::NotifyUserSignup(data) = &item else {
        return Err(unexpected(&item));
    };
    let Some(user) = get_user(&ctx, data.id).await? else {
        return Ok(JobStatus::Skipped);
    };
    let config = get_config(&ctx, true).await?;
    let rendered = EmailTemplate::Welcome {
        base_url: get_external_domain(&config.dto.server),
        display_name: user.name.clone(),
        username: user.email.clone(),
        password: data.password.clone(),
    }
    .render(&config.dto.templates.email.welcome_template)?;
    crate::jobs::queue(
        &ctx,
        JobItem::SendMail(EmailJob {
            to: user.email,
            subject: "Welcome to Immich".to_owned(),
            html: rendered.html,
            text: rendered.text,
            image_attachments: None,
        }),
    )
    .await?;
    Ok(JobStatus::Success)
}

pub async fn handle_album_invite(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::NotifyAlbumInvite(data) = &item else {
        return Err(unexpected(&item));
    };
    let Some(album) = album_repo::get_by_id(&ctx.db.jobs, data.id, None).await? else {
        return Ok(JobStatus::Skipped);
    };
    let Some(recipient) = get_user(&ctx, data.recipient_id).await? else {
        return Ok(JobStatus::Skipped);
    };
    send_album_local_notification(&ctx, &album, data.recipient_id, true, &data.sender_name).await?;
    queue_album_apprise(&ctx, &album, &recipient, true, &data.sender_name).await?;

    let preferences = get_preferences(&recipient.metadata.0);
    if !flag(&preferences, "/emailNotifications/enabled")
        || !flag(&preferences, "/emailNotifications/albumInvite")
    {
        return Ok(JobStatus::Skipped);
    }

    let attachment = album_thumbnail_attachment(&ctx, &album).await?;
    let config = get_config(&ctx, false).await?;
    let rendered = EmailTemplate::AlbumInvite {
        base_url: get_external_domain(&config.dto.server),
        album_id: album.id.to_string(),
        album_name: album.album_name.clone(),
        sender_name: data.sender_name.clone(),
        recipient_name: recipient.name.clone(),
        cid: attachment.as_ref().map(|attachment| attachment.cid.clone()),
    }
    .render(&config.dto.templates.email.album_invite_template)?;
    crate::jobs::queue(
        &ctx,
        JobItem::SendMail(EmailJob {
            to: recipient.email,
            subject: format!(
                "You have been added to a shared album - {}",
                album.album_name
            ),
            html: rendered.html,
            text: rendered.text,
            image_attachments: attachment.map(|attachment| vec![attachment]),
        }),
    )
    .await?;
    Ok(JobStatus::Success)
}

pub async fn handle_album_update(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::NotifyAlbumUpdate(data) = &item else {
        return Err(unexpected(&item));
    };
    let Some(album) = album_repo::get_by_id(&ctx.db.jobs, data.id, None).await? else {
        return Ok(JobStatus::Skipped);
    };
    let Some(recipient) = get_user(&ctx, data.recipient_id).await? else {
        return Ok(JobStatus::Skipped);
    };
    send_album_local_notification(&ctx, &album, data.recipient_id, false, "").await?;
    queue_album_apprise(&ctx, &album, &recipient, false, "").await?;

    let attachment = album_thumbnail_attachment(&ctx, &album).await?;
    let config = get_config(&ctx, false).await?;
    let Some(user) = get_user(&ctx, data.recipient_id).await? else {
        return Ok(JobStatus::Skipped);
    };
    let preferences = get_preferences(&user.metadata.0);
    if !flag(&preferences, "/emailNotifications/enabled")
        || !flag(&preferences, "/emailNotifications/albumUpdate")
    {
        return Ok(JobStatus::Skipped);
    }
    let rendered = EmailTemplate::AlbumUpdate {
        base_url: get_external_domain(&config.dto.server),
        album_id: album.id.to_string(),
        album_name: album.album_name.clone(),
        recipient_name: user.name.clone(),
        cid: attachment.as_ref().map(|attachment| attachment.cid.clone()),
    }
    .render(&config.dto.templates.email.album_update_template)?;
    crate::jobs::queue(
        &ctx,
        JobItem::SendMail(EmailJob {
            to: user.email,
            subject: format!(
                "New media has been added to an album - {}",
                album.album_name
            ),
            html: rendered.html,
            text: rendered.text,
            image_attachments: attachment.map(|attachment| vec![attachment]),
        }),
    )
    .await?;
    Ok(JobStatus::Success)
}

pub async fn handle_send_email(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::SendMail(data) = &item else {
        return Err(unexpected(&item));
    };
    let config = get_config(&ctx, false).await?;
    let smtp = &config.dto.notifications.smtp;
    if !smtp.enabled {
        return Ok(JobStatus::Skipped);
    }
    let response = email::smtp::send(&SendEmailOptions {
        from: smtp.from.clone(),
        to: data.to.clone(),
        subject: data.subject.clone(),
        html: data.html.clone(),
        text: data.text.clone(),
        image_attachments: data.image_attachments.clone().unwrap_or_default(),
        smtp: smtp_options(&smtp.transport),
    })
    .await
    .map_err(|error| ApiError::internal(anyhow::anyhow!(error)))?;
    tracing::info!(
        target: LOG_TARGET,
        "Sent mail with id: {} status: {}",
        response.message_id,
        response.response
    );
    Ok(JobStatus::Success)
}

fn apprise_type(kind: Option<AppriseType>) -> &'static str {
    match kind.unwrap_or(AppriseType::Info) {
        AppriseType::Info => "info",
        AppriseType::Success => "success",
        AppriseType::Warning => "warning",
        AppriseType::Failure => "failure",
    }
}

pub async fn handle_send_apprise(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::SendApprise(data) = &item else {
        return Err(unexpected(&item));
    };
    let config = get_config(&ctx, false).await?;
    let apprise = &config.dto.notifications.apprise;
    if !apprise.enabled || apprise.url.is_empty() {
        return Ok(JobStatus::Skipped);
    }
    let Some(recipient) = get_user(&ctx, data.recipient_id).await? else {
        return Ok(JobStatus::Skipped);
    };
    let preferences = get_preferences(&recipient.metadata.0);
    let use_server_config = flag(&preferences, "/appriseNotifications/useServerConfig")
        && !apprise.config_id.is_empty();
    let tag = text(&preferences, "/appriseNotifications/tag");
    let urls = urls(&preferences);
    let missing_target = if use_server_config {
        tag.is_empty()
    } else {
        urls.is_empty()
    };
    if !flag(&preferences, "/appriseNotifications/enabled") || missing_target {
        return Ok(JobStatus::Skipped);
    }
    let options = AppriseOptions::from(apprise);
    let kind = apprise_type(data.kind);
    if use_server_config {
        apprise::notify_tag(&options, &data.title, &data.body, tag, kind).await?;
    } else {
        apprise::notify(&options, &data.title, &data.body, &urls, kind).await?;
    }
    tracing::info!(target: LOG_TARGET, "Sent Apprise notification");
    Ok(JobStatus::Success)
}
