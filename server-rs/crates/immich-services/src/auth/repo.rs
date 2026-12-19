use chrono::{DateTime, Utc};
use sqlx::PgPool;
use sqlx::types::Json;
use uuid::Uuid;

use super::AuthUser;

const SHARED_LINK_TYPE_INDIVIDUAL: &str = "INDIVIDUAL";

#[derive(Debug, sqlx::FromRow)]
pub struct SessionRow {
    pub id: Uuid,
    #[sqlx(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
    #[sqlx(rename = "pinExpiresAt")]
    pub pin_expires_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "appVersion")]
    pub app_version: Option<String>,
    pub user: Option<Json<AuthUser>>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct ApiKeyRow {
    pub id: Uuid,
    pub permissions: Vec<String>,
    pub user: Option<Json<AuthUser>>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct SharedLinkRow {
    pub id: Uuid,
    #[sqlx(rename = "userId")]
    pub user_id: Uuid,
    #[sqlx(rename = "albumId")]
    pub album_id: Option<Uuid>,
    #[sqlx(rename = "expiresAt")]
    pub expires_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "showExif")]
    pub show_exif: bool,
    #[sqlx(rename = "allowUpload")]
    pub allow_upload: bool,
    #[sqlx(rename = "allowDownload")]
    pub allow_download: bool,
    pub password: Option<String>,
    pub user: Option<Json<AuthUser>>,
}

const SESSION_BY_TOKEN: &str = r#"
select
  "session"."id",
  "session"."updatedAt",
  "session"."pinExpiresAt",
  "session"."appVersion",
  (
    select
      to_json(obj)
    from
      (
        select
          "user"."id",
          "user"."name",
          "user"."email",
          "user"."isAdmin",
          "user"."quotaUsageInBytes",
          "user"."quotaSizeInBytes"
        from
          "user"
        where
          "user"."id" = "session"."userId"
          and "user"."deletedAt" is null
      ) as obj
  ) as "user"
from
  "session"
where
  "session"."token" = $1
  and (
    "session"."expiresAt" is null
    or "session"."expiresAt" > $2
  )
"#;

const API_KEY_BY_KEY: &str = r#"
select
  "api_key"."id",
  "api_key"."permissions",
  (
    select
      to_json(obj)
    from
      (
        select
          "user"."id",
          "user"."name",
          "user"."email",
          "user"."isAdmin",
          "user"."quotaUsageInBytes",
          "user"."quotaSizeInBytes"
        from
          "user"
        where
          "user"."id" = "api_key"."userId"
          and "user"."deletedAt" is null
      ) as obj
  ) as "user"
from
  "api_key"
where
  "api_key"."key" = $1
"#;

const SHARED_LINK_SELECT: &str = r#"
select
  "shared_link"."id",
  "shared_link"."userId",
  "shared_link"."albumId",
  "shared_link"."expiresAt",
  "shared_link"."showExif",
  "shared_link"."allowUpload",
  "shared_link"."allowDownload",
  "shared_link"."password",
  (
    select
      to_json(obj)
    from
      (
        select
          "user"."id",
          "user"."name",
          "user"."email",
          "user"."isAdmin",
          "user"."quotaUsageInBytes",
          "user"."quotaSizeInBytes"
        from
          "user"
        where
          "user"."id" = "shared_link"."userId"
      ) as obj
  ) as "user"
from
  "shared_link"
  left join "album" on "album"."id" = "shared_link"."albumId"
where
  "album"."deletedAt" is null
  and (
    "shared_link"."type" = $1
    or "album"."id" is not null
  )
"#;

pub async fn session_by_token(
    pool: &PgPool,
    token: &[u8],
    now: DateTime<Utc>,
) -> Result<Option<SessionRow>, sqlx::Error> {
    sqlx::query_as(SESSION_BY_TOKEN)
        .bind(token)
        .bind(now)
        .fetch_optional(pool)
        .await
}

pub async fn touch_session(
    pool: &PgPool,
    id: Uuid,
    updated_at: DateTime<Utc>,
    app_version: Option<&str>,
    device_os: &str,
    device_type: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"update "session" set "id" = $1, "updatedAt" = $2, "appVersion" = $3, "deviceOS" = $4, "deviceType" = $5 where "session"."id" = $1"#,
    )
    .bind(id)
    .bind(updated_at)
    .bind(app_version)
    .bind(device_os)
    .bind(device_type)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn set_pin_expires_at(
    pool: &PgPool,
    id: Uuid,
    pin_expires_at: Option<DateTime<Utc>>,
) -> Result<(), sqlx::Error> {
    sqlx::query(r#"update "session" set "pinExpiresAt" = $2 where "session"."id" = $1"#)
        .bind(id)
        .bind(pin_expires_at)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn api_key_by_key(pool: &PgPool, key: &[u8]) -> Result<Option<ApiKeyRow>, sqlx::Error> {
    sqlx::query_as(API_KEY_BY_KEY)
        .bind(key)
        .fetch_optional(pool)
        .await
}

pub async fn shared_link_by_key(
    pool: &PgPool,
    key: &[u8],
) -> Result<Option<SharedLinkRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        r#"{SHARED_LINK_SELECT} and "shared_link"."key" = $2"#
    )))
    .bind(SHARED_LINK_TYPE_INDIVIDUAL)
    .bind(key)
    .fetch_optional(pool)
    .await
}

pub async fn shared_link_by_slug(
    pool: &PgPool,
    slug: &str,
) -> Result<Option<SharedLinkRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        r#"{SHARED_LINK_SELECT} and "shared_link"."slug" = $2"#
    )))
    .bind(SHARED_LINK_TYPE_INDIVIDUAL)
    .bind(slug)
    .fetch_optional(pool)
    .await
}

pub async fn system_metadata(
    pool: &PgPool,
    key: &str,
) -> Result<Option<serde_json::Value>, sqlx::Error> {
    let row: Option<(Json<serde_json::Value>,)> =
        sqlx::query_as(r#"select "value" from "system_metadata" where "key" = $1"#)
            .bind(key)
            .fetch_optional(pool)
            .await?;
    Ok(row.map(|(value,)| value.0))
}
