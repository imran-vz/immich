use std::sync::Arc;

use super::{LOG_TARGET, error_message, smtp_options};
use crate::apprise::{self, AppriseOptions};
use crate::ctx::Ctx;
use crate::email;
use crate::system_config::{AsyncConfigValidator, ConfigValidateArgs, js_equal};

const PRIORITY: i32 = -100;

fn section_changed(args: &ConfigValidateArgs<'_>, key: &str, pointer: &str) -> bool {
    match (args.old_config.get(key), args.new_value.pointer(pointer)) {
        (Some(old), Some(new)) => !js_equal(old, new),
        (None, None) => false,
        _ => true,
    }
}

async fn validate(args: &ConfigValidateArgs<'_>) -> Result<(), String> {
    let notifications = &args.new_config.notifications;
    if notifications.smtp.enabled
        && section_changed(args, "notifications.smtp", "/notifications/smtp")
        && let Err(error) = email::smtp::verify(&smtp_options(&notifications.smtp.transport)).await
    {
        tracing::error!(target: LOG_TARGET, "Failed to validate SMTP configuration: {error}");
        return Err(format!("Invalid SMTP configuration: {error}"));
    }

    let apprise = &notifications.apprise;
    if apprise.enabled
        && section_changed(args, "notifications.apprise", "/notifications/apprise")
        && let Err(error) = apprise::verify(&AppriseOptions::from(apprise)).await
    {
        let message = error_message(&error);
        tracing::error!(target: LOG_TARGET, "Failed to validate Apprise configuration: {message}");
        return Err(format!("Apprise check failed: {message}"));
    }
    Ok(())
}

pub fn config_validator() -> AsyncConfigValidator {
    Arc::new(|args| Box::pin(validate(args)))
}

pub fn register_config_validator(ctx: &Ctx) {
    ctx.config.add_async_validator(
        "NotificationService.onConfigValidate",
        PRIORITY,
        config_validator(),
    );
}
