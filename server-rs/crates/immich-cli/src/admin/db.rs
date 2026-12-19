use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

const USER_ADMIN_COLUMNS: &str = r#""id", "name", "email", "avatarColor", "profileImagePath", "profileChangedAt", "clusterGroupId", "createdAt", "updatedAt", "deletedAt", "isAdmin", "status", "oauthId", "shouldChangePassword", "storageLabel", "quotaSizeInBytes", "quotaUsageInBytes", (select "user_metadata"."value"::text from "user_metadata" where "user_metadata"."userId" = "user"."id" and "user_metadata"."key" = 'license') as "license""#;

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
    pub license: Option<String>,
}

pub async fn get_list_with_deleted(pool: &PgPool) -> Result<Vec<UserAdminRow>, sqlx::Error> {
    let sql = format!(r#"select {USER_ADMIN_COLUMNS} from "user" order by "createdAt" desc"#);
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .fetch_all(pool)
        .await
}

pub async fn get_admin(pool: &PgPool) -> Result<Option<UserAdminRow>, sqlx::Error> {
    let sql = format!(
        r#"select {USER_ADMIN_COLUMNS} from "user" where "user"."isAdmin" = $1 and "user"."deletedAt" is null"#
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(true)
        .fetch_optional(pool)
        .await
}

pub async fn get_by_email(pool: &PgPool, email: &str) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        r#"select "id" from "user" where "email" = $1 and "user"."deletedAt" is null"#,
    )
    .bind(email)
    .fetch_optional(pool)
    .await
}

pub async fn update_is_admin(pool: &PgPool, id: Uuid, is_admin: bool) -> Result<(), sqlx::Error> {
    sqlx::query(r#"update "user" set "isAdmin" = $1 where "user"."id" = $2::uuid and "user"."deletedAt" is null"#)
        .bind(is_admin)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn update_password(pool: &PgPool, id: Uuid, password: &str) -> Result<(), sqlx::Error> {
    sqlx::query(r#"update "user" set "password" = $1 where "user"."id" = $2::uuid and "user"."deletedAt" is null"#)
        .bind(password)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn invalidate_all_sessions(pool: &PgPool, user_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(r#"delete from "session" where "userId" = $1"#)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn get_system_metadata(pool: &PgPool, key: &str) -> Result<Option<Value>, sqlx::Error> {
    let text: Option<String> =
        sqlx::query_scalar(r#"select "value"::text from "system_metadata" where "key" = $1"#)
            .bind(key)
            .fetch_optional(pool)
            .await?;
    Ok(text.and_then(|text| serde_json::from_str(&text).ok()))
}

pub async fn set_system_metadata(
    pool: &PgPool,
    key: &str,
    value: &Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"insert into "system_metadata" ("key", "value") values ($1, $2::jsonb) on conflict ("key") do update set "value" = $2::jsonb"#,
    )
    .bind(key)
    .bind(value.to_string())
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn delete_system_metadata(pool: &PgPool, key: &str) -> Result<(), sqlx::Error> {
    sqlx::query(r#"delete from "system_metadata" where "key" = $1"#)
        .bind(key)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn notify_app_restart(pool: &PgPool, payload: &Value) -> Result<(), sqlx::Error> {
    sqlx::query("select pg_notify($1, $2)")
        .bind(super::APP_RESTART_CHANNEL)
        .bind(payload.to_string())
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn get_file_samples(pool: &PgPool) -> Result<Vec<String>, sqlx::Error> {
    let people: Vec<String> = sqlx::query_scalar(
        r#"select "thumbnailPath" from "person" where "thumbnailPath" != '' limit 3"#,
    )
    .fetch_all(pool)
    .await?;
    let users: Vec<String> = sqlx::query_scalar(
        r#"select "profileImagePath" from "user" where "profileImagePath" != '' limit 3"#,
    )
    .fetch_all(pool)
    .await?;
    let assets: Vec<String> = sqlx::query_scalar(r#"select "path" from "asset_file" limit 3"#)
        .fetch_all(pool)
        .await?;
    Ok(people
        .into_iter()
        .chain(users)
        .chain(assets)
        .filter(|path| !path.is_empty())
        .collect())
}

pub async fn migrate_file_paths(
    pool: &PgPool,
    source: &str,
    target: &str,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    for (table, column) in [
        ("asset", "originalPath"),
        ("asset_file", "path"),
        ("person", "thumbnailPath"),
        ("user", "profileImagePath"),
    ] {
        let sql =
            format!(r#"update "{table}" set "{column}" = REGEXP_REPLACE("{column}", $1, $2)"#);
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(source)
            .bind(target)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await
}

pub async fn get_migrations(pool: &PgPool) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(r#"select "name" from "kysely_migrations" order by "name" asc"#)
        .fetch_all(pool)
        .await
}
