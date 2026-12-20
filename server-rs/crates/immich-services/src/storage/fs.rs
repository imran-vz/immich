use std::fs::Metadata;
use std::io;
use std::path::Path;
use std::time::SystemTime;

use futures::future::BoxFuture;
use tokio::io::AsyncWriteExt;

use super::{StorageCore, StorageFolder, node_path};

const LOG_TARGET: &str = "StorageRepository";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiskUsage {
    pub available: u64,
    pub free: u64,
    pub total: u64,
}

fn to_timespec(time: SystemTime) -> rustix::fs::Timespec {
    let time = chrono::DateTime::<chrono::Utc>::from(time);
    rustix::fs::Timespec {
        tv_sec: time.timestamp(),
        tv_nsec: time.timestamp_subsec_nanos().into(),
    }
}

fn readonly_error() -> io::Error {
    io::Error::from(rustix::io::Errno::ROFS)
}

impl StorageCore {
    pub fn guard_write(&self) -> io::Result<()> {
        if self.is_readonly() {
            return Err(readonly_error());
        }
        Ok(())
    }

    pub async fn realpath(&self, path: &str) -> io::Result<String> {
        let resolved = tokio::fs::canonicalize(path).await?;
        Ok(resolved.to_string_lossy().into_owned())
    }

    pub async fn readdir(&self, folder: &str) -> io::Result<Vec<String>> {
        let mut entries = tokio::fs::read_dir(folder).await?;
        let mut names = Vec::new();
        while let Some(entry) = entries.next_entry().await? {
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
        names.sort();
        Ok(names)
    }

    pub async fn copy_file(&self, source: &str, target: &str) -> io::Result<()> {
        self.guard_write()?;
        tokio::fs::copy(source, target).await.map(|_| ())
    }

    pub async fn stat(&self, path: &str) -> io::Result<Metadata> {
        tokio::fs::metadata(path).await
    }

    pub async fn create_file(&self, path: &str, contents: &[u8]) -> io::Result<()> {
        self.guard_write()?;
        let mut file = tokio::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .await?;
        file.write_all(contents).await?;
        file.flush().await
    }

    pub async fn create_or_overwrite_file(&self, path: &str, contents: &[u8]) -> io::Result<()> {
        self.guard_write()?;
        tokio::fs::write(path, contents).await
    }

    pub async fn overwrite_file(&self, path: &str, contents: &[u8]) -> io::Result<()> {
        self.guard_write()?;
        let mut file = tokio::fs::OpenOptions::new().write(true).open(path).await?;
        file.write_all(contents).await?;
        file.flush().await
    }

    pub async fn rename(&self, source: &str, target: &str) -> io::Result<()> {
        self.guard_write()?;
        tokio::fs::rename(source, target).await
    }

    pub async fn utimes(&self, path: &str, atime: SystemTime, mtime: SystemTime) -> io::Result<()> {
        self.guard_write()?;
        let path = path.to_owned();
        tokio::task::spawn_blocking(move || {
            rustix::fs::utimensat(
                rustix::fs::CWD,
                &path,
                &rustix::fs::Timestamps {
                    last_access: to_timespec(atime),
                    last_modification: to_timespec(mtime),
                },
                rustix::fs::AtFlags::empty(),
            )
            .map_err(io::Error::from)
        })
        .await
        .map_err(io::Error::other)?
    }

    pub async fn read_file(&self, path: &str) -> io::Result<Vec<u8>> {
        tokio::fs::read(path).await
    }

    pub async fn check_file_exists(&self, path: &str) -> bool {
        tokio::fs::metadata(path).await.is_ok()
    }

    pub async fn unlink(&self, path: &str) -> io::Result<()> {
        self.guard_write()?;
        match tokio::fs::remove_file(path).await {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                tracing::warn!(target: LOG_TARGET, "File {path} does not exist.");
                Ok(())
            }
            Err(error) => Err(error),
        }
    }

    pub async fn unlink_dir(&self, folder: &str, recursive: bool, force: bool) -> io::Result<()> {
        self.guard_write()?;
        let result = if recursive {
            tokio::fs::remove_dir_all(folder).await
        } else {
            tokio::fs::remove_dir(folder).await
        };
        match result {
            Err(error) if force && error.kind() == io::ErrorKind::NotFound => Ok(()),
            other => other,
        }
    }

