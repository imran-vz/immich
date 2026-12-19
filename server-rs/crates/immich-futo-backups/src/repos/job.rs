use serde_json::{Map, Value};

use super::{Arg, query_json, query_json_one};
use crate::Orchestrator;
use crate::error::FutoResult;
use crate::js;

pub const ACTIVE_STATUSES: &[&str] = &["queued", "running"];
pub const FINISHED_STATUSES: &[&str] = &["complete", "warn", "failed", "cancelled", "incomplete"];

pub fn to_job_dto(job: &Value) -> Value {
    let mut output = Map::new();
    if let Some(object) = job.as_object() {
        for (key, value) in object {
            if matches!(
                key.as_str(),
                "data" | "logFilePath" | "sequence" | "queuedAt" | "start" | "end" | "outcome"
            ) {
                continue;
            }
            output.insert(key.clone(), value.clone());
        }
        if let Some(queued_at) = object.get("queuedAt") {
            output.insert("queuedAt".to_owned(), queued_at.clone());
        }
        for key in ["start", "end", "outcome"] {
            if let Some(value) = object.get(key).filter(|value| !value.is_null()) {
                output.insert(key.to_owned(), value.clone());
            }
        }
        let resumed = object
            .get("data")
            .and_then(|data| data.get("resumed"))
            .is_some_and(js::truthy);
        if resumed {
            output.insert("resumed".to_owned(), Value::Bool(true));
        }
    }
    Value::Object(output)
}

pub fn job_id(job: &Value) -> String {
    js::get_str(job, "id").unwrap_or_default().to_owned()
}

pub fn job_field(job: &Value, key: &str) -> String {
    js::get_str(job, key).unwrap_or_default().to_owned()
}

impl Orchestrator {
    pub async fn job_repo_find(&self, id: &str) -> FutoResult<Option<Value>> {
        query_json_one(
            &self.db,
            r#"SELECT "id", "sequence", "name", "data", "repositoryId", "status", "outcome", "logFilePath", "queuedAt", "start", "end" FROM futo_backups_jobs WHERE "id" = $1::uuid"#,
            vec![Arg::from(id)],
        )
        .await
    }

    pub async fn job_repo_insert_queued(&self, jobs: &[Value]) -> FutoResult<Vec<Value>> {
        let mut output = Vec::new();
        let mut tx = self.db.begin().await?;
        for job in jobs {
            let row = insert_queued(&mut tx, job).await?;
            if let Some(row) = row {
                output.push(row);
            }
        }
        tx.commit().await?;
        Ok(output)
    }

    pub async fn job_repo_interrupt(
        &self,
        statuses: &[&str],
        except: Option<&str>,
    ) -> FutoResult<Vec<Value>> {
        query_json(
            &self.db,
            r#"UPDATE futo_backups_jobs SET "status" = 'incomplete', "end" = $3::timestamptz
               WHERE "status"::text = ANY($1) AND ($2::uuid IS NULL OR "id" != $2::uuid)
               RETURNING "id", "sequence", "name", "data", "repositoryId", "status", "outcome", "logFilePath", "queuedAt", "start", "end""#,
            vec![
                Arg::TextArray(statuses.iter().map(|status| (*status).to_owned()).collect()),
                Arg::OptText(except.map(str::to_owned)),
                Arg::Text(js::now_iso()),
            ],
        )
        .await
    }

    pub async fn job_repo_queue_unless_active(&self, job: &Value) -> FutoResult<Option<Value>> {
        let name = job_field(job, "name");
        let mut tx = self.db.begin().await?;
        sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
            .bind(format!("futo_backups_jobs:{name}"))
            .execute(&mut *tx)
            .await?;
        let active = query_json_one(
            &mut *tx,
            r#"SELECT "id" FROM futo_backups_jobs WHERE "name"::text = $1 AND "status"::text = ANY($2)"#,
            vec![
                Arg::Text(name),
                Arg::TextArray(ACTIVE_STATUSES.iter().map(|status| (*status).to_owned()).collect()),
            ],
        )
        .await?;
        if active.is_some() {
            tx.commit().await?;
            return Ok(None);
        }
        let row = insert_queued(&mut tx, job).await?;
        tx.commit().await?;
        Ok(row)
    }

