use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use immich_db::ledger;
use regex::Regex;
use serde_json::Value;
use sqlx::postgres::PgConnectOptions;
use sqlx::{Connection, PgConnection, PgPool};

use super::db;

pub const SCHEMA_DRIFT: &str =
    "Detected schema drift. For more information, see https://docs.immich.app/errors#schema-drift";
const IGNORE_PREFIX: &str = "futo_backups_";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MigrationStatus {
    Applied,
    Missing,
    Deleted,
}

pub fn migration_report(files: &[&str], rows: &[String]) -> Vec<(String, MigrationStatus)> {
    let files: BTreeSet<&str> = files.iter().copied().collect();
    let rows: BTreeSet<&str> = rows.iter().map(String::as_str).collect();
    let mut combined: Vec<&str> = files.iter().chain(rows.iter()).copied().collect();
    combined.sort_unstable();
    combined
        .into_iter()
        .map(|name| {
            let status = match (files.contains(name), rows.contains(name)) {
                (true, true) => MigrationStatus::Applied,
                (true, false) => MigrationStatus::Missing,
                _ => MigrationStatus::Deleted,
            };
            (name.to_owned(), status)
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriftItem {
    pub kind: &'static str,
    pub human: String,
    pub sql: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Column {
    data_type: String,
    not_null: bool,
    default: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Constraint {
    table: String,
    kind: String,
    definition: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Index {
    table: String,
    definition: String,
    unique: bool,
    method: String,
    columns: Option<Vec<String>>,
    expression: Option<String>,
    predicate: Option<String>,
}

#[derive(Debug, Default)]
struct Snapshot {
    extensions: BTreeSet<String>,
    enums: BTreeMap<String, Vec<String>>,
    tables: BTreeMap<String, Vec<(String, Column)>>,
    constraints: BTreeMap<String, Constraint>,
    indexes: BTreeMap<String, Index>,
    functions: BTreeMap<String, String>,
    triggers: BTreeMap<(String, String), String>,
}

fn ignored(name: &str) -> bool {
    name.starts_with(IGNORE_PREFIX)
}

const NOT_EXTENSION_MEMBER: &str =
    "not exists (select 1 from pg_depend d where d.objid = {oid} and d.deptype = 'e')";

fn not_extension(oid: &str) -> String {
    NOT_EXTENSION_MEMBER.replace("{oid}", oid)
}

#[derive(Debug, sqlx::FromRow)]
struct IndexRow {
    name: String,
    table_name: String,
    definition: String,
    is_unique: bool,
    method: String,
    columns: Option<Vec<String>>,
    expression: Option<String>,
    predicate: Option<String>,
}

async fn snapshot(connection: &mut PgConnection) -> Result<Snapshot, sqlx::Error> {
    sqlx::query("select set_config('search_path', '', false)")
        .execute(&mut *connection)
        .await?;
    let mut snapshot = Snapshot::default();

    let extensions: Vec<String> = sqlx::query_scalar("select extname::text from pg_extension")
        .fetch_all(&mut *connection)
        .await?;
    snapshot.extensions = extensions.into_iter().collect();

    let enums: Vec<(String, Vec<String>)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select t.typname::text, array_agg(e.enumlabel::text order by e.enumsortorder) from pg_type t join pg_enum e on e.enumtypid = t.oid join pg_namespace n on n.oid = t.typnamespace where n.nspname = 'public' and {} group by t.typname",
        not_extension("t.oid")
    )))
    .fetch_all(&mut *connection)
    .await?;
    snapshot.enums = enums
        .into_iter()
        .filter(|(name, _)| !ignored(name))
        .collect();

    let tables: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select c.relname::text from pg_class c join pg_namespace n on n.oid = c.relnamespace where n.nspname = 'public' and c.relkind in ('r', 'p') and {}",
        not_extension("c.oid")
    )))
    .fetch_all(&mut *connection)
    .await?;
    for table in tables.into_iter().filter(|name| !ignored(name)) {
        snapshot.tables.insert(table, Vec::new());
    }

    let columns: Vec<(String, String, String, bool, Option<String>)> = sqlx::query_as(
        "select c.relname::text, a.attname::text, format_type(a.atttypid, a.atttypmod), a.attnotnull, pg_get_expr(ad.adbin, ad.adrelid) from pg_attribute a join pg_class c on c.oid = a.attrelid join pg_namespace n on n.oid = c.relnamespace left join pg_attrdef ad on ad.adrelid = a.attrelid and ad.adnum = a.attnum where n.nspname = 'public' and c.relkind in ('r', 'p') and a.attnum > 0 and not a.attisdropped order by c.relname, a.attnum",
    )
    .fetch_all(&mut *connection)
    .await?;
    for (table, name, data_type, not_null, default) in columns {
        if let Some(entry) = snapshot.tables.get_mut(&table) {
            entry.push((
                name,
                Column {
                    data_type,
                    not_null,
                    default,
                },
            ));
        }
    }

    let constraints: Vec<(String, String, String, String)> = sqlx::query_as(
        "select c.conname::text, t.relname::text, c.contype::text, pg_get_constraintdef(c.oid) from pg_constraint c join pg_class t on t.oid = c.conrelid join pg_namespace n on n.oid = t.relnamespace where n.nspname = 'public' and c.contype in ('p', 'f', 'u', 'c', 'x')",
    )
    .fetch_all(&mut *connection)
    .await?;
    for (name, table, kind, definition) in constraints {
        if ignored(&table) || ignored(&name) {
            continue;
        }
        snapshot.constraints.insert(
            name,
            Constraint {
                table,
                kind,
                definition,
            },
        );
    }

    let indexes: Vec<IndexRow> = sqlx::query_as(
        "select i.relname::text as name, t.relname::text as table_name, pg_get_indexdef(i.oid) as definition, x.indisunique as is_unique, am.amname::text as method, case when x.indexprs is null then array(select a.attname::text from unnest(x.indkey[0:x.indnkeyatts - 1]) with ordinality k(attnum, ord) join pg_attribute a on a.attrelid = x.indrelid and a.attnum = k.attnum order by k.ord) end as columns, pg_get_expr(x.indexprs, x.indrelid) as expression, pg_get_expr(x.indpred, x.indrelid) as predicate from pg_index x join pg_class i on i.oid = x.indexrelid join pg_class t on t.oid = x.indrelid join pg_am am on am.oid = i.relam join pg_namespace n on n.oid = t.relnamespace where n.nspname = 'public' and not exists (select 1 from pg_constraint c where c.conindid = x.indexrelid and c.conrelid = x.indrelid and c.contype in ('p', 'u', 'x'))",
    )
    .fetch_all(&mut *connection)
    .await?;
    for row in indexes {
        if ignored(&row.table_name) || ignored(&row.name) {
            continue;
        }
        snapshot.indexes.insert(
            row.name,
            Index {
                table: row.table_name,
                definition: row.definition,
                unique: row.is_unique,
                method: row.method,
                columns: row.columns,
                expression: row.expression,
                predicate: row.predicate,
            },
        );
    }

    let functions: Vec<(String, String)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select p.proname::text, pg_get_functiondef(p.oid) from pg_proc p join pg_namespace n on n.oid = p.pronamespace where n.nspname = 'public' and p.prokind in ('f', 'p') and {}",
        not_extension("p.oid")
    )))
    .fetch_all(&mut *connection)
    .await?;
    for (name, definition) in functions {
        if ignored(&name) {
            continue;
        }
        snapshot.functions.insert(name, definition);
    }

    let triggers: Vec<(String, String, String)> = sqlx::query_as(
        "select t.tgname::text, c.relname::text, pg_get_triggerdef(t.oid) from pg_trigger t join pg_class c on c.oid = t.tgrelid join pg_namespace n on n.oid = c.relnamespace where n.nspname = 'public' and not t.tgisinternal",
    )
    .fetch_all(&mut *connection)
    .await?;
    for (name, table, definition) in triggers {
        if ignored(&table) || ignored(&name) {
            continue;
        }
        snapshot.triggers.insert((table, name), definition);
    }

    Ok(snapshot)
}

