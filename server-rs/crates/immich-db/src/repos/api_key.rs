use chrono::{DateTime, Utc};
use sqlx::PgExecutor;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ApiKeyRow {
    pub id: Uuid,
    pub name: String,
    #[sqlx(rename = "userId")]
    pub user_id: Uuid,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[sqlx(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
    pub permissions: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ApiKeyUpdate<'a> {
    pub name: Option<&'a str>,
    pub permissions: Option<&'a [String]>,
    pub key: Option<&'a [u8]>,
}

impl ApiKeyUpdate<'_> {
    pub fn is_empty(&self) -> bool {
        self.name.is_none() && self.permissions.is_none() && self.key.is_none()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ApiKeyUpdateError {
    #[error(transparent)]
    Sqlx(#[from] sqlx::Error),
    #[error("syntax error at or near \"where\"")]
    EmptyUpdate,
}

pub async fn create(
    executor: impl PgExecutor<'_>,
    key: &[u8],
    name: &str,
    user_id: Uuid,
    permissions: &[String],
) -> Result<ApiKeyRow, sqlx::Error> {
    sqlx::query_as(
        r#"insert into "api_key" ("key", "name", "userId", "permissions") values ($1, $2, $3, $4::character varying[]) returning "id", "name", "userId", "createdAt", "updatedAt", "permissions""#,
    )
    .bind(key)
    .bind(name)
    .bind(user_id)
    .bind(permissions)
    .fetch_one(executor)
    .await
}

pub async fn update(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    id: Uuid,
    update: &ApiKeyUpdate<'_>,
) -> Result<ApiKeyRow, ApiKeyUpdateError> {
    if update.is_empty() {
        return Err(ApiKeyUpdateError::EmptyUpdate);
    }
    let mut query = sqlx::QueryBuilder::<sqlx::Postgres>::new(r#"update "api_key" set "#);
    let mut fields = query.separated(", ");
    if let Some(name) = update.name {
        fields.push(r#""name" = "#).push_bind_unseparated(name);
    }
    if let Some(permissions) = update.permissions {
        fields
            .push(r#""permissions" = "#)
            .push_bind_unseparated(permissions)
            .push_unseparated("::character varying[]");
    }
    if let Some(key) = update.key {
        fields.push(r#""key" = "#).push_bind_unseparated(key);
    }
    query
        .push(r#" where "api_key"."userId" = "#)
        .push_bind(user_id)
        .push(r#" and "id" = "#)
        .push_bind(id)
        .push(
            r#"::uuid returning "id", "name", "userId", "createdAt", "updatedAt", "permissions""#,
        );
    let row = query.build_query_as().fetch_one(executor).await?;
    Ok(row)
}

pub async fn delete(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(r#"delete from "api_key" where "userId" = $1 and "id" = $2::uuid"#)
        .bind(user_id)
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn get_by_id(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    id: Uuid,
) -> Result<Option<ApiKeyRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select "id", "name", "userId", "createdAt", "updatedAt", "permissions" from "api_key" where "id" = $1::uuid and "userId" = $2"#,
    )
    .bind(id)
    .bind(user_id)
    .fetch_optional(executor)
    .await
}

pub async fn get_by_user_id(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
) -> Result<Vec<ApiKeyRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select "id", "name", "userId", "createdAt", "updatedAt", "permissions" from "api_key" where "userId" = $1 order by "createdAt" desc"#,
    )
    .bind(user_id)
    .fetch_all(executor)
    .await
}
