use chrono::{DateTime, Utc};
use sqlx::types::{Json, JsonValue};
use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

macro_rules! user_admin_columns {
    () => {
        r#""user"."id", "user"."name", "user"."email", "user"."avatarColor", "user"."profileImagePath", "user"."profileChangedAt", "user"."clusterGroupId", "user"."createdAt", "user"."updatedAt", "user"."deletedAt", "user"."isAdmin", "user"."status", "user"."oauthId", "user"."shouldChangePassword", "user"."storageLabel", "user"."quotaSizeInBytes", "user"."quotaUsageInBytes", (select coalesce(json_agg(agg), '[]') from (select "user_metadata"."key", "user_metadata"."value" from "user_metadata" where "user"."id" = "user_metadata"."userId") as agg) as "metadata""#
    };
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct UserAdminRow {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    #[sqlx(rename = "avatarColor")]
    pub avatar_color: Option<String>,
    #[sqlx(rename = "profileImagePath")]
    pub profile_image_path: String,
    #[sqlx(rename = "profileChangedAt")]
    pub profile_changed_at: DateTime<Utc>,
    #[sqlx(rename = "clusterGroupId")]
    pub cluster_group_id: Uuid,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[sqlx(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
    #[sqlx(rename = "deletedAt")]
    pub deleted_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "isAdmin")]
    pub is_admin: bool,
    pub status: String,
    #[sqlx(rename = "oauthId")]
    pub oauth_id: Option<String>,
    #[sqlx(rename = "shouldChangePassword")]
    pub should_change_password: bool,
    #[sqlx(rename = "storageLabel")]
    pub storage_label: Option<String>,
    #[sqlx(rename = "quotaSizeInBytes")]
    pub quota_size_in_bytes: Option<i64>,
    #[sqlx(rename = "quotaUsageInBytes")]
    pub quota_usage_in_bytes: i64,
    pub metadata: Json<Vec<JsonValue>>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct UserWithPasswordRow {
    #[sqlx(flatten)]
    pub user: UserAdminRow,
    pub password: Option<String>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct UserSecretsRow {
    #[sqlx(rename = "pinCode")]
    pub pin_code: Option<String>,
    pub password: Option<String>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct UserIdAdminRow {
    pub id: Uuid,
    #[sqlx(rename = "isAdmin")]
    pub is_admin: bool,
}

#[derive(Debug, Clone)]
pub struct NewAdminUser<'a> {
    pub email: &'a str,
    pub name: &'a str,
    pub password: &'a str,
    pub storage_label: &'a str,
}

pub async fn get(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<UserAdminRow>, sqlx::Error> {
    sqlx::query_as(concat!(
        "select ",
        user_admin_columns!(),
        r#" from "user" where "user"."id" = $1 and "user"."deletedAt" is null"#
    ))
    .bind(id)
    .fetch_optional(executor)
    .await
}

pub async fn get_by_email(
    executor: impl PgExecutor<'_>,
    email: &str,
) -> Result<Option<UserAdminRow>, sqlx::Error> {
    sqlx::query_as(concat!(
        "select ",
        user_admin_columns!(),
        r#" from "user" where "email" = $1 and "user"."deletedAt" is null"#
    ))
    .bind(email)
    .fetch_optional(executor)
    .await
}

pub async fn get_by_email_with_password(
    executor: impl PgExecutor<'_>,
    email: &str,
) -> Result<Option<UserWithPasswordRow>, sqlx::Error> {
    sqlx::query_as(concat!(
        "select ",
        user_admin_columns!(),
        r#", "password" from "user" where "email" = $1 and "user"."deletedAt" is null"#
    ))
    .bind(email)
    .fetch_optional(executor)
    .await
}

pub async fn get_for_pin_code(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<UserSecretsRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select "user"."pinCode", "user"."password" from "user" where "user"."id" = $1 and "user"."deletedAt" is null"#,
    )
    .bind(id)
    .fetch_optional(executor)
    .await
}

pub async fn get_for_change_password(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<UserSecretsRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select null::varchar as "pinCode", "user"."password" from "user" where "user"."id" = $1 and "user"."deletedAt" is null"#,
    )
    .bind(id)
    .fetch_optional(executor)
    .await
}

pub async fn create_admin(
    connection: &mut PgConnection,
    user: &NewAdminUser<'_>,
) -> Result<UserAdminRow, sqlx::Error> {
    let (cluster_group_id,): (Uuid,) =
        sqlx::query_as(r#"insert into "cluster_group" default values returning "id""#)
            .fetch_one(&mut *connection)
            .await?;
    sqlx::query_as(concat!(
        r#"insert into "user" ("isAdmin", "email", "name", "password", "storageLabel", "clusterGroupId") values (true, $1, $2, $3, $4, $5) returning "#,
        user_admin_columns!()
    ))
    .bind(user.email)
    .bind(user.name)
    .bind(user.password)
    .bind(user.storage_label)
    .bind(cluster_group_id)
    .fetch_one(&mut *connection)
    .await
}

pub async fn upsert_setup_metadata(executor: impl PgExecutor<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"insert into "system_metadata" ("key", "value") values ('setup', '{"isComplete":true}'::jsonb) on conflict ("key") do update set "value" = '{"isComplete":true}'::jsonb"#,
    )
    .execute(executor)
    .await
    .map(|_| ())
}

pub async fn update_password(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    password: &str,
) -> Result<UserAdminRow, sqlx::Error> {
    sqlx::query_as(concat!(
        r#"update "user" set "password" = $2, "shouldChangePassword" = false where "user"."id" = $1::uuid and "user"."deletedAt" is null returning "#,
        user_admin_columns!()
    ))
    .bind(id)
    .bind(password)
    .fetch_one(executor)
    .await
}

pub async fn update_pin_code(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    pin_code: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"update "user" set "pinCode" = $2 where "user"."id" = $1::uuid and "user"."deletedAt" is null returning "user"."id""#,
    )
    .bind(id)
    .bind(pin_code)
    .fetch_one(executor)
    .await
    .map(|_| ())
}

pub async fn unlink_all_oauth(executor: impl PgExecutor<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(r#"update "user" set "oauthId" = null"#)
        .execute(executor)
        .await
        .map(|_| ())
}

pub async fn get_list_ids(
    executor: impl PgExecutor<'_>,
) -> Result<Vec<UserIdAdminRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select "id", "isAdmin" from "user" where "user"."deletedAt" is null order by "createdAt" desc"#,
    )
    .fetch_all(executor)
    .await
}
