use std::cmp::Ordering;

use futures::future::BoxFuture;
use immich_core::error::{ApiError, ApiResult};
use immich_db::repos::library::LibraryScanAsset;
use uuid::Uuid;

use super::walk::WalkBatch;

pub const ASSET_STATUS_DELETED: &str = "deleted";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LibraryChange {
    Import,
    Offline,
    Online,
    Refresh,
}

impl LibraryChange {
    pub const ALL: [LibraryChange; 4] = [
        LibraryChange::Import,
        LibraryChange::Offline,
        LibraryChange::Online,
        LibraryChange::Refresh,
    ];
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiffBatch {
    Import(Vec<String>),
    Offline(Vec<Uuid>),
    Online(Vec<Uuid>),
    Refresh(Vec<Uuid>),
}

impl DiffBatch {
    pub fn change(&self) -> LibraryChange {
        match self {
            DiffBatch::Import(_) => LibraryChange::Import,
            DiffBatch::Offline(_) => LibraryChange::Offline,
            DiffBatch::Online(_) => LibraryChange::Online,
            DiffBatch::Refresh(_) => LibraryChange::Refresh,
        }
    }

    pub fn len(&self) -> usize {
        match self {
            DiffBatch::Import(items) => items.len(),
            DiffBatch::Offline(items) | DiffBatch::Online(items) | DiffBatch::Refresh(items) => {
                items.len()
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WalkedFiles {
    pub files: Vec<String>,
    pub modified: Vec<i64>,
}

impl From<WalkBatch> for WalkedFiles {
    fn from(batch: WalkBatch) -> Self {
        Self {
            files: batch.files,
            modified: batch.modified,
        }
    }
}

pub trait FileSource: Send {
    fn next_files(&mut self) -> BoxFuture<'_, ApiResult<Option<WalkedFiles>>>;
}

pub trait AssetSource: Send {
    fn next_assets(&mut self) -> BoxFuture<'_, ApiResult<Vec<LibraryScanAsset>>>;
}

pub trait DiffSink: Send {
    fn handle(&mut self, batch: DiffBatch) -> BoxFuture<'_, ApiResult<()>>;
}

fn change_on_disk(asset: &LibraryScanAsset, modified: i64) -> Option<LibraryChange> {
    if asset.is_offline {
        return (asset.status != ASSET_STATUS_DELETED).then_some(LibraryChange::Online);
    }
    (asset.file_modified_at.timestamp_millis() != modified).then_some(LibraryChange::Refresh)
}

fn change_when_missing(asset: &LibraryScanAsset) -> Option<LibraryChange> {
    (!asset.is_offline).then_some(LibraryChange::Offline)
}

fn require_ascending<'a>(
    keys: impl Iterator<Item = &'a str>,
    previous: Option<String>,
    name: &str,
) -> ApiResult<Option<String>> {
    let mut previous = previous;
    for key in keys {
        if let Some(last) = previous.as_deref()
            && last.as_bytes().cmp(key.as_bytes()) != Ordering::Less
        {
            return Err(ApiError::internal(anyhow::anyhow!(
                "{name} is not in ascending order: {} after {}",
                serde_json::Value::String(key.to_owned()),
                serde_json::Value::String(last.to_owned())
            )));
        }
        previous = Some(key.to_owned());
    }
    Ok(previous)
}

#[derive(Default)]
struct Pending {
    import: Vec<String>,
    offline: Vec<Uuid>,
    online: Vec<Uuid>,
    refresh: Vec<Uuid>,
}

impl Pending {
    fn push(
        &mut self,
        change: LibraryChange,
        file: &str,
        asset: Option<&LibraryScanAsset>,
        limit: usize,
    ) -> Option<DiffBatch> {
        match (change, asset) {
            (LibraryChange::Import, _) => {
                self.import.push(file.to_owned());
                (self.import.len() == limit)
                    .then(|| DiffBatch::Import(std::mem::take(&mut self.import)))
            }
            (LibraryChange::Offline, Some(asset)) => {
                self.offline.push(asset.id);
                (self.offline.len() == limit)
                    .then(|| DiffBatch::Offline(std::mem::take(&mut self.offline)))
            }
            (LibraryChange::Online, Some(asset)) => {
                self.online.push(asset.id);
                (self.online.len() == limit)
                    .then(|| DiffBatch::Online(std::mem::take(&mut self.online)))
            }
            (LibraryChange::Refresh, Some(asset)) => {
                self.refresh.push(asset.id);
                (self.refresh.len() == limit)
                    .then(|| DiffBatch::Refresh(std::mem::take(&mut self.refresh)))
            }
            _ => None,
        }
    }

    fn drain(&mut self) -> Vec<DiffBatch> {
        LibraryChange::ALL
            .iter()
            .filter_map(|change| {
                let batch = match change {
                    LibraryChange::Import => DiffBatch::Import(std::mem::take(&mut self.import)),
                    LibraryChange::Offline => DiffBatch::Offline(std::mem::take(&mut self.offline)),
                    LibraryChange::Online => DiffBatch::Online(std::mem::take(&mut self.online)),
                    LibraryChange::Refresh => DiffBatch::Refresh(std::mem::take(&mut self.refresh)),
                };
                (!batch.is_empty()).then_some(batch)
            })
            .collect()
    }
}

struct Cursor<'a, F: FileSource, A: AssetSource> {
    disk: &'a mut F,
    database: &'a mut A,
    last_file: Option<String>,
    last_asset: Option<String>,
}

impl<F: FileSource, A: AssetSource> Cursor<'_, F, A> {
    async fn next_files(&mut self) -> ApiResult<WalkedFiles> {
        let value = self.disk.next_files().await?.unwrap_or_default();
        self.last_file = require_ascending(
            value.files.iter().map(String::as_str),
            self.last_file.take(),
            "File walk",
        )?;
        Ok(value)
    }

    async fn next_assets(&mut self) -> ApiResult<Vec<LibraryScanAsset>> {
        let value = self.database.next_assets().await?;
        self.last_asset = require_ascending(
            value.iter().map(|asset| asset.original_path.as_str()),
            self.last_asset.take(),
            "Library asset stream",
        )?;
        Ok(value)
    }
}

pub async fn diff_library<F, A, S>(
    disk: &mut F,
    database: &mut A,
    sink: &mut S,
    batch_size: usize,
) -> ApiResult<()>
where
    F: FileSource,
    A: AssetSource,
    S: DiffSink,
{
    let mut cursor = Cursor {
        disk,
        database,
        last_file: None,
        last_asset: None,
    };
    let mut pending = Pending::default();

    let WalkedFiles {
        mut files,
        mut modified,
    } = cursor.next_files().await?;
    let mut assets = cursor.next_assets().await?;
    let mut file_index = 0;
    let mut asset_index = 0;

    while file_index < files.len() || asset_index < assets.len() {
        let order = if asset_index == assets.len() {
            Ordering::Less
        } else if file_index == files.len() {
            Ordering::Greater
        } else {
            files[file_index]
                .as_bytes()
                .cmp(assets[asset_index].original_path.as_bytes())
        };

        let asset = assets.get(asset_index);
        let change = match (order, asset) {
            (Ordering::Less, _) => Some(LibraryChange::Import),
            (Ordering::Equal, Some(asset)) => change_on_disk(asset, modified[file_index]),
            (Ordering::Greater, Some(asset)) => change_when_missing(asset),
            _ => None,
        };
        if let Some(change) = change {
            let file = files
                .get(file_index)
                .map(String::as_str)
                .unwrap_or_default();
            let asset = if order == Ordering::Less { None } else { asset };
            if let Some(batch) = pending.push(change, file, asset, batch_size) {
                sink.handle(batch).await?;
            }
        }

        if order != Ordering::Less {
            asset_index += 1;
            if asset_index == assets.len() {
                assets = cursor.next_assets().await?;
                asset_index = 0;
            }
        }

        if order == Ordering::Greater {
            continue;
        }
        file_index += 1;
        if file_index < files.len() {
            continue;
        }

        WalkedFiles { files, modified } = cursor.next_files().await?;
        file_index = 0;
    }

    for batch in pending.drain() {
        sink.handle(batch).await?;
    }
    Ok(())
}
