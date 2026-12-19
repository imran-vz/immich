pub mod backend;
pub mod config;
pub mod job;
pub mod repository;
pub mod schedule;

use serde_json::Value;
use sqlx::postgres::PgArguments;
use sqlx::query::Query;
use sqlx::{AssertSqlSafe, Executor, Postgres, Row};

use crate::error::FutoResult;
use crate::js;

#[derive(Debug, Clone)]
pub enum Arg {
    Text(String),
    OptText(Option<String>),
    Json(Value),
    OptJson(Option<Value>),
    TextArray(Vec<String>),
    Bool(bool),
    Int(i64),
    OptInt(Option<i64>),
}

impl From<&str> for Arg {
    fn from(value: &str) -> Self {
        Arg::Text(value.to_owned())
    }
}

impl From<String> for Arg {
    fn from(value: String) -> Self {
        Arg::Text(value)
    }
}

fn bind_all<'q>(
    mut query: Query<'q, Postgres, PgArguments>,
    args: Vec<Arg>,
) -> Query<'q, Postgres, PgArguments> {
    for arg in args {
        query = match arg {
            Arg::Text(value) => query.bind(value),
            Arg::OptText(value) => query.bind(value),
            Arg::Json(value) => query.bind(value),
            Arg::OptJson(value) => query.bind(value),
            Arg::TextArray(value) => query.bind(value),
            Arg::Bool(value) => query.bind(value),
            Arg::Int(value) => query.bind(value),
            Arg::OptInt(value) => query.bind(value),
        };
    }
    query
}

pub const TIMESTAMP_KEYS: &[&str] = &[
    "queuedAt",
    "start",
    "end",
    "lastRun",
    "lastFinished",
    "lastBackup",
    "createdAt",
    "lastUsedAt",
];

pub fn fix_dates(value: &mut Value) {
    if let Some(object) = value.as_object_mut() {
        for key in TIMESTAMP_KEYS {
            if let Some(field) = object.get_mut(*key)
                && let Some(text) = field.as_str()
                && let Some(date) = js::parse_date(text)
            {
                *field = Value::String(js::iso(date));
            }
        }
    }
}

pub async fn query_json<'e, E>(
    executor: E,
    sql: &'static str,
    args: Vec<Arg>,
) -> FutoResult<Vec<Value>>
where
    E: Executor<'e, Database = Postgres>,
{
    let wrapped = format!("WITH t AS ({sql}) SELECT row_to_json(t) AS row FROM t");
    let query = bind_all(sqlx::query(AssertSqlSafe(wrapped)), args);
    let rows = query.fetch_all(executor).await?;
    rows.iter()
        .map(|row| {
            let mut value: Value = row.try_get::<sqlx::types::Json<Value>, _>("row")?.0;
            fix_dates(&mut value);
            Ok(value)
        })
        .collect()
}

pub async fn query_json_one<'e, E>(
    executor: E,
    sql: &'static str,
    args: Vec<Arg>,
) -> FutoResult<Option<Value>>
where
    E: Executor<'e, Database = Postgres>,
{
    Ok(query_json(executor, sql, args).await?.into_iter().next())
}

pub async fn execute<'e, E>(executor: E, sql: &'static str, args: Vec<Arg>) -> FutoResult<u64>
where
    E: Executor<'e, Database = Postgres>,
{
    let query = bind_all(sqlx::query(sql), args);
    Ok(query.execute(executor).await?.rows_affected())
}
