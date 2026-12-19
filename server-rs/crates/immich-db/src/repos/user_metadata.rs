use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::types::Json;
use uuid::Uuid;

pub const KEY_PREFERENCES: &str = "preferences";
pub const KEY_LICENSE: &str = "license";
pub const KEY_ONBOARDING: &str = "onboarding";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, sqlx::FromRow)]
pub struct UserMetadataItem {
    pub key: String,
    pub value: Value,
}

pub fn find<'a>(items: &'a [UserMetadataItem], key: &str) -> Option<&'a Value> {
    items
        .iter()
        .find(|item| item.key == key)
        .map(|item| &item.value)
}

pub async fn get_metadata(
    executor: impl sqlx::PgExecutor<'_>,
    user_id: Uuid,
) -> Result<Vec<UserMetadataItem>, sqlx::Error> {
    let rows: Vec<(String, Json<Value>)> = sqlx::query_as(
        r#"select "key", "value" from "user_metadata" where "user_metadata"."userId" = $1"#,
    )
    .bind(user_id)
    .fetch_all(executor)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(key, value)| UserMetadataItem {
            key,
            value: value.0,
        })
        .collect())
}

pub async fn upsert_metadata(
    executor: impl sqlx::PgExecutor<'_>,
    user_id: Uuid,
    key: &str,
    value: &Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"insert into "user_metadata" ("userId", "key", "value") values ($1, $2, $3) on conflict ("userId", "key") do update set "key" = $4, "value" = $5"#,
    )
    .bind(user_id)
    .bind(key)
    .bind(Json(value))
    .bind(key)
    .bind(Json(value))
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn delete_metadata(
    executor: impl sqlx::PgExecutor<'_>,
    user_id: Uuid,
    key: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(r#"delete from "user_metadata" where "userId" = $1 and "key" = $2"#)
        .bind(user_id)
        .bind(key)
        .execute(executor)
        .await?;
    Ok(())
}
