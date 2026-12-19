use serde_json::Value;
use sqlx::types::Json;

pub async fn get(
    executor: impl sqlx::PgExecutor<'_>,
    key: &str,
) -> Result<Option<Value>, sqlx::Error> {
    let row: Option<(Json<Value>,)> =
        sqlx::query_as(r#"select "value" from "system_metadata" where "key" = $1"#)
            .bind(key)
            .fetch_optional(executor)
            .await?;
    Ok(row.map(|(value,)| value.0))
}

pub async fn set(
    executor: impl sqlx::PgExecutor<'_>,
    key: &str,
    value: &Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"insert into "system_metadata" ("key", "value") values ($1, $2) on conflict ("key") do update set "value" = $2"#,
    )
    .bind(key)
    .bind(Json(value))
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn delete(executor: impl sqlx::PgExecutor<'_>, key: &str) -> Result<(), sqlx::Error> {
    sqlx::query(r#"delete from "system_metadata" where "key" = $1"#)
        .bind(key)
        .execute(executor)
        .await?;
    Ok(())
}
