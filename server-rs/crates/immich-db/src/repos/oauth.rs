use chrono::{DateTime, Utc};
use sqlx::{PgExecutor, Postgres, QueryBuilder};
use uuid::Uuid;

use super::user_auth::UserAdminRow;

macro_rules! oauth_user_columns {
    () => {
        r#""user"."id", "user"."name", "user"."email", "user"."avatarColor", "user"."profileImagePath", "user"."profileChangedAt", "user"."clusterGroupId", "user"."createdAt", "user"."updatedAt", "user"."deletedAt", "user"."isAdmin", "user"."status", "user"."oauthId", "user"."shouldChangePassword", "user"."storageLabel", "user"."quotaSizeInBytes", "user"."quotaUsageInBytes", (select coalesce(json_agg(agg), '[]') from (select "user_metadata"."key", "user_metadata"."value" from "user_metadata" where "user"."id" = "user_metadata"."userId") as agg) as "metadata""#
    };
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OAuthUserUpdate {
    pub oauth_id: Option<Option<String>>,
    pub is_admin: Option<bool>,
    pub storage_label: Option<Option<String>>,
    pub quota_size_in_bytes: Option<Option<i64>>,
    pub profile_image_path: Option<String>,
    pub profile_changed_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewOAuthUser {
    pub name: String,
    pub email: String,
    pub oauth_id: String,
    pub quota_size_in_bytes: Option<i64>,
    pub storage_label: Option<String>,
    pub is_admin: bool,
    pub cluster_group_id: Uuid,
}

pub async fn get_by_oauth_id(
    executor: impl PgExecutor<'_>,
    oauth_id: &str,
) -> Result<Option<UserAdminRow>, sqlx::Error> {
    sqlx::query_as(concat!(
        r#"select "#,
        oauth_user_columns!(),
        r#" from "user" where "user"."oauthId" = $1 and "user"."deletedAt" is null"#
    ))
    .bind(oauth_id)
    .fetch_optional(executor)
    .await
}

pub async fn get_by_storage_label_id(
    executor: impl PgExecutor<'_>,
    storage_label: &str,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        r#"select "id" from "user" where "user"."storageLabel" = $1 and "user"."deletedAt" is null"#,
    )
    .bind(storage_label)
    .fetch_optional(executor)
    .await
}

pub async fn create_user(
    executor: impl PgExecutor<'_>,
    user: &NewOAuthUser,
) -> Result<UserAdminRow, sqlx::Error> {
    sqlx::query_as(concat!(r#"insert into "user" ("name", "email", "oauthId", "quotaSizeInBytes", "storageLabel", "isAdmin", "clusterGroupId") values ($1, $2, $3, $4, $5, $6, $7) returning "#, oauth_user_columns!()))
    .bind(&user.name)
    .bind(&user.email)
    .bind(&user.oauth_id)
    .bind(user.quota_size_in_bytes)
    .bind(&user.storage_label)
    .bind(user.is_admin)
    .bind(user.cluster_group_id)
    .fetch_one(executor)
    .await
}

pub async fn update_user(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    dto: &OAuthUserUpdate,
) -> Result<UserAdminRow, sqlx::Error> {
    let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(r#"update "user" set "#);
    let mut separated = builder.separated(", ");
    if let Some(oauth_id) = &dto.oauth_id {
        separated
            .push(r#""oauthId" = "#)
            .push_bind_unseparated(oauth_id.clone());
    }
    if let Some(is_admin) = dto.is_admin {
        separated
            .push(r#""isAdmin" = "#)
            .push_bind_unseparated(is_admin);
    }
    if let Some(storage_label) = &dto.storage_label {
        separated
            .push(r#""storageLabel" = "#)
            .push_bind_unseparated(storage_label.clone());
    }
    if let Some(quota) = dto.quota_size_in_bytes {
        separated
            .push(r#""quotaSizeInBytes" = "#)
            .push_bind_unseparated(quota);
    }
    if let Some(path) = &dto.profile_image_path {
        separated
            .push(r#""profileImagePath" = "#)
            .push_bind_unseparated(path.clone());
    }
    if let Some(changed_at) = dto.profile_changed_at {
        separated
            .push(r#""profileChangedAt" = "#)
            .push_bind_unseparated(changed_at);
    }
    if let Some(updated_at) = dto.updated_at {
        separated
            .push(r#""updatedAt" = "#)
            .push_bind_unseparated(updated_at);
    }
    builder
        .push(r#" where "user"."id" = "#)
        .push_bind(id)
        .push(r#"::uuid and "user"."deletedAt" is null returning "#)
        .push(oauth_user_columns!());
    builder
        .build_query_as::<UserAdminRow>()
        .fetch_one(executor)
        .await
}

pub async fn update_session_oauth(
    executor: impl PgExecutor<'_>,
    session_id: Uuid,
    oauth_sid: Option<Option<&str>>,
    oauth_bearer_token: Option<Option<&str>>,
) -> Result<(), sqlx::Error> {
    let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(r#"update "session" set "#);
    let mut separated = builder.separated(", ");
    if let Some(sid) = oauth_sid {
        separated
            .push(r#""oauthSid" = "#)
            .push_bind_unseparated(sid.map(str::to_owned));
    }
    if let Some(token) = oauth_bearer_token {
        separated
            .push(r#""oauthBearerToken" = "#)
            .push_bind_unseparated(token.map(str::to_owned));
    }
    builder
        .push(r#" where "session"."id" = "#)
        .push_bind(session_id)
        .push("::uuid");
    builder.build().execute(executor).await?;
    Ok(())
}

pub async fn invalidate_sessions(
    executor: impl PgExecutor<'_>,
    oauth_sid: Option<&str>,
    oauth_id: Option<&str>,
) -> Result<Vec<Uuid>, sqlx::Error> {
    match (oauth_sid, oauth_id) {
        (Some(sid), Some(oauth_id)) => {
            sqlx::query_scalar(
                r#"delete from "session" using "user" where "user"."id" = "session"."userId" and "session"."oauthSid" = $1 and "user"."oauthId" = $2 returning "session"."id""#,
            )
            .bind(sid)
            .bind(oauth_id)
            .fetch_all(executor)
            .await
        }
        (None, Some(oauth_id)) => {
            sqlx::query_scalar(
                r#"delete from "session" using "user" where "user"."id" = "session"."userId" and "user"."oauthId" = $1 returning "session"."id""#,
            )
            .bind(oauth_id)
            .fetch_all(executor)
            .await
        }
        (Some(sid), None) => {
            sqlx::query_scalar(
                r#"delete from "session" where "session"."oauthSid" = $1 returning "session"."id""#,
            )
            .bind(sid)
            .fetch_all(executor)
            .await
        }
        (None, None) => Ok(Vec::new()),
    }
}
