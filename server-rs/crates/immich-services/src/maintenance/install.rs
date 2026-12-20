use immich_core::error::{ApiError, ApiResult};
use immich_openapi::{
    MaintenanceDetectInstallResponseDto, MaintenanceDetectInstallStorageFolderDto,
};
use tokio::io::AsyncWriteExt;

use crate::ctx::Ctx;
use crate::database_backup::{BackupError, read_dir_sorted};
use crate::storage::{StorageCore, StorageFolder, node_path};

const MARKER: &str = ".immich";

async fn probe(storage: &StorageCore, path: &str) -> (bool, bool) {
    if tokio::fs::read(path).await.is_err() {
        return (false, false);
    }
    let written = async {
        storage.guard_write()?;
        let mut file = tokio::fs::OpenOptions::new().write(true).open(path).await?;
        file.write_all(chrono::Utc::now().timestamp_millis().to_string().as_bytes())
            .await?;
        file.flush().await
    }
    .await;
    (true, written.is_ok())
}

async fn detect_folder(
    storage: &StorageCore,
    folder: StorageFolder,
) -> ApiResult<MaintenanceDetectInstallStorageFolderDto> {
    let path = storage.get_base_folder(folder);
    let files = read_dir_sorted(&path)
        .await
        .map_err(|error| ApiError::from(BackupError::from_io(&error, "scandir", &path)))?;
    let (readable, writable) = probe(storage, &node_path::join([path.as_str(), MARKER])).await;
    Ok(MaintenanceDetectInstallStorageFolderDto {
        folder,
        readable,
        writable,
        files: files.iter().filter(|name| name.as_str() != MARKER).count() as i64,
    })
}

pub async fn detect_prior_install(ctx: &Ctx) -> ApiResult<MaintenanceDetectInstallResponseDto> {
    let storage = StorageCore::from_ctx(ctx);
    let storage = &storage;
    let storage = futures::future::try_join_all(
        StorageFolder::ALL
            .iter()
            .map(|folder| detect_folder(storage, *folder)),
    )
    .await?;
    Ok(MaintenanceDetectInstallResponseDto { storage })
}
