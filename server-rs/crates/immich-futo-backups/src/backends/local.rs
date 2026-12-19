use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::error::{FutoError, FutoResult};
use crate::js;

pub const LOCAL_METADATA_FILE_NAME: &str = "futo-backups.json";
const UNKNOWN_REPOSITORY_NAME: &str = "Unknown";

#[derive(Clone)]
pub struct LocalBackend {
    pub configuration: Value,
}

pub fn resolve(base: &Path, relative: &str) -> PathBuf {
    let joined = if Path::new(relative).is_absolute() {
        PathBuf::from(relative)
    } else {
        base.join(relative)
    };
    let mut output = PathBuf::from("/");
    for component in joined.components() {
        match component {
            std::path::Component::ParentDir => {
                output.pop();
            }
            std::path::Component::Normal(part) => output.push(part),
            _ => {}
        }
    }
    output
}

pub fn resolve_path(path: &str) -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"));
    resolve(&cwd, path)
}

pub struct LocalMetadata {
    path: PathBuf,
}

impl LocalMetadata {
    pub fn new(directory: &Path) -> Self {
        Self {
            path: directory.join(LOCAL_METADATA_FILE_NAME),
        }
    }

    pub async fn read_name(&self) -> Option<String> {
        self.read_content()
            .await
            .get("name")
            .and_then(Value::as_str)
            .map(str::to_owned)
    }

    pub async fn update(&self, changes: Map<String, Value>) -> FutoResult<()> {
        let mut content = self.read_content().await;
        for (key, value) in changes {
            content.insert(key, value);
        }
        self.write_content(&Value::Object(content)).await
    }

    async fn read_content(&self) -> Map<String, Value> {
        match tokio::fs::read_to_string(&self.path).await {
            Ok(text) => match serde_json::from_str::<Value>(&text) {
                Ok(Value::Object(map)) => map,
                _ => Map::new(),
            },
            Err(_) => Map::new(),
        }
    }

    async fn write_content(&self, content: &Value) -> FutoResult<()> {
        let temporary = PathBuf::from(format!("{}.{}.tmp", self.path.to_string_lossy(), js::uuid_v4()));
        let result = async {
            let mut options = tokio::fs::OpenOptions::new();
            options.write(true).create_new(true);
            let mut file = options.open(&temporary).await?;
            tokio::io::AsyncWriteExt::write_all(&mut file, js::stringify(content).as_bytes()).await?;
            tokio::io::AsyncWriteExt::flush(&mut file).await?;
            drop(file);
            tokio::fs::rename(&temporary, &self.path).await?;
            Ok::<(), std::io::Error>(())
        }
        .await;
        let _ = tokio::fs::remove_file(&temporary).await;
        result.map_err(FutoError::from)
    }
}

impl LocalBackend {
    pub fn new(configuration: Value) -> Self {
        Self { configuration }
    }

    fn root(&self) -> PathBuf {
        let path = self.configuration.get("path").map(js::to_string).unwrap_or_else(|| "undefined".to_owned());
        resolve_path(&path)
    }

    pub fn repository_path(&self, id: &str) -> FutoResult<PathBuf> {
        let root = self.root();
        let path = resolve(&root, id);
        if path.parent() != Some(root.as_path()) {
            return Err(FutoError::error(format!("Invalid repository id {id}")));
        }
        Ok(path)
    }

    fn metadata(&self, id: &str) -> FutoResult<LocalMetadata> {
        Ok(LocalMetadata::new(&self.repository_path(id)?))
    }

    async fn read_name(&self, id: &str) -> FutoResult<String> {
        Ok(self
            .metadata(id)?
            .read_name()
            .await
            .unwrap_or_else(|| UNKNOWN_REPOSITORY_NAME.to_owned()))
    }

    pub fn to_repository(id: &str, name: Value, worm: Value) -> Value {
        json!({
            "id": id,
            "name": name,
            "worm": worm,
            "siteCode": null,
            "storageClusterCode": null,
            "connectionId": "",
            "connectionType": "local",
            "metrics": { "sizeBytes": 0 },
            "schedule": null,
        })
    }

    pub async fn create_repository(&self, dto: &Value) -> FutoResult<Value> {
        let id = js::uuid_v4();
        tokio::fs::create_dir_all(self.repository_path(&id)?).await?;
        let name = dto.get("name").cloned().unwrap_or(Value::Null);
        let mut changes = Map::new();
        if dto.get("name").is_some() {
            changes.insert("name".to_owned(), name.clone());
        }
        self.metadata(&id)?.update(changes).await?;
        let worm = dto.get("worm").cloned().unwrap_or(Value::Bool(false));
        Ok(json!({ "repository": Self::to_repository(&id, name, worm) }))
    }

    pub async fn update_repository(&self, id: &str, dto: &Value) -> FutoResult<Value> {
        let name = dto.get("name").cloned();
        if let Some(name) = &name {
            let mut changes = Map::new();
            changes.insert("name".to_owned(), name.clone());
            self.metadata(id)?.update(changes).await?;
        }
        let name = match name {
            Some(name) if !name.is_null() => name,
            _ => Value::String(self.read_name(id).await?),
        };
        let worm = dto.get("worm").cloned().unwrap_or(Value::Bool(false));
        Ok(json!({ "repository": Self::to_repository(id, name, worm) }))
    }

    pub async fn get_repository(&self, id: &str) -> FutoResult<Value> {
        let path = self.repository_path(id)?;
        let metadata = tokio::fs::metadata(&path).await.map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                FutoError::Js {
                    name: "Error".to_owned(),
                    message: format!(
                        "ENOENT: no such file or directory, stat '{}'",
                        path.to_string_lossy()
                    ),
                }
            } else {
                FutoError::from(error)
            }
        })?;
        if !metadata.is_dir() {
            return Err(FutoError::error(format!("Repository {id} is not a directory")));
        }
        let name = self.read_name(id).await?;
        Ok(json!({ "repository": Self::to_repository(id, Value::String(name), Value::Bool(false)) }))
    }

    pub async fn get_repositories(&self) -> FutoResult<Value> {
        let mut files = Vec::new();
        if let Ok(mut entries) = tokio::fs::read_dir(self.root()).await {
            while let Ok(Some(entry)) = entries.next_entry().await {
                files.push(entry.file_name().to_string_lossy().into_owned());
            }
        }
        files.sort();
        let mut repositories = Vec::new();
        for file in files {
            let path = self.repository_path(&file)?;
            let metadata = tokio::fs::metadata(&path).await?;
            if metadata.is_dir() {
                let name = self.read_name(&file).await?;
                repositories.push(Self::to_repository(&file, Value::String(name), Value::Bool(false)));
            }
        }
        Ok(json!({ "repositories": repositories }))
    }

    pub async fn delete_repository(&self, id: &str) -> FutoResult<()> {
        let path = self.repository_path(id)?;
        match tokio::fs::remove_dir_all(&path).await {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error.into()),
        }
    }
}
