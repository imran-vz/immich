use chrono::{DateTime, Utc};
use sqlx::{AssertSqlSafe, PgExecutor, PgPool};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct CheckpointRow {
    pub r#type: String,
    pub ack: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckpointInsert {
    pub session_id: Uuid,
    pub r#type: String,
    pub ack: String,
}

pub async fn get_all(
    executor: impl PgExecutor<'_>,
    session_id: Uuid,
) -> Result<Vec<CheckpointRow>, sqlx::Error> {
    sqlx::query_as(r#"select "type", "ack" from "session_sync_checkpoint" where "sessionId" = $1"#)
        .bind(session_id)
        .fetch_all(executor)
        .await
}

pub async fn get_pending_resets(
    executor: impl PgExecutor<'_>,
    session_id: Uuid,
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(
        r#"select "type" from "session_sync_checkpoint" where "sessionId" = $1 and "isPendingReset" = true"#,
    )
    .bind(session_id)
    .fetch_all(executor)
    .await
}

pub async fn get_oldest(
    executor: impl PgExecutor<'_>,
    session_id: Uuid,
) -> Result<Option<DateTime<Utc>>, sqlx::Error> {
    sqlx::query_scalar(
        r#"select "createdAt" from "session_sync_checkpoint" where "sessionId" = $1 order by "createdAt" asc limit $2"#,
    )
    .bind(session_id)
    .bind(1_i64)
    .fetch_optional(executor)
    .await
}

pub async fn upsert_all(
    executor: impl PgExecutor<'_>,
    items: &[CheckpointInsert],
) -> Result<(), sqlx::Error> {
    if items.is_empty() {
        sqlx::raw_sql(
            r#"insert into "session_sync_checkpoint" values on conflict ("sessionId", "type") do update set "ack" = "excluded"."ack""#,
        )
        .execute(executor)
        .await?;
        return Ok(());
    }
    let session_ids: Vec<Uuid> = items.iter().map(|item| item.session_id).collect();
    let types: Vec<String> = items.iter().map(|item| item.r#type.clone()).collect();
    let acks: Vec<String> = items.iter().map(|item| item.ack.clone()).collect();
    sqlx::query(
        r#"insert into "session_sync_checkpoint" ("sessionId", "type", "ack")
select "sessionId", "type", "ack" from unnest($1::uuid[], $2::varchar[], $3::varchar[]) with ordinality as t("sessionId", "type", "ack", "position")
order by "position"
on conflict ("sessionId", "type") do update set "ack" = "excluded"."ack""#,
    )
    .bind(session_ids)
    .bind(types)
    .bind(acks)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn delete_all(
    executor: impl PgExecutor<'_>,
    session_id: Uuid,
    types: Option<&[String]>,
) -> Result<(), sqlx::Error> {
    match types {
        None => {
            sqlx::query(r#"delete from "session_sync_checkpoint" where "sessionId" = $1"#)
                .bind(session_id)
                .execute(executor)
                .await?;
        }
        Some([]) => {
            sqlx::query(
                r#"delete from "session_sync_checkpoint" where "sessionId" = $1 and "type" in ()"#,
            )
            .bind(session_id)
            .execute(executor)
            .await?;
        }
        Some(types) => {
            let placeholders: Vec<String> = (0..types.len())
                .map(|index| format!("${}", index + 2))
                .collect();
            let sql = format!(
                r#"delete from "session_sync_checkpoint" where "sessionId" = $1 and "type" in ({})"#,
                placeholders.join(", ")
            );
            let mut query = sqlx::query(AssertSqlSafe(sql)).bind(session_id);
            for item in types {
                query = query.bind(item.as_str());
            }
            query.execute(executor).await?;
        }
    }
    Ok(())
}

pub async fn delete_pending_reset(
    executor: impl PgExecutor<'_>,
    session_id: Uuid,
    r#type: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"delete from "session_sync_checkpoint" where "sessionId" = $1 and "type" = $2 and "isPendingReset" = true"#,
    )
    .bind(session_id)
    .bind(r#type)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn get_max_ack(executor: impl PgExecutor<'_>) -> Result<String, sqlx::Error> {
    sqlx::query_scalar(
        r#"select
  left(
    immich_uuid_v7 (
      least(now(), min(activity.xact_start)) - interval '1 millisecond'
    )::text,
    13
  ) || '-7000-8000-000000000000' as "maxAckId"
from
  pg_locks as locks
  inner join pg_class as class on class.oid = locks.relation
  inner join pg_stat_activity as activity on activity.pid = locks.pid
where
  locks.mode = 'RowExclusiveLock'
  and class.relkind = 'r'
  and class.relname != 'session_sync_checkpoint'
  and activity.datname = current_database()"#,
    )
    .fetch_one(executor)
    .await
}

pub async fn get_now(executor: impl PgExecutor<'_>) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(r#"select immich_uuid_v7 (now() - interval '1 millisecond') as "nowId""#)
        .fetch_one(executor)
        .await
}

pub async fn is_pending_sync_reset(
    executor: impl PgExecutor<'_>,
    session_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let value: Option<bool> =
        sqlx::query_scalar(r#"select "isPendingSyncReset" from "session" where "id" = $1"#)
            .bind(session_id)
            .fetch_optional(executor)
            .await?;
    Ok(value.unwrap_or(false))
}

pub async fn reset_sync_progress(pool: &PgPool, session_id: Uuid) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query(r#"update "session" set "isPendingSyncReset" = false where "id" = $1"#)
        .bind(session_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(r#"delete from "session_sync_checkpoint" where "sessionId" = $1"#)
        .bind(session_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await
}