    pub async fn job_repo_backup_jobs(
        &self,
        repository_id: Option<&str>,
    ) -> FutoResult<(Vec<Value>, Vec<Value>)> {
        let active = query_json(
            &self.db,
            r#"SELECT "id", "sequence", "name", "data", "repositoryId", "status", "outcome", "logFilePath", "queuedAt", "start", "end" FROM futo_backups_jobs
               WHERE "name" = 'repository-backup' AND "status" IN ('queued', 'running') AND ($1::text IS NULL OR "repositoryId" = $1)
               ORDER BY "sequence""#,
            vec![Arg::OptText(repository_id.map(str::to_owned))],
        )
        .await?;
        let finished = query_json(
            &self.db,
            r#"SELECT DISTINCT ON ("repositoryId") "id", "sequence", "name", "data", "repositoryId", "status", "outcome", "logFilePath", "queuedAt", "start", "end" FROM futo_backups_jobs
               WHERE "name" = 'repository-backup' AND "status" IN ('complete', 'warn', 'failed', 'cancelled', 'incomplete') AND "start" IS NOT NULL
                 AND ($1::text IS NULL OR "repositoryId" = $1)
               ORDER BY "repositoryId", "end" DESC, "sequence" DESC"#,
            vec![Arg::OptText(repository_id.map(str::to_owned))],
        )
        .await?;
        Ok((active, finished))
    }

