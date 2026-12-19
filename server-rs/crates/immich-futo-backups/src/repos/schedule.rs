use serde_json::{Map, Value};

use super::{Arg, execute, query_json, query_json_one};
use crate::Orchestrator;
use crate::error::{FutoError, FutoResult};
use crate::js;

fn strip_unset_dates(mut schedule: Value) -> Value {
    if let Some(object) = schedule.as_object_mut() {
        for key in ["lastRun", "lastFinished"] {
            if object.get(key).is_some_and(Value::is_null) {
                object.remove(key);
            }
        }
    }
    schedule
}

impl Orchestrator {
    pub async fn schedule_repo_create(
        &self,
        id: &str,
        name: &Value,
        cron: &Value,
        paused: Option<bool>,
        ordering: &[String],
    ) -> FutoResult<Value> {
        query_json_one(
            &self.db,
            r#"INSERT INTO futo_backups_schedule ("id", "name", "cron", "paused", "ordering")
               VALUES ($1::uuid, $2, $3, coalesce(($4::jsonb)::boolean, false), $5::uuid[])
               RETURNING "id", "name", "paused", "cron", "ordering", "lastRun", "lastFinished""#,
            vec![
                Arg::from(id),
                Arg::OptText((!name.is_null()).then(|| js::to_string(name))),
                Arg::OptText((!cron.is_null()).then(|| js::to_string(cron))),
                Arg::Json(paused.map_or(Value::Null, Value::Bool)),
                Arg::TextArray(ordering.to_vec()),
            ],
        )
        .await
        .and_then(|row| {
            row.ok_or_else(|| FutoError::Js {
                name: "NoResultError".to_owned(),
                message: "no result".to_owned(),
            })
        })
    }

    pub async fn schedule_repo_get(&self, id: &str) -> FutoResult<Option<Value>> {
        query_json_one(
            &self.db,
            r#"SELECT "id", "name", "paused", "cron", "lastRun", "lastFinished",
                 array(SELECT "repositoryId" FROM futo_backups_repository_schedule
                       WHERE "scheduleId" = futo_backups_schedule.id
                       ORDER BY array_position(futo_backups_schedule.ordering, "repositoryId")) AS "repositories"
               FROM futo_backups_schedule WHERE "id" = $1::uuid"#,
            vec![Arg::from(id)],
        )
        .await
        .map(|row| row.map(strip_unset_dates))
    }

    pub async fn schedule_repo_get_all(&self) -> FutoResult<Vec<Value>> {
        query_json(
            &self.db,
            r#"SELECT "id", "name", "paused", "cron", "lastRun", "lastFinished",
                 array(SELECT "repositoryId" FROM futo_backups_repository_schedule
                       WHERE "scheduleId" = futo_backups_schedule.id
                       ORDER BY array_position(futo_backups_schedule.ordering, "repositoryId")) AS "repositories"
               FROM futo_backups_schedule"#,
            Vec::new(),
        )
        .await
        .map(|rows| rows.into_iter().map(strip_unset_dates).collect())
    }

    pub async fn schedule_repo_get_by_repositories(
        &self,
        repository_ids: &[String],
    ) -> FutoResult<Vec<Value>> {
        if repository_ids.is_empty() {
            return Ok(Vec::new());
        }
        query_json(
            &self.db,
            r#"SELECT "id", "name" FROM futo_backups_schedule
               WHERE EXISTS (SELECT "repositoryId" FROM futo_backups_repository_schedule
                             WHERE "scheduleId" = futo_backups_schedule.id AND "repositoryId"::text = ANY($1))
               ORDER BY "name""#,
            vec![Arg::TextArray(repository_ids.to_vec())],
        )
        .await
    }

    pub async fn schedule_repo_get_repository_ids(&self, id: &str) -> FutoResult<Vec<String>> {
        let rows = query_json(
            &self.db,
            r#"SELECT "scheduleId", "repositoryId" FROM futo_backups_repository_schedule WHERE "scheduleId" = $1::uuid"#,
            vec![Arg::from(id)],
        )
        .await?;
        Ok(rows
            .iter()
            .filter_map(|row| js::get_str(row, "repositoryId").map(str::to_owned))
            .collect())
    }

