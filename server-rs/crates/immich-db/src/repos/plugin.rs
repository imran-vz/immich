use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::Value;
use sqlx::types::Json;
use sqlx::{PgExecutor, PgPool, Postgres, QueryBuilder};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PluginLoadMethod {
    pub name: String,
    #[serde(rename = "hostFunctions")]
    pub host_functions: bool,
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct PluginLoadRow {
    pub id: Uuid,
    pub name: String,
    pub version: String,
    #[sqlx(rename = "wasmBytes")]
    pub wasm_bytes: Vec<u8>,
    pub methods: Json<Vec<PluginLoadMethod>>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PluginMethodJson {
    pub name: String,
    pub title: String,
    pub description: String,
    pub types: Vec<String>,
    pub schema: Option<Value>,
    #[serde(rename = "hostFunctions")]
    pub host_functions: bool,
    #[serde(rename = "allowedHosts")]
    pub allowed_hosts: Vec<String>,
    #[serde(rename = "uiHints")]
    pub ui_hints: Vec<String>,
    #[serde(rename = "pluginName")]
    pub plugin_name: String,
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct PluginRow {
    pub id: Uuid,
    pub name: String,
    pub title: String,
    pub description: String,
    pub author: String,
    pub version: String,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[sqlx(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
    pub templates: Json<Value>,
    pub methods: Json<Vec<PluginMethodJson>>,
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct PluginMethodValidationRow {
    pub id: Uuid,
    pub name: String,
    #[sqlx(rename = "pluginName")]
    pub plugin_name: String,
    pub types: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct PluginMethodSearchRow {
    #[sqlx(rename = "pluginName")]
    pub plugin_name: String,
    #[sqlx(rename = "pluginId")]
    pub plugin_id: Uuid,
    pub id: Uuid,
    pub name: String,
    pub title: String,
    pub description: String,
    pub types: Vec<String>,
    pub schema: Option<Json<Value>>,
    #[sqlx(rename = "hostFunctions")]
    pub host_functions: bool,
    #[sqlx(rename = "allowedHosts")]
    pub allowed_hosts: Vec<String>,
    #[sqlx(rename = "uiHints")]
    pub ui_hints: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct PluginMethodRow {
    pub id: Uuid,
    #[sqlx(rename = "pluginId")]
    pub plugin_id: Uuid,
    pub name: String,
    pub title: String,
    pub description: String,
    pub types: Vec<String>,
    #[sqlx(rename = "hostFunctions")]
    pub host_functions: bool,
    #[sqlx(rename = "allowedHosts")]
    pub allowed_hosts: Vec<String>,
    pub schema: Option<Json<Value>>,
    #[sqlx(rename = "uiHints")]
    pub ui_hints: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PluginSearch {
    pub id: Option<Uuid>,
    pub name: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PluginMethodSearch {
    pub id: Option<Uuid>,
    pub name: Option<String>,
    pub title: Option<String>,
    pub method_type: Option<String>,
    pub description: Option<String>,
    pub plugin_version: Option<String>,
    pub plugin_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NewPlugin {
    pub enabled: bool,
    pub name: String,
    pub title: String,
    pub description: String,
    pub author: String,
    pub version: String,
    pub templates: Value,
    pub wasm_bytes: Vec<u8>,
    pub sha256hash: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NewPluginMethod {
    pub name: String,
    pub title: String,
    pub description: String,
    pub types: Vec<String>,
    pub host_functions: bool,
    pub allowed_hosts: Vec<String>,
    pub schema: Option<Value>,
    pub ui_hints: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UpsertedPlugin {
    pub id: Uuid,
    pub name: String,
    pub methods: Vec<PluginMethodRow>,
}

const SELECT_PLUGIN: &str = r#"select
  "plugin"."id",
  "plugin"."name",
  "plugin"."title",
  "plugin"."description",
  "plugin"."author",
  "plugin"."version",
  "plugin"."createdAt",
  "plugin"."updatedAt",
  "plugin"."templates",
  (
    select
      coalesce(json_agg(agg), '[]')
    from
      (
        select
          "plugin_method"."name",
          "plugin_method"."title",
          "plugin_method"."description",
          "plugin_method"."types",
          "plugin_method"."schema",
          "plugin_method"."hostFunctions",
          "plugin_method"."allowedHosts",
          "plugin_method"."uiHints",
          "plugin"."name" as "pluginName"
        from
          "plugin_method"
        where
          "plugin_method"."pluginId" = "plugin"."id"
      ) as agg
  ) as "methods"
from
  "plugin""#;

const METHOD_COLUMNS: &str = r#""plugin_method"."id", "plugin_method"."pluginId", "plugin_method"."name", "plugin_method"."title", "plugin_method"."description", "plugin_method"."types", "plugin_method"."hostFunctions", "plugin_method"."allowedHosts", "plugin_method"."schema", "plugin_method"."uiHints""#;

fn filled(value: &Option<String>) -> Option<&str> {
    value.as_deref().filter(|value| !value.is_empty())
}

pub async fn get_for_load(executor: impl PgExecutor<'_>) -> sqlx::Result<Vec<PluginLoadRow>> {
    sqlx::query_as(
        r#"select
  "plugin"."id",
  "plugin"."name",
  "plugin"."version",
  "plugin"."wasmBytes",
  (
    select
      coalesce(json_agg(agg), '[]')
    from
      (
        select
          "plugin_method"."name",
          "plugin_method"."hostFunctions"
        from
          "plugin_method"
        where
          "plugin_method"."pluginId" = "plugin"."id"
      ) as agg
  ) as "methods"
from
  "plugin"
where
  "enabled" = $1"#,
    )
    .bind(true)
    .fetch_all(executor)
    .await
}

pub async fn get_for_load_by_id(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> sqlx::Result<Option<PluginLoadRow>> {
    sqlx::query_as(
        r#"select
  "plugin"."id",
  "plugin"."name",
  "plugin"."version",
  "plugin"."wasmBytes",
  (
    select
      coalesce(json_agg(agg), '[]')
    from
      (
        select
          "plugin_method"."name",
          "plugin_method"."hostFunctions"
        from
          "plugin_method"
        where
          "plugin_method"."pluginId" = "plugin"."id"
      ) as agg
  ) as "methods"
from
  "plugin"
where
  "enabled" = $1
  and "plugin"."id" = $2"#,
    )
    .bind(true)
    .bind(id)
    .fetch_optional(executor)
    .await
}

pub async fn search(
    executor: impl PgExecutor<'_>,
    dto: &PluginSearch,
) -> sqlx::Result<Vec<PluginRow>> {
    let mut query = QueryBuilder::<Postgres>::new(SELECT_PLUGIN);
    let mut first = true;
    let mut and = |query: &mut QueryBuilder<Postgres>| {
        query.push(if first { " where " } else { " and " });
        first = false;
    };
    if let Some(id) = dto.id {
        and(&mut query);
        query.push(r#""plugin"."id" = "#).push_bind(id);
    }
    for (column, value) in [
        ("name", &dto.name),
        ("title", &dto.title),
        ("description", &dto.description),
        ("version", &dto.version),
    ] {
        if let Some(value) = filled(value) {
            and(&mut query);
            query
                .push(format!(r#""plugin"."{column}" = "#))
                .push_bind(value.to_owned());
        }
    }
    query.push(r#" order by "plugin"."name""#);
    query.build_query_as().fetch_all(executor).await
}

pub async fn get_by_hash(
    executor: impl PgExecutor<'_>,
    hash: &[u8],
) -> sqlx::Result<Option<PluginRow>> {
    let sql = format!(r#"{SELECT_PLUGIN} where "plugin"."sha256hash" = $1"#);
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(hash)
        .fetch_optional(executor)
        .await
}

pub async fn get_by_name(
    executor: impl PgExecutor<'_>,
    name: &str,
) -> sqlx::Result<Option<PluginRow>> {
    let sql = format!(r#"{SELECT_PLUGIN} where "plugin"."name" = $1"#);
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(name)
        .fetch_optional(executor)
        .await
}

pub async fn get(executor: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<PluginRow>> {
    let sql = format!(r#"{SELECT_PLUGIN} where "plugin"."id" = $1"#);
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(executor)
        .await
}

pub async fn get_for_validation(
    executor: impl PgExecutor<'_>,
) -> sqlx::Result<Vec<PluginMethodValidationRow>> {
    sqlx::query_as(
        r#"select
  "plugin_method"."id",
  "plugin_method"."name",
  "plugin"."name" as "pluginName",
  "plugin_method"."types"::text[] as "types"
from
  "plugin_method"
  inner join "plugin" on "plugin_method"."pluginId" = "plugin"."id""#,
    )
    .fetch_all(executor)
    .await
}

pub async fn search_methods(
    executor: impl PgExecutor<'_>,
    dto: &PluginMethodSearch,
) -> sqlx::Result<Vec<PluginMethodSearchRow>> {
    let mut query = QueryBuilder::<Postgres>::new(
        r#"select
  "plugin"."name" as "pluginName",
  "plugin_method"."pluginId",
  "plugin_method"."id",
  "plugin_method"."name",
  "plugin_method"."title",
  "plugin_method"."description",
  "plugin_method"."types"::text[] as "types",
  "plugin_method"."schema",
  "plugin_method"."hostFunctions",
  "plugin_method"."allowedHosts"::text[] as "allowedHosts",
  "plugin_method"."uiHints"::text[] as "uiHints"
from
  "plugin_method"
  inner join "plugin" on "plugin"."id" = "plugin_method"."pluginId""#,
    );
    let mut first = true;
    let mut and = |query: &mut QueryBuilder<Postgres>| {
        query.push(if first { " where " } else { " and " });
        first = false;
    };
    if let Some(id) = dto.id {
        and(&mut query);
        query.push(r#""plugin_method"."id" = "#).push_bind(id);
    }
    if let Some(name) = filled(&dto.name) {
        and(&mut query);
        query
            .push(r#""plugin_method"."name" = "#)
            .push_bind(name.to_owned());
    }
    if let Some(title) = filled(&dto.title) {
        and(&mut query);
        query
            .push(r#""plugin_method"."title" = "#)
            .push_bind(title.to_owned());
    }
    if let Some(method_type) = filled(&dto.method_type) {
        and(&mut query);
        query
            .push(r#""plugin_method"."types" @> ("#)
            .push_bind(method_type.to_owned())
            .push(")");
    }
    if let Some(description) = filled(&dto.description) {
        and(&mut query);
        query
            .push(r#""plugin_method"."description" = "#)
            .push_bind(description.to_owned());
    }
    if let Some(version) = filled(&dto.plugin_version) {
        and(&mut query);
        query
            .push(r#""plugin"."version" = "#)
            .push_bind(version.to_owned());
    }
    if let Some(name) = filled(&dto.plugin_name) {
        and(&mut query);
        query
            .push(r#""plugin"."name" = "#)
            .push_bind(name.to_owned());
    }
    query.push(r#" order by "plugin_method"."name""#);
    query.build_query_as().fetch_all(executor).await
}

pub async fn upsert(
    pool: &PgPool,
    plugin: &NewPlugin,
    methods: &[NewPluginMethod],
) -> sqlx::Result<UpsertedPlugin> {
    let mut tx = pool.begin().await?;
    let (id, name): (Uuid, String) = sqlx::query_as(
        r#"insert into "plugin" ("enabled", "name", "title", "description", "author", "version", "templates", "wasmBytes", "sha256hash")
values ($1, $2, $3, $4, $5, $6, $7, $8, $9)
on conflict ("name") do update set
  "title" = "excluded"."title",
  "description" = "excluded"."description",
  "author" = "excluded"."author",
  "version" = "excluded"."version",
  "wasmBytes" = "excluded"."wasmBytes",
  "templates" = "excluded"."templates",
  "sha256hash" = "excluded"."sha256hash"
returning "id", "name""#,
    )
    .bind(plugin.enabled)
    .bind(&plugin.name)
    .bind(&plugin.title)
    .bind(&plugin.description)
    .bind(&plugin.author)
    .bind(&plugin.version)
    .bind(Json(&plugin.templates))
    .bind(&plugin.wasm_bytes)
    .bind(&plugin.sha256hash)
    .fetch_one(&mut *tx)
    .await?;

    let mut rows = Vec::with_capacity(methods.len());
    if !methods.is_empty() {
        let names: Vec<&str> = methods.iter().map(|method| method.name.as_str()).collect();
        sqlx::query(
            r#"delete from "plugin_method" where "plugin_method"."pluginId" = $1 and "name" <> all($2::varchar[])"#,
        )
        .bind(id)
        .bind(&names)
        .execute(&mut *tx)
        .await?;

        let mut query = QueryBuilder::<Postgres>::new(
            r#"insert into "plugin_method" ("pluginId", "name", "title", "description", "types", "hostFunctions", "allowedHosts", "schema", "uiHints") "#,
        );
        query.push_values(methods, |mut row, method| {
            row.push_bind(id)
                .push_bind(&method.name)
                .push_bind(&method.title)
                .push_bind(&method.description)
                .push_bind(&method.types)
                .push_unseparated("::varchar[]")
                .push_bind(method.host_functions)
                .push_bind(&method.allowed_hosts)
                .push_unseparated("::varchar[]")
                .push_bind(method.schema.as_ref().map(Json))
                .push_bind(method.ui_hints.clone().unwrap_or_default())
                .push_unseparated("::varchar[]");
        });
        query.push(format!(
            r#" on conflict ("pluginId", "name") do update set
  "pluginId" = "excluded"."pluginId",
  "name" = "excluded"."name",
  "title" = "excluded"."title",
  "description" = "excluded"."description",
  "types" = "excluded"."types",
  "hostFunctions" = "excluded"."hostFunctions",
  "allowedHosts" = "excluded"."allowedHosts",
  "uiHints" = "excluded"."uiHints",
  "schema" = "excluded"."schema"
returning {}"#,
            METHOD_COLUMNS
                .replace(
                    r#""plugin_method"."types""#,
                    r#""plugin_method"."types"::text[] as "types""#
                )
                .replace(
                    r#""plugin_method"."allowedHosts""#,
                    r#""plugin_method"."allowedHosts"::text[] as "allowedHosts""#
                )
                .replace(
                    r#""plugin_method"."uiHints""#,
                    r#""plugin_method"."uiHints"::text[] as "uiHints""#
                )
        ));
        rows = query.build_query_as().fetch_all(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(UpsertedPlugin {
        id,
        name,
        methods: rows,
    })
}
