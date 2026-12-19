use std::path::Path;

use rusqlite::types::{Value as SqlValue, ValueRef};
use rusqlite::{Connection, OpenFlags, params_from_iter};
use serde_json::{Map, Number, Value};

use crate::error::{FutoError, FutoResult};
use crate::js;

const MIGRATION_TABLE: &str = "kysely_migrations";
const MIGRATION_LOCK_TABLE: &str = "kysely_migrations_lock";
const MIGRATION_LOCK_ID: &str = "migration_lock";
const CHUNK_SIZE: usize = 500;

pub type Row = Map<String, Value>;

enum Step {
    Sql(&'static str),
    MigrateRunHistoryToJobs,
}

struct Migration {
    name: &'static str,
    steps: &'static [Step],
}

const REBUILD_RUN_HISTORY_AS_SELECT: &[Step] = &[
    Step::Sql("PRAGMA foreign_keys = OFF"),
    Step::Sql(r#"create table "runHistory_new" as select * from "runHistory""#),
    Step::Sql(r#"drop table "runHistory""#),
    Step::Sql(r#"ALTER TABLE "runHistory_new" RENAME TO "runHistory""#),
    Step::Sql("PRAGMA foreign_keys = ON"),
];

const MIGRATIONS: &[Migration] = &[
    Migration {
        name: "20260218105210-InitialMigration",
        steps: &[Step::Sql(
            r#"create table "config" ("key" varchar primary key, "value" varchar)"#,
        )],
    },
    Migration {
        name: "20260218122600-AddRepositories",
        steps: &[
            Step::Sql(r#"create table "backends" ("id" text primary key, "configuration" jsonb)"#),
            Step::Sql(
                r#"create table "repositories" ("id" text primary key, "backendId" text references "backends" ("id"))"#,
            ),
        ],
    },
    Migration {
        name: "20260224112323-RepositoryPathTable",
        steps: &[Step::Sql(
            r#"create table "repositoryPaths" ("id" text references "repositories" ("id"), "path" text, constraint "primary_key" primary key ("id", "path"))"#,
        )],
    },
    Migration {
        name: "20260224123344-RunHistoryTable",
        steps: &[Step::Sql(
            r#"create table "runHistory" ("id" text primary key, "repositoryId" text references "repositories" ("id"), "start" datetime, "end" datetime, "logFilePath" text, "status" text check (status IN ('incomplete', 'complete', 'failed')))"#,
        )],
    },
    Migration {
        name: "20260224125102-RepositoryMetricsTable",
        steps: &[Step::Sql(
            r#"create table "repositoryLocalMetrics" ("id" text primary key references "repositories" ("id"), "sizeBytes" integer, "lastBackup" datetime)"#,
        )],
    },
    Migration {
        name: "20260304162353-ScheduleTable",
        steps: &[
            Step::Sql(
                r#"create table "schedules" ("id" text primary key, "name" text, "paused" boolean, "cron" jsonb, "ordering" jsonb default '[]', "lastRun" datetime, "lastFinished" datetime)"#,
            ),
            Step::Sql(
                r#"create table "repositorySchedules" ("repository" text references "repositories" ("id") on delete cascade, "schedule" text references "schedules" ("id") on delete cascade, constraint "primary_key" primary key ("repository", "schedule"))"#,
            ),
        ],
    },
    Migration {
        name: "20260313222211-AddMetricsColumns",
        steps: &[
            Step::Sql(
                r#"alter table "repositoryLocalMetrics" add column "lastSuccessfulBackup" datetime"#,
            ),
            Step::Sql(
                r#"alter table "repositoryLocalMetrics" add column "lastBackupDuration" integer"#,
            ),
        ],
    },
    Migration {
        name: "20260330120000-RepositoryIntegrationImmichTable",
        steps: &[Step::Sql(
            r#"create table "repositoryIntegrationImmich" ("id" text primary key references "repositories" ("id"), "configuration" jsonb not null)"#,
        )],
    },
    Migration {
        name: "20260330130000-AddScheduleIdToImmichIntegration",
        steps: &[Step::Sql(
            r#"alter table "repositoryIntegrationImmich" add column "scheduleId" text references "schedules" ("id")"#,
        )],
    },
    Migration {
        name: "20260507120000-AddRunHistoryType",
        steps: &[Step::Sql(
            r#"alter table "runHistory" add column "type" text default 'backup' not null check (type IN ('backup', 'restore'))"#,
        )],
    },
    Migration {
        name: "20260512120000-AddRepositoryRetentionPolicy",
        steps: &[Step::Sql(
            r#"alter table "repositories" add column "retentionPolicy" text"#,
        )],
    },
    Migration {
        name: "20260512130000-AllowForgetRunHistoryType",
        steps: REBUILD_RUN_HISTORY_AS_SELECT,
    },
    Migration {
        name: "20260603120000-AddRepositoryRemoteId",
        steps: &[
            Step::Sql(r#"alter table "repositories" add column "remoteId" text"#),
            Step::Sql(r#"UPDATE repositories SET "remoteId" = id"#),
        ],
    },
    Migration {
        name: "20260729130000-AddRepositoryPlacement",
        steps: &[
            Step::Sql(r#"alter table "repositories" add column "siteCode" text"#),
            Step::Sql(r#"alter table "repositories" add column "storageClusterCode" text"#),
        ],
    },
    Migration {
        name: "20260814120000-AllowWarnRunHistoryStatus",
        steps: REBUILD_RUN_HISTORY_AS_SELECT,
    },
    Migration {
        name: "20260814120100-AddLastBackupStatus",
        steps: &[
            Step::Sql(
                r#"alter table "repositoryLocalMetrics" add column "lastBackupStatus" text check ("lastBackupStatus" IS NULL OR "lastBackupStatus" IN ('complete', 'warn', 'failed'))"#,
            ),
            Step::Sql(
                r#"
    UPDATE "repositoryLocalMetrics"
    SET "lastBackupStatus" = CASE
      WHEN "lastBackup" IS NULL THEN NULL
      WHEN "lastSuccessfulBackup" = "lastBackup" THEN 'complete'
      ELSE 'failed'
    END
  "#,
            ),
            Step::Sql(r#"alter table "repositoryLocalMetrics" drop column "lastSuccessfulBackup""#),
        ],
    },
    Migration {
        name: "20260917120000-AllowCancelledStatus",
        steps: &[
            Step::Sql("PRAGMA foreign_keys = OFF"),
            Step::Sql(
                r#"create table "runHistory_new" ("id" text primary key, "repositoryId" text references "repositories" ("id"), "start" datetime, "end" datetime, "logFilePath" text, "status" text check (status IN ('incomplete', 'complete', 'warn', 'failed', 'cancelled')), "type" text default 'backup' not null check (type IN ('backup', 'restore', 'forget')))"#,
            ),
            Step::Sql(
                r#"
    INSERT INTO "runHistory_new" ("id", "repositoryId", "start", "end", "logFilePath", "status", "type")
    SELECT "id", "repositoryId", "start", "end", "logFilePath", "status", "type" FROM "runHistory"
  "#,
            ),
            Step::Sql(r#"drop table "runHistory""#),
            Step::Sql(r#"ALTER TABLE "runHistory_new" RENAME TO "runHistory""#),
            Step::Sql("PRAGMA foreign_keys = ON"),
            Step::Sql("PRAGMA foreign_keys = OFF"),
            Step::Sql(
                r#"create table "repositoryLocalMetrics_new" ("id" text primary key references "repositories" ("id"), "sizeBytes" integer, "lastBackup" datetime, "lastBackupDuration" integer, "lastBackupStatus" text check ("lastBackupStatus" IS NULL OR "lastBackupStatus" IN ('complete', 'warn', 'failed', 'cancelled')))"#,
            ),
            Step::Sql(
                r#"
    INSERT INTO "repositoryLocalMetrics_new" ("id", "sizeBytes", "lastBackup", "lastBackupDuration", "lastBackupStatus")
    SELECT "id", "sizeBytes", "lastBackup", "lastBackupDuration", "lastBackupStatus"
    FROM "repositoryLocalMetrics"
    WHERE "rowid" IN (SELECT MAX("rowid") FROM "repositoryLocalMetrics" GROUP BY "id")
  "#,
            ),
            Step::Sql(r#"drop table "repositoryLocalMetrics""#),
            Step::Sql(
                r#"ALTER TABLE "repositoryLocalMetrics_new" RENAME TO "repositoryLocalMetrics""#,
            ),
            Step::Sql("PRAGMA foreign_keys = ON"),
        ],
    },
    Migration {
        name: "20261013120000-AddJobs",
        steps: &[Step::Sql(
            r#"create table "jobs" ("id" text primary key, "name" text not null, "repositoryId" text not null, "data" text not null, "status" text not null check (status IN ('queued', 'running', 'complete', 'warn', 'failed', 'cancelled', 'incomplete')), "outcome" text, "logFilePath" text not null, "queuedAt" datetime not null, "start" datetime, "end" datetime)"#,
        )],
    },
    Migration {
        name: "20261015120000-MigrateRunHistoryToJobs",
        steps: &[Step::MigrateRunHistoryToJobs],
    },
    Migration {
        name: "20261015120100-DropRunHistory",
        steps: &[Step::Sql(r#"drop table "runHistory""#)],
    },
];

pub fn sqlite_error(error: &rusqlite::Error) -> FutoError {
    FutoError::Js {
        name: "SqliteError".to_owned(),
        message: match error {
            rusqlite::Error::SqliteFailure(_, Some(message)) => message.clone(),
            other => other.to_string(),
        },
    }
}

fn to_json(value: ValueRef<'_>) -> Value {
    match value {
        ValueRef::Null => Value::Null,
        ValueRef::Integer(integer) => Value::Number(Number::from(integer)),
        ValueRef::Real(real) => js::num(real),
        ValueRef::Text(text) | ValueRef::Blob(text) => {
            Value::String(String::from_utf8_lossy(text).into_owned())
        }
    }
}

pub fn to_sql(value: &Value) -> SqlValue {
    match value {
        Value::Null => SqlValue::Null,
        Value::Bool(flag) => SqlValue::Integer(i64::from(*flag)),
        Value::Number(number) => match number.as_i64() {
            Some(integer) => SqlValue::Integer(integer),
            None => number.as_f64().map_or(SqlValue::Null, SqlValue::Real),
        },
        Value::String(text) => SqlValue::Text(text.clone()),
        other => SqlValue::Text(js::stringify(other)),
    }
}

pub fn select_all(connection: &Connection, sql: &str) -> FutoResult<Vec<Row>> {
    let mut statement = connection
        .prepare(sql)
        .map_err(|error| sqlite_error(&error))?;
    let names: Vec<String> = statement.column_names().map(str::to_owned).collect();
    let mut rows = statement.query([]).map_err(|error| sqlite_error(&error))?;
    let mut output = Vec::new();
    while let Some(row) = rows.next().map_err(|error| sqlite_error(&error))? {
        let mut map = Map::new();
        for (index, name) in names.iter().enumerate() {
            let value = row.get_ref(index).map_err(|error| sqlite_error(&error))?;
            map.insert(name.clone(), to_json(value));
        }
        output.push(map);
    }
    Ok(output)
}

fn execute(connection: &Connection, sql: &str) -> FutoResult<()> {
    connection
        .execute_batch(sql)
        .map_err(|error| sqlite_error(&error))
}

fn basename(path: &str) -> String {
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() {
        return String::new();
    }
    trimmed.rsplit('/').next().unwrap_or_default().to_owned()
}

pub fn posix_join(parts: &[&str]) -> String {
    let joined = parts
        .iter()
        .filter(|part| !part.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join("/");
    if joined.is_empty() {
        return ".".to_owned();
    }
    let absolute = joined.starts_with('/');
    let trailing = joined.ends_with('/');
    let mut segments: Vec<&str> = Vec::new();
    for segment in joined.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                if segments.last().is_some_and(|last| *last != "..") {
                    segments.pop();
                } else if !absolute {
                    segments.push("..");
                }
            }
            other => segments.push(other),
        }
    }
    let mut output = segments.join("/");
    if absolute {
        output.insert(0, '/');
    }
    if output.is_empty() {
        output.push('.');
    }
    if trailing && !output.ends_with('/') {
        output.push('/');
    }
    output
}

fn null_coalesce<'a>(values: &[&'a Value]) -> Option<&'a Value> {
    values.iter().copied().find(|value| !value.is_null())
}

fn migrate_run_history_to_jobs(connection: &Connection) -> FutoResult<()> {
    let runs = select_all(
        connection,
        r#"select * from "runHistory" where "repositoryId" is not null"#,
    )?;
    for chunk in runs.chunks(CHUNK_SIZE) {
        let mut sql = String::from(
            r#"insert into "jobs" ("id", "name", "repositoryId", "data", "status", "logFilePath", "queuedAt", "start", "end") values "#,
        );
        let mut params = Vec::new();
        for (index, run) in chunk.iter().enumerate() {
            if index > 0 {
                sql.push_str(", ");
            }
            let base = index * 9;
            sql.push('(');
            sql.push_str(
                &(1..=9)
                    .map(|offset| format!("?{}", base + offset))
                    .collect::<Vec<_>>()
                    .join(", "),
            );
            sql.push(')');
            let get = |key: &str| run.get(key).cloned().unwrap_or(Value::Null);
            let id = get("id");
            let repository_id = get("repositoryId");
            let run_type = get("type");
            let name = match run_type.as_str() {
                Some("backup") => Value::from("repository-backup"),
                Some("restore") => Value::from("repository-restore"),
                Some("forget") => Value::from("repository-prune"),
                _ => Value::Null,
            };
            let status = get("status");
            let status =
                if status.as_str() == Some("incomplete") && run_type.as_str() == Some("backup") {
                    Value::from("running")
                } else if status.is_null() {
                    Value::from("incomplete")
                } else {
                    status
                };
            let log_file_path = get("logFilePath");
            let repository_text = js::to_string(&repository_id);
            let log_file_path = if js::truthy(&log_file_path) {
                posix_join(&[
                    "logs",
                    &repository_text,
                    &basename(&js::to_string(&log_file_path)),
                ])
            } else {
                posix_join(&["logs", "jobs", &format!("{}.jsonl", js::to_string(&id))])
            };
            let data = js::stringify(&serde_json::json!({ "repositoryId": repository_id }));
            let start = get("start");
            let end = get("end");
            let queued_at = null_coalesce(&[&start, &end])
                .cloned()
                .unwrap_or_else(|| Value::from(""));
            params.extend([
                to_sql(&id),
                to_sql(&name),
                to_sql(&repository_id),
                SqlValue::Text(data),
                to_sql(&status),
                SqlValue::Text(log_file_path),
                to_sql(&queued_at),
                to_sql(&start),
                to_sql(&end),
            ]);
        }
        connection
            .execute(&sql, params_from_iter(params))
            .map_err(|error| sqlite_error(&error))?;
    }
    Ok(())
}

fn executed_at(name: &str, timestamp: &Value) -> FutoResult<i64> {
    timestamp
        .as_str()
        .and_then(js::parse_date)
        .map(|date| date.timestamp_millis())
        .ok_or_else(|| {
            FutoError::error(format!(
                "corrupted migrations: previously executed migration {name} has an invalid timestamp {}",
                js::to_string(timestamp)
            ))
        })
}

fn ensure_migration_tables(connection: &Connection) -> FutoResult<()> {
    execute(
        connection,
        &format!(
            r#"create table if not exists "{MIGRATION_TABLE}" ("name" varchar(255) not null primary key, "timestamp" varchar(255) not null)"#
        ),
    )?;
    execute(
        connection,
        &format!(
            r#"create table if not exists "{MIGRATION_LOCK_TABLE}" ("id" varchar(255) not null primary key, "is_locked" integer default 0 not null)"#
        ),
    )?;
    let exists = select_all(
        connection,
        &format!(r#"select "id" from "{MIGRATION_LOCK_TABLE}" where "id" = '{MIGRATION_LOCK_ID}'"#),
    )?;
    if exists.is_empty() {
        connection
            .execute(
                &format!(
                    r#"insert into "{MIGRATION_LOCK_TABLE}" ("id", "is_locked") values (?1, ?2)"#
                ),
                rusqlite::params![MIGRATION_LOCK_ID, 0],
            )
            .map_err(|error| sqlite_error(&error))?;
    }
    Ok(())
}

fn migrate_to_latest(connection: &Connection) -> FutoResult<()> {
    ensure_migration_tables(connection)?;
    let rows = select_all(
        connection,
        &format!(r#"select "name", "timestamp" from "{MIGRATION_TABLE}""#),
    )?;
    let mut executed = Vec::new();
    let mut max_executed_at = 0_i64;
    for row in &rows {
        let name = row.get("name").map(js::to_string).unwrap_or_default();
        let at = executed_at(&name, row.get("timestamp").unwrap_or(&Value::Null))?;
        max_executed_at = max_executed_at.max(at);
        executed.push((at, name));
    }
    executed.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    let executed: Vec<String> = executed.into_iter().map(|(_, name)| name).collect();
    for name in &executed {
        if !MIGRATIONS.iter().any(|migration| migration.name == name) {
            return Err(FutoError::error(format!(
                "corrupted migrations: previously executed migration {name} is missing"
            )));
        }
    }
    for (index, name) in executed.iter().enumerate() {
        let found = MIGRATIONS
            .get(index)
            .map(|migration| migration.name)
            .unwrap_or_default();
        if found != name {
            return Err(FutoError::error(format!(
                "corrupted migrations: expected previously executed migration {name} to be at index {index} but {found} was found in its place. New migrations must always have a name that comes alphabetically after the last executed migration."
            )));
        }
    }
    for migration in MIGRATIONS
        .iter()
        .filter(|migration| !executed.iter().any(|name| name == migration.name))
    {
        for step in migration.steps {
            match step {
                Step::Sql(sql) => execute(connection, sql)?,
                Step::MigrateRunHistoryToJobs => migrate_run_history_to_jobs(connection)?,
            }
        }
        let now = js::now_ms();
        max_executed_at = if now > max_executed_at {
            now
        } else {
            max_executed_at + 1
        };
        let timestamp = js::from_ms(max_executed_at)
            .map(js::iso)
            .unwrap_or_default();
        connection
            .execute(
                &format!(
                    r#"insert into "{MIGRATION_TABLE}" ("name", "timestamp") values (?1, ?2)"#
                ),
                rusqlite::params![migration.name, timestamp],
            )
            .map_err(|error| sqlite_error(&error))?;
    }
    Ok(())
}

pub fn open_legacy_state_database(path: &Path) -> FutoResult<Connection> {
    let connection = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_URI
            | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|error| sqlite_error(&error))?;
    execute(&connection, "PRAGMA foreign_keys = ON")?;
    let probe = select_all(
        &connection,
        "\n      SELECT name FROM sqlite_master WHERE type = 'table' AND name = 'kysely_migrations'\n    ",
    )?;
    if probe.is_empty() {
        return Err(FutoError::error(
            "Refusing to open legacy state database, doesn't appear to be from the app",
        ));
    }
    migrate_to_latest(&connection)?;
    Ok(connection)
}

pub fn migration_names() -> Vec<&'static str> {
    MIGRATIONS.iter().map(|migration| migration.name).collect()
}

#[cfg(test)]
pub fn create_app_database(path: &Path) -> Connection {
    let connection = Connection::open(path).expect("open sqlite");
    execute(&connection, "PRAGMA foreign_keys = ON").expect("pragma");
    migrate_to_latest(&connection).expect("migrate");
    connection
}

#[cfg(test)]
pub fn create_app_database_until(path: &Path, last: &str) -> Connection {
    let connection = Connection::open(path).expect("open sqlite");
    execute(&connection, "PRAGMA foreign_keys = ON").expect("pragma");
    ensure_migration_tables(&connection).expect("tables");
    for migration in MIGRATIONS {
        for step in migration.steps {
            match step {
                Step::Sql(sql) => execute(&connection, sql).expect("sql"),
                Step::MigrateRunHistoryToJobs => {
                    migrate_run_history_to_jobs(&connection).expect("data")
                }
            }
        }
        connection
            .execute(
                &format!(
                    r#"insert into "{MIGRATION_TABLE}" ("name", "timestamp") values (?1, ?2)"#
                ),
                rusqlite::params![migration.name, js::now_iso()],
            )
            .expect("ledger");
        if migration.name == last {
            break;
        }
    }
    connection
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_posix_paths() {
        assert_eq!(
            posix_join(&["logs", "repo", "run.jsonl"]),
            "logs/repo/run.jsonl"
        );
        assert_eq!(posix_join(&["logs", "a/../b", "x"]), "logs/b/x");
        assert_eq!(basename("/var/state/logs/run.jsonl"), "run.jsonl");
        assert_eq!(basename("dir/"), "dir");
    }

    #[test]
    fn migrations_are_sorted() {
        let names = migration_names();
        let mut sorted = names.clone();
        sorted.sort_unstable();
        assert_eq!(names, sorted);
        assert_eq!(names.len(), 20);
    }

    #[test]
    fn refuses_foreign_databases() {
        let directory = tempfile::tempdir().expect("tempdir");
        let path = directory.path().join("state.sqlite3");
        Connection::open(&path)
            .expect("open")
            .execute_batch("create table x (y text)")
            .expect("create");
        let error = open_legacy_state_database(&path).expect_err("error");
        assert_eq!(
            error.to_string(),
            "Error: Refusing to open legacy state database, doesn't appear to be from the app"
        );
    }

    #[test]
    fn migrates_run_history_into_jobs() {
        let directory = tempfile::tempdir().expect("tempdir");
        let path = directory.path().join("state.sqlite3");
        let connection = create_app_database_until(&path, "20261013120000-AddJobs");
        connection
            .execute_batch(
                r#"
                insert into backends (id, configuration) values ('b1', '{"type":"local","path":"/x"}');
                insert into repositories (id, backendId, remoteId) values ('r1', 'b1', 'r1');
                insert into runHistory (id, repositoryId, start, "end", logFilePath, status, type)
                  values ('h1', 'r1', '2026-01-01T00:00:00.000Z', null, '/state/logs/r1/old.log', 'incomplete', 'backup');
                insert into runHistory (id, repositoryId, start, "end", logFilePath, status, type)
                  values ('h2', 'r1', null, null, null, null, 'forget');
                insert into runHistory (id, repositoryId, start, "end", logFilePath, status, type)
                  values ('h3', null, null, null, null, 'complete', 'restore');
                "#,
            )
            .expect("seed");
        drop(connection);
        let connection = open_legacy_state_database(&path).expect("open");
        let jobs = select_all(&connection, r#"select * from "jobs" order by id"#).expect("jobs");
        assert_eq!(jobs.len(), 2);
        assert_eq!(jobs[0]["name"], "repository-backup");
        assert_eq!(jobs[0]["status"], "running");
        assert_eq!(jobs[0]["logFilePath"], "logs/r1/old.log");
        assert_eq!(jobs[0]["queuedAt"], "2026-01-01T00:00:00.000Z");
        assert_eq!(jobs[0]["data"], r#"{"repositoryId":"r1"}"#);
        assert_eq!(jobs[1]["name"], "repository-prune");
        assert_eq!(jobs[1]["status"], "incomplete");
        assert_eq!(jobs[1]["logFilePath"], "logs/jobs/h2.jsonl");
        assert_eq!(jobs[1]["queuedAt"], "");
        let ledger =
            select_all(&connection, r#"select * from "kysely_migrations""#).expect("ledger");
        assert_eq!(ledger.len(), 20);
        let tables = select_all(
            &connection,
            "select name from sqlite_master where name = 'runHistory'",
        )
        .expect("t");
        assert!(tables.is_empty());
    }
}
