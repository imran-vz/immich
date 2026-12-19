use chrono::{DateTime, Utc};
use sqlx::types::Json;
use sqlx::{PgExecutor, Postgres, QueryBuilder};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct ClusterGroupRequestRow {
    pub id: Uuid,
    #[sqlx(rename = "clusterGroupId")]
    pub cluster_group_id: Uuid,
    #[sqlx(rename = "userId")]
    pub user_id: Uuid,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct CreatedRequestRow {
    #[sqlx(flatten)]
    pub request: ClusterGroupRequestRow,
    #[sqlx(rename = "isInserted")]
    pub is_inserted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct ClusterGroupUserRow {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    #[sqlx(rename = "avatarColor")]
    pub avatar_color: Option<String>,
    #[sqlx(rename = "profileImagePath")]
    pub profile_image_path: String,
    #[sqlx(rename = "profileChangedAt")]
    pub profile_changed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct NotificationRow {
    pub id: Uuid,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    pub level: String,
    #[sqlx(rename = "type")]
    pub notification_type: String,
    pub data: Option<serde_json::Value>,
    pub title: String,
    pub description: Option<String>,
    #[sqlx(rename = "readAt")]
    pub read_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotificationInsert {
    pub user_id: Uuid,
    pub notification_type: String,
    pub level: String,
    pub title: String,
    pub description: String,
    pub data: String,
}

pub async fn create(executor: impl PgExecutor<'_>) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(r#"insert into "cluster_group" default values returning "id""#)
        .fetch_one(executor)
        .await
}

pub async fn has_other_members(
    executor: impl PgExecutor<'_>,
    cluster_group_id: Uuid,
    user_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let member: Option<Uuid> = sqlx::query_scalar(
        r#"select
  "user"."id"
from
  "user"
where
  "user"."clusterGroupId" = $1
  and "user"."id" != $2
  and "user"."deletedAt" is null"#,
    )
    .bind(cluster_group_id)
    .bind(user_id)
    .fetch_optional(executor)
    .await?;
    Ok(member.is_some())
}

pub async fn create_request(
    executor: impl PgExecutor<'_>,
    cluster_group_id: Uuid,
    user_id: Uuid,
) -> Result<Option<CreatedRequestRow>, sqlx::Error> {
    sqlx::query_as(
        r#"insert into
  "cluster_group_request" ("clusterGroupId", "userId")
values
  ($1, $2)
on conflict ("clusterGroupId", "userId") do update
set
  "clusterGroupId" = $1
returning
  *,
  (xmax = 0) as "isInserted""#,
    )
    .bind(cluster_group_id)
    .bind(user_id)
    .fetch_optional(executor)
    .await
}

pub async fn get_request(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<ClusterGroupRequestRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "cluster_group_request".*
from
  "cluster_group_request"
where
  "cluster_group_request"."id" = $1"#,
    )
    .bind(id)
    .fetch_optional(executor)
    .await
}

pub async fn search_requests(
    executor: impl PgExecutor<'_>,
    user_id: Option<Uuid>,
    cluster_group_id: Option<Uuid>,
) -> Result<Vec<ClusterGroupRequestRow>, sqlx::Error> {
    let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(
        r#"select "cluster_group_request".* from "cluster_group_request" where true"#,
    );
    if let Some(user_id) = user_id {
        builder.push(r#" and "cluster_group_request"."userId" = "#);
        builder.push_bind(user_id);
    }
    if let Some(cluster_group_id) = cluster_group_id {
        builder.push(r#" and "cluster_group_request"."clusterGroupId" = "#);
        builder.push_bind(cluster_group_id);
    }
    builder.push(r#" order by "cluster_group_request"."createdAt" asc"#);
    builder
        .build_query_as::<ClusterGroupRequestRow>()
        .fetch_all(executor)
        .await
}

pub async fn get_users(
    executor: impl PgExecutor<'_>,
    cluster_group_id: Uuid,
    user_id: Uuid,
) -> Result<Vec<ClusterGroupUserRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "id",
  "name",
  "email",
  "avatarColor",
  "profileImagePath",
  "profileChangedAt"
from
  "user"
where
  "user"."clusterGroupId" = $1
  and "user"."deletedAt" is null
order by
  "user"."id" = $2 desc,
  "user"."name" asc"#,
    )
    .bind(cluster_group_id)
    .bind(user_id)
    .fetch_all(executor)
    .await
}

pub async fn delete_request(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(r#"delete from "cluster_group_request" where "cluster_group_request"."id" = $1"#)
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn get_user_cluster_group_id(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        r#"select "user"."clusterGroupId" from "user" where "user"."id" = $1 and "user"."deletedAt" is null"#,
    )
    .bind(user_id)
    .fetch_optional(executor)
    .await
}

pub async fn set_user_cluster_group_id(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    cluster_group_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"update "user" set "clusterGroupId" = $1 where "user"."id" = $2 and "user"."deletedAt" is null"#,
    )
    .bind(cluster_group_id)
    .bind(user_id)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn create_notification(
    executor: impl PgExecutor<'_>,
    notification: &NotificationInsert,
) -> Result<NotificationRow, sqlx::Error> {
    sqlx::query_as(
        r#"insert into "notification" ("userId", "type", "level", "title", "description", "data")
values ($1, $2, $3, $4, $5, $6)
returning "id", "createdAt", "level", "type", "data", "title", "description", "readAt""#,
    )
    .bind(notification.user_id)
    .bind(&notification.notification_type)
    .bind(&notification.level)
    .bind(&notification.title)
    .bind(&notification.description)
    .bind(Json(&notification.data))
    .fetch_one(executor)
    .await
}
