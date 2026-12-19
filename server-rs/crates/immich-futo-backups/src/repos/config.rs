use std::path::Path;

use serde_json::{Value, json};
use sqlx::Row;

use crate::Orchestrator;
use crate::enums::{ConfigurationKey, ConnectionsSource};
use crate::error::{FutoError, FutoResult};
use crate::js;

pub fn to_restic_password(key: &[u8]) -> String {
    hex::encode(key)
}

pub struct ResticOptions {
    pub connections: i64,
    pub pack_size_mib: Option<f64>,
}

#[derive(Debug, Clone, Default)]
pub struct Placement {
    pub site_code: Option<String>,
    pub storage_cluster_code: Option<String>,
}

pub fn parse_support_mode(value: Option<Value>) -> Value {
    let mut settings = json!({ "remainingRuns": 0, "streamToFuto": false, "includePaths": false });
    if let Some(value) = value.filter(js::truthy) {
        js::spread(&mut settings, &value);
    }
    settings
}

pub struct StateSummary {
    pub backends: i64,
    pub repositories: i64,
    pub active_schedules: i64,
}

impl Orchestrator {
    pub async fn config_repo_bootstrap(&self) -> FutoResult<()> {
        let state_path =
            crate::backends::local::resolve_path(&self.config().state_path.to_string_lossy());
        let state_path = state_path.to_string_lossy().into_owned();
        if !self.config_has(ConfigurationKey::EncryptionKey).await? {
            self.assert_state_is_empty(&state_path).await?;
            tracing::warn!(
                target: "Yucca/ConfigRepository",
                "Generating a new master encryption key for the state in {state_path}. Backups written with a previous key cannot be decrypted with this one."
            );
            self.config_set(
                ConfigurationKey::EncryptionKey,
                &json!({ "key": js::random_hex_32() }),
            )
            .await?;
        }
        self.record_state_path(&state_path).await?;
        self.get_installation_id().await?;
        if !self.config_has(ConfigurationKey::SessionSecret).await? {
            self.config_set(
                ConfigurationKey::SessionSecret,
                &json!({ "secret": js::random_hex_32() }),
            )
            .await?;
        }
        Ok(())
    }

    pub async fn get_state_summary(&self) -> FutoResult<StateSummary> {
        let backends: i64 = sqlx::query_scalar("SELECT count(*) FROM futo_backups_backends")
            .fetch_one(&self.db)
            .await?;
        let repositories: i64 =
            sqlx::query_scalar("SELECT count(*) FROM futo_backups_repositories")
                .fetch_one(&self.db)
                .await?;
        let active_schedules: i64 =
            sqlx::query_scalar("SELECT count(*) FROM futo_backups_schedule WHERE paused = false")
                .fetch_one(&self.db)
                .await?;
        Ok(StateSummary {
            backends,
            repositories,
            active_schedules,
        })
    }

    async fn assert_state_is_empty(&self, state_path: &str) -> FutoResult<()> {
        let summary = self.get_state_summary().await?;
        if summary.backends == 0 && summary.repositories == 0 {
            return Ok(());
        }
        Err(FutoError::error(format!(
            "The state in {state_path} has {} backend(s) and {} repository(ies) but no master encryption key. Refusing to generate one, as that would make those backups undecryptable. Restore the original state database.",
            summary.backends, summary.repositories
        )))
    }

    async fn record_state_path(&self, state_path: &str) -> FutoResult<()> {
        let recorded = self
            .config_get_optional(ConfigurationKey::StatePath)
            .await?;
        let previous = recorded
            .as_ref()
            .and_then(|value| js::get_str(value, "path"))
            .map(str::to_owned);
        if previous.as_deref() == Some(state_path) {
            return Ok(());
        }
        if let Some(previous) = previous.filter(|previous| !previous.is_empty()) {
            tracing::warn!(
                target: "Yucca/ConfigRepository",
                "The state database was created in {previous} but is being opened from {state_path}. If the original directory is still populated, two installations are now diverging."
            );
        }
        self.config_set(ConfigurationKey::StatePath, &json!({ "path": state_path }))
            .await
    }

