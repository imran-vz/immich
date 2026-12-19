use chrono::{SubsecRound, Utc};
use immich_core::error::{ApiError, ApiResult};
use immich_db::repos::library::{self as repo, LibraryCreate, LibraryRow, LibraryUpdate};
use immich_db::repos::user as user_repo;
use immich_openapi::{
    CreateLibraryDto, LibraryResponseDto, LibraryStatsResponseDto, UpdateLibraryDto,
    ValidateLibraryDto, ValidateLibraryImportPathResponseDto, ValidateLibraryResponseDto,
    js::JsDate,
};
use uuid::Uuid;

use super::LOG_TARGET;
use super::events::{LibraryEvent, emit_event};
use crate::ctx::Ctx;
use crate::jobs::{self, EntityJob, JobItem};
use crate::resource::{self, ResourceEvent, paths};
use crate::storage::StorageCore;
use crate::storage::node_path;

pub const DEFAULT_LIBRARY_NAME: &str = "New External Library";

pub fn default_exclusion_patterns() -> Vec<String> {
    [
        "**/@eaDir/**",
        "**/._*",
        "**/#recycle/**",
        "**/#snapshot/**",
        "**/.stversions/**",
        "**/.stfolder/**",
    ]
    .map(String::from)
    .to_vec()
}

pub fn map_library(row: LibraryRow) -> LibraryResponseDto {
    LibraryResponseDto {
        id: row.id,
        owner_id: row.owner_id,
        name: row.name,
        created_at: JsDate::from(row.created_at),
        updated_at: JsDate::from(row.updated_at),
        refreshed_at: row.refreshed_at.map(JsDate::from),
        asset_count: 0,
        import_paths: row.import_paths,
        exclusion_patterns: row.exclusion_patterns,
    }
}

pub async fn find_or_fail(ctx: &Ctx, id: Uuid) -> ApiResult<LibraryRow> {
    repo::get(&ctx.db.api, id, false)
        .await?
        .ok_or_else(|| ApiError::bad_request("Library not found"))
}

async fn send_to_admins(ctx: &Ctx, changed: Vec<String>, deleted: Vec<String>) -> ApiResult<()> {
    let user_ids = user_repo::get_admin_ids(&ctx.db.api).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids,
            changed,
            deleted,
        },
    );
    Ok(())
}

pub async fn get_statistics(ctx: &Ctx, id: Uuid) -> ApiResult<LibraryStatsResponseDto> {
    let statistics = repo::get_statistics(&ctx.db.api, id)
        .await?
        .ok_or_else(|| ApiError::bad_request(format!("Library {id} not found")))?;
    Ok(LibraryStatsResponseDto {
        photos: statistics.photos,
        videos: statistics.videos,
        usage: statistics.usage,
        total: statistics.total,
    })
}

pub async fn get(ctx: &Ctx, id: Uuid) -> ApiResult<LibraryResponseDto> {
    Ok(map_library(find_or_fail(ctx, id).await?))
}

pub async fn get_all(ctx: &Ctx) -> ApiResult<Vec<LibraryResponseDto>> {
    let libraries = repo::get_all(&ctx.db.api, false).await?;
    Ok(libraries.into_iter().map(map_library).collect())
}

pub async fn create(ctx: &Ctx, dto: CreateLibraryDto) -> ApiResult<LibraryResponseDto> {
    let library = repo::create(
        &ctx.db.api,
        &LibraryCreate {
            owner_id: dto.owner_id,
            name: dto.name.unwrap_or_else(|| DEFAULT_LIBRARY_NAME.to_owned()),
            import_paths: dto.import_paths.unwrap_or_default(),
            exclusion_patterns: dto
                .exclusion_patterns
                .unwrap_or_else(default_exclusion_patterns),
        },
    )
    .await?;

    send_to_admins(ctx, vec![paths::libraries()], Vec::new()).await?;
    emit_event(LibraryEvent::Create(library.id));
    Ok(map_library(library))
}