    pub async fn schedule_repo_update(
        &self,
        id: &str,
        patch: &Map<String, Value>,
    ) -> FutoResult<Option<Value>> {
        let allowed = [
            "name",
            "paused",
            "cron",
            "ordering",
            "lastRun",
            "lastFinished",
        ];
        if patch.keys().any(|key| !allowed.contains(&key.as_str())) {
            return Err(FutoError::error("Invalid schedule patch"));
        }
        let get = |key: &str| patch.get(key).cloned();
        query_json_one(
            &self.db,
            r#"UPDATE futo_backups_schedule SET
                 "name" = CASE WHEN $2 THEN $3 ELSE "name" END,
                 "paused" = CASE WHEN $4 THEN ($5::jsonb)::boolean ELSE "paused" END,
                 "cron" = CASE WHEN $6 THEN $7 ELSE "cron" END,
                 "ordering" = CASE WHEN $8 THEN $9::uuid[] ELSE "ordering" END,
                 "lastRun" = CASE WHEN $10 THEN $11::timestamptz ELSE "lastRun" END,
                 "lastFinished" = CASE WHEN $12 THEN $13::timestamptz ELSE "lastFinished" END
               WHERE "id" = $1::uuid
               RETURNING "id", "name", "paused", "cron", "ordering", "lastRun", "lastFinished""#,
            vec![
                Arg::from(id),
                Arg::Bool(patch.contains_key("name")),
                Arg::OptText(
                    get("name")
                        .filter(|value| !value.is_null())
                        .map(|value| js::to_string(&value)),
                ),
                Arg::Bool(patch.contains_key("paused")),
                Arg::Json(get("paused").unwrap_or(Value::Null)),
                Arg::Bool(patch.contains_key("cron")),
                Arg::OptText(
                    get("cron")
                        .filter(|value| !value.is_null())
                        .map(|value| js::to_string(&value)),
                ),
                Arg::Bool(patch.contains_key("ordering")),
                Arg::TextArray(
                    get("ordering")
                        .and_then(|value| value.as_array().cloned())
                        .map(|items| items.iter().map(js::to_string).collect())
                        .unwrap_or_default(),
                ),
                Arg::Bool(patch.contains_key("lastRun")),
                Arg::OptText(get("lastRun").and_then(|value| value.as_str().map(str::to_owned))),
                Arg::Bool(patch.contains_key("lastFinished")),
                Arg::OptText(
                    get("lastFinished").and_then(|value| value.as_str().map(str::to_owned)),
                ),
            ],
        )
        .await
    }

    pub async fn schedule_repo_remove(&self, id: &str) -> FutoResult<()> {
        execute(
            &self.db,
            r#"DELETE FROM futo_backups_schedule WHERE "id" = $1::uuid"#,
            vec![Arg::from(id)],
        )
        .await?;
        Ok(())
    }

    pub async fn schedule_repo_add_repository(
        &self,
        schedule_id: &str,
        repository_id: &str,
    ) -> FutoResult<()> {
        execute(
            &self.db,
            r#"INSERT INTO futo_backups_repository_schedule ("repositoryId", "scheduleId") VALUES ($1::uuid, $2::uuid)"#,
            vec![Arg::from(repository_id), Arg::from(schedule_id)],
        )
        .await?;
        Ok(())
    }

    pub async fn schedule_repo_remove_repository(
        &self,
        schedule_id: &str,
        repository_id: &str,
    ) -> FutoResult<()> {
        execute(
            &self.db,
            r#"DELETE FROM futo_backups_repository_schedule WHERE "scheduleId" = $1::uuid AND "repositoryId" = $2::uuid"#,
            vec![Arg::from(schedule_id), Arg::from(repository_id)],
        )
        .await?;
        Ok(())
    }
}
