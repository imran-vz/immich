use chrono::{DateTime, Utc};
use sqlx::PgExecutor;
use uuid::Uuid;

pub const TYPE_PASSKEY_REGISTRATION: &str = "PasskeyRegistration";
pub const TYPE_PASSKEY_AUTHENTICATION: &str = "PasskeyAuthentication";

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ConsumedChallengeRow {
    pub id: Uuid,
    #[sqlx(rename = "userId")]
    pub user_id: Option<Uuid>,
}

#[derive(Debug, Clone)]
pub struct NewAuthChallenge<'a> {
    pub challenge_type: &'a str,
    pub challenge: &'a str,
    pub user_id: Option<Uuid>,
    pub code_challenge: Option<&'a str>,
    pub expires_at: DateTime<Utc>,
}

pub async fn create(
    executor: impl PgExecutor<'_>,
    dto: &NewAuthChallenge<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"insert into "auth_challenge" ("type", "challenge", "userId", "codeChallenge", "expiresAt") values ($1, $2, $3, $4, $5)"#,
    )
    .bind(dto.challenge_type)
    .bind(dto.challenge)
    .bind(dto.user_id)
    .bind(dto.code_challenge)
    .bind(dto.expires_at)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn consume(
    executor: impl PgExecutor<'_>,
    challenge_type: &str,
    challenge: &str,
    code_challenge: Option<&str>,
    now: DateTime<Utc>,
) -> Result<Option<ConsumedChallengeRow>, sqlx::Error> {
    sqlx::query_as(
        r#"delete from "auth_challenge" where "challenge" = $1 and "type" = $2 and "codeChallenge" is not distinct from $3 and "expiresAt" > $4 returning "id", "userId""#,
    )
    .bind(challenge)
    .bind(challenge_type)
    .bind(code_challenge)
    .bind(now)
    .fetch_optional(executor)
    .await
}

pub async fn delete_expired(
    executor: impl PgExecutor<'_>,
    now: DateTime<Utc>,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(r#"delete from "auth_challenge" where "expiresAt" <= $1"#)
        .bind(now)
        .execute(executor)
        .await?;
    Ok(result.rows_affected())
}
