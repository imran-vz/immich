pub mod names;
pub mod postgres;
pub mod process;
pub mod sort;
pub mod transform;
pub mod upload;

use std::fmt;

use immich_core::error::{ApiError, ApiResult};
use immich_db::repos::user as user_repo;
use immich_openapi::{DatabaseBackupDto, DatabaseBackupListResponseDto};

use self::names::{
    find_database_backup_version, is_failed_database_backup_name, is_pg_cluster_dump_version,
    is_valid_database_backup_name, is_valid_database_routine_backup_name,
};
use self::postgres::{PgBin, build_postgres_launch_arguments};
use self::process::{Input, compression_command, dump_to_file, run_psql};
use self::transform::OwnerTransform;
use crate::ctx::Ctx;
use crate::file_response::{CacheControl, ImmichFileResponse};
use crate::jobs::JobItem;
use crate::jobs::registry::{JobResult, JobStatus};
use crate::resource::{self, ResourceEvent, paths};
use crate::storage::{StorageCore, StorageFolder, node_path};
use crate::system_config::get_config;
use crate::version::SERVER_VERSION;

const LOG_TARGET: &str = "DatabaseBackupService";
pub const INVALID_BACKUP_NAME: &str = "Invalid backup name!";

const SQL_DROP_CONNECTIONS: &str = "\n  -- drop all other database connections\n  SELECT pg_terminate_backend(pid)\n  FROM pg_stat_activity\n  WHERE datname = current_database()\n    AND pid <> pg_backend_pid();\n";
const SQL_CONNECT_POSTGRES: &str = "\n        \\c postgres\n      ";

fn sql_reset_schema(username: &str) -> String {
    format!(
        "\n  -- re-create the default schema\n  DROP SCHEMA public CASCADE;\n  CREATE SCHEMA public;\n\n  -- restore access to schema\n  GRANT ALL ON SCHEMA public TO \"{username}\";\n  GRANT ALL ON SCHEMA public TO public;\n"
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackupError {
    Message(String),
    UnsupportedPostgres(String),
}

impl BackupError {
    pub fn from_display(error: impl fmt::Display) -> Self {
        BackupError::Message(error.to_string())
    }

    pub fn from_io(error: &std::io::Error, syscall: &str, path: &str) -> Self {
        Self::from_io_detail(error, &format!("{syscall} '{path}'"))
    }

    pub fn from_io_detail(error: &std::io::Error, detail: &str) -> Self {
        let (code, description) = match error.kind() {
            std::io::ErrorKind::NotFound => ("ENOENT", "no such file or directory"),
            std::io::ErrorKind::PermissionDenied => ("EACCES", "permission denied"),
            std::io::ErrorKind::AlreadyExists => ("EEXIST", "file already exists"),
            std::io::ErrorKind::IsADirectory => ("EISDIR", "illegal operation on a directory"),
            std::io::ErrorKind::NotADirectory => ("ENOTDIR", "not a directory"),
            _ => return BackupError::Message(format!("{error}, {detail}")),
        };
        BackupError::Message(format!("{code}: {description}, {detail}"))
    }

    pub fn message(&self) -> String {
        match self {
            BackupError::Message(message) => message.clone(),
            BackupError::UnsupportedPostgres(version) => {
                format!("Unsupported PostgreSQL version: {version}")
            }
        }
    }
}

impl fmt::Display for BackupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Error: {}", self.message())
    }
}

