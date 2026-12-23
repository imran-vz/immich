use std::cmp::Ordering;

use immich_core::enums::{DatabaseExtension, DatabaseLock, VectorIndex};
use immich_core::env::Env;
use semver::Version;
use sqlx::PgPool;

use crate::ledger::{self, LedgerState};
use crate::rs_migrations;
use crate::upgrade::{self, Assessment};
use crate::{Db, DbError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VersionRange {
    pub text: &'static str,
    pub min: (u64, u64, u64),
    pub max_exclusive: Option<(u64, u64, u64)>,
}

impl VersionRange {
    pub fn satisfies(&self, version: &Version) -> bool {
        if !version.pre.is_empty() {
            return false;
        }
        let tuple = (version.major, version.minor, version.patch);
        tuple >= self.min && self.max_exclusive.is_none_or(|max| tuple < max)
    }
}

pub const POSTGRES_VERSION_RANGE: VersionRange = VersionRange {
    text: ">=14.0.0",
    min: (14, 0, 0),
    max_exclusive: None,
};
pub const VECTORCHORD_VERSION_RANGE: VersionRange = VersionRange {
    text: ">=0.4 <2",
    min: (0, 4, 0),
    max_exclusive: Some((2, 0, 0)),
};
pub const VECTOR_VERSION_RANGE: VersionRange = VersionRange {
    text: ">=0.7 <2",
    min: (0, 7, 0),
    max_exclusive: Some((2, 0, 0)),
};

pub fn extension_version_range(extension: DatabaseExtension) -> Result<VersionRange, DbError> {
    match extension {
        DatabaseExtension::VectorChord => Ok(VECTORCHORD_VERSION_RANGE),
        DatabaseExtension::Vector => Ok(VECTOR_VERSION_RANGE),
        other => Err(DbError::Boot(format!(
            "Unsupported vector extension: '{other}'"
        ))),
    }
}

pub fn coerce_version(value: &str) -> Option<Version> {
    let bytes = value.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index].is_ascii_digit() && (index == 0 || !bytes[index - 1].is_ascii_digit()) {
            let mut parts = [0u64; 3];
            let mut cursor = index;
            let mut count = 0;
            while count < 3 {
                let start = cursor;
                while cursor < bytes.len() && bytes[cursor].is_ascii_digit() {
                    cursor += 1;
                }
                if cursor == start || cursor - start > 16 {
                    break;
                }
                parts[count] = value[start..cursor].parse().ok()?;
                count += 1;
                if count < 3
                    && cursor + 1 < bytes.len()
                    && bytes[cursor] == b'.'
                    && bytes[cursor + 1].is_ascii_digit()
                {
                    cursor += 1;
                } else {
                    break;
                }
            }
            if count > 0 {
                return Some(Version::new(parts[0], parts[1], parts[2]));
            }
        }
        index += 1;
    }
    None
}

fn parse_version(value: &str) -> Result<Version, DbError> {
    Version::parse(value).map_err(|_| DbError::Boot(format!("Invalid Version: {value}")))
}

pub fn check_postgres_version(version: &str) -> Result<(), DbError> {
    match coerce_version(version) {
        Some(current) if POSTGRES_VERSION_RANGE.satisfies(&current) => Ok(()),
        _ => Err(DbError::Boot(format!(
            "Invalid PostgreSQL version. Found {version}, but needed {}. Please use a supported version.",
            POSTGRES_VERSION_RANGE.text
        ))),
    }
}

pub mod messages {
    pub fn not_installed(name: &str) -> String {
        format!(
            "The {name} extension is not available in this Postgres instance.\n    If using a container image, ensure the image has the extension installed."
        )
    }

    pub fn nightly_version(name: &str, extension: &str, version: &str) -> String {
        format!(
            "\n    The {name} extension version is {version}, which means it is a nightly release.\n\n    Please run 'DROP EXTENSION IF EXISTS {extension}' and switch to a release version.\n    See https://docs.immich.app/guides/database-queries for how to query the database."
        )
    }

    pub fn out_of_range(name: &str, version: &str, range: &str) -> String {
        format!(
            "The {name} extension version is {version}, but Immich only supports {range}.\n    Please change {name} to a compatible version in the Postgres instance."
        )
    }