fn normalize(definition: &str) -> String {
    definition
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '(' && *c != ')')
        .collect()
}

static USING: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r" USING \w+ ").ok());

fn same_index(source: &Index, target: &Index) -> bool {
    if source.table != target.table {
        return false;
    }
    let target_definition = match USING.as_ref() {
        Some(using) if source.definition.contains(" USING btree ") => using
            .replace(&target.definition, " USING btree ")
            .into_owned(),
        _ => target.definition.clone(),
    };
    normalize(&source.definition) == normalize(&target_definition)
}

fn same_constraint(source: &Constraint, target: &Constraint) -> bool {
    source.table == target.table
        && source.kind == target.kind
        && normalize(&source.definition) == normalize(&target.definition)
}

fn quote(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

fn literal(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

fn constraint_type(kind: &str) -> &'static str {
    match kind {
        "p" => "primary-key",
        "f" => "foreign-key",
        "u" => "unique",
        "c" => "check",
        _ => "exclusion",
    }
}

fn column_sql(name: &str, column: &Column) -> String {
    let mut sql = format!("{} {}", quote(name), column.data_type);
    if column.not_null {
        sql.push_str(" NOT NULL");
    }
    if let Some(default) = &column.default {
        sql.push_str(&format!(" DEFAULT {default}"));
    }
    sql
}

fn constraint_add(name: &str, constraint: &Constraint) -> DriftItem {
    DriftItem {
        kind: "ConstraintAdd",
        human: format!(
            "The constraint \"{}\".\"{name}\" ({}) is missing and needs to be created",
            constraint.table,
            constraint_type(&constraint.kind)
        ),
        sql: format!(
            "ALTER TABLE {} ADD CONSTRAINT {} {};",
            quote(&constraint.table),
            quote(name),
            constraint.definition
        ),
    }
}

fn constraint_drop(name: &str, constraint: &Constraint) -> DriftItem {
    DriftItem {
        kind: "ConstraintDrop",
        human: format!(
            "The constraint \"{}\".\"{name}\" exists but should be removed",
            constraint.table
        ),
        sql: format!(
            "ALTER TABLE {} DROP CONSTRAINT {};",
            quote(&constraint.table),
            quote(name)
        ),
    }
}

fn column_add(table: &str, name: &str, column: &Column) -> DriftItem {
    DriftItem {
        kind: "ColumnAdd",
        human: format!("The column \"{table}\".\"{name}\" is missing and needs to be created"),
        sql: format!(
            "ALTER TABLE {} ADD {};",
            quote(table),
            column_sql(name, column)
        ),
    }
}

fn column_items(table: &str, name: &str, source: &Column, target: &Column) -> Vec<DriftItem> {
    if source.data_type != target.data_type {
        return vec![
            DriftItem {
                kind: "ColumnDrop",
                human: format!("The column \"{table}\".\"{name}\" exists but should be removed"),
                sql: format!("ALTER TABLE {} DROP COLUMN {};", quote(table), quote(name)),
            },
            column_add(table, name, source),
        ];
    }
    let base = format!("ALTER TABLE {} ALTER COLUMN {}", quote(table), quote(name));
    let alter = |changes: Value, sql: String| DriftItem {
        kind: "ColumnAlter",
        human: format!(
            "The column \"{table}\".\"{name}\" has changes that need to be applied {changes}"
        ),
        sql,
    };
    let mut items = Vec::new();
    if source.not_null != target.not_null {
        let nullable = !source.not_null;
        let statement = if nullable {
            "DROP NOT NULL"
        } else {
            "SET NOT NULL"
        };
        items.push(alter(
            serde_json::json!({ "nullable": nullable }),
            format!("{base} {statement};"),
        ));
    }
    if source.default != target.default {
        let default = source.default.clone().unwrap_or_else(|| "NULL".to_owned());
        items.push(alter(
            serde_json::json!({ "default": default }),
            format!("{base} SET DEFAULT {default};"),
        ));
    }
    items
}

fn table_items(source: &Snapshot, target: &Snapshot, table: &str) -> Vec<DriftItem> {
    let mut items = Vec::new();
    let empty = Vec::new();
    let columns = source.tables.get(table).unwrap_or(&empty);
    let Some(existing) = target.tables.get(table) else {
        items.push(DriftItem {
            kind: "TableCreate",
            human: format!("The table \"{table}\" is missing and needs to be created"),
            sql: format!(
                "CREATE TABLE {} (\n  {}\n);",
                quote(table),
                columns
                    .iter()
                    .map(|(name, column)| column_sql(name, column))
                    .collect::<Vec<_>>()
                    .join(",\n  ")
            ),
        });
        for (name, constraint) in source.constraints.iter().filter(|(_, c)| c.table == table) {
            items.push(constraint_add(name, constraint));
        }
        for (name, index) in source.indexes.iter().filter(|(_, i)| i.table == table) {
            items.push(index_create(name, index));
        }
        for ((_, name), definition) in source.triggers.iter().filter(|((t, _), _)| t == table) {
            items.push(trigger_create(table, name, definition));
        }
        return items;
    };

    for (name, column) in columns {
        match existing
            .iter()
            .find(|(existing_name, _)| existing_name == name)
        {
            None => items.push(column_add(table, name, column)),
            Some((_, current)) => items.extend(column_items(table, name, column, current)),
        }
    }

    for (name, index) in source.indexes.iter().filter(|(_, i)| i.table == table) {
        match target.indexes.get(name) {
            Some(current) if same_index(index, current) => {}
            Some(_) => {
                items.push(DriftItem {
                    kind: "IndexDrop",
                    human: format!("The index \"{name}\" exists but is no longer needed"),
                    sql: format!("DROP INDEX {};", quote(name)),
                });
                items.push(index_create(name, index));
            }
            None => items.push(index_create(name, index)),
        }
    }

    for (name, constraint) in source.constraints.iter().filter(|(_, c)| c.table == table) {
        match target.constraints.get(name) {
            Some(current) if same_constraint(constraint, current) => {}
            Some(current) => {
                items.push(constraint_drop(name, current));
                items.push(constraint_add(name, constraint));
            }
            None => items.push(constraint_add(name, constraint)),
        }
    }
    for (name, constraint) in target.constraints.iter().filter(|(_, c)| c.table == table) {
        if !source.constraints.contains_key(name) {
            items.push(constraint_drop(name, constraint));
        }
    }

    for ((_, name), definition) in source.triggers.iter().filter(|((t, _), _)| t == table) {
        match target.triggers.get(&(table.to_owned(), name.clone())) {
            Some(current) if normalize(current) == normalize(definition) => {}
            Some(_) => {
                items.push(DriftItem {
                    kind: "TriggerDrop",
                    human: format!(
                        "The trigger \"{table}\".\"{name}\" exists but is no longer needed"
                    ),
                    sql: format!("DROP TRIGGER {} ON {};", quote(name), quote(table)),
                });
                items.push(trigger_create(table, name, definition));
            }
            None => items.push(trigger_create(table, name, definition)),
        }
    }
    items
}

fn enum_create(name: &str, labels: &[String]) -> DriftItem {
    DriftItem {
        kind: "EnumCreate",
        human: format!("The enum \"{name}\" is missing and needs to be created"),
        sql: format!(
            "CREATE TYPE {} AS ENUM ({});",
            quote(name),
            labels
                .iter()
                .map(|label| literal(label))
                .collect::<Vec<_>>()
                .join(",")
        ),
    }
}

fn enum_drop(name: &str) -> DriftItem {
    DriftItem {
        kind: "EnumDrop",
        human: format!("The enum \"{name}\" exists but is no longer needed"),
        sql: format!("DROP TYPE {};", quote(name)),
    }
}

fn diff(source: &Snapshot, target: &Snapshot) -> Vec<DriftItem> {
    let mut items = Vec::new();

    for name in source.extensions.difference(&target.extensions) {
        items.push(DriftItem {
            kind: "ExtensionCreate",
            human: format!("The extension \"{name}\" is missing and needs to be created"),
            sql: format!("CREATE EXTENSION IF NOT EXISTS {};", quote(name)),
        });
    }

    for (name, definition) in &source.functions {
        let differs = target.functions.get(name) != Some(definition);
        if differs {
            items.push(DriftItem {
                kind: "FunctionCreate",
                human: format!("The function \"{name}\" is missing and needs to be created"),
                sql: format!("{};", definition.trim_end()),
            });
        }
    }
    for name in target.functions.keys() {
        if !source.functions.contains_key(name) {
            items.push(DriftItem {
                kind: "FunctionDrop",
                human: format!("The function \"{name}\" exists but should be removed"),
                sql: format!("DROP FUNCTION {name};"),
            });
        }
    }

    for (name, labels) in &source.enums {
        match target.enums.get(name) {
            None => items.push(enum_create(name, labels)),
            Some(existing) if existing != labels => {
                items.push(enum_drop(name));
                items.push(enum_create(name, labels));
            }
            Some(_) => {}
        }
    }
    for name in target
        .enums
        .keys()
        .filter(|name| !source.enums.contains_key(*name))
    {
        items.push(enum_drop(name));
    }

    for table in source.tables.keys() {
        items.extend(table_items(source, target, table));
    }

    items
}

fn index_create(name: &str, index: &Index) -> DriftItem {
    let mut sql = "CREATE".to_owned();
    if index.unique {
        sql.push_str(" UNIQUE");
    }
    sql.push_str(&format!(
        " INDEX {} ON {}",
        quote(name),
        quote(&index.table)
    ));
    if let Some(columns) = &index.columns {
        sql.push_str(&format!(
            " ({})",
            columns
                .iter()
                .map(|column| quote(column))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if index.method != "btree" {
        sql.push_str(&format!(" USING {}", index.method));
    }
    if let Some(expression) = &index.expression {
        sql.push_str(&format!(" ({expression})"));
    }
    if let Some(predicate) = &index.predicate {
        sql.push_str(&format!(" WHERE ({predicate})"));
    }
    sql.push(';');
    DriftItem {
        kind: "IndexCreate",
        human: format!(
            "The index \"{}\".\"{name}\" is missing and needs to be created",
            index.table
        ),
        sql,
    }
}

fn trigger_create(table: &str, name: &str, definition: &str) -> DriftItem {
    DriftItem {
        kind: "TriggerCreate",
        human: format!("The trigger \"{table}\".\"{name}\" is missing and needs to be created"),
        sql: format!("{definition};"),
    }
}

async fn reference_snapshot(pool: &PgPool, options: &PgConnectOptions) -> anyhow::Result<Snapshot> {
    let name = format!(
        "immich_schema_check_{}",
        hex::encode(immich_core::crypto::random_bytes(8))
    );
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "CREATE DATABASE {} TEMPLATE template0",
        quote(&name)
    )))
    .execute(pool)
    .await?;
    let result = async {
        let reference = immich_db::pool::connect_pool(&options.clone().database(&name), 1).await?;
        let applied = ledger::apply_baseline(&reference).await;
        let snapshot = match applied {
            Ok(()) => {
                let mut connection = reference.acquire().await?;
                snapshot(&mut connection).await.map_err(anyhow::Error::from)
            }
            Err(error) => Err(anyhow::Error::from(error)),
        };
        reference.close().await;
        snapshot
    }
    .await;
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "DROP DATABASE IF EXISTS {} WITH (FORCE)",
        quote(&name)
    )))
    .execute(pool)
    .await?;
    result
}

