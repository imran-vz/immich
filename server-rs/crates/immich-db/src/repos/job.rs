use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::types::Json;

pub const NOTIFY_CHANNEL: &str = "immich_rs_job";

pub const STATE_WAITING: &str = "waiting";
pub const STATE_DELAYED: &str = "delayed";
pub const STATE_ACTIVE: &str = "active";
pub const STATE_COMPLETED: &str = "completed";
pub const STATE_FAILED: &str = "failed";

#[derive(Debug, Clone, PartialEq)]
pub struct JobInsert {
    pub queue: &'static str,
    pub name: &'static str,
    pub data: Value,
    pub priority: i32,
    pub delay_ms: i64,
    pub job_key: Option<String>,
    pub dedup_key: Option<String>,
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct JobRow {
    pub id: i64,
    pub queue: String,
    pub name: String,
    pub data: Json<Value>,
    pub state: String,
    pub priority: i32,
    pub run_at: DateTime<Utc>,
    pub job_key: Option<String>,
    pub dedup_key: Option<String>,
    pub created_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub finished_at: Option<DateTime<Utc>>,
    pub error: Option<String>,
    pub crashes: i32,
    pub retries: i32,
}

impl JobRow {
    pub fn job_id(&self) -> String {
        self.job_key.clone().unwrap_or_else(|| self.id.to_string())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoveOutcome {
    Removed,
    NotFound,
    Locked,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct QueuedCount {
    pub queue: String,
    pub count: i64,
}

pub async fn queue_all(
    executor: impl sqlx::PgExecutor<'_>,
    jobs: &[JobInsert],
) -> Result<Vec<QueuedCount>, sqlx::Error> {
    if jobs.is_empty() {
        return Ok(Vec::new());
    }
    let mut queues = Vec::with_capacity(jobs.len());
    let mut names = Vec::with_capacity(jobs.len());
    let mut data = Vec::with_capacity(jobs.len());
    let mut priorities = Vec::with_capacity(jobs.len());
    let mut delays = Vec::with_capacity(jobs.len());
    let mut job_keys = Vec::with_capacity(jobs.len());
    let mut dedup_keys = Vec::with_capacity(jobs.len());
    for job in jobs {
        queues.push(job.queue);
        names.push(job.name);
        data.push(Json(&job.data));
        priorities.push(job.priority);
        delays.push(job.delay_ms);
        job_keys.push(job.job_key.as_deref());
        dedup_keys.push(job.dedup_key.as_deref());
    }
    sqlx::query_as(
        r#"
        with "input" as (
          select *
          from unnest($1::text[], $2::text[], $3::jsonb[], $4::int4[], $5::int8[], $6::text[], $7::text[])
            with ordinality as t("queue", "name", "data", "priority", "delay_ms", "job_key", "dedup_key", "ord")
        ),
        "inserted" as (
          insert into immich_rs.job ("queue", "name", "data", "state", "priority", "run_at", "job_key", "dedup_key")
          select
            "queue",
            "name",
            "data",
            case when "delay_ms" > 0 then 'delayed' else 'waiting' end,
            "priority",
            now() + greatest("delay_ms", 0) * interval '1 millisecond',
            "job_key",
            "dedup_key"
          from "input"
          order by "ord"
          on conflict do nothing
          returning "queue"
        ),
        "counts" as (
          select "queue", count(*)::int8 as "count" from "inserted" group by "queue"
        )
        select "queue", "count", pg_notify('immich_rs_job', "queue")::text as "notified"
        from "counts"
        order by "queue"
        "#,
    )
    .bind(queues)
    .bind(names)
    .bind(data)
    .bind(priorities)
    .bind(delays)
    .bind(job_keys)
    .bind(dedup_keys)
    .fetch_all(executor)
    .await
}

pub async fn get_job(
    executor: impl sqlx::PgExecutor<'_>,
    queue: &str,
    job_id: &str,
) -> Result<Option<JobRow>, sqlx::Error> {
    sqlx::query_as(
        r#"
        select *
        from immich_rs.job
        where "queue" = $1
          and ("job_key" = $2 or ("job_key" is null and "id"::text = $2))
        "#,
    )
    .bind(queue)
    .bind(job_id)
    .fetch_optional(executor)
    .await
}

pub async fn remove_job(
    executor: impl sqlx::PgExecutor<'_>,
    queue: &str,
    job_id: &str,
) -> Result<RemoveOutcome, sqlx::Error> {
    let (removed, locked): (bool, bool) = sqlx::query_as(
        r#"
        with "deleted" as (
          delete from immich_rs.job
          where "queue" = $1
            and ("job_key" = $2 or ("job_key" is null and "id"::text = $2))
            and "state" <> 'active'
          returning "id"
        )
        select
          exists (select 1 from "deleted"),
          exists (
            select 1 from immich_rs.job
            where "queue" = $1
              and ("job_key" = $2 or ("job_key" is null and "id"::text = $2))
              and "state" = 'active'
          )
        "#,
    )
    .bind(queue)
    .bind(job_id)
    .fetch_one(executor)
    .await?;
    Ok(if removed {
        RemoveOutcome::Removed
    } else if locked {
        RemoveOutcome::Locked
    } else {
        RemoveOutcome::NotFound
    })
}

pub async fn is_paused(
    executor: impl sqlx::PgExecutor<'_>,
    queue: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        r#"select coalesce((select "is_paused" from immich_rs.queue_state where "queue" = $1), false)"#,
    )
    .bind(queue)
    .fetch_one(executor)
    .await
}

pub async fn set_paused(
    executor: impl sqlx::PgExecutor<'_>,
    queue: &str,
    paused: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into immich_rs.queue_state ("queue", "is_paused", "updated_at")
        values ($1, $2, now())
        on conflict ("queue") do update set "is_paused" = excluded."is_paused", "updated_at" = now()
        "#,
    )
    .bind(queue)
    .bind(paused)
    .execute(executor)
    .await?;
    Ok(())
}

pub const CLEAN_BATCH_SIZE: i64 = 1000;
pub const SEARCH_LIMIT: i64 = 1001;

#[derive(Debug, Clone, Default, PartialEq, Eq, sqlx::FromRow)]
pub struct JobCounts {
    pub queue: String,
    pub active: i64,
    pub completed: i64,
    pub failed: i64,
    pub delayed: i64,
    pub waiting: i64,
    pub is_paused: bool,
}

pub async fn notify(executor: impl sqlx::PgExecutor<'_>, queue: &str) -> Result<(), sqlx::Error> {
    sqlx::query("select pg_notify('immich_rs_job', $1)::text")
        .bind(queue)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn get_job_counts(
    executor: impl sqlx::PgExecutor<'_>,
    queues: &[&str],
) -> Result<Vec<JobCounts>, sqlx::Error> {
    sqlx::query_as(
        r#"
        select
          "q"."queue",
          count(*) filter (where "j"."state" = 'active')::int8 as "active",
          count(*) filter (where "j"."state" = 'completed')::int8 as "completed",
          count(*) filter (where "j"."state" = 'failed')::int8 as "failed",
          count(*) filter (where "j"."state" = 'delayed')::int8 as "delayed",
          count(*) filter (where "j"."state" = 'waiting' and "j"."priority" = 0)::int8 as "waiting",
          coalesce(bool_or("s"."is_paused"), false) as "is_paused"
        from unnest($1::text[]) with ordinality as "q"("queue", "ord")
        left join immich_rs.job "j" on "j"."queue" = "q"."queue"
        left join immich_rs.queue_state "s" on "s"."queue" = "q"."queue"
        group by "q"."queue", "q"."ord"
        order by "q"."ord"
        "#,
    )
    .bind(queues)
    .fetch_all(executor)
    .await
}

pub async fn is_active(
    executor: impl sqlx::PgExecutor<'_>,
    queue: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        r#"select exists (select 1 from immich_rs.job where "queue" = $1 and "state" = 'active')"#,
    )
    .bind(queue)
    .fetch_one(executor)
    .await
}

pub async fn pause(executor: impl sqlx::PgExecutor<'_>, queue: &str) -> Result<(), sqlx::Error> {
    set_paused(executor, queue, true).await
}

pub async fn resume(executor: impl sqlx::PgExecutor<'_>, queue: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        with "updated" as (
          insert into immich_rs.queue_state ("queue", "is_paused", "updated_at")
          values ($1, false, now())
          on conflict ("queue") do update set "is_paused" = false, "updated_at" = now()
          returning "queue"
        )
        select pg_notify('immich_rs_job', "queue")::text from "updated"
        "#,
    )
    .bind(queue)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn drain(executor: impl sqlx::PgExecutor<'_>, queue: &str) -> Result<u64, sqlx::Error> {
    let result =
        sqlx::query(r#"delete from immich_rs.job where "queue" = $1 and "state" = 'waiting'"#)
            .bind(queue)
            .execute(executor)
            .await?;
    Ok(result.rows_affected())
}

pub async fn clean_failed_batch(
    executor: impl sqlx::PgExecutor<'_>,
    queue: &str,
    limit: i64,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        r#"
        delete from immich_rs.job
        where "id" in (
          select "id" from immich_rs.job
          where "queue" = $1 and "state" = 'failed'
          order by "id"
          limit $2
        )
        "#,
    )
    .bind(queue)
    .bind(limit)
    .execute(executor)
    .await?;
    Ok(result.rows_affected())
}

pub async fn search_jobs(
    executor: impl sqlx::PgExecutor<'_>,
    queue: &str,
    states: &[&str],
    limit: i64,
) -> Result<Vec<JobRow>, sqlx::Error> {
    sqlx::query_as(
        r#"
        select "j".*
        from unnest($2::text[]) with ordinality as "s"("state", "ord")
        cross join lateral (
          select *
          from immich_rs.job
          where "queue" = $1
            and "state" = "s"."state"
            and ("s"."state" <> 'waiting' or "priority" = 0)
          order by "id" desc
          limit $3
        ) "j"
        order by "s"."ord", "j"."id" desc
        "#,
    )
    .bind(queue)
    .bind(states)
    .bind(limit)
    .fetch_all(executor)
    .await
}

pub async fn promote_delayed(
    executor: impl sqlx::PgExecutor<'_>,
    queue: &str,
) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar(
        r#"
        with "promoted" as (
          update immich_rs.job set "state" = 'waiting'
          where "queue" = $1 and "state" = 'delayed' and "run_at" <= now()
          returning "id"
        )
        select (
          select ceil(extract(epoch from (min("run_at") - now())) * 1000)::int8
          from immich_rs.job
          where "queue" = $1 and "state" = 'delayed' and "run_at" > now()
        )
        from (select count(*) from "promoted") as "done"
        "#,
    )
    .bind(queue)
    .fetch_one(executor)
    .await
}