fn errno_message(path: &str, error: &std::io::Error) -> String {
    use rustix::io::Errno;
    let (code, description) = match Errno::from_io_error(error) {
        Some(Errno::PERM) => ("EPERM", "operation not permitted"),
        Some(Errno::IO) => ("EIO", "i/o error"),
        Some(Errno::ACCESS) => ("EACCES", "permission denied"),
        Some(Errno::NOTDIR) => ("ENOTDIR", "not a directory"),
        Some(Errno::LOOP) => ("ELOOP", "too many symbolic links encountered"),
        Some(Errno::NAMETOOLONG) => ("ENAMETOOLONG", "name too long"),
        _ => return format!("Error: {error}"),
    };
    format!("Error: {code}: {description}, stat '{path}'")
}

fn has_read_access(path: &str) -> bool {
    rustix::fs::access(path, rustix::fs::Access::READ_OK).is_ok()
}

pub async fn validate_import_path(
    ctx: &Ctx,
    import_path: &str,
) -> ValidateLibraryImportPathResponseDto {
    let invalid = |message: String| ValidateLibraryImportPathResponseDto {
        import_path: import_path.to_owned(),
        is_valid: false,
        message: Some(message),
    };

    if StorageCore::from_ctx(ctx).is_immich_path(import_path) {
        return invalid("Cannot use media upload folder for external libraries".to_owned());
    }

    if !import_path.starts_with('/') {
        return invalid(format!(
            "Import path must be absolute, try {}",
            node_path::resolve(&[import_path])
        ));
    }

    match tokio::fs::metadata(import_path).await {
        Ok(metadata) if !metadata.is_dir() => {
            return invalid("Not a directory".to_owned());
        }
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return invalid("Path does not exist (ENOENT)".to_owned());
        }
        Err(error) => return invalid(errno_message(import_path, &error)),
    }

    let path = import_path.to_owned();
    let readable = tokio::task::spawn_blocking(move || has_read_access(&path))
        .await
        .unwrap_or(false);
    if !readable {
        return invalid("Lacking read permission for folder".to_owned());
    }

    ValidateLibraryImportPathResponseDto {
        import_path: import_path.to_owned(),
        is_valid: true,
        message: None,
    }
}

pub async fn validate(
    ctx: &Ctx,
    _id: Uuid,
    dto: ValidateLibraryDto,
) -> ApiResult<ValidateLibraryResponseDto> {
    let mut import_paths = Vec::new();
    for import_path in dto.import_paths.unwrap_or_default() {
        import_paths.push(validate_import_path(ctx, &import_path).await);
    }
    Ok(ValidateLibraryResponseDto {
        import_paths: Some(import_paths),
    })
}

pub async fn update(ctx: &Ctx, id: Uuid, dto: UpdateLibraryDto) -> ApiResult<LibraryResponseDto> {
    find_or_fail(ctx, id).await?;

    if let Some(import_paths) = &dto.import_paths {
        for import_path in import_paths {
            let validation = validate_import_path(ctx, import_path).await;
            if !validation.is_valid {
                return Err(ApiError::bad_request(format!(
                    "Invalid import path: {}",
                    validation.message.unwrap_or_default()
                )));
            }
        }
    }

    let changes = LibraryUpdate {
        name: dto.name,
        import_paths: dto.import_paths,
        exclusion_patterns: dto.exclusion_patterns,
        refreshed_at: None,
    };
    if changes.is_empty() {
        return Err(ApiError::internal(anyhow::anyhow!(
            "update requires at least one column"
        )));
    }
    let library = repo::update(&ctx.db.api, id, &changes).await?;
    send_to_admins(ctx, vec![paths::library(id)], Vec::new()).await?;
    emit_event(LibraryEvent::Update(id));
    Ok(map_library(library))
}

pub async fn delete(ctx: &Ctx, id: Uuid) -> ApiResult<()> {
    find_or_fail(ctx, id).await?;

    repo::soft_delete(&ctx.db.api, id, Utc::now().trunc_subsecs(3)).await?;
    send_to_admins(ctx, Vec::new(), vec![paths::library(id)]).await?;
    jobs::queue(ctx, JobItem::LibraryDelete(EntityJob::new(id))).await?;
    emit_event(LibraryEvent::Delete(id));
    Ok(())
}

pub async fn queue_scan(ctx: &Ctx, id: Uuid) -> ApiResult<()> {
    find_or_fail(ctx, id).await?;
    tracing::info!(target: LOG_TARGET, "Starting to scan library {id}");
    jobs::queue(ctx, JobItem::LibrarySyncFilesQueueAll(EntityJob::new(id))).await
}
