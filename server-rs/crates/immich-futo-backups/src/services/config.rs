use serde_json::{Value, json};

use crate::Orchestrator;
use crate::enums::{ConfigurationKey, ConnectionsSource};
use crate::error::FutoResult;
use crate::js;
use crate::module_config::Throttle;
use crate::repos::config::Placement;

pub const MIN_CONNECTIONS: i64 = 1;
pub const MAX_CONNECTIONS: i64 = 128;

fn unplaced() -> Placement {
    Placement {
        site_code: None,
        storage_cluster_code: None,
    }
}

fn parse_throttle(value: Option<&Value>) -> Option<Throttle> {
    value.and_then(|value| serde_json::from_value(value.clone()).ok())
}

impl Orchestrator {
    pub async fn has_restore_awaiting_continue(&self) -> FutoResult<bool> {
        self.config_has(ConfigurationKey::RestoreAwaitingContinue).await
    }

    pub async fn get_restore_awaiting_continue(&self) -> FutoResult<Option<Value>> {
        self.config_get_optional(ConfigurationKey::RestoreAwaitingContinue).await
    }

    pub async fn config_set_restore_awaiting_continue(&self, database_restored: bool) -> FutoResult<()> {
        self.config_set(
            ConfigurationKey::RestoreAwaitingContinue,
            &json!({ "isAwaiting": true, "databaseRestored": database_restored }),
        )
        .await
    }

    pub async fn clear_restore_awaiting_continue(&self) -> FutoResult<()> {
        self.config_delete(ConfigurationKey::RestoreAwaitingContinue).await
    }

    pub async fn has_encryption_key(&self) -> FutoResult<bool> {
        self.config_has(ConfigurationKey::EncryptionKey).await
    }

    pub async fn has_onboarded_key(&self) -> FutoResult<bool> {
        self.config_has(ConfigurationKey::OnboardedKey).await
    }

    pub async fn confirm_key_onboarded(&self) -> FutoResult<()> {
        self.config_set(ConfigurationKey::OnboardedKey, &json!({ "isOnboarded": true }))
            .await
    }

    pub async fn has_telemetry(&self) -> FutoResult<bool> {
        self.config_has(ConfigurationKey::Telemetry).await
    }

    pub async fn enable_telemetry(&self) -> FutoResult<()> {
        self.config_set(
            ConfigurationKey::Telemetry,
            &json!({ "level": crate::enums::TelemetryLevel::Full.as_str() }),
        )
        .await
    }

    pub async fn has_skipped_extra_config(&self) -> FutoResult<bool> {
        self.config_has(ConfigurationKey::SkippedOnboardingExtraConfig).await
    }

    pub async fn skip_extra_config(&self) -> FutoResult<()> {
        self.config_set(ConfigurationKey::SkippedOnboardingExtraConfig, &json!({ "isSkipped": true }))
            .await
    }

    pub async fn has_ignored_immich_database_dump_warning(&self) -> FutoResult<bool> {
        self.config_has(ConfigurationKey::IgnoredImmichDatabaseDumpWarning).await
    }

    pub async fn ignore_immich_database_dump_warning(&self) -> FutoResult<()> {
        self.config_set(ConfigurationKey::IgnoredImmichDatabaseDumpWarning, &json!({ "isIgnored": true }))
            .await
    }

    pub async fn get_throttle(&self) -> FutoResult<Option<Value>> {
        self.config_get_optional(ConfigurationKey::Throttle).await
    }

    fn apply_throttle(&self, stored: Option<Value>) {
        self.update_config(|config| {
            config.throttle = parse_throttle(stored.as_ref());
            config.throttle_value = stored;
        });
    }

    pub async fn config_service_bootstrap(&self) -> FutoResult<()> {
        if let Some(stored) = self.get_throttle().await?.filter(|value| !value.is_null()) {
            self.apply_throttle(Some(stored));
        }
        Ok(())
    }

    pub async fn config_on_event(&self, event: &Value) -> FutoResult<()> {
        if js::get_str(event, "type") == Some("ConfigUpdate") {
            self.config_reload().await?;
        }
        Ok(())
    }

    pub async fn config_reload(&self) -> FutoResult<()> {
        let stored = self.get_throttle().await?.filter(|value| !value.is_null());
        if stored != self.config().throttle_value {
            self.apply_throttle(stored);
        }
        Ok(())
    }

    pub async fn get_config(&self) -> FutoResult<Value> {
        let bandwidth = self.config().throttle_value.unwrap_or_else(|| json!({ "bytesPerSec": 0 }));
        Ok(json!({ "bandwidth": bandwidth, "connections": self.get_connections().await? }))
    }

    pub async fn update_config_dto(&self, dto: &Value) -> FutoResult<Value> {
        if let Some(bandwidth) = dto.get("bandwidth").filter(|value| js::truthy(value)) {
            self.config_set(ConfigurationKey::Throttle, bandwidth).await?;
            self.apply_throttle(Some(bandwidth.clone()));
        }
        if let Some(connections) = dto.get("connections") {
            self.set_connections_override((!connections.is_null()).then(|| connections.clone()))
                .await?;
        }
        self.publish(json!({ "type": "ConfigUpdate" }));
        self.get_config().await
    }

    async fn get_connections(&self) -> FutoResult<Value> {
        let override_value = self
            .config_get_optional(ConfigurationKey::ResticOptionRestConnections)
            .await?
            .and_then(|value| value.get("connections").cloned())
            .filter(js::truthy);
        let mut placements = Vec::new();
        for placement in self.get_placements().await? {
            let (automatic, source) = match self.get_automatic_connections(&placement).await {
                Ok(result) => result,
                Err(_) => self.get_automatic_connections(&unplaced()).await?,
            };
            let source = if override_value.is_some() {
                ConnectionsSource::Override
            } else {
                source
            };
            placements.push(json!({
                "siteCode": placement.site_code,
                "storageClusterCode": placement.storage_cluster_code,
                "automatic": automatic,
                "effective": override_value.clone().unwrap_or_else(|| json!(automatic)),
                "source": source.as_str(),
            }));
        }
        Ok(json!({
            "override": override_value,
            "placements": placements,
            "min": MIN_CONNECTIONS,
            "max": MAX_CONNECTIONS,
        }))
    }

    async fn get_placements(&self) -> FutoResult<Vec<Placement>> {
        let repositories = self.repository_repo_get_all().await?;
        let mut keys: Vec<String> = Vec::new();
        let mut placements: Vec<Placement> = Vec::new();
        for repository in &repositories {
            let site_code = js::get_str(repository, "siteCode").map(str::to_owned);
            let storage_cluster_code = js::get_str(repository, "storageClusterCode").map(str::to_owned);
            let key = format!(
                "{}/{}",
                site_code.as_deref().unwrap_or("null"),
                storage_cluster_code.as_deref().unwrap_or("null")
            );
            let placement = Placement {
                site_code,
                storage_cluster_code,
            };
            match keys.iter().position(|existing| *existing == key).and_then(|index| placements.get_mut(index)) {
                Some(existing) => *existing = placement,
                None => {
                    keys.push(key);
                    placements.push(placement);
                }
            }
        }
        if placements.is_empty() {
            placements.push(unplaced());
        }
        Ok(placements)
    }
}
