use std::collections::HashMap;

use serde_json::{Map, Value, json};

use super::{Arg, execute, query_json, query_json_one};
use crate::Orchestrator;
use crate::error::{FutoError, FutoResult};
use crate::js;

fn no_result() -> FutoError {
    FutoError::Js {
        name: "NoResultError".to_owned(),
        message: "no result".to_owned(),
    }
}

pub struct NewRepository {
    pub remote_id: String,
    pub name: Option<String>,
    pub backend_id: String,
    pub retention_policy: Option<Value>,
    pub site_code: Option<String>,
    pub storage_cluster_code: Option<String>,
    pub password: Option<String>,
    pub restore_only: Option<bool>,
    pub exclude_paths: Option<Vec<String>>,
    pub exclude_patterns: Option<Vec<String>>,
}

const METRIC_KEYS: [&str; 4] = [
    "sizeBytes",
    "lastBackup",
    "lastBackupStatus",
    "lastBackupDuration",
];
const METRIC_KEYS_LAST_BACKUP_LAST: [&str; 4] = [
    "sizeBytes",
    "lastBackupStatus",
    "lastBackupDuration",
    "lastBackup",
];

fn metrics_value(row: &Value) -> Value {
    metrics_value_ordered(row, METRIC_KEYS)
}

fn metrics_value_ordered(row: &Value, keys: [&str; 4]) -> Value {
    let mut metrics = Map::new();
    if let Some(object) = row.as_object() {
        for key in keys {
            if let Some(value) = object.get(key)
                && !(key == "lastBackup" && value.is_null())
            {
                metrics.insert(key.to_owned(), value.clone());
            }
        }
    }
    Value::Object(metrics)
}

impl Orchestrator {
    pub async fn repository_repo_update(
        &self,
        id: &str,
        patch: &Map<String, Value>,
    ) -> FutoResult<()> {
        if patch.is_empty() {
            return Ok(());
        }
        let mut sets = Vec::new();
        let mut args = Vec::new();
        for (index, (key, value)) in patch.iter().enumerate() {
            let placeholder = index + 2;
            let (cast, arg) = match key.as_str() {
                "retentionPolicy" => (
                    "",
                    Arg::OptJson(Some(value.clone()).filter(|value| !value.is_null())),
                ),
                "restoreOnly" => ("::boolean", Arg::Json(value.clone())),
                "excludePaths" | "excludePatterns" => (
                    "",
                    Arg::TextArray(
                        value
                            .as_array()
                            .map(|items| items.iter().map(js::to_string).collect())
                            .unwrap_or_default(),
                    ),
                ),
                "backendId" => ("::uuid", Arg::OptText(value.as_str().map(str::to_owned))),
                _ => (
                    "",
                    Arg::OptText(if value.is_null() {
                        None
                    } else {
                        Some(js::to_string(value))
                    }),
                ),
            };
            let expression = if key == "restoreOnly" {
                format!("\"{key}\" = (${placeholder}::jsonb)::boolean")
            } else {
                format!("\"{key}\" = ${placeholder}{cast}")
            };
            sets.push(expression);
            args.push(arg);
        }
        let allowed = [
            "remoteId",
            "name",
            "backendId",
            "retentionPolicy",
            "siteCode",
            "storageClusterCode",
            "password",
            "restoreOnly",
            "excludePaths",
            "excludePatterns",
        ];
        if patch.keys().any(|key| !allowed.contains(&key.as_str())) {
            return Err(FutoError::error("Invalid repository patch"));
        }
        let sql = format!(
            "UPDATE futo_backups_repositories SET {} WHERE \"id\" = $1::uuid",
            sets.join(", ")
        );
        let mut query = sqlx::query(sqlx::AssertSqlSafe(sql)).bind(id.to_owned());
        for arg in args {
            query = match arg {
                Arg::Text(value) => query.bind(value),
                Arg::OptText(value) => query.bind(value),
                Arg::Json(value) => query.bind(value),
                Arg::OptJson(value) => query.bind(value),
                Arg::TextArray(value) => query.bind(value),
                Arg::Bool(value) => query.bind(value),
                Arg::Int(value) => query.bind(value),
                Arg::OptInt(value) => query.bind(value),
            };
        }
        query.execute(&self.db).await?;
        Ok(())
    }