pub async fn fetch_next(
    executor: impl sqlx::PgExecutor<'_>,
    queue: &str,
    limit: i64,
) -> Result<Vec<JobRow>, sqlx::Error> {
    let mut rows: Vec<JobRow> = sqlx::query_as(
        r#"
        with "next" as (
          select "id"
          from immich_rs.job
          where "queue" = $1
            and "state" in ('waiting', 'delayed')
            and "run_at" <= now()
            and not exists (
              select 1 from immich_rs.queue_state
              where immich_rs.queue_state."queue" = $1 and immich_rs.queue_state."is_paused"
            )
          order by "priority", "run_at", "id"
          limit $2
          for update skip locked
        )
        update immich_rs.job
        set "state" = 'active', "started_at" = now(), "finished_at" = null, "error" = null
        from "next"
        where immich_rs.job."id" = "next"."id"
        returning immich_rs.job.*
        "#,
    )
    .bind(queue)
    .bind(limit)
    .fetch_all(executor)
    .await?;
    rows.sort_by(|left, right| {
        (left.priority, left.run_at, left.id).cmp(&(right.priority, right.run_at, right.id))
    });
    Ok(rows)
}

pub async fn complete(executor: impl sqlx::PgExecutor<'_>, id: i64) -> Result<(), sqlx::Error> {
    sqlx::query(r#"delete from immich_rs.job where "id" = $1"#)
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn fail(
    executor: impl sqlx::PgExecutor<'_>,
    id: i64,
    error: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        update immich_rs.job
        set "state" = 'failed', "error" = $2, "finished_at" = now()
        where "id" = $1
        "#,
    )
    .bind(id)
    .bind(error)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn retry_later(
    executor: impl sqlx::PgExecutor<'_>,
    id: i64,
    error: &str,
    delay_ms: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        update immich_rs.job
        set
          "state" = 'delayed',
          "run_at" = now() + greatest($3::int8, 0) * interval '1 millisecond',
          "started_at" = null,
          "error" = $2,
          "retries" = "retries" + 1
        where "id" = $1
        "#,
    )
    .bind(id)
    .bind(error)
    .bind(delay_ms)
    .execute(executor)
    .await?;
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct CrashedJob {
    pub id: i64,
    pub queue: String,
    pub name: String,
    pub gave_up: bool,
}

pub async fn recover_crashed(
    executor: impl sqlx::PgExecutor<'_>,
    max_crashes: i32,
) -> Result<Vec<CrashedJob>, sqlx::Error> {
    sqlx::query_as(
        r#"
        update immich_rs.job
        set
          "crashes" = "crashes" + 1,
          "state" = case
            when "crashes" + 1 >= $1 then 'failed'
            when "run_at" > now() then 'delayed'
            else 'waiting'
          end,
          "started_at" = case when "crashes" + 1 >= $1 then "started_at" end,
          "finished_at" = case when "crashes" + 1 >= $1 then now() end,
          "error" = case
            when "crashes" + 1 >= $1
            then 'The server stopped unexpectedly ' || ("crashes" + 1) || ' times while this job was running'
          end
        where "state" = 'active'
        returning "id", "queue", "name", "state" = 'failed' as "gave_up"
        "#,
    )
    .bind(max_crashes)
    .fetch_all(executor)
    .await
}

pub async fn requeue_active(
    executor: impl sqlx::PgExecutor<'_>,
    ids: &[i64],
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(
        r#"
        with "requeued" as (
          update immich_rs.job
          set
            "state" = case when "run_at" > now() then 'delayed' else 'waiting' end,
            "started_at" = null
          where "state" = 'active' and "id" = any($1::int8[])
          returning "queue"
        )
        select distinct "queue" from "requeued" order by "queue"
        "#,
    )
    .bind(ids)
    .fetch_all(executor)
    .await
}