    pub fn invalid_downgrade(
        name: &str,
        installed_version: &str,
        available_version: &str,
    ) -> String {
        format!(
            "The database currently has {name} {installed_version} activated, but the Postgres instance only has {available_version} available.\n    This most likely means the extension was downgraded.\n    If {name} {installed_version} is compatible with Immich, please ensure the Postgres instance has this available."
        )
    }

    pub fn create_failed(name: &str, extension: &str) -> String {
        format!(
            "Failed to activate {name} extension.\n    Please ensure the Postgres instance has {name} installed.\n\n    If the Postgres instance already has {name} installed, Immich may not have the necessary permissions to activate it.\n    In this case, please run 'CREATE EXTENSION IF NOT EXISTS {extension} CASCADE' manually as a superuser.\n    See https://docs.immich.app/guides/database-queries for how to query the database."
        )
    }

    pub fn update_available(
        name: &str,
        extension: &str,
        installed_version: &str,
        available_version: &str,
    ) -> String {
        format!(
            "The {name} extension is at {installed_version} but {available_version} is available.\n    The Rust server does not update extensions; run 'ALTER EXTENSION {extension} UPDATE' as a superuser and restart, or start the Node server once."
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct ExtensionVersion {
    pub name: String,
    #[sqlx(rename = "availableVersion")]
    pub available_version: Option<String>,
    #[sqlx(rename = "installedVersion")]
    pub installed_version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtensionCheck {
    Ok,
    NotActivated,
    UpdateAvailable {
        installed: String,
        available: String,
    },
}

pub fn check_extension(
    extension: DatabaseExtension,
    versions: &[ExtensionVersion],
) -> Result<ExtensionCheck, DbError> {
    let name = extension.display_name();
    let range = extension_version_range(extension)?;
    let found = versions
        .iter()
        .find(|version| version.name == extension.as_str());
    let installed = found.and_then(|version| version.installed_version.clone());
    let Some(available) = found.and_then(|version| version.available_version.clone()) else {
        return Err(DbError::Boot(messages::not_installed(name)));
    };

    let available_version = parse_version(&available)?;
    let installed_version = installed.as_deref().map(parse_version).transpose()?;
    let nightly = Version::new(0, 0, 0);
    if available_version == nightly || installed_version.as_ref() == Some(&nightly) {
        return Err(DbError::Boot(messages::nightly_version(
            name,
            extension.as_str(),
            "0.0.0",
        )));
    }

    if !range.satisfies(&available_version) {
        return Err(DbError::Boot(messages::out_of_range(
            name, &available, range.text,
        )));
    }

    let (Some(installed), Some(installed_version)) = (installed, installed_version) else {
        return Ok(ExtensionCheck::NotActivated);
    };

    match available_version.cmp_precedence(&installed_version) {
        Ordering::Greater if !range.satisfies(&installed_version) => Err(DbError::Boot(
            messages::update_available(name, extension.as_str(), &installed, &available),
        )),
        Ordering::Greater => Ok(ExtensionCheck::UpdateAvailable {
            installed,
            available,
        }),
        _ if !range.satisfies(&installed_version) => Err(DbError::Boot(messages::out_of_range(
            name, &installed, range.text,
        ))),
        Ordering::Less => Err(DbError::Boot(messages::invalid_downgrade(
            name, &installed, &available,
        ))),
        Ordering::Equal => Ok(ExtensionCheck::Ok),
    }
}

pub async fn get_postgres_version(pool: &PgPool) -> Result<String, sqlx::Error> {
    sqlx::query_scalar("SHOW server_version")
        .fetch_one(pool)
        .await
}

pub async fn get_extension_versions(
    pool: &PgPool,
    extensions: &[DatabaseExtension],
) -> Result<Vec<ExtensionVersion>, sqlx::Error> {
    let names: Vec<&str> = extensions
        .iter()
        .map(|extension| extension.as_str())
        .collect();
    sqlx::query_as(
        "SELECT name, default_version AS \"availableVersion\", installed_version AS \"installedVersion\"
         FROM pg_available_extensions
         WHERE name = ANY($1)",
    )
    .bind(names)
    .fetch_all(pool)
    .await
}

pub async fn detect_vector_extension(
    pool: &PgPool,
    configured: Option<DatabaseExtension>,
) -> Result<DatabaseExtension, DbError> {
    if let Some(extension) = configured {
        return Ok(extension);
    }
    let names: Vec<&str> = DatabaseExtension::VECTOR_EXTENSIONS
        .iter()
        .map(|extension| extension.as_str())
        .collect();
    let available: Vec<String> =
        sqlx::query_scalar("SELECT name FROM pg_available_extensions WHERE name = ANY($1)")
            .bind(&names)
            .fetch_all(pool)
            .await?;
    DatabaseExtension::VECTOR_EXTENSIONS
        .iter()
        .copied()
        .find(|extension| available.iter().any(|name| name == extension.as_str()))
        .ok_or_else(|| {
            DbError::Boot(format!(
                "No vector extension found. Available extensions: {}",
                names.join(", ")
            ))
        })
}

pub async fn get_database_name(pool: &PgPool) -> Result<String, sqlx::Error> {
    sqlx::query_scalar("SELECT current_database()")
        .fetch_one(pool)
        .await
}

pub fn quote_ident(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\"\""))
}

pub async fn set_default_probes(pool: &PgPool) -> Result<(), sqlx::Error> {
    let database = get_database_name(pool).await?;
    let statement = format!(
        "ALTER DATABASE {} SET vchordrq.probes = 1",
        quote_ident(&database)
    );
    sqlx::raw_sql(sqlx::AssertSqlSafe(statement))
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn create_extension(
    pool: &PgPool,
    extension: DatabaseExtension,
) -> Result<(), sqlx::Error> {
    tracing::info!(target: "DatabaseRepository", "Creating {} extension", extension.display_name());
    let statement = format!(
        "CREATE EXTENSION IF NOT EXISTS {} CASCADE",
        quote_ident(extension.as_str())
    );
    sqlx::raw_sql(sqlx::AssertSqlSafe(statement))
        .execute(pool)
        .await?;
    if extension == DatabaseExtension::VectorChord {
        set_default_probes(pool).await?;
    }
    Ok(())
}

pub async fn prewarm(
    pool: &PgPool,
    extension: DatabaseExtension,
    index: VectorIndex,
) -> Result<(), sqlx::Error> {
    if extension != DatabaseExtension::VectorChord {
        return Ok(());
    }
    tracing::debug!(target: "DatabaseRepository", "Prewarming {index}");
    sqlx::query("SELECT vchordrq_prewarm($1)")
        .bind(index.as_str())
        .execute(pool)
        .await?;
    Ok(())
}

async fn reindex_vectorchord_if_needed(
    pool: &PgPool,
    extension: DatabaseExtension,
    index: VectorIndex,
    indexdef: &str,
) -> Result<(), sqlx::Error> {
    use crate::repos::smart_search::{
        VECTORCHORD_LIST_SLACK_FACTOR, parse_lists, reindex_vectors, set_probes, target_list_count,
        target_probe_count,
    };
    let lists = parse_lists(indexdef);
    let count = crate::repos::smart_search::get_row_count(pool, index.table()).await?;
    #[allow(clippy::cast_precision_loss)]
    let count = count as f64;
    let target_lists = target_list_count(count);
    tracing::info!(target: "DatabaseRepository", "targetLists={target_lists}, current={lists} for {index} of {count} rows");
    let lower = indexdef.to_lowercase();
    let current_type = lower.contains("halfvec") && lower.contains("using vchordrq");
    if !current_type
        || (lists != target_lists
            && lists != target_list_count(count * VECTORCHORD_LIST_SLACK_FACTOR))
    {
        set_probes(index, target_probe_count(target_lists));
        return reindex_vectors(pool, extension, index, Some(target_lists)).await;
    }
    set_probes(index, target_probe_count(lists));
    Ok(())
}

async fn reindex_vectors_inner(
    pool: &PgPool,
    extension: DatabaseExtension,
    indexes: &[VectorIndex],
) -> Result<(), sqlx::Error> {
    use crate::repos::smart_search::reindex_vectors;
    let names: Vec<&str> = indexes.iter().map(|index| index.as_str()).collect();
    let rows: Vec<(String, String)> =
        sqlx::query_as("SELECT indexdef, indexname FROM pg_indexes WHERE indexname = ANY($1)")
            .bind(&names)
            .fetch_all(pool)
            .await?;

    let mut tasks: Vec<futures::future::BoxFuture<'_, Result<(), sqlx::Error>>> = Vec::new();
    for index in indexes.iter().copied() {
        let Some((indexdef, _)) = rows.iter().find(|(_, name)| name == index.as_str()) else {
            tasks.push(Box::pin(reindex_vectors(pool, extension, index, None)));
            continue;
        };
        match extension {
            DatabaseExtension::Vector => {
                let lower = indexdef.to_lowercase();
                if !(lower.contains("halfvec") && lower.contains("using hnsw")) {
                    tasks.push(Box::pin(reindex_vectors(pool, extension, index, None)));
                }
            }
            DatabaseExtension::VectorChord => {
                tasks.push(Box::pin(reindex_vectorchord_if_needed(
                    pool, extension, index, indexdef,
                )));
            }
            _ => {}
        }
    }
    for result in futures::future::join_all(tasks).await {
        result?;
    }
    Ok(())
}

pub async fn reindex_vectors_if_needed(
    pool: &PgPool,
    extension: DatabaseExtension,
    indexes: &[VectorIndex],
) -> Result<(), DbError> {
    reindex_vectors_inner(pool, extension, indexes).await.map_err(|error| {
        tracing::warn!(target: "DatabaseService", "Could not run vector reindexing checks. If the extension was updated, please restart the Postgres instance. If you are upgrading directly from a version below 1.107.2, please upgrade to 1.107.2 first.");
        DbError::from(error)
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BootReport {
    pub postgres_version: String,
    pub vector_extension: DatabaseExtension,
    pub baseline_applied: bool,
    pub ledger_count: usize,
    pub migrations_applied: Vec<String>,
    pub rs_migrations_applied: Vec<String>,
}

pub async fn run_boot_checks(db: &Db, env: &Env) -> Result<BootReport, DbError> {
    let pool = &db.api;
    let postgres_version = get_postgres_version(pool).await?;
    check_postgres_version(&postgres_version)?;

    db.with_lock(DatabaseLock::Migrations, || async {
        let extension = detect_vector_extension(pool, env.database.vector_extension).await?;
        let name = extension.display_name();
        check_extension(extension, &get_extension_versions(pool, DatabaseExtension::VECTOR_EXTENSIONS).await?)?;

        let mut baseline_applied = false;
        let mut pending_upgrade = false;
        let ledger_count = match upgrade::assess(pool).await? {
            Assessment::Current { count } => count,
            Assessment::Upgrade { pending, .. } if env.database.skip_migrations => {
                return Err(DbError::Boot(format!(
                    "The database is missing migrations that this server would apply ({}), but DB_SKIP_MIGRATIONS is set. Unset it to upgrade the database.",
                    pending.join(", ")
                )));
            }
            Assessment::Upgrade { count, .. } => {
                pending_upgrade = true;
                count
            }
            Assessment::Fresh if env.database.skip_migrations => {
                return Err(DbError::Baseline(
                    "the database has no Immich schema and DB_SKIP_MIGRATIONS is set, so the baseline was not applied"
                        .to_owned(),
                ));
            }
            Assessment::Fresh => {
                tracing::info!(target: "DatabaseRepository", "Fresh database detected, applying baseline schema");
                ledger::apply_baseline(pool).await?;
                if extension == DatabaseExtension::VectorChord {
                    set_default_probes(pool).await?;
                }
                baseline_applied = true;
                match ledger::check_ledger(pool).await? {
                    LedgerState::Current { count } => count,
                    LedgerState::Fresh => {
                        return Err(DbError::Baseline(
                            "baseline.sql did not populate kysely_migrations".to_owned(),
                        ));
                    }
                }
            }
        };

        match check_extension(extension, &get_extension_versions(pool, DatabaseExtension::VECTOR_EXTENSIONS).await?)? {
            ExtensionCheck::Ok => {}
            ExtensionCheck::NotActivated => {
                create_extension(pool, extension).await.map_err(|error| {
                    DbError::Boot(format!(
                        "{}\n    {error}",
                        messages::create_failed(name, extension.as_str())
                    ))
                })?;
            }
            ExtensionCheck::UpdateAvailable { installed, available } => {
                tracing::warn!(
                    target: "DatabaseService",
                    "{}",
                    messages::update_available(name, extension.as_str(), &installed, &available)
                );
            }
        }

        reindex_vectors_if_needed(pool, extension, &[VectorIndex::Clip, VectorIndex::Face]).await?;
        let migrations_applied = if pending_upgrade {
            upgrade::run_migrations(pool).await?
        } else {
            Vec::new()
        };
        let rs_migrations_applied = rs_migrations::run_rs_migrations(pool).await?;
        let vacuum = async {
            if !migrations_applied.is_empty() {
                crate::repos::smart_search::vacuum(pool, true, None).await;
            }
        };
        let (_, clip, face) = futures::join!(
            vacuum,
            prewarm(pool, extension, VectorIndex::Clip),
            prewarm(pool, extension, VectorIndex::Face)
        );
        clip?;
        face?;

        Ok(BootReport {
            postgres_version: postgres_version.clone(),
            vector_extension: extension,
            baseline_applied,
            ledger_count: ledger_count + migrations_applied.len(),
            migrations_applied,
            rs_migrations_applied,
        })
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn versions(
        name: &str,
        available: Option<&str>,
        installed: Option<&str>,
    ) -> Vec<ExtensionVersion> {
        vec![ExtensionVersion {
            name: name.into(),
            available_version: available.map(Into::into),
            installed_version: installed.map(Into::into),
        }]
    }

    fn boot_message(result: Result<ExtensionCheck, DbError>) -> String {
        match result {
            Err(DbError::Boot(message)) => message,
            other => panic!("expected boot error, got {other:?}"),
        }
    }

    #[test]
    fn coerces_postgres_versions() {
        assert_eq!(
            coerce_version("19.0 (Debian 19.0-1.pgdg13+1)"),
            Some(Version::new(19, 0, 0))
        );
        assert_eq!(coerce_version("14.12"), Some(Version::new(14, 12, 0)));
        assert_eq!(coerce_version("19beta1"), Some(Version::new(19, 0, 0)));
        assert_eq!(coerce_version("v1.2.3.4"), Some(Version::new(1, 2, 3)));
        assert_eq!(coerce_version("abc"), None);
        assert!(check_postgres_version("16.4").is_ok());
        assert_eq!(
            check_postgres_version("13.9").err().map(|error| error.to_string()),
            Some("Invalid PostgreSQL version. Found 13.9, but needed >=14.0.0. Please use a supported version.".into())
        );
    }

    #[test]
    fn version_ranges_match_node_semver() {
        assert!(VECTORCHORD_VERSION_RANGE.satisfies(&Version::new(0, 4, 0)));
        assert!(VECTORCHORD_VERSION_RANGE.satisfies(&Version::new(1, 5, 0)));
        assert!(!VECTORCHORD_VERSION_RANGE.satisfies(&Version::new(2, 0, 0)));
        assert!(!VECTORCHORD_VERSION_RANGE.satisfies(&Version::new(0, 3, 9)));
        assert!(!VECTOR_VERSION_RANGE.satisfies(&Version::new(0, 6, 2)));
        let pre = Version::parse("1.0.0-rc.1").ok();
        assert!(pre.is_some_and(|pre| !VECTORCHORD_VERSION_RANGE.satisfies(&pre)));
    }

    #[test]
    fn checks_extension_versions() {
        let vchord = DatabaseExtension::VectorChord;
        assert_eq!(
            check_extension(vchord, &versions("vchord", Some("1.5.0"), Some("1.5.0"))).ok(),
            Some(ExtensionCheck::Ok)
        );
        assert_eq!(
            check_extension(vchord, &versions("vchord", Some("1.5.0"), None)).ok(),
            Some(ExtensionCheck::NotActivated)
        );
        assert_eq!(
            check_extension(vchord, &versions("vchord", Some("1.5.0"), Some("0.4.3"))).ok(),
            Some(ExtensionCheck::UpdateAvailable {
                installed: "0.4.3".into(),
                available: "1.5.0".into()
            })
        );
        assert!(
            boot_message(check_extension(vchord, &[]))
                .starts_with("The VectorChord extension is not available")
        );
        assert!(
            boot_message(check_extension(
                vchord,
                &versions("vchord", Some("0.0.0"), None)
            ))
            .contains("nightly release")
        );
        assert_eq!(
            boot_message(check_extension(
                vchord,
                &versions("vchord", Some("2.1.0"), None)
            )),
            "The VectorChord extension version is 2.1.0, but Immich only supports >=0.4 <2.\n    Please change VectorChord to a compatible version in the Postgres instance."
        );
        assert!(
            boot_message(check_extension(
                vchord,
                &versions("vchord", Some("1.4.0"), Some("1.5.0"))
            ))
            .contains("downgraded")
        );
        assert!(
            boot_message(check_extension(
                vchord,
                &versions("vchord", Some("0.4.0"), Some("0.3.0"))
            ))
            .contains("ALTER EXTENSION vchord UPDATE")
        );
        assert!(check_extension(DatabaseExtension::Cube, &[]).is_err());
    }
}
