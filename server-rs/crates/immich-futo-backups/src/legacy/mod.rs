pub mod sqlite;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Map, Value, json};

use crate::Orchestrator;
use crate::enums::ConfigurationKey;
use crate::error::{FutoError, FutoResult};
use crate::js;

use self::sqlite::Row;

const CHUNK_SIZE: usize = 500;
const LOG: &str = "Yucca/LegacyStateRepository";

static UUID: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r"^([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[1-8][0-9a-fA-F]{3}-[89abAB][0-9a-fA-F]{3}-[0-9a-fA-F]{12}|00000000-0000-0000-0000-000000000000|ffffffff-ffff-ffff-ffff-ffffffffffff)$",
    )
    .ok()
});

struct LegacyState {
    config: Vec<Row>,
    backends: Vec<Row>,
    repositories: Vec<Row>,
    paths: Vec<Row>,
    schedules: Vec<Row>,
    links: Vec<Row>,
    integrations: Vec<Row>,
    metrics: Vec<Row>,
    jobs: Vec<Row>,
}

struct ImportedSchedule {
    id: Value,
    name: Value,
    paused: bool,
    cron: Value,
    ordering: Vec<String>,
    last_run: Value,
    last_finished: Value,
}

struct ImportedJob {
    id: String,
    name: Value,
    status: Value,
    repository_id: Value,
    data: Value,
    outcome: Value,
    log_file_path: Value,
    queued_at: Value,
    start: Value,
    end: Value,
}

struct Imported {
    config: Vec<(ConfigurationKey, Value)>,
    backends: Vec<(Value, Value)>,
    repositories: Vec<Map<String, Value>>,
    schedules: Vec<ImportedSchedule>,
    paths: Vec<(String, Value)>,
    links: Vec<(String, Value)>,
    integrations: Vec<(String, Value, Value)>,
    metrics: Vec<(String, Value, Value, Value, Value)>,
    jobs: Vec<ImportedJob>,
}

fn key(value: &Value) -> String {
    js::stringify(value)
}

fn field(row: &Row, name: &str) -> Value {
    row.get(name).cloned().unwrap_or(Value::Null)
}

fn is_uuid(value: &Value) -> bool {
    value
        .as_str()
        .is_some_and(|text| UUID.as_ref().is_some_and(|regex| regex.is_match(text)))
}

fn to_id(value: &Value) -> String {
    match value.as_str() {
        Some(text) if is_uuid(value) => text.to_owned(),
        _ => js::uuid_v4(),
    }
}

fn json_parse(value: &Value) -> FutoResult<Value> {
    Ok(serde_json::from_str(&js::to_string(value))?)
}

fn is_js_whitespace(character: char) -> bool {
    character.is_whitespace() || character == '\u{feff}'
}

pub fn parse_int(value: &Value) -> Value {
    let text = js::to_string(value);
    let trimmed = text.trim_start_matches(is_js_whitespace);
    let (negative, rest) = match trimmed.as_bytes().first() {
        Some(b'-') => (true, &trimmed[1..]),
        Some(b'+') => (false, &trimmed[1..]),
        _ => (false, trimmed),
    };
    let (radix, digits) = if rest.len() >= 2 && (rest.starts_with("0x") || rest.starts_with("0X")) {
        (16_u32, &rest[2..])
    } else {
        (10_u32, rest)
    };
    let mut result = 0_f64;
    let mut seen = false;
    for character in digits.chars() {
        let Some(digit) = character.to_digit(radix) else {
            break;
        };
        seen = true;
        result = result * f64::from(radix) + f64::from(digit);
    }
    if !seen {
        return Value::Null;
    }
    js::num(if negative { -result } else { result })
}