    pub async fn config_set(&self, key: ConfigurationKey, value: &Value) -> FutoResult<()> {
        sqlx::query(
            r#"INSERT INTO futo_backups_config ("key", "value") VALUES ($1::futo_backups_configuration_key_enum, $2)
               ON CONFLICT ("key") DO UPDATE SET "value" = $2"#,
        )
        .bind(key.as_str())
        .bind(value)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn config_get(&self, key: ConfigurationKey) -> FutoResult<Value> {
        self.config_get_optional(key)
            .await?
            .ok_or_else(|| FutoError::Js {
                name: "NoResultError".to_owned(),
                message: "no result".to_owned(),
            })
    }

    pub async fn config_get_optional(&self, key: ConfigurationKey) -> FutoResult<Option<Value>> {
        let row = sqlx::query(r#"SELECT "value" FROM futo_backups_config WHERE "key" = $1::futo_backups_configuration_key_enum"#)
            .bind(key.as_str())
            .fetch_optional(&self.db)
            .await?;
        Ok(row
            .map(|row| row.try_get::<Value, _>("value"))
            .transpose()?)
    }

    pub async fn config_has(&self, key: ConfigurationKey) -> FutoResult<bool> {
        Ok(self.config_get_optional(key).await?.is_some())
    }

    pub async fn config_delete(&self, key: ConfigurationKey) -> FutoResult<()> {
        sqlx::query(r#"DELETE FROM futo_backups_config WHERE "key" = $1::futo_backups_configuration_key_enum"#)
            .bind(key.as_str())
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn get_installation_id(&self) -> FutoResult<String> {
        sqlx::query(
            r#"INSERT INTO futo_backups_config ("key", "value") VALUES ($1::futo_backups_configuration_key_enum, $2)
               ON CONFLICT ("key") DO NOTHING"#,
        )
        .bind(ConfigurationKey::InstallationId.as_str())
        .bind(json!({ "id": js::uuid_v4() }))
        .execute(&self.db)
        .await?;
        let value = self.config_get(ConfigurationKey::InstallationId).await?;
        Ok(js::get_str(&value, "id").unwrap_or_default().to_owned())
    }

    pub async fn get_master_encryption_key(&self) -> FutoResult<String> {
        let value = self.config_get(ConfigurationKey::EncryptionKey).await?;
        Ok(value.get("key").map(js::to_string).unwrap_or_default())
    }

    pub async fn derive_encryption_key(
        &self,
        info: &str,
        recovery_key: Option<&str>,
    ) -> FutoResult<Vec<u8>> {
        let encryption_key = match recovery_key {
            Some(key) => key.to_owned(),
            None => self.get_master_encryption_key().await?,
        };
        let master = decode_hex_lenient(&encryption_key);
        let salt = [0u8; 32];
        let hkdf = hkdf::Hkdf::<sha2::Sha256>::new(Some(&salt), &master);
        let mut output = vec![0u8; 32];
        hkdf.expand(info.as_bytes(), &mut output)
            .map_err(|error| FutoError::error(error.to_string()))?;
        Ok(output)
    }

    pub async fn import_encryption_key(&self, key: &str) -> FutoResult<()> {
        self.config_set(ConfigurationKey::EncryptionKey, &json!({ "key": key }))
            .await
    }

    pub async fn get_session_secret(&self) -> FutoResult<Vec<u8>> {
        let value = self.config_get(ConfigurationKey::SessionSecret).await?;
        Ok(decode_hex_lenient(
            js::get_str(&value, "secret").unwrap_or_default(),
        ))
    }

    pub async fn get_support_mode(&self) -> FutoResult<Value> {
        Ok(parse_support_mode(
            self.config_get_optional(ConfigurationKey::SupportMode)
                .await?,
        ))
    }

    pub async fn consume_support_mode_run(&self) -> FutoResult<Option<Value>> {
        let mut tx = self.db.begin().await?;
        let row = sqlx::query(
            r#"SELECT "value" FROM futo_backups_config WHERE "key" = $1::futo_backups_configuration_key_enum FOR UPDATE"#,
        )
        .bind(ConfigurationKey::SupportMode.as_str())
        .fetch_optional(&mut *tx)
        .await?;
        let settings = parse_support_mode(
            row.map(|row| row.try_get::<Value, _>("value"))
                .transpose()?,
        );
        let remaining = js::get_f64(&settings, "remainingRuns").unwrap_or(0.0);
        if remaining <= 0.0 {
            tx.commit().await?;
            return Ok(None);
        }
        let mut updated = settings.clone();
        js::spread(
            &mut updated,
            &json!({ "remainingRuns": js::num(remaining - 1.0) }),
        );
        sqlx::query(r#"UPDATE futo_backups_config SET "value" = $2 WHERE "key" = $1::futo_backups_configuration_key_enum"#)
            .bind(ConfigurationKey::SupportMode.as_str())
            .bind(&updated)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(Some(settings))
    }

    pub async fn get_connections_override(&self) -> FutoResult<Option<i64>> {
        let value = self
            .config_get_optional(ConfigurationKey::ResticOptionRestConnections)
            .await?;
        Ok(value
            .as_ref()
            .and_then(|value| value.get("connections"))
            .filter(|value| js::truthy(value))
            .and_then(Value::as_f64)
            .map(|connections| {
                #[allow(clippy::cast_possible_truncation)]
                let connections = connections as i64;
                connections
            }))
    }

    pub async fn set_connections_override(&self, connections: Option<Value>) -> FutoResult<()> {
        match connections {
            None => {
                self.config_delete(ConfigurationKey::ResticOptionRestConnections)
                    .await
            }
            Some(connections) => {
                self.config_set(
                    ConfigurationKey::ResticOptionRestConnections,
                    &json!({ "connections": connections }),
                )
                .await
            }
        }
    }

    pub async fn get_automatic_connections(
        &self,
        placement: &Placement,
    ) -> FutoResult<(i64, ConnectionsSource)> {
        let cores = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
        let well_known = self
            .well_known
            .get_connections(
                cores,
                placement.site_code.as_deref(),
                placement.storage_cluster_code.as_deref(),
            )
            .await?;
        Ok(match well_known.filter(|connections| *connections != 0) {
            Some(connections) => (connections, ConnectionsSource::WellKnown),
            None => (i64::try_from(cores).unwrap_or(1), ConnectionsSource::Cores),
        })
    }

    pub async fn get_restic_options(&self, placement: &Placement) -> FutoResult<ResticOptions> {
        let connections = match self.get_connections_override().await? {
            Some(connections) => connections,
            None => self.get_automatic_connections(placement).await?.0,
        };
        let pack_size_mib = self
            .well_known
            .get_pack_size_mib(
                placement.site_code.as_deref(),
                placement.storage_cluster_code.as_deref(),
            )
            .await?;
        Ok(ResticOptions {
            connections,
            pack_size_mib,
        })
    }
}

pub fn decode_hex_lenient(text: &str) -> Vec<u8> {
    let mut output = Vec::with_capacity(text.len() / 2);
    let bytes = text.as_bytes();
    let mut index = 0;
    while index + 1 < bytes.len() {
        match u8::from_str_radix(&text[index..index + 2], 16) {
            Ok(byte) => output.push(byte),
            Err(_) => break,
        }
        index += 2;
    }
    output
}

pub fn state_path_join(state_path: &Path, relative: &str) -> std::path::PathBuf {
    crate::backends::local::resolve(
        &crate::backends::local::resolve_path(&state_path.to_string_lossy()),
        relative,
    )
}
