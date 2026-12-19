pub mod health;
pub mod install;
pub mod jwt;
pub mod worker;

use immich_core::enums::SystemMetadataKey;
use immich_core::error::{ApiError, ApiResult};
use immich_core::events::{AppRestartEvent, Event};
use immich_db::Db;
use immich_openapi::{
    MaintenanceAction, MaintenanceDetectInstallResponseDto, MaintenanceStatusResponseDto,
    SetMaintenanceModeDto,
};
use serde_json::{Map, Value, json};

pub use health::{HEALTH_CHECK_ENV, is_health_check_worker};
pub use worker::MaintenanceWorker;

use crate::ctx::Ctx;
use crate::system_metadata::set_value;
use crate::websocket::{AppRestartEvent as ClientAppRestartEvent, ClientEvent};

const UNDEFINED_TABLE: &str = "42P01";
const SECRET_BYTES: usize = 64;

pub async fn is_maintenance_mode(db: &Db) -> Result<bool, sqlx::Error> {
    match crate::auth::system_metadata(&db.api, SystemMetadataKey::MaintenanceMode.as_str()).await {
        Ok(value) => Ok(value
            .and_then(|value| value.get("isMaintenanceMode").and_then(Value::as_bool))
            .unwrap_or(false)),
        Err(sqlx::Error::Database(error)) if error.code().as_deref() == Some(UNDEFINED_TABLE) => {
            Ok(false)
        }
        Err(error) => Err(error),
    }
}

pub fn generate_maintenance_secret() -> String {
    hex::encode(immich_core::crypto::random_bytes(SECRET_BYTES))
}

pub fn sign_maintenance_jwt(secret: &str, username: &str) -> String {
    let mut data = Map::new();
    data.insert("username".to_owned(), json!(username));
    jwt::sign(secret, &data, chrono::Utc::now().timestamp())
}

pub fn maintenance_cookie(token: &str, is_secure: bool) -> String {
    crate::auth_flows::cookies::set_cookie(
        immich_core::enums::ImmichCookie::MaintenanceToken,
        token,
        is_secure,
        chrono::Utc::now(),
    )
}

pub fn get_maintenance_status() -> MaintenanceStatusResponseDto {
    MaintenanceStatusResponseDto {
        active: false,
        action: MaintenanceAction::End,
        error: None,
        futo_backups_job_id: None,
        progress: None,
        task: None,
    }
}

pub async fn detect_prior_install(ctx: &Ctx) -> ApiResult<MaintenanceDetectInstallResponseDto> {
    install::detect_prior_install(ctx).await
}

pub async fn start_maintenance(
    ctx: &Ctx,
    action: &SetMaintenanceModeDto,
    username: &str,
) -> ApiResult<String> {
    ctx.socket_gate.close();
    let result = request_maintenance_restart(ctx, action, username).await;
    if result.is_err() {
        ctx.socket_gate.reopen();
    }
    result
}

async fn request_maintenance_restart(
    ctx: &Ctx,
    action: &SetMaintenanceModeDto,
    username: &str,
) -> ApiResult<String> {
    let secret = generate_maintenance_secret();
    let action = serde_json::to_value(action).map_err(ApiError::internal)?;
    set_value(
        ctx,
        SystemMetadataKey::MaintenanceMode,
        &json!({ "isMaintenanceMode": true, "secret": secret, "action": action }),
    )
    .await?;

    ctx.ws
        .client_broadcast(ClientEvent::AppRestartV1(ClientAppRestartEvent {
            is_maintenance_mode: true,
        }));
    ctx.events
        .emit(Event::AppRestart(AppRestartEvent {
            is_maintenance_mode: true,
        }))
        .await
        .map_err(ApiError::internal)?;

    Ok(sign_maintenance_jwt(&secret, username))
}

pub async fn start_restore_flow(ctx: &Ctx) -> ApiResult<String> {
    start_maintenance(
        ctx,
        &SetMaintenanceModeDto {
            action: MaintenanceAction::SelectDatabaseRestore,
            restore_backup_filename: None,
            rollback_repository_id: None,
            rollback_snapshot_id: None,
        },
        "admin",
    )
    .await
}
