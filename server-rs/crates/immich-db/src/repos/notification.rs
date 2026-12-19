use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::types::Json;
use sqlx::{PgExecutor, Postgres, QueryBuilder};
use uuid::Uuid;

const COLUMNS: &str =
    r#""id", "createdAt", "level", "type", "title", "description", "data", "readAt""#;

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct NotificationRow {
    pub id: Uuid,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    pub level: String,
    #[sqlx(rename = "type")]
    pub notification_type: String,
    pub title: String,
    pub description: Option<String>,
    pub data: Option<Value>,
    #[sqlx(rename = "readAt")]
    pub read_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NotificationSearch {
    pub id: Option<Uuid>,
    pub level: Option<String>,
    pub notification_type: Option<String>,
    pub unread: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NewNotification {
    pub user_id: Uuid,
    pub notification_type: String,
    pub level: String,
    pub title: String,
    pub description: Option<String>,
    pub data: Option<Value>,
    pub read_at: Option<DateTime<Utc>>,
}

pub async fn search(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
    filter: &NotificationSearch,
) -> Result<Vec<NotificationRow>, sqlx::Error> {
    let mut builder = QueryBuilder::<Postgres>::new(format!(
        r#"select {COLUMNS} from "notification" where ("userId" = "#
    ));
    builder.push_bind(user_id);
    if let Some(id) = filter.id {
        builder.push(r#" and "id" = "#).push_bind(id);
    }
    if let Some(level) = &filter.level {
        builder.push(r#" and "level" = "#).push_bind(level.clone());
    }
    if let Some(notification_type) = &filter.notification_type {
        builder
            .push(r#" and "type" = "#)
            .push_bind(notification_type.clone());
    }
    if filter.unread {
        builder.push(r#" and "readAt" is null"#);
    }
    builder.push(r#") and "deletedAt" is null order by "createdAt" desc"#);
    builder.build_query_as().fetch_all(db).await
}

pub async fn create(
    db: impl PgExecutor<'_>,
    notification: &NewNotification,
) -> Result<NotificationRow, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        r#"insert into "notification" ("userId", "type", "level", "title", "description", "data", "readAt")
values ($1, $2, $3, $4, $5, $6, $7)
returning {COLUMNS}"#
    )))
    .bind(notification.user_id)
    .bind(&notification.notification_type)
    .bind(&notification.level)
    .bind(&notification.title)
    .bind(&notification.description)
    .bind(notification.data.as_ref().map(Json))
    .bind(notification.read_at)
    .fetch_one(db)
    .await
}

pub async fn get(
    db: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<NotificationRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        r#"select {COLUMNS} from "notification" where "id" = $1 and "deletedAt" is not null"#
    )))
    .bind(id)
    .fetch_optional(db)
    .await
}

pub async fn update(
    db: impl PgExecutor<'_>,
    id: Uuid,
    read_at: Option<DateTime<Utc>>,
) -> Result<Option<NotificationRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        r#"update "notification" set "readAt" = $1
where "deletedAt" is null and "id" = $2
returning {COLUMNS}"#
    )))
    .bind(read_at)
    .bind(id)
    .fetch_optional(db)
    .await
}

pub async fn update_all(
    db: impl PgExecutor<'_>,
    ids: &[Uuid],
    read_at: Option<DateTime<Utc>>,
) -> Result<(), sqlx::Error> {
    sqlx::query(r#"update "notification" set "readAt" = $1 where "id" = any($2::uuid[])"#)
        .bind(read_at)
        .bind(ids)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn delete(db: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(r#"update "notification" set "deletedAt" = now() where "id" = $1"#)
        .bind(id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn delete_all(db: impl PgExecutor<'_>, ids: &[Uuid]) -> Result<(), sqlx::Error> {
    sqlx::query(r#"update "notification" set "deletedAt" = now() where "id" = any($1::uuid[])"#)
        .bind(ids)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn get_album_thumbnail_files(
    db: impl PgExecutor<'_>,
    asset_id: Uuid,
    file_type: &str,
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(
        r#"select "asset_file"."path" from "asset_file" where "asset_file"."assetId" = $1 and "asset_file"."type" = $2"#,
    )
    .bind(asset_id)
    .bind(file_type)
    .fetch_all(db)
    .await
}