impl From<BackupError> for ApiError {
    fn from(error: BackupError) -> Self {
        ApiError::internal(anyhow::anyhow!(error.message()))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestoreTask {
    Backup,
    Restore,
    Migrations,
    Rollback,
}

impl RestoreTask {
    pub const fn as_str(self) -> &'static str {
        match self {
            RestoreTask::Backup => "backup",
            RestoreTask::Restore => "restore",
            RestoreTask::Migrations => "migrations",
            RestoreTask::Rollback => "rollback",
        }
    }
}

pub fn backups_folder(ctx: &Ctx) -> String {
    StorageCore::from_ctx(ctx).get_base_folder(StorageFolder::Backups)
}

pub async fn read_dir_sorted(folder: &str) -> std::io::Result<Vec<String>> {
    let mut entries = tokio::fs::read_dir(folder).await?;
    let mut names = Vec::new();
    while let Some(entry) = entries.next_entry().await? {
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    Ok(names)
}

fn io_error(error: &std::io::Error, syscall: &str, path: &str) -> ApiError {
    ApiError::from(BackupError::from_io(error, syscall, path))
}

fn local_backup_timestamp() -> String {
    chrono::Local::now().format("%Y%m%dT%H%M%S").to_string()
}

pub fn backup_filename(prefix: &str, timestamp: &str, database_version: &str) -> String {
    let pg = database_version.split(' ').next().unwrap_or_default();
    format!("{prefix}immich-db-backup-{timestamp}-v{SERVER_VERSION}-pg{pg}.sql.gz")
}

fn canonical_zone(name: &str) -> String {
    match name {
        "Etc/UTC" | "Etc/UCT" | "Etc/Universal" | "Etc/Zulu" | "Etc/GMT" | "Etc/GMT0"
        | "Etc/GMT+0" | "Etc/GMT-0" | "Etc/Greenwich" | "GMT" | "GMT0" | "GMT+0" | "GMT-0"
        | "Greenwich" | "UCT" | "Universal" | "Zulu" | "UTC" => "UTC".to_owned(),
        other => other.to_owned(),
    }
}

fn parse_zone(name: &str) -> Option<String> {
    chrono_tz::Tz::from_str_insensitive(name)
        .ok()
        .map(|zone| canonical_zone(zone.name()))
}

pub fn local_zone_name() -> String {
    if let Ok(value) = std::env::var("TZ") {
        let value = value.trim_start_matches(':');
        if let Some(zone) = parse_zone(value) {
            return zone;
        }
        if !value.is_empty() {
            return "UTC".to_owned();
        }
    }
    if let Ok(target) = std::fs::read_link("/etc/localtime") {
        let target = target.to_string_lossy();
        if let Some(index) = target.find("zoneinfo/")
            && let Some(zone) = parse_zone(&target[index + "zoneinfo/".len()..])
        {
            return zone;
        }
    }
    "UTC".to_owned()
}

pub async fn handle_backup_database(ctx: Ctx, _item: JobItem) -> JobResult {
    match create_database_backup(&ctx, "").await {
        Ok(_) => {}
        Err(BackupError::UnsupportedPostgres(_)) => return Ok(JobStatus::Failed),
        Err(error) => return Err(error.into()),
    }
    cleanup_database_backups(&ctx).await?;
    Ok(JobStatus::Success)
}

pub async fn create_database_backup(
    ctx: &Ctx,
    filename_prefix: &str,
) -> Result<String, BackupError> {
    tracing::debug!(target: LOG_TARGET, "Database Backup Started");
    StorageCore::from_ctx(ctx)
        .guard_write()
        .map_err(BackupError::from_display)?;
    let launch = build_postgres_launch_arguments(ctx, PgBin::PgDump, false).await?;
    tracing::info!(target: LOG_TARGET, "Database Backup Starting. Database Version: {}", launch.major);

    let filename = backup_filename(filename_prefix, &local_backup_timestamp(), &launch.version);
    let backup_file_path = node_path::join([backups_folder(ctx).as_str(), filename.as_str()]);
    let temporary_file_path = format!("{backup_file_path}.tmp");
    let compression = compression_command();

    let result = async {
        dump_to_file(&launch, &compression, &temporary_file_path).await?;
        tokio::fs::rename(&temporary_file_path, &backup_file_path)
            .await
            .map_err(|error| {
                BackupError::from_io_detail(
                    &error,
                    &format!("rename '{temporary_file_path}' -> '{backup_file_path}'"),
                )
            })
    }
    .await;

    if let Err(error) = result {
        tracing::error!(target: LOG_TARGET, "Database Backup Failure: {error}");
        if let Err(unlink) = crate::integrity::unlink(ctx, &temporary_file_path).await {
            tracing::error!(
                target: LOG_TARGET,
                "Failed to delete failed backup file: {}",
                BackupError::from_io(&unlink, "unlink", &temporary_file_path)
            );
        }
        return Err(error);
    }

    tracing::info!(target: LOG_TARGET, "Database Backup Success");
    Ok(backup_file_path)
}

pub async fn cleanup_database_backups(ctx: &Ctx) -> ApiResult<()> {
    tracing::debug!(target: LOG_TARGET, "Database Backup Cleanup Started");
    let config = get_config(ctx, false).await?;
    let keep = usize::try_from(config.dto.backup.database.keep_last_amount.max(0)).unwrap_or(0);

    let folder = backups_folder(ctx);
    let files = read_dir_sorted(&folder)
        .await
        .map_err(|error| io_error(&error, "scandir", &folder))?;
    let mut backups: Vec<&String> = files
        .iter()
        .filter(|name| is_valid_database_routine_backup_name(name))
        .collect();
    backups.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    backups.reverse();

    let mut to_delete: Vec<&String> = backups.into_iter().skip(keep).collect();
    to_delete.extend(
        files
            .iter()
            .filter(|name| is_failed_database_backup_name(name)),
    );

    for file in &to_delete {
        let path = node_path::join([folder.as_str(), file.as_str()]);
        crate::integrity::unlink(ctx, &path)
            .await
            .map_err(|error| io_error(&error, "unlink", &path))?;
    }

    tracing::debug!(target: LOG_TARGET, "Database Backup Cleanup Finished, deleted {} backups", to_delete.len());
    Ok(())
}

async fn notify_admins(ctx: &Ctx) -> ApiResult<()> {
    let user_ids = user_repo::get_admin_ids(&ctx.db.api).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids,
            changed: vec![paths::database_backups()],
            deleted: Vec::new(),
        },
    );
    Ok(())
}