    pub fn remove_empty_dirs_in<'a>(
        &'a self,
        directory: &'a str,
        remove_self: bool,
    ) -> BoxFuture<'a, io::Result<()>> {
        Box::pin(async move {
            let stats = tokio::fs::symlink_metadata(directory).await?;
            if !stats.is_dir() {
                return Ok(());
            }
            let children = self.readdir(directory).await?;
            futures::future::try_join_all(children.iter().map(|child| async move {
                let child_path = node_path::join([directory, child.as_str()]);
                self.remove_empty_dirs_in(&child_path, true).await
            }))
            .await?;
            if !remove_self {
                return Ok(());
            }
            if self.readdir(directory).await?.is_empty() {
                let result = match self.guard_write() {
                    Ok(()) => tokio::fs::remove_dir(directory).await,
                    Err(error) => Err(error),
                };
                if let Err(error) = result
                    && error.raw_os_error() != Some(rustix::io::Errno::NOTEMPTY.raw_os_error())
                {
                    tracing::warn!(
                        target: LOG_TARGET,
                        "Attempted to remove directory, but failed: {error}"
                    );
                }
            }
            Ok(())
        })
    }

    pub async fn remove_empty_dirs(&self, folder: StorageFolder) -> io::Result<()> {
        let base = self.get_base_folder(folder);
        self.remove_empty_dirs_in(&base, false).await
    }

    pub fn mkdir_sync(&self, path: &str) -> io::Result<()> {
        self.guard_write()?;
        std::fs::create_dir_all(path)
    }

    pub fn ensure_folders(&self, path: &str) -> io::Result<()> {
        self.mkdir_sync(&node_path::dirname(path))
    }

    pub fn exists_sync(&self, path: &str) -> bool {
        Path::new(path).exists()
    }

    pub fn check_disk_usage(&self, folder: &str) -> io::Result<DiskUsage> {
        let stats = rustix::fs::statvfs(folder).map_err(io::Error::from)?;
        Ok(DiskUsage {
            available: stats.f_bavail * stats.f_frsize,
            free: stats.f_bfree * stats.f_frsize,
            total: stats.f_blocks * stats.f_frsize,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> String {
        let dir =
            std::env::temp_dir().join(format!("immich-storage-{name}-{}", uuid::Uuid::new_v4()));
        dir.to_string_lossy().into_owned()
    }

    #[tokio::test]
    async fn remove_empty_dirs_keeps_root_and_files() -> io::Result<()> {
        let root = scratch("empty");
        let core = StorageCore::new(&root);
        let thumbs = core.get_base_folder(StorageFolder::Thumbs);
        std::fs::create_dir_all(format!("{thumbs}/a/b/c"))?;
        std::fs::create_dir_all(format!("{thumbs}/d/e"))?;
        std::fs::write(format!("{thumbs}/d/e/file"), b"x")?;
        core.remove_empty_dirs(StorageFolder::Thumbs).await?;
        assert!(Path::new(&thumbs).exists());
        assert!(!Path::new(&format!("{thumbs}/a")).exists());
        assert!(Path::new(&format!("{thumbs}/d/e/file")).exists());
        std::fs::remove_dir_all(&root)
    }

    #[tokio::test]
    async fn utimes_works_on_files_without_write_permission() -> io::Result<()> {
        let root = scratch("utimes");
        let core = StorageCore::new(&root);
        core.mkdir_sync(&root)?;
        let file = format!("{root}/a.jpg");
        std::fs::write(&file, b"x")?;
        let mut permissions = std::fs::metadata(&file)?.permissions();
        permissions.set_readonly(true);
        std::fs::set_permissions(&file, permissions)?;
        for time in [
            SystemTime::UNIX_EPOCH + std::time::Duration::from_millis(1_500),
            SystemTime::UNIX_EPOCH - std::time::Duration::from_millis(1_500),
        ] {
            core.utimes(&file, time, time).await?;
            assert_eq!(std::fs::metadata(&file)?.modified()?, time);
        }
        std::fs::remove_dir_all(&root)
    }

    #[tokio::test]
    async fn readonly_rejects_writes() -> io::Result<()> {
        let root = scratch("ro");
        let core = StorageCore::new(&root).with_readonly(true);
        assert!(core.mkdir_sync(&root).is_err());
        assert!(core.unlink(&format!("{root}/x")).await.is_err());
        assert!(!Path::new(&root).exists());
        Ok(())
    }

    #[tokio::test]
    async fn create_file_is_exclusive() -> io::Result<()> {
        let root = scratch("wx");
        let core = StorageCore::new(&root);
        core.mkdir_sync(&root)?;
        let file = format!("{root}/.immich");
        core.create_file(&file, b"1").await?;
        let error = core
            .create_file(&file, b"2")
            .await
            .err()
            .ok_or_else(|| io::Error::other("expected error"))?;
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        core.overwrite_file(&file, b"3").await?;
        assert!(
            core.overwrite_file(&format!("{root}/missing"), b"3")
                .await
                .is_err()
        );
        core.unlink(&file).await?;
        core.unlink(&file).await?;
        std::fs::remove_dir_all(&root)
    }
}