    pub async fn repository_repo_get(&self, id: &str) -> FutoResult<Option<Value>> {
        query_json_one(
            &self.db,
            r#"SELECT "id", "remoteId", "backendId", "retentionPolicy", "siteCode", "storageClusterCode", "name", "password", "restoreOnly", "excludePaths", "excludePatterns" FROM futo_backups_repositories WHERE "id" = $1::uuid"#,
            vec![Arg::from(id)],
        )
        .await
    }

    pub async fn repository_repo_get_all(&self) -> FutoResult<Vec<Value>> {
        query_json(
            &self.db,
            r#"SELECT "id", "remoteId", "backendId", "retentionPolicy", "siteCode", "storageClusterCode", "name", "password", "restoreOnly", "excludePaths", "excludePatterns" FROM futo_backups_repositories"#,
            Vec::new(),
        )
        .await
    }

    pub async fn repository_repo_get_by_backend(&self, backend_id: &str) -> FutoResult<Vec<Value>> {
        query_json(
            &self.db,
            r#"SELECT "id", "remoteId", "backendId", "retentionPolicy", "siteCode", "storageClusterCode", "name", "password", "restoreOnly", "excludePaths", "excludePatterns" FROM futo_backups_repositories WHERE "backendId" = $1::uuid"#,
            vec![Arg::from(backend_id)],
        )
        .await
    }