pub fn download_backup(ctx: &Ctx, filename: &str) -> ApiResult<ImmichFileResponse> {
    if !is_valid_database_backup_name(filename) {
        return Err(ApiError::bad_request(INVALID_BACKUP_NAME));
    }
    Ok(ImmichFileResponse {
        path: node_path::join([backups_folder(ctx).as_str(), filename]),
        content_type: if filename.ends_with(".gz") {
            "application/gzip".to_owned()
        } else {
            "application/sql".to_owned()
        },
        cache_control: CacheControl::PrivateWithoutCache,
        file_name: Some(filename.to_owned()),
    })
}

pub async fn download(
    ctx: &Ctx,
    request: crate::file_response::FileRequest<'_>,
    filename: &str,
) -> ApiResult<axum::response::Response> {
    let file = match download_backup(ctx, filename) {
        Ok(file) => file,
        Err(error) => {
            tracing::debug!(target: LOG_TARGET, "HttpException({}): {}", error.status_code().as_u16(), error);
            return Err(ApiError::status(http::StatusCode::NOT_FOUND));
        }
    };
    crate::file_response::send_file(request, file).await
}

pub async fn list_backups(ctx: &Ctx) -> ApiResult<DatabaseBackupListResponseDto> {
    let folder = backups_folder(ctx);
    let files = read_dir_sorted(&folder)
        .await
        .map_err(|error| io_error(&error, "scandir", &folder))?;
    let timezone = local_zone_name();
    let mut valid: Vec<String> = files
        .into_iter()
        .filter(|name| is_valid_database_backup_name(name))
        .collect();
    sort::sort_backups_for_listing(&mut valid);

    let mut backups = Vec::with_capacity(valid.len());
    for filename in valid {
        let path = node_path::join([folder.as_str(), filename.as_str()]);
        let metadata = tokio::fs::metadata(&path)
            .await
            .map_err(|error| io_error(&error, "stat", &path))?;
        backups.push(DatabaseBackupDto {
            filename,
            filesize: i64::try_from(metadata.len()).unwrap_or(i64::MAX),
            timezone: timezone.clone(),
        });
    }
    Ok(DatabaseBackupListResponseDto { backups })
}

pub async fn delete_backup(ctx: &Ctx, files: &[String]) -> ApiResult<()> {
    if files
        .iter()
        .any(|name| !is_valid_database_backup_name(name))
    {
        return Err(ApiError::bad_request(INVALID_BACKUP_NAME));
    }
    let folder = backups_folder(ctx);
    let deletions = files.iter().map(|filename| {
        let path = node_path::join([folder.as_str(), filename.as_str()]);
        async move {
            crate::integrity::unlink(ctx, &path)
                .await
                .map_err(|error| io_error(&error, "unlink", &path))
        }
    });
    futures::future::try_join_all(deletions).await?;
    notify_admins(ctx).await
}

pub async fn upload_backup<S, O, E>(ctx: &Ctx, content_type: Option<&str>, body: S) -> ApiResult<()>
where
    S: futures::Stream<Item = Result<O, E>> + Send + 'static,
    O: Into<bytes::Bytes> + 'static,
    E: Into<Box<dyn std::error::Error + Send + Sync>> + 'static,
{
    upload::receive_backup(ctx, content_type, body).await?;
    notify_admins(ctx).await
}

async fn health_checks(ctx: &Ctx) -> Result<(), BackupError> {
    immich_db::boot::run_boot_checks(&ctx.db, &ctx.env)
        .await
        .map_err(BackupError::from_display)?;
    let has_admin = user_repo::has_admin(&ctx.db.api)
        .await
        .map_err(BackupError::from_display)?;
    if !has_admin {
        return Err(BackupError::Message(
            "Server health check failed, no admin exists.".to_owned(),
        ));
    }
    crate::maintenance::health::check_api_health().await
}

pub async fn restore_database_backup<F>(
    ctx: &Ctx,
    filename: &str,
    progress: F,
) -> Result<(), BackupError>
where
    F: Fn(RestoreTask, f64) + Send + Sync,
{
    tracing::debug!(target: LOG_TARGET, "Database Restore Started");
    let complete = std::sync::atomic::AtomicBool::new(false);
    let result = restore_inner(ctx, filename, &progress, &complete).await;
    complete.store(true, std::sync::atomic::Ordering::SeqCst);
    match result {
        Ok(()) => {
            tracing::info!(target: LOG_TARGET, "Database Restore Success");
            Ok(())
        }
        Err(error) => {
            tracing::error!(target: LOG_TARGET, "Database Restore Failure: {error}");
            Err(error)
        }
    }
}