fn imported_config_value(key: ConfigurationKey, value: &Value) -> FutoResult<Option<Value>> {
    Ok(match key {
        ConfigurationKey::EncryptionKey => Some(json!({ "key": value })),
        ConfigurationKey::OnboardedKey => Some(json!({ "isOnboarded": true })),
        ConfigurationKey::Telemetry => Some(json!({ "level": value })),
        ConfigurationKey::SkippedOnboardingExtraConfig => Some(json!({ "isSkipped": true })),
        ConfigurationKey::IgnoredImmichDatabaseDumpWarning => Some(json!({ "isIgnored": true })),
        ConfigurationKey::ResticOptionRestConnections => {
            Some(json!({ "connections": parse_int(value) }))
        }
        ConfigurationKey::SupportMode => Some(json_parse(value)?),
        ConfigurationKey::RestoreAwaitingContinue => Some(json!({ "isAwaiting": true })),
        _ => None,
    })
}

fn preset(cron: &Value) -> Value {
    match js::to_string(cron).as_str() {
        "0 3 * * *" => Value::from("@daily"),
        "0 3 * * 0" => Value::from("@weekly"),
        "0 3 1 * *" => Value::from("@monthly"),
        _ => cron.clone(),
    }
}

fn type_error(message: &str) -> FutoError {
    FutoError::type_error(message)
}

