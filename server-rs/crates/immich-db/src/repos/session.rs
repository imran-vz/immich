use chrono::{DateTime, Utc};
use sqlx::PgExecutor;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct SessionRow {
    pub id: Uuid,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[sqlx(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
    #[sqlx(rename = "expiresAt")]
    pub expires_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "userId")]
    pub user_id: Uuid,
    #[sqlx(rename = "parentId")]
    pub parent_id: Option<Uuid>,
    #[sqlx(rename = "deviceType")]
    pub device_type: String,
    #[sqlx(rename = "deviceOS")]
    pub device_os: String,
    #[sqlx(rename = "appVersion")]
    pub app_version: Option<String>,
    #[sqlx(rename = "isPendingSyncReset")]
    pub is_pending_sync_reset: bool,
    #[sqlx(rename = "pinExpiresAt")]
    pub pin_expires_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "oauthSid")]
    pub oauth_sid: Option<String>,
    #[sqlx(rename = "oauthBearerToken")]
    pub oauth_bearer_token: Option<String>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct SessionGetRow {
    pub id: Uuid,
    #[sqlx(rename = "expiresAt")]
    pub expires_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "pinExpiresAt")]
    pub pin_expires_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "oauthBearerToken")]
    pub oauth_bearer_token: Option<String>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct SessionCleanupRow {
    pub id: Uuid,
    #[sqlx(rename = "deviceOS")]
    pub device_os: String,
    #[sqlx(rename = "deviceType")]
    pub device_type: String,
}

#[derive(Debug, Clone, Default)]
pub struct NewSession<'a> {
    pub token: &'a [u8],
    pub user_id: Uuid,
    pub parent_id: Option<Uuid>,
    pub expires_at: Option<DateTime<Utc>>,
    pub device_type: Option<&'a str>,
    pub device_os: Option<&'a str>,
    pub app_version: Option<&'a str>,
    pub oauth_sid: Option<&'a str>,
    pub oauth_bearer_token: Option<&'a str>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct AuthCodeRow {
    pub id: Uuid,
    #[sqlx(rename = "userId")]
    pub user_id: Option<Uuid>,
}

pub async fn cleanup(
    executor: impl PgExecutor<'_>,
    now: DateTime<Utc>,
    stale_before: DateTime<Utc>,
) -> Result<Vec<SessionCleanupRow>, sqlx::Error> {
    sqlx::query_as(
        r#"delete from "session" where ("updatedAt" <= $1 or ("expiresAt" is not null and "expiresAt" <= $2)) returning "id", "deviceOS", "deviceType""#,
    )
    .bind(stale_before)
    .bind(now)
    .fetch_all(executor)
    .await
}

pub async fn get(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<SessionGetRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select "id", "expiresAt", "pinExpiresAt", "oauthBearerToken" from "session" where "id" = $1"#,
    )
    .bind(id)
    .fetch_optional(executor)
    .await
}

pub async fn get_by_user_id(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    now: DateTime<Utc>,
) -> Result<Vec<SessionRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select "session".* from "session" inner join "user" on "user"."id" = "session"."userId" and "user"."deletedAt" is null where "session"."userId" = $1 and ("session"."expiresAt" is null or "session"."expiresAt" > $2) order by "session"."updatedAt" desc, "session"."createdAt" desc"#,
    )
    .bind(user_id)
    .bind(now)
    .fetch_all(executor)
    .await
}

pub async fn create(
    executor: impl PgExecutor<'_>,
    session: &NewSession<'_>,
) -> Result<SessionRow, sqlx::Error> {
    sqlx::query_as(
        r#"insert into "session" ("token", "userId", "parentId", "expiresAt", "deviceType", "deviceOS", "appVersion", "oauthSid", "oauthBearerToken") values ($1, $2, $3, $4, coalesce($5, ''), coalesce($6, ''), $7, $8, $9) returning *"#,
    )
    .bind(session.token)
    .bind(session.user_id)
    .bind(session.parent_id)
    .bind(session.expires_at)
    .bind(session.device_type)
    .bind(session.device_os)
    .bind(session.app_version)
    .bind(session.oauth_sid)
    .bind(session.oauth_bearer_token)
    .fetch_one(executor)
    .await
}

pub async fn update_pin_expires_at(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    pin_expires_at: Option<DateTime<Utc>>,
) -> Result<SessionRow, sqlx::Error> {
    sqlx::query_as(
        r#"update "session" set "pinExpiresAt" = $2 where "session"."id" = $1 returning *"#,
    )
    .bind(id)
    .bind(pin_expires_at)
    .fetch_one(executor)
    .await
}

pub async fn update_is_pending_sync_reset(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    is_pending_sync_reset: bool,
) -> Result<SessionRow, sqlx::Error> {
    sqlx::query_as(
        r#"update "session" set "isPendingSyncReset" = $2 where "session"."id" = $1 returning *"#,
    )
    .bind(id)
    .bind(is_pending_sync_reset)
    .fetch_one(executor)
    .await
}

pub async fn delete(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(r#"delete from "session" where "id" = $1::uuid"#)
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn invalidate_all(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    exclude_id: Option<Uuid>,
) -> Result<(), sqlx::Error> {
    match exclude_id {
        Some(exclude_id) => {
            sqlx::query(r#"delete from "session" where "userId" = $1 and "id" != $2"#)
                .bind(user_id)
                .bind(exclude_id)
                .execute(executor)
                .await?
        }
        None => {
            sqlx::query(r#"delete from "session" where "userId" = $1"#)
                .bind(user_id)
                .execute(executor)
                .await?
        }
    };
    Ok(())
}

pub async fn lock_all(executor: impl PgExecutor<'_>, user_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(r#"update "session" set "pinExpiresAt" = null where "userId" = $1"#)
        .bind(user_id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn create_app_login_code(
    executor: impl PgExecutor<'_>,
    challenge: &str,
    user_id: Uuid,
    code_challenge: &str,
    expires_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"insert into "auth_challenge" ("type", "challenge", "userId", "codeChallenge", "expiresAt") values ('AppLogin', $1, $2, $3, $4)"#,
    )
    .bind(challenge)
    .bind(user_id)
    .bind(code_challenge)
    .bind(expires_at)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn consume_app_login_code(
    executor: impl PgExecutor<'_>,
    challenge: &str,
    code_challenge: &str,
    now: DateTime<Utc>,
) -> Result<Option<AuthCodeRow>, sqlx::Error> {
    sqlx::query_as(
        r#"delete from "auth_challenge" where "challenge" = $1 and "type" = 'AppLogin' and "codeChallenge" is not distinct from $2 and "expiresAt" > $3 returning "id", "userId""#,
    )
    .bind(challenge)
    .bind(code_challenge)
    .bind(now)
    .fetch_optional(executor)
    .await
}
