use immich_core::env::DatabaseConnection;
use immich_db::boot::{coerce_version, get_postgres_version};
use url::Url;

use super::BackupError;
use crate::ctx::Ctx;

const LOG_TARGET: &str = "DatabaseBackupService";
pub const BIN_DIR_OVERRIDE: &str = "IMMICH_RS_PG_BIN_DIR";
pub const RS_SCHEMA_EXCLUSION: &str = "--exclude-schema=immich_rs";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PgBin {
    PgDump,
    PgDumpAll,
    Psql,
}

impl PgBin {
    pub const fn as_str(self) -> &'static str {
        match self {
            PgBin::PgDump => "pg_dump",
            PgBin::PgDumpAll => "pg_dumpall",
            PgBin::Psql => "psql",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PgLaunch {
    pub bin: String,
    pub args: Vec<String>,
    pub username: String,
    pub password: String,
    pub version: String,
    pub major: u64,
}

fn url_arguments(url: &str) -> (String, Option<String>, Option<String>) {
    let Ok(mut parsed) = Url::parse(url) else {
        return (url.to_owned(), None, None);
    };
    let pairs: Vec<(String, String)> = parsed
        .query_pairs()
        .filter(|(key, _)| key != "uselibpqcompat")
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
        .collect();
    if parsed.query().is_some() {
        if pairs.is_empty() {
            parsed.set_query(None);
        } else {
            parsed.query_pairs_mut().clear().extend_pairs(&pairs);
        }
    }
    let username = Some(parsed.username().to_owned())
        .filter(|username| !username.is_empty())
        .or_else(|| {
            pairs
                .iter()
                .find(|(key, _)| key == "user")
                .map(|(_, value)| value.clone())
        });
    let password = Some(parsed.password().unwrap_or_default().to_owned());
    (parsed.to_string(), username, password)
}

pub fn launch_arguments(
    connection: &DatabaseConnection,
    bin: PgBin,
    single_transaction: bool,
) -> (Vec<String>, String, String) {
    let mut args = Vec::new();
    let (username, password) = match connection {
        DatabaseConnection::Url { url } => {
            if bin != PgBin::PgDump {
                args.push("--dbname".to_owned());
            }
            let (url, username, password) = url_arguments(url);
            args.push(url);
            (
                username.unwrap_or_else(|| "postgres".to_owned()),
                password.unwrap_or_default(),
            )
        }
        DatabaseConnection::Parts {
            host,
            port,
            username,
            password,
            database,
            ..
        } => {
            args.extend([
                "--username".to_owned(),
                username.clone(),
                "--host".to_owned(),
                host.clone(),
                "--port".to_owned(),
                port.to_string(),
            ]);
            match bin {
                PgBin::PgDump => {}
                PgBin::PgDumpAll => args.push("--database".to_owned()),
                PgBin::Psql => args.push("--dbname".to_owned()),
            }
            args.push(database.clone());
            (username.clone(), password.clone())
        }
    };
    match bin {
        PgBin::PgDump | PgBin::PgDumpAll => {
            args.extend(["--clean".to_owned(), "--if-exists".to_owned()]);
            if bin == PgBin::PgDump {
                args.push(RS_SCHEMA_EXCLUSION.to_owned());
            }
        }
        PgBin::Psql => {
            if single_transaction {
                args.extend([
                    "--single-transaction".to_owned(),
                    "--set".to_owned(),
                    "ON_ERROR_STOP=on".to_owned(),
                ]);
            }
            args.extend(["--echo-all".to_owned(), "--output=/dev/null".to_owned()]);
        }
    }
    (args, username, password)
}

pub fn bin_path(major: u64, bin: PgBin) -> String {
    match std::env::var(BIN_DIR_OVERRIDE) {
        Ok(dir) if !dir.is_empty() => format!("{}/{}", dir.trim_end_matches('/'), bin.as_str()),
        _ => format!("/usr/lib/postgresql/{major}/bin/{}", bin.as_str()),
    }
}

pub fn supported_major(version: &str) -> Option<u64> {
    let coerced = coerce_version(version)?;
    (coerced.major >= 14 && coerced.major < 20 && coerced.major > 0).then_some(coerced.major)
}

pub async fn build_postgres_launch_arguments(
    ctx: &Ctx,
    bin: PgBin,
    single_transaction: bool,
) -> Result<PgLaunch, BackupError> {
    let version = get_postgres_version(&ctx.db.api)
        .await
        .map_err(BackupError::from_display)?;
    let (args, username, password) =
        launch_arguments(&ctx.env.database.connection, bin, single_transaction);
    let Some(major) = supported_major(&version) else {
        tracing::error!(target: LOG_TARGET, "Database Restore Failure: Unsupported PostgreSQL version: {version}");
        return Err(BackupError::UnsupportedPostgres(version));
    };
    Ok(PgLaunch {
        bin: bin_path(major, bin),
        args,
        username,
        password,
        version,
        major,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(value: &str) -> DatabaseConnection {
        DatabaseConnection::Url {
            url: value.to_owned(),
        }
    }

    #[test]
    fn url_connections() {
        let (args, username, password) = launch_arguments(
            &url("postgres://immich:secret@db:5432/immich?uselibpqcompat=true&sslmode=require"),
            PgBin::PgDump,
            false,
        );
        assert_eq!(
            args,
            vec![
                "postgres://immich:secret@db:5432/immich?sslmode=require",
                "--clean",
                "--if-exists",
                RS_SCHEMA_EXCLUSION,
            ]
        );
        assert_eq!((username.as_str(), password.as_str()), ("immich", "secret"));

        let (args, username, password) = launch_arguments(
            &url("postgres://db:5432/immich?user=bob&uselibpqcompat=true"),
            PgBin::Psql,
            true,
        );
        assert_eq!(
            args,
            vec![
                "--dbname",
                "postgres://db:5432/immich?user=bob",
                "--single-transaction",
                "--set",
                "ON_ERROR_STOP=on",
                "--echo-all",
                "--output=/dev/null",
            ]
        );
        assert_eq!((username.as_str(), password.as_str()), ("bob", ""));

        let (args, username, _) = launch_arguments(&url("not a url"), PgBin::Psql, false);
        assert_eq!(
            args,
            vec!["--dbname", "not a url", "--echo-all", "--output=/dev/null"]
        );
        assert_eq!(username, "postgres");
    }

    #[test]
    fn part_connections() {
        let connection = DatabaseConnection::Parts {
            host: "database".to_owned(),
            port: 5432,
            username: "postgres".to_owned(),
            password: "pw".to_owned(),
            database: "immich".to_owned(),
            ssl: None,
        };
        let (args, _, password) = launch_arguments(&connection, PgBin::PgDumpAll, false);
        assert_eq!(
            args,
            vec![
                "--username",
                "postgres",
                "--host",
                "database",
                "--port",
                "5432",
                "--database",
                "immich",
                "--clean",
                "--if-exists",
            ]
        );
        assert_eq!(password, "pw");
    }

    #[test]
    fn postgres_versions() {
        assert_eq!(supported_major("19.0 (Debian 19.0-1.pgdg12+1)"), Some(19));
        assert_eq!(supported_major("14.17"), Some(14));
        assert_eq!(supported_major("13.4"), None);
        assert_eq!(supported_major("20.0"), None);
        assert_eq!(supported_major("garbage"), None);
    }
}