fn build(legacy: LegacyState) -> FutoResult<Imported> {
    let backend_ids: HashSet<String> = legacy
        .backends
        .iter()
        .map(|row| key(&field(row, "id")))
        .collect();
    let imported_repositories: Vec<&Row> = legacy
        .repositories
        .iter()
        .filter(|row| backend_ids.contains(&key(&field(row, "backendId"))))
        .collect();
    let repository_ids: HashMap<String, String> = imported_repositories
        .iter()
        .map(|row| {
            let id = field(row, "id");
            (key(&id), to_id(&id))
        })
        .collect();
    let schedule_ids: HashSet<String> = legacy
        .schedules
        .iter()
        .map(|row| key(&field(row, "id")))
        .collect();

    let mut config = Vec::new();
    for row in &legacy.config {
        let Some(name) = field(row, "key").as_str().and_then(ConfigurationKey::parse) else {
            continue;
        };
        if let Some(value) = imported_config_value(name, &field(row, "value"))? {
            config.push((name, value));
        }
    }
    let find_config = |name: &str| {
        legacy
            .config
            .iter()
            .find(|row| field(row, "key").as_str() == Some(name))
            .map(|row| field(row, "value"))
    };
    if let Some(bytes_per_sec) = find_config("throttle-bytes-per-sec") {
        let mut throttle = Map::new();
        throttle.insert("bytesPerSec".to_owned(), parse_int(&bytes_per_sec));
        if let Some(quiet_hours) = find_config("throttle-quiet-hours").filter(js::truthy) {
            throttle.insert("quietHours".to_owned(), quiet_hours);
        }
        config.push((ConfigurationKey::Throttle, Value::Object(throttle)));
    }

    let mapped = |value: &Value| repository_ids.get(&key(value)).cloned();

    let paths: Vec<(String, Value)> = legacy
        .paths
        .iter()
        .filter_map(|row| mapped(&field(row, "id")).map(|id| (id, field(row, "path"))))
        .collect();

    let mut links: Vec<(Value, Value)> = legacy
        .links
        .iter()
        .filter(|row| {
            repository_ids.contains_key(&key(&field(row, "repository")))
                && schedule_ids.contains(&key(&field(row, "schedule")))
        })
        .map(|row| (field(row, "repository"), field(row, "schedule")))
        .collect();

    let mut immich_schedules = Vec::new();
    let mut integrations = Vec::new();
    for row in legacy
        .integrations
        .iter()
        .filter(|row| repository_ids.contains_key(&key(&field(row, "id"))))
    {
        let id = field(row, "id");
        let schedule_id = field(row, "scheduleId");
        let schedule = if !schedule_id.is_null() && schedule_ids.contains(&key(&schedule_id)) {
            schedule_id
        } else if let Some((_, linked)) = links
            .iter()
            .find(|(repository, _)| key(repository) == key(&id))
        {
            linked.clone()
        } else {
            let schedule_id = Value::String(js::uuid_v4());
            immich_schedules.push(json!({
                "id": schedule_id,
                "name": "Immich Backup",
                "paused": 1,
                "cron": "0 2 * * *",
                "ordering": js::stringify(&json!([id])),
                "lastRun": null,
                "lastFinished": null,
            }));
            links.push((id.clone(), schedule_id.clone()));
            schedule_id
        };
        integrations.push((id, schedule, field(row, "configuration")));
    }

    let mut schedules = Vec::new();
    let all_schedules = legacy.schedules.iter().cloned().chain(
        immich_schedules
            .into_iter()
            .filter_map(|value| value.as_object().cloned()),
    );
    for row in all_schedules {
        let parsed = json_parse(&field(&row, "ordering"))?;
        let Some(items) = parsed.as_array() else {
            return Err(type_error("JSON.parse(...).flatMap is not a function"));
        };
        schedules.push(ImportedSchedule {
            id: field(&row, "id"),
            name: field(&row, "name"),
            cron: preset(&field(&row, "cron")),
            paused: field(&row, "paused") == json!(1),
            ordering: items.iter().filter_map(&mapped).collect(),
            last_run: field(&row, "lastRun"),
            last_finished: field(&row, "lastFinished"),
        });
    }

    let mut jobs = Vec::new();
    for row in &legacy.jobs {
        let repository_id = field(row, "repositoryId");
        let job_repository_id = mapped(&repository_id).map_or(repository_id, Value::String);
        let job_data = json_parse(&field(row, "data"))?;
        let data = match &job_data {
            Value::Null => {
                return Err(type_error(
                    "Cannot read properties of null (reading 'repositoryId')",
                ));
            }
            Value::Object(object) => {
                let mut object = object.clone();
                if object.get("repositoryId").is_some_and(js::truthy) {
                    object.insert("repositoryId".to_owned(), job_repository_id.clone());
                }
                Value::Object(object)
            }
            _ => Value::Object(Map::new()),
        };
        let outcome = field(row, "outcome");
        let outcome = if outcome.is_null() {
            Value::Null
        } else {
            json_parse(&outcome)?
        };
        let queued_at = [
            field(row, "queuedAt"),
            field(row, "start"),
            field(row, "end"),
        ]
        .into_iter()
        .find(js::truthy)
        .unwrap_or_else(|| Value::from("1970-01-01T00:00:00.000Z"));
        let truthy_or_null = |value: Value| {
            if js::truthy(&value) {
                value
            } else {
                Value::Null
            }
        };
        jobs.push(ImportedJob {
            id: to_id(&field(row, "id")),
            name: field(row, "name"),
            status: field(row, "status"),
            repository_id: job_repository_id,
            data,
            outcome,
            log_file_path: field(row, "logFilePath"),
            queued_at,
            start: truthy_or_null(field(row, "start")),
            end: truthy_or_null(field(row, "end")),
        });
    }

    let backends = legacy
        .backends
        .iter()
        .map(|row| Ok((field(row, "id"), json_parse(&field(row, "configuration"))?)))
        .collect::<FutoResult<Vec<_>>>()?;

    let repositories = imported_repositories
        .iter()
        .map(|row| {
            let mut repository = (*row).clone();
            let id = repository.remove("id").unwrap_or(Value::Null);
            let retention_policy = repository.remove("retentionPolicy").unwrap_or(Value::Null);
            repository.insert(
                "id".to_owned(),
                mapped(&id).map_or(Value::Null, Value::String),
            );
            let retention_policy = if retention_policy.is_null() {
                Value::Null
            } else {
                json_parse(&retention_policy)?
            };
            repository.insert("retentionPolicy".to_owned(), retention_policy);
            Ok(repository)
        })
        .collect::<FutoResult<Vec<_>>>()?;

    let links = links
        .into_iter()
        .filter_map(|(repository, schedule)| mapped(&repository).map(|id| (id, schedule)))
        .collect();

    let integrations = integrations
        .into_iter()
        .filter_map(|(id, schedule, configuration)| {
            mapped(&id).map(|id| (id, schedule, configuration))
        })
        .map(|(id, schedule, configuration)| {
            let parsed = json_parse(&configuration)?;
            let mut immich = match parsed {
                Value::Null => {
                    return Err(type_error(
                        "Cannot destructure 'JSON.parse(...)' as it is null.",
                    ));
                }
                Value::Object(object) => object,
                _ => Map::new(),
            };
            let libraries = immich.remove("libraries");
            match libraries {
                Some(Value::String(text)) if text == "all" => {
                    immich.insert("libraries".to_owned(), json!(["all"]));
                }
                Some(libraries) => {
                    immich.insert("libraries".to_owned(), libraries);
                }
                None => {}
            }
            Ok((id, schedule, Value::Object(immich)))
        })
        .collect::<FutoResult<Vec<_>>>()?;

    let metrics = legacy
        .metrics
        .iter()
        .filter_map(|row| {
            mapped(&field(row, "id")).map(|id| {
                (
                    id,
                    field(row, "sizeBytes"),
                    field(row, "lastBackup"),
                    field(row, "lastBackupDuration"),
                    field(row, "lastBackupStatus"),
                )
            })
        })
        .collect();

    Ok(Imported {
        config,
        backends,
        repositories,
        schedules,
        paths,
        links,
        integrations,
        metrics,
        jobs,
    })
}