    pub async fn job_repo_persist(&self, job: &Value) -> FutoResult<()> {
        sqlx::query(
            r#"INSERT INTO futo_backups_jobs ("id", "name", "data", "repositoryId", "status", "outcome", "logFilePath", "queuedAt", "start", "end")
               VALUES ($1::uuid, $2::futo_backups_job_name_enum, $3, $4, $5::futo_backups_job_status_enum, $6, $7, $8::timestamptz, $9::timestamptz, $10::timestamptz)
               ON CONFLICT ("id") DO NOTHING"#,
        )
        .bind(job_field(job, "id"))
        .bind(job_field(job, "name"))
        .bind(job.get("data").cloned().unwrap_or(Value::Null))
        .bind(job_field(job, "repositoryId"))
        .bind(job_field(job, "status"))
        .bind(job.get("outcome").cloned().filter(|value| !value.is_null()))
        .bind(job_field(job, "logFilePath"))
        .bind(js::get_str(job, "queuedAt").map(str::to_owned))
        .bind(js::get_str(job, "start").map(str::to_owned))
        .bind(js::get_str(job, "end").map(str::to_owned))
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn job_repo_finish(
        &self,
        job: &Value,
        status: &str,
        outcome: &Value,
    ) -> FutoResult<Option<Value>> {
        query_json_one(
            &self.db,
            r#"INSERT INTO futo_backups_jobs ("id", "name", "data", "repositoryId", "status", "outcome", "logFilePath", "queuedAt", "start", "end")
               VALUES ($1::uuid, $2::futo_backups_job_name_enum, $3, $4, $5::futo_backups_job_status_enum, $6, $7, $8::timestamptz, $9::timestamptz, $10::timestamptz)
               ON CONFLICT ("id") DO UPDATE SET "status" = $5::futo_backups_job_status_enum, "outcome" = $6, "end" = $10::timestamptz
               WHERE futo_backups_jobs."status" = 'running'
               RETURNING "id", "sequence", "name", "data", "repositoryId", "status", "outcome", "logFilePath", "queuedAt", "start", "end""#,
            vec![
                Arg::Text(job_field(job, "id")),
                Arg::Text(job_field(job, "name")),
                Arg::Json(job.get("data").cloned().unwrap_or(Value::Null)),
                Arg::Text(job_field(job, "repositoryId")),
                Arg::from(status),
                Arg::Json(outcome.clone()),
                Arg::Text(job_field(job, "logFilePath")),
                Arg::OptText(js::get_str(job, "queuedAt").map(str::to_owned)),
                Arg::OptText(js::get_str(job, "start").map(str::to_owned)),
                Arg::Text(js::now_iso()),
            ],
        )
        .await
    }

    pub async fn job_repo_latest_by_name(&self, name: &str) -> FutoResult<Option<Value>> {
        query_json_one(
            &self.db,
            r#"SELECT "id", "sequence", "name", "data", "repositoryId", "status", "outcome", "logFilePath", "queuedAt", "start", "end" FROM futo_backups_jobs
               WHERE "name"::text = $1 ORDER BY "queuedAt" DESC, "sequence" DESC LIMIT 1"#,
            vec![Arg::from(name)],
        )
        .await
    }

    pub async fn job_repo_active_by_name(&self, name: &str) -> FutoResult<Option<Value>> {
        query_json_one(
            &self.db,
            r#"SELECT "id", "sequence", "name", "data", "repositoryId", "status", "outcome", "logFilePath", "queuedAt", "start", "end" FROM futo_backups_jobs
               WHERE "name"::text = $1 AND "status" IN ('queued', 'running') ORDER BY "sequence" LIMIT 1"#,
            vec![Arg::from(name)],
        )
        .await
    }

    pub async fn job_repo_active_for_repository(
        &self,
        repository_id: &str,
        name: &str,
    ) -> FutoResult<Option<Value>> {
        query_json_one(
            &self.db,
            r#"SELECT "id", "sequence", "name", "data", "repositoryId", "status", "outcome", "logFilePath", "queuedAt", "start", "end" FROM futo_backups_jobs
               WHERE "repositoryId" = $1 AND "name"::text = $2 AND "status" IN ('queued', 'running') ORDER BY "sequence" LIMIT 1"#,
            vec![Arg::from(repository_id), Arg::from(name)],
        )
        .await
    }

    pub async fn job_repo_active_repository_ids(&self, name: &str) -> FutoResult<Vec<String>> {
        let rows = query_json(
            &self.db,
            r#"SELECT DISTINCT "repositoryId" FROM futo_backups_jobs WHERE "name"::text = $1 AND "status" IN ('queued', 'running')"#,
            vec![Arg::from(name)],
        )
        .await?;
        Ok(rows
            .iter()
            .map(|row| job_field(row, "repositoryId"))
            .collect())
    }

    pub async fn job_repo_get_all(&self, repository_id: &str) -> FutoResult<Vec<Value>> {
        query_json(
            &self.db,
            r#"SELECT "id", "sequence", "name", "data", "repositoryId", "status", "outcome", "logFilePath", "queuedAt", "start", "end" FROM futo_backups_jobs
               WHERE "repositoryId" = $1 ORDER BY "queuedAt" DESC, "sequence" DESC"#,
            vec![Arg::from(repository_id)],
        )
        .await
    }

    pub async fn job_repo_recent(
        &self,
        repository_id: &str,
        name: &str,
        limit: i64,
    ) -> FutoResult<Vec<Value>> {
        query_json(
            &self.db,
            r#"SELECT "id", "sequence", "name", "data", "repositoryId", "status", "outcome", "logFilePath", "queuedAt", "start", "end" FROM futo_backups_jobs
               WHERE "repositoryId" = $1 AND "name"::text = $2 ORDER BY "queuedAt" DESC, "sequence" DESC LIMIT $3"#,
            vec![Arg::from(repository_id), Arg::from(name), Arg::Int(limit)],
        )
        .await
    }

    pub async fn job_repo_interrupted_repository_ids(&self, name: &str) -> FutoResult<Vec<String>> {
        let rows = query_json(
            &self.db,
            r#"SELECT DISTINCT ON ("repositoryId") "repositoryId", "status" FROM futo_backups_jobs
               WHERE "name"::text = $1 ORDER BY "repositoryId", "queuedAt" DESC, "sequence" DESC"#,
            vec![Arg::from(name)],
        )
        .await?;
        Ok(rows
            .iter()
            .filter(|row| js::get_str(row, "status") == Some("incomplete"))
            .map(|row| job_field(row, "repositoryId"))
            .collect())
    }

    pub async fn job_repo_last_backup(
        &self,
        repository_id: &str,
    ) -> FutoResult<Option<(String, Option<i64>)>> {
        let row = query_json_one(
            &self.db,
            r#"SELECT outcome -> 'summary' ->> 'snapshotId' AS "snapshotId", (outcome -> 'summary' ->> 'totalBytesProcessed')::int8 AS "totalBytes"
               FROM futo_backups_jobs
               WHERE "repositoryId" = $1 AND "name" = 'repository-backup' AND outcome -> 'summary' ->> 'snapshotId' IS NOT NULL
               ORDER BY "queuedAt" DESC, "sequence" DESC LIMIT 1"#,
            vec![Arg::from(repository_id)],
        )
        .await?;
        Ok(row.and_then(|row| {
            let snapshot_id = js::get_str(&row, "snapshotId")
                .filter(|id| !id.is_empty())?
                .to_owned();
            Some((snapshot_id, row.get("totalBytes").and_then(Value::as_i64)))
        }))
    }

    pub async fn job_repo_running_ids(&self, ids: &[String]) -> FutoResult<Vec<String>> {
        let rows = query_json(
            &self.db,
            r#"SELECT "id" FROM futo_backups_jobs WHERE "id"::text = ANY($1) AND "status" = 'running'"#,
            vec![Arg::TextArray(ids.to_vec())],
        )
        .await?;
        Ok(rows.iter().map(job_id).collect())
    }

    pub async fn job_repo_running_for_repository(
        &self,
        repository_id: &str,
    ) -> FutoResult<Vec<String>> {
        let rows = query_json(
            &self.db,
            r#"SELECT "id" FROM futo_backups_jobs WHERE "repositoryId" = $1 AND "status" = 'running'"#,
            vec![Arg::from(repository_id)],
        )
        .await?;
        Ok(rows.iter().map(job_id).collect())
    }

    pub async fn job_repo_cancel_queued(
        &self,
        id: Option<&str>,
        repository_id: Option<&str>,
    ) -> FutoResult<Vec<Value>> {
        query_json(
            &self.db,
            r#"UPDATE futo_backups_jobs SET "status" = 'cancelled', "end" = $3::timestamptz
               WHERE "status" = 'queued' AND ($1::uuid IS NULL OR "id" = $1::uuid) AND ($2::text IS NULL OR "repositoryId" = $2)
               RETURNING "id", "sequence", "name", "data", "repositoryId", "status", "outcome", "logFilePath", "queuedAt", "start", "end""#,
            vec![
                Arg::OptText(id.map(str::to_owned)),
                Arg::OptText(repository_id.map(str::to_owned)),
                Arg::Text(js::now_iso()),
            ],
        )
        .await
    }

    pub async fn job_repo_restoring_from_backend(&self, backend_id: &str) -> FutoResult<bool> {
        let row = query_json_one(
            &self.db,
            r#"SELECT "id" FROM futo_backups_jobs WHERE "name" = 'repository-restore-from-point' AND "status" IN ('queued', 'running') AND data->>'backendId' = $1"#,
            vec![Arg::from(backend_id)],
        )
        .await?;
        Ok(row.is_some())
    }

    pub async fn job_repo_claim(&self) -> FutoResult<Option<Value>> {
        query_json_one(
            &self.db,
            r#"UPDATE futo_backups_jobs SET "status" = 'running', "start" = $1::timestamptz
               WHERE "status" = 'queued' AND "id" = (SELECT "id" FROM futo_backups_jobs WHERE "status" = 'queued' ORDER BY "sequence" LIMIT 1 FOR UPDATE SKIP LOCKED)
               RETURNING "id", "sequence", "name", "data", "repositoryId", "status", "outcome", "logFilePath", "queuedAt", "start", "end""#,
            vec![Arg::Text(js::now_iso())],
        )
        .await
    }
}

async fn insert_queued(
    tx: &mut sqlx::Transaction<'static, sqlx::Postgres>,
    job: &Value,
) -> FutoResult<Option<Value>> {
    query_json_one(
        &mut **tx,
        r#"INSERT INTO futo_backups_jobs ("id", "name", "repositoryId", "data", "status", "logFilePath")
           VALUES ($1::uuid, $2::futo_backups_job_name_enum, $3, $4, 'queued', $5)
           RETURNING "id", "sequence", "name", "data", "repositoryId", "status", "outcome", "logFilePath", "queuedAt", "start", "end""#,
        vec![
            Arg::Text(job_field(job, "id")),
            Arg::Text(job_field(job, "name")),
            Arg::Text(job_field(job, "repositoryId")),
            Arg::Json(job.get("data").cloned().unwrap_or(Value::Null)),
            Arg::Text(job_field(job, "logFilePath")),
        ],
    )
    .await
}