    pub async fn repository_repo_delete(&self, id: &str) -> FutoResult<()> {
        let mut tx = self.db.begin().await?;
        execute(
            &mut *tx,
            r#"DELETE FROM futo_backups_jobs WHERE "repositoryId" = $1"#,
            vec![Arg::from(id)],
        )
        .await?;
        execute(
            &mut *tx,
            r#"DELETE FROM futo_backups_repositories WHERE "id" = $1::uuid"#,
            vec![Arg::from(id)],
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn repository_path_create(&self, repository_id: &str, path: &str) -> FutoResult<()> {
        execute(
            &self.db,
            r#"INSERT INTO futo_backups_repository_path ("repositoryId", "path") VALUES ($1::uuid, $2)"#,
            vec![Arg::from(repository_id), Arg::from(path)],
        )
        .await?;
        Ok(())
    }

    pub async fn repository_path_get(&self, repository_id: &str) -> FutoResult<Vec<String>> {
        let rows = query_json(
            &self.db,
            r#"SELECT "path" FROM futo_backups_repository_path WHERE "repositoryId" = $1::uuid"#,
            vec![Arg::from(repository_id)],
        )
        .await?;
        Ok(rows
            .iter()
            .filter_map(|row| js::get_str(row, "path").map(str::to_owned))
            .collect())
    }

    pub async fn repository_path_get_all(&self) -> FutoResult<Vec<Value>> {
        query_json(
            &self.db,
            r#"SELECT "repositoryId", "path" FROM futo_backups_repository_path"#,
            Vec::new(),
        )
        .await
    }

    pub async fn repository_path_delete(&self, repository_id: &str, path: &str) -> FutoResult<()> {
        execute(
            &self.db,
            r#"DELETE FROM futo_backups_repository_path WHERE "repositoryId" = $1::uuid AND "path" = $2"#,
            vec![Arg::from(repository_id), Arg::from(path)],
        )
        .await?;
        Ok(())
    }

    pub async fn local_metrics_save(
        &self,
        repository_id: &str,
        metrics: &Map<String, Value>,
    ) -> FutoResult<Value> {
        let size = metrics.get("sizeBytes").and_then(Value::as_f64);
        let has_size = metrics.contains_key("sizeBytes");
        let last_backup = metrics
            .get("lastBackup")
            .and_then(Value::as_str)
            .map(str::to_owned);
        let has_last_backup = metrics.contains_key("lastBackup");
        let status = metrics
            .get("lastBackupStatus")
            .and_then(Value::as_str)
            .map(str::to_owned);
        let has_status = metrics.contains_key("lastBackupStatus");
        let duration = metrics.get("lastBackupDuration").and_then(Value::as_f64);
        let has_duration = metrics.contains_key("lastBackupDuration");
        #[allow(clippy::cast_possible_truncation)]
        let size = size.map(|size| size as i64);
        #[allow(clippy::cast_possible_truncation)]
        let duration = duration.map(|duration| js::round(duration) as i64);
        let row = query_json_one(
            &self.db,
            r#"INSERT INTO futo_backups_local_metrics ("repositoryId", "sizeBytes", "lastBackup", "lastBackupStatus", "lastBackupDuration")
               VALUES ($1::uuid, coalesce($2::bigint, 0), $3::timestamptz, $4::futo_backups_last_backup_status_enum, $5::integer)
               ON CONFLICT ("repositoryId") DO UPDATE SET
                 "sizeBytes" = CASE WHEN $6 THEN coalesce($2::bigint, 0) ELSE futo_backups_local_metrics."sizeBytes" END,
                 "lastBackup" = CASE WHEN $7 THEN $3::timestamptz ELSE futo_backups_local_metrics."lastBackup" END,
                 "lastBackupStatus" = CASE WHEN $8 THEN $4::futo_backups_last_backup_status_enum ELSE futo_backups_local_metrics."lastBackupStatus" END,
                 "lastBackupDuration" = CASE WHEN $9 THEN $5::integer ELSE futo_backups_local_metrics."lastBackupDuration" END
               RETURNING "sizeBytes", "lastBackup", "lastBackupStatus", "lastBackupDuration""#,
            vec![
                Arg::from(repository_id),
                Arg::OptInt(size),
                Arg::OptText(last_backup),
                Arg::OptText(status),
                Arg::OptInt(duration),
                Arg::Bool(has_size),
                Arg::Bool(has_last_backup),
                Arg::Bool(has_status),
                Arg::Bool(has_duration),
            ],
        )
        .await?
        .ok_or_else(no_result)?;
        Ok(metrics_value(&row))
    }

    pub async fn local_metrics_get(&self, repository_id: &str) -> FutoResult<Value> {
        let row = query_json_one(
            &self.db,
            r#"SELECT "sizeBytes", "lastBackup", "lastBackupStatus", "lastBackupDuration" FROM futo_backups_local_metrics WHERE "repositoryId" = $1::uuid"#,
            vec![Arg::from(repository_id)],
        )
        .await?;
        Ok(row.map_or_else(|| json!({ "sizeBytes": 0 }), |row| metrics_value(&row)))
    }

    pub async fn local_metrics_get_all(&self) -> FutoResult<HashMap<String, Value>> {
        let rows = query_json(
            &self.db,
            r#"SELECT "repositoryId", "sizeBytes", "lastBackup", "lastBackupStatus", "lastBackupDuration" FROM futo_backups_local_metrics"#,
            Vec::new(),
        )
        .await?;
        Ok(rows
            .iter()
            .filter_map(|row| {
                js::get_str(row, "repositoryId").map(|id| {
                    (
                        id.to_owned(),
                        metrics_value_ordered(row, METRIC_KEYS_LAST_BACKUP_LAST),
                    )
                })
            })
            .collect())
    }

    pub async fn integration_immich_get(&self) -> FutoResult<Option<Value>> {
        let row = query_json_one(
            &self.db,
            r#"SELECT "repositoryId", "scheduleId", "configuration" FROM futo_backups_integrations_immich_config LIMIT 1"#,
            Vec::new(),
        )
        .await?;
        Ok(row.map(|row| {
            json!({
                "id": row.get("repositoryId").cloned().unwrap_or(Value::Null),
                "scheduleId": row.get("scheduleId").cloned().unwrap_or(Value::Null),
                "configuration": row.get("configuration").cloned().unwrap_or(Value::Null),
            })
        }))
    }

    pub async fn integration_immich_upsert(
        &self,
        repository_id: &str,
        schedule_id: &str,
        configuration: &Value,
    ) -> FutoResult<()> {
        let mut tx = self.db.begin().await?;
        execute(
            &mut *tx,
            r#"DELETE FROM futo_backups_integrations_immich_config WHERE "repositoryId" != $1::uuid"#,
            vec![Arg::from(repository_id)],
        )
        .await?;
        execute(
            &mut *tx,
            r#"INSERT INTO futo_backups_integrations_immich_config ("repositoryId", "scheduleId", "configuration") VALUES ($1::uuid, $2::uuid, $3)
               ON CONFLICT ("repositoryId") DO UPDATE SET "configuration" = $3, "scheduleId" = $2::uuid"#,
            vec![Arg::from(repository_id), Arg::from(schedule_id), Arg::Json(configuration.clone())],
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn integration_immich_delete(&self) -> FutoResult<()> {
        execute(
            &self.db,
            "DELETE FROM futo_backups_integrations_immich_config",
            Vec::new(),
        )
        .await?;
        Ok(())
    }
}