fn text(value: &Value) -> Option<String> {
    if value.is_null() {
        None
    } else {
        Some(js::to_string(value))
    }
}

fn jsonb(value: &Value) -> Option<Value> {
    if value.is_null() {
        None
    } else {
        Some(value.clone())
    }
}

fn read_legacy(path: PathBuf) -> FutoResult<LegacyState> {
    let connection = sqlite::open_legacy_state_database(&path)?;
    let read =
        |table: &str| sqlite::select_all(&connection, &format!(r#"select * from "{table}""#));
    Ok(LegacyState {
        config: read("config")?,
        backends: read("backends")?,
        repositories: read("repositories")?,
        paths: read("repositoryPaths")?,
        schedules: read("schedules")?,
        links: read("repositorySchedules")?,
        integrations: read("repositoryIntegrationImmich")?,
        metrics: read("repositoryLocalMetrics")?,
        jobs: read("jobs")?,
    })
}

fn imported_path(path: &Path) -> PathBuf {
    PathBuf::from(format!("{}.imported", path.to_string_lossy()))
}

impl Orchestrator {
    pub async fn legacy_import_from(&self, state_path: &Path) -> FutoResult<()> {
        let root = crate::backends::local::resolve_path(&state_path.to_string_lossy());
        let path = crate::backends::local::resolve(&root, "state.sqlite3");
        if !path.exists() {
            return Ok(());
        }
        let existing: Option<String> =
            sqlx::query_scalar(r#"SELECT "key"::text FROM futo_backups_config LIMIT 1"#)
                .fetch_optional(&self.db)
                .await?;
        if existing.is_some() {
            tracing::warn!(
                target: LOG,
                "Not importing {} again: the state has already been imported",
                path.to_string_lossy()
            );
            tokio::fs::rename(&path, imported_path(&path)).await?;
            return Ok(());
        }
        let reading = path.clone();
        let legacy = tokio::task::spawn_blocking(move || read_legacy(reading))
            .await
            .map_err(|error| FutoError::error(error.to_string()))??;
        let imported = build(legacy)?;
        self.write_imported(imported).await?;
        tokio::fs::rename(&path, imported_path(&path)).await?;
        tracing::info!(
            target: LOG,
            "Imported the legacy state database from {}",
            path.to_string_lossy()
        );
        Ok(())
    }

    async fn write_imported(&self, imported: Imported) -> FutoResult<()> {
        let mut tx = self.db.begin().await?;
        sqlx::query("SET LOCAL TimeZone = 'UTC'")
            .execute(&mut *tx)
            .await?;
        for (name, value) in &imported.config {
            sqlx::query(
                r#"INSERT INTO futo_backups_config ("key", "value") VALUES ($1::futo_backups_configuration_key_enum, $2)"#,
            )
            .bind(name.as_str())
            .bind(value)
            .execute(&mut *tx)
            .await?;
        }
        for (id, configuration) in &imported.backends {
            sqlx::query(r#"INSERT INTO futo_backups_backends ("id", "configuration") VALUES ($1::uuid, $2)"#)
                .bind(text(id))
                .bind(jsonb(configuration))
                .execute(&mut *tx)
                .await?;
        }
        for repository in &imported.repositories {
            let get = |name: &str| repository.get(name).cloned().unwrap_or(Value::Null);
            sqlx::query(
                r#"INSERT INTO futo_backups_repositories ("backendId", "remoteId", "siteCode", "storageClusterCode", "id", "retentionPolicy")
                   VALUES ($1::uuid, $2, $3, $4, $5::uuid, $6)"#,
            )
            .bind(text(&get("backendId")))
            .bind(text(&get("remoteId")))
            .bind(text(&get("siteCode")))
            .bind(text(&get("storageClusterCode")))
            .bind(text(&get("id")))
            .bind(jsonb(&get("retentionPolicy")))
            .execute(&mut *tx)
            .await?;
        }
        for schedule in &imported.schedules {
            sqlx::query(
                r#"INSERT INTO futo_backups_schedule ("id", "name", "cron", "paused", "ordering", "lastRun", "lastFinished")
                   VALUES ($1::uuid, $2, $3, $4, $5::uuid[], $6::timestamptz, $7::timestamptz)"#,
            )
            .bind(text(&schedule.id))
            .bind(text(&schedule.name))
            .bind(text(&schedule.cron))
            .bind(schedule.paused)
            .bind(&schedule.ordering)
            .bind(text(&schedule.last_run))
            .bind(text(&schedule.last_finished))
            .execute(&mut *tx)
            .await?;
        }
        for (repository_id, path) in &imported.paths {
            sqlx::query(r#"INSERT INTO futo_backups_repository_path ("repositoryId", "path") VALUES ($1::uuid, $2)"#)
                .bind(repository_id)
                .bind(text(path))
                .execute(&mut *tx)
                .await?;
        }
        for (repository_id, schedule_id) in &imported.links {
            sqlx::query(
                r#"INSERT INTO futo_backups_repository_schedule ("repositoryId", "scheduleId") VALUES ($1::uuid, $2::uuid)"#,
            )
            .bind(repository_id)
            .bind(text(schedule_id))
            .execute(&mut *tx)
            .await?;
        }
        for (repository_id, schedule_id, configuration) in &imported.integrations {
            sqlx::query(
                r#"INSERT INTO futo_backups_integrations_immich_config ("repositoryId", "scheduleId", "configuration") VALUES ($1::uuid, $2::uuid, $3)"#,
            )
            .bind(repository_id)
            .bind(text(schedule_id))
            .bind(configuration)
            .execute(&mut *tx)
            .await?;
        }
        for (repository_id, size_bytes, last_backup, last_backup_duration, last_backup_status) in
            &imported.metrics
        {
            sqlx::query(
                r#"INSERT INTO futo_backups_local_metrics ("sizeBytes", "lastBackup", "lastBackupDuration", "repositoryId", "lastBackupStatus")
                   VALUES ($1::int8, $2::timestamptz, $3::int4, $4::uuid, $5::futo_backups_last_backup_status_enum)"#,
            )
            .bind(text(size_bytes))
            .bind(text(last_backup))
            .bind(text(last_backup_duration))
            .bind(repository_id)
            .bind(text(last_backup_status))
            .execute(&mut *tx)
            .await?;
        }
        for chunk in imported.jobs.chunks(CHUNK_SIZE) {
            for job in chunk {
                sqlx::query(
                    r#"INSERT INTO futo_backups_jobs ("id", "name", "status", "repositoryId", "data", "outcome", "logFilePath", "queuedAt", "start", "end")
                       VALUES ($1::uuid, $2::futo_backups_job_name_enum, $3::futo_backups_job_status_enum, $4, $5, $6, $7, $8::timestamptz, $9::timestamptz, $10::timestamptz)"#,
                )
                .bind(&job.id)
                .bind(text(&job.name))
                .bind(text(&job.status))
                .bind(text(&job.repository_id))
                .bind(&job.data)
                .bind(jsonb(&job.outcome))
                .bind(text(&job.log_file_path))
                .bind(text(&job.queued_at))
                .bind(text(&job.start))
                .bind(text(&job.end))
                .execute(&mut *tx)
                .await?;
            }
        }
        tx.commit().await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
