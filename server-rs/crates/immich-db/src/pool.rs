use std::str::FromStr;
use std::time::Duration;

use immich_core::enums::DatabaseSslMode;
use immich_core::env::{DatabaseConnection, Env};
use sqlx::PgPool;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions, PgSslMode};

use crate::DbError;

pub const APPLICATION_NAME: &str = "immich-rs";
pub const ACQUIRE_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone)]
pub struct PoolSizes {
    pub api: u32,
    pub jobs: u32,
}

impl PoolSizes {
    pub fn from_env(env: &Env) -> Self {
        Self {
            api: env.rs.api_db_pool,
            jobs: env.rs.jobs_db_pool,
        }
    }
}

pub fn ssl_mode(mode: DatabaseSslMode) -> PgSslMode {
    match mode {
        DatabaseSslMode::Disable => PgSslMode::Disable,
        DatabaseSslMode::Allow => PgSslMode::Allow,
        DatabaseSslMode::Prefer => PgSslMode::Prefer,
        DatabaseSslMode::Require => PgSslMode::Require,
        DatabaseSslMode::VerifyFull => PgSslMode::VerifyFull,
    }
}

fn url_ssl_mode(value: &str) -> Result<PgSslMode, DbError> {
    match value {
        "true" => Ok(PgSslMode::Require),
        "false" => Ok(PgSslMode::Disable),
        other => PgSslMode::from_str(other)
            .map_err(|error| DbError::Config(format!("invalid ssl mode '{other}': {error}"))),
    }
}

fn options_from_url(raw: &str) -> Result<PgConnectOptions, DbError> {
    let mut url = url::Url::parse(raw)
        .map_err(|error| DbError::Config(format!("invalid DB_URL: {error}")))?;
    let pairs: Vec<(String, String)> = url
        .query_pairs()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    let explicit_mode = pairs
        .iter()
        .find(|(key, _)| key == "sslmode" || key == "ssl-mode")
        .map(|(_, value)| value.clone());
    let legacy_ssl = pairs
        .iter()
        .find(|(key, _)| key == "ssl")
        .map(|(_, value)| value.clone());
    let remaining: Vec<&(String, String)> = pairs
        .iter()
        .filter(|(key, _)| key != "ssl" && key != "sslmode" && key != "ssl-mode")
        .collect();
    if remaining.is_empty() {
        url.set_query(None);
    } else {
        url.query_pairs_mut()
            .clear()
            .extend_pairs(remaining.iter().map(|(k, v)| (k.as_str(), v.as_str())));
    }

    let options = PgConnectOptions::from_str(url.as_str())?;
    let mode = match explicit_mode.or(legacy_ssl) {
        Some(value) => url_ssl_mode(&value)?,
        None if std::env::var_os("PGSSLMODE").is_some() => options.get_ssl_mode(),
        None => PgSslMode::Disable,
    };
    Ok(options.ssl_mode(mode))
}

pub fn connect_options(connection: &DatabaseConnection) -> Result<PgConnectOptions, DbError> {
    let options = match connection {
        DatabaseConnection::Url { url } => options_from_url(url)?,
        DatabaseConnection::Parts {
            host,
            port,
            username,
            password,
            database,
            ssl,
        } => {
            let options = PgConnectOptions::new_without_pgpass()
                .port(*port)
                .username(username)
                .password(password)
                .database(database)
                .ssl_mode(ssl.map(ssl_mode).unwrap_or(PgSslMode::Disable));
            if host.starts_with('/') {
                options.socket(host)
            } else {
                options.host(host)
            }
        }
    };
    Ok(match options.get_application_name() {
        Some(_) => options,
        None => options.application_name(APPLICATION_NAME),
    })
}

pub fn pool_options(max_connections: u32) -> PgPoolOptions {
    PgPoolOptions::new()
        .max_connections(max_connections.max(1))
        .min_connections(0)
        .acquire_timeout(ACQUIRE_TIMEOUT)
}

pub async fn connect_pool(
    options: &PgConnectOptions,
    max_connections: u32,
) -> Result<PgPool, DbError> {
    Ok(pool_options(max_connections)
        .connect_with(options.clone())
        .await?)
}

pub fn connect_pool_lazy(options: &PgConnectOptions, max_connections: u32) -> PgPool {
    pool_options(max_connections).connect_lazy_with(options.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts(connection: DatabaseConnection) -> PgConnectOptions {
        match connect_options(&connection) {
            Ok(options) => options,
            Err(error) => panic!("{error}"),
        }
    }

    #[test]
    fn parts_default_to_no_tls() {
        let options = opts(DatabaseConnection::Parts {
            host: "database".into(),
            port: 5432,
            username: "postgres".into(),
            password: "postgres".into(),
            database: "immich".into(),
            ssl: None,
        });
        assert_eq!(options.get_host(), "database");
        assert_eq!(options.get_port(), 5432);
        assert_eq!(options.get_username(), "postgres");
        assert_eq!(options.get_database(), Some("immich"));
        assert!(matches!(options.get_ssl_mode(), PgSslMode::Disable));

        let options = opts(DatabaseConnection::Parts {
            host: "db".into(),
            port: 5440,
            username: "u".into(),
            password: "p".into(),
            database: "d".into(),
            ssl: Some(DatabaseSslMode::VerifyFull),
        });
        assert!(matches!(options.get_ssl_mode(), PgSslMode::VerifyFull));
    }

    #[test]
    fn urls_support_sslmode_and_legacy_ssl() {
        let options = opts(DatabaseConnection::Url {
            url: "postgres://a:b@host:5441/db".into(),
        });
        assert_eq!(options.get_host(), "host");
        assert_eq!(options.get_port(), 5441);
        assert_eq!(options.get_database(), Some("db"));
        assert!(matches!(options.get_ssl_mode(), PgSslMode::Disable));

        let options = opts(DatabaseConnection::Url {
            url: "postgres://a:b@host/db?sslmode=require".into(),
        });
        assert!(matches!(options.get_ssl_mode(), PgSslMode::Require));

        let options = opts(DatabaseConnection::Url {
            url: "postgresql://a:b@host/db?ssl=true&application_name=x".into(),
        });
        assert!(matches!(options.get_ssl_mode(), PgSslMode::Require));

        assert!(
            connect_options(&DatabaseConnection::Url {
                url: "not a url".into()
            })
            .is_err()
        );
    }
}