async fn restore_inner<F>(
    ctx: &Ctx,
    filename: &str,
    progress: &F,
    complete: &std::sync::atomic::AtomicBool,
) -> Result<(), BackupError>
where
    F: Fn(RestoreTask, f64) + Send + Sync,
{
    if !is_valid_database_backup_name(filename) {
        return Err(BackupError::Message(
            "Invalid backup file format!".to_owned(),
        ));
    }
    let backup_file_path = node_path::join([backups_folder(ctx).as_str(), filename]);
    tokio::fs::metadata(&backup_file_path)
        .await
        .map_err(|error| BackupError::from_io(&error, "stat", &backup_file_path))?;

    let is_pg_cluster_dump = find_database_backup_version(filename)
        .is_some_and(|version| is_pg_cluster_dump_version(&version));
    let launch = build_postgres_launch_arguments(ctx, PgBin::Psql, !is_pg_cluster_dump).await?;

    progress(RestoreTask::Backup, 0.05);
    let restore_point = create_database_backup(ctx, "restore-point-").await?;
    tracing::info!(target: LOG_TARGET, "Database Restore Starting. Database Version: {}", launch.major);

    let preamble = if is_pg_cluster_dump {
        SQL_CONNECT_POSTGRES.to_owned()
    } else {
        sql_reset_schema(&launch.username)
    };
    let inputs = vec![
        Input::Text(SQL_DROP_CONNECTIONS.to_owned()),
        Input::Text(preamble),
        Input::File {
            gunzip: backup_file_path.ends_with(".gz"),
            path: backup_file_path,
        },
    ];
    let report = |task: RestoreTask, label: &'static str| {
        move |value: f64| {
            if complete.load(std::sync::atomic::Ordering::SeqCst) {
                return;
            }
            tracing::info!(target: LOG_TARGET, "{label} progress ~ {:.2}%", value * 100.0);
            progress(task, value);
        }
    };
    let restore_report = report(RestoreTask::Restore, "Restore");
    let restored = run_psql(
        &launch,
        inputs,
        Some(OwnerTransform::new(&launch.username)),
        &restore_report,
    )
    .await?;

    progress(RestoreTask::Migrations, 0.9);
    let verify = verify_or_rollback(
        ctx,
        &launch,
        restore_point,
        report(RestoreTask::Rollback, "Rollback"),
        progress,
    );
    tokio::pin!(verify);
    tokio::select! {
        outcome = &mut verify => return outcome,
        () = tokio::time::sleep(process::PROGRESS_INTERVAL) => {
            if let Some(value) = restored.take_progress() {
                restore_report(value);
            }
        }
    }
    verify.await
}

async fn verify_or_rollback<F, R>(
    ctx: &Ctx,
    launch: &postgres::PgLaunch,
    restore_point: String,
    rollback_report: R,
    progress: &F,
) -> Result<(), BackupError>
where
    F: Fn(RestoreTask, f64) + Send + Sync,
    R: Fn(f64) + Send + Sync,
{
    if let Err(error) = health_checks(ctx).await {
        progress(RestoreTask::Rollback, 0.0);
        let inputs = vec![
            Input::Text(SQL_DROP_CONNECTIONS.to_owned()),
            Input::Text(sql_reset_schema(&launch.username)),
            Input::File {
                path: restore_point,
                gunzip: true,
            },
        ];
        run_psql(launch, inputs, None, rollback_report).await?;
        return Err(error);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backup_filenames() {
        assert_eq!(
            backup_filename("", "20260114T184016", "19.0 (Debian 19.0-1.pgdg12+1)"),
            format!("immich-db-backup-20260114T184016-v{SERVER_VERSION}-pg19.0.sql.gz")
        );
        assert!(is_valid_database_routine_backup_name(&backup_filename(
            "",
            "20260114T184016",
            "14.17"
        )));
        assert!(!is_valid_database_routine_backup_name(&backup_filename(
            "restore-point-",
            "20260114T184016",
            "14.17"
        )));
    }

    #[test]
    fn io_errors_match_node() {
        let error = std::io::Error::from(std::io::ErrorKind::NotFound);
        assert_eq!(
            BackupError::from_io(&error, "stat", "/data/backups/a.sql").to_string(),
            "Error: ENOENT: no such file or directory, stat '/data/backups/a.sql'"
        );
    }

    #[test]
    fn zones_are_canonical() {
        assert_eq!(canonical_zone("Etc/UTC"), "UTC");
        assert_eq!(
            parse_zone("europe/berlin").as_deref(),
            Some("Europe/Berlin")
        );
    }
}
