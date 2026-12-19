use chrono::{DateTime, Utc};
use sqlx::PgExecutor;
use uuid::Uuid;

macro_rules! passkey_columns {
    () => {
        r#""id", "name", "userId", "credentialId", "transports", "createdAt", "updatedAt", "usedAt""#
    };
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct PasskeyRow {
    pub id: Uuid,
    pub name: Option<String>,
    #[sqlx(rename = "userId")]
    pub user_id: Uuid,
    #[sqlx(rename = "credentialId")]
    pub credential_id: String,
    pub transports: Vec<String>,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[sqlx(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
    #[sqlx(rename = "usedAt")]
    pub used_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct PasskeyCredentialRow {
    pub id: Uuid,
    #[sqlx(rename = "userId")]
    pub user_id: Uuid,
    #[sqlx(rename = "credentialId")]
    pub credential_id: String,
    #[sqlx(rename = "publicKey")]
    pub public_key: Vec<u8>,
    pub counter: i64,
    pub transports: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct NewPasskey<'a> {
    pub user_id: Uuid,
    pub name: &'a str,
    pub credential_id: &'a str,
    pub public_key: &'a [u8],
    pub counter: i64,
    pub transports: &'a [String],
    pub backed_up: bool,
    pub device_type: &'a str,
}

pub async fn create(
    executor: impl PgExecutor<'_>,
    dto: &NewPasskey<'_>,
) -> Result<PasskeyRow, sqlx::Error> {
    sqlx::query_as(concat!(r#"insert into "passkey" ("userId", "name", "credentialId", "publicKey", "counter", "transports", "backedUp", "deviceType") values ($1, $2, $3, $4, $5, $6, $7, $8) returning "#, passkey_columns!()))
    .bind(dto.user_id)
    .bind(dto.name)
    .bind(dto.credential_id)
    .bind(dto.public_key)
    .bind(dto.counter)
    .bind(dto.transports)
    .bind(dto.backed_up)
    .bind(dto.device_type)
    .fetch_one(executor)
    .await
}

pub async fn update_name(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    name: Option<&str>,
) -> Result<PasskeyRow, sqlx::Error> {
    sqlx::query_as(concat!(
        r#"update "passkey" set "name" = $2 where "id" = $1::uuid returning "#,
        passkey_columns!()
    ))
    .bind(id)
    .bind(name)
    .fetch_one(executor)
    .await
}

pub async fn update_usage(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    counter: i64,
    used_at: DateTime<Utc>,
) -> Result<PasskeyRow, sqlx::Error> {
    sqlx::query_as(concat!(
        r#"update "passkey" set "counter" = $2, "usedAt" = $3 where "id" = $1::uuid returning "#,
        passkey_columns!()
    ))
    .bind(id)
    .bind(counter)
    .bind(used_at)
    .fetch_one(executor)
    .await
}

pub async fn delete(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(r#"delete from "passkey" where "id" = $1::uuid"#)
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn get_by_credential_id(
    executor: impl PgExecutor<'_>,
    credential_id: &str,
) -> Result<Option<PasskeyCredentialRow>, sqlx::Error> {
    sqlx::query_as(r#"select * from "passkey" where "credentialId" = $1"#)
        .bind(credential_id)
        .fetch_optional(executor)
        .await
}

pub async fn get(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<PasskeyRow>, sqlx::Error> {
    sqlx::query_as(concat!(
        r#"select "#,
        passkey_columns!(),
        r#" from "passkey" where "id" = $1::uuid"#
    ))
    .bind(id)
    .fetch_optional(executor)
    .await
}

pub async fn search(
    executor: impl PgExecutor<'_>,
    id: Option<Uuid>,
    user_id: Option<Uuid>,
) -> Result<Vec<PasskeyRow>, sqlx::Error> {
    sqlx::query_as(concat!(r#"select "#, passkey_columns!(), r#" from "passkey" where ($1::uuid is null or "id" = $1::uuid) and ($2::uuid is null or "userId" = $2) order by "createdAt" desc"#))
    .bind(id)
    .bind(user_id)
    .fetch_all(executor)
    .await
}