pub async fn schema_drift(
    pool: &PgPool,
    options: &PgConnectOptions,
) -> anyhow::Result<Vec<DriftItem>> {
    let source = reference_snapshot(pool, options).await?;
    let mut connection = PgConnection::connect_with(options).await?;
    let target = snapshot(&mut connection).await;
    connection.close().await?;
    Ok(diff(&source, &target?))
}

pub async fn report(pool: &PgPool, options: &PgConnectOptions) -> anyhow::Result<String> {
    let rows = db::get_migrations(pool).await?;
    let migrations = migration_report(&ledger::expected_migrations(), &rows);
    let drift = schema_drift(pool, options).await?;
    Ok(format_report(&migrations, &drift))
}

pub fn format_report(migrations: &[(String, MigrationStatus)], drift: &[DriftItem]) -> String {
    let mut out = String::new();
    if migrations
        .iter()
        .all(|(_, status)| *status == MigrationStatus::Applied)
    {
        out.push_str("Migrations are up to date\n");
    } else {
        out.push_str("Migration issues detected:\n");
        for (name, status) in migrations {
            match status {
                MigrationStatus::Deleted => out.push_str(&format!(
                    "  - {name} was applied, but the file no longer exists on disk\n"
                )),
                MigrationStatus::Missing => out.push_str(&format!(
                    "  - {name} exists on disk, but has not been applied to the database\n"
                )),
                MigrationStatus::Applied => {}
            }
        }
    }
    if drift.is_empty() {
        out.push_str("\nNo schema drift detected\n");
        return out;
    }
    out.push_str(&format!("\n{SCHEMA_DRIFT}\n"));
    for item in drift {
        out.push_str(&format!("  - {}: {}\n", item.kind, item.human));
    }
    let sql: Vec<&str> = drift.iter().map(|item| item.sql.as_str()).collect();
    out.push_str(&format!(
        "\n\nThe below SQL is automatically generated and may be helpful for resolving drift. ** Use at your own risk! **\n\n```sql\n{}\n```\n\n",
        sql.join("\n")
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_migrations_like_node() {
        let report = migration_report(
            &["a", "b", "c"],
            &["a".to_owned(), "c".to_owned(), "z".to_owned()],
        );
        assert_eq!(
            report,
            vec![
                ("a".to_owned(), MigrationStatus::Applied),
                ("a".to_owned(), MigrationStatus::Applied),
                ("b".to_owned(), MigrationStatus::Missing),
                ("c".to_owned(), MigrationStatus::Applied),
                ("c".to_owned(), MigrationStatus::Applied),
                ("z".to_owned(), MigrationStatus::Deleted),
            ]
        );
        assert_eq!(
            format_report(&report, &[]),
            "Migration issues detected:\n  - b exists on disk, but has not been applied to the database\n  - z was applied, but the file no longer exists on disk\n\nNo schema drift detected\n"
        );
        assert_eq!(
            format_report(&[("a".to_owned(), MigrationStatus::Applied)], &[]),
            "Migrations are up to date\n\nNo schema drift detected\n"
        );
    }

    #[test]
    fn diffs_columns_and_constraints() {
        let column = |data_type: &str, not_null: bool| Column {
            data_type: data_type.to_owned(),
            not_null,
            default: None,
        };
        let mut source = Snapshot::default();
        source.tables.insert(
            "t".to_owned(),
            vec![
                ("a".to_owned(), column("integer", true)),
                ("b".to_owned(), column("text", false)),
            ],
        );
        source.constraints.insert(
            "t_pkey".to_owned(),
            Constraint {
                table: "t".to_owned(),
                kind: "p".to_owned(),
                definition: "PRIMARY KEY (a)".to_owned(),
            },
        );
        let mut target = Snapshot::default();
        target.tables.insert(
            "t".to_owned(),
            vec![("a".to_owned(), column("integer", false))],
        );
        let items = diff(&source, &target);
        let kinds: Vec<&str> = items.iter().map(|item| item.kind).collect();
        assert_eq!(kinds, vec!["ColumnAlter", "ColumnAdd", "ConstraintAdd"]);
        assert_eq!(
            items[0].sql,
            "ALTER TABLE \"t\" ALTER COLUMN \"a\" SET NOT NULL;"
        );
        assert_eq!(
            items[0].human,
            "The column \"t\".\"a\" has changes that need to be applied {\"nullable\":false}"
        );
        assert_eq!(
            items[2].sql,
            "ALTER TABLE \"t\" ADD CONSTRAINT \"t_pkey\" PRIMARY KEY (a);"
        );
    }
}
