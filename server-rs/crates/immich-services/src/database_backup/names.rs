use std::sync::LazyLock;

use regex::Regex;

static VALID: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^[0-9A-Za-z_\-.]+\.sql(?:\.gz)?$").ok());
static ROUTINE_OLD: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^immich-db-backup-[0-9]+\.sql\.gz$").ok());
static ROUTINE_NEW: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^immich-db-backup-[0-9]{8}T[0-9]{6}-v.*-pg.*\.sql\.gz$").ok());
static FAILED: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^immich-db-backup-.*\.sql\.gz\.tmp$").ok());
static VERSION: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"-v(.*)-").ok());

fn matches(regex: &LazyLock<Option<Regex>>, text: &str) -> bool {
    regex.as_ref().is_some_and(|regex| regex.is_match(text))
}

pub fn is_valid_database_backup_name(filename: &str) -> bool {
    matches(&VALID, filename)
}

pub fn is_valid_database_routine_backup_name(filename: &str) -> bool {
    matches(&ROUTINE_OLD, filename) || matches(&ROUTINE_NEW, filename)
}

pub fn is_failed_database_backup_name(filename: &str) -> bool {
    matches(&FAILED, filename)
}

pub fn find_database_backup_version(filename: &str) -> Option<String> {
    VERSION
        .as_ref()?
        .captures(filename)?
        .get(1)
        .map(|capture| capture.as_str().to_owned())
}

fn numeric_identifier(text: &str) -> Option<u64> {
    if text.is_empty()
        || !text.bytes().all(|byte| byte.is_ascii_digit())
        || (text.len() > 1 && text.starts_with('0'))
    {
        return None;
    }
    text.parse().ok()
}

fn valid_identifiers(text: &str, allow_leading_zero: bool) -> bool {
    text.split('.').all(|part| {
        !part.is_empty()
            && part
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            && (allow_leading_zero
                || !part.bytes().all(|byte| byte.is_ascii_digit())
                || numeric_identifier(part).is_some())
    })
}

pub fn is_pg_cluster_dump_version(version: &str) -> bool {
    let trimmed = version.trim();
    let trimmed = trimmed.strip_prefix('v').unwrap_or(trimmed);
    let (rest, build) = match trimmed.split_once('+') {
        Some((rest, build)) => (rest, Some(build)),
        None => (trimmed, None),
    };
    if build.is_some_and(|build| !valid_identifiers(build, true)) {
        return false;
    }
    let (main, prerelease) = match rest.split_once('-') {
        Some((main, prerelease)) => (main, Some(prerelease)),
        None => (rest, None),
    };
    if prerelease.is_some_and(|prerelease| !valid_identifiers(prerelease, false)) {
        return false;
    }
    let parts: Vec<&str> = main.split('.').collect();
    let [major, minor, patch] = parts.as_slice() else {
        return false;
    };
    let (Some(major), Some(minor), Some(_)) = (
        numeric_identifier(major),
        numeric_identifier(minor),
        numeric_identifier(patch),
    ) else {
        return false;
    };
    prerelease.is_none() && (major, minor) < (2, 5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_names_like_node() {
        assert!(is_valid_database_backup_name(
            "immich-db-backup-20250729T114018-v1.136.0-pg14.17.sql.gz"
        ));
        assert!(is_valid_database_backup_name("uploaded-a_b.sql"));
        assert!(is_valid_database_backup_name("x.sql.gz"));
        assert!(!is_valid_database_backup_name(".sql"));
        assert!(!is_valid_database_backup_name(".sql.gz"));
        assert!(is_valid_database_backup_name("a.sql.sql.gz"));
        assert!(!is_valid_database_backup_name("a b.sql"));
        assert!(!is_valid_database_backup_name("../a.sql"));
        assert!(!is_valid_database_backup_name("é.sql"));
        assert!(!is_valid_database_backup_name("a.sql.gz.tmp"));
    }

    #[test]
    fn routine_and_failed_names() {
        assert!(is_valid_database_routine_backup_name(
            "immich-db-backup-20250729T114018-v1.136.0-pg14.17.sql.gz"
        ));
        assert!(is_valid_database_routine_backup_name(
            "immich-db-backup-1700000000.sql.gz"
        ));
        assert!(!is_valid_database_routine_backup_name(
            "restore-point-immich-db-backup-20250729T114018-v1.136.0-pg14.17.sql.gz"
        ));
        assert!(!is_valid_database_routine_backup_name(
            "uploaded-immich-db-backup-20250729T114018-v1.136.0-pg14.17.sql.gz"
        ));
        assert!(is_failed_database_backup_name(
            "immich-db-backup-20250729T114018-v1.136.0-pg14.17.sql.gz.tmp"
        ));
        assert!(!is_failed_database_backup_name(
            "restore-point-immich-db-backup-1.sql.gz.tmp"
        ));
    }

    #[test]
    fn versions_and_cluster_dumps() {
        assert_eq!(
            find_database_backup_version("immich-db-backup-20260114T184016-v2.5.0-pg14.19.sql.gz")
                .as_deref(),
            Some("2.5.0")
        );
        assert_eq!(
            find_database_backup_version("uploaded-x-v1-v2-y.sql").as_deref(),
            Some("1-v2")
        );
        assert_eq!(
            find_database_backup_version("development-empty.sql.gz"),
            None
        );
        assert!(is_pg_cluster_dump_version("2.4.0"));
        assert!(is_pg_cluster_dump_version("1.136.0"));
        assert!(is_pg_cluster_dump_version("v2.4.9"));
        assert!(!is_pg_cluster_dump_version("2.5.0"));
        assert!(!is_pg_cluster_dump_version("2.4.0-rc.1"));
        assert!(!is_pg_cluster_dump_version("2.4"));
        assert!(!is_pg_cluster_dump_version("1-v2"));
        assert!(!is_pg_cluster_dump_version("02.4.0"));
    }
}
