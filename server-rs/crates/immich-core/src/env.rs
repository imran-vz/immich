use std::collections::{BTreeMap, HashMap};
use std::net::IpAddr;
use std::path::Path;
use std::str::FromStr;

use base64::Engine;

use crate::enums::{
    DatabaseExtension, DatabaseSslMode, ImmichEnvironment, ImmichTelemetry, ImmichWorker,
    LogFormat, LogLevel,
};

pub const CONFIG_ENV_PREFIX: &str = "IMMICH_CONFIG_";
pub const CONFIG_FILE_ENV: &str = "IMMICH_CONFIG_FILE";
pub const DEPRECATED_CONFIG_VARIABLES: &[(&str, &str)] = &[
    ("IMMICH_LOG_LEVEL", "IMMICH_CONFIG_LOGGING_LEVEL"),
    (
        "IMMICH_MACHINE_LEARNING_ENABLED",
        "IMMICH_CONFIG_MACHINE_LEARNING_ENABLED",
    ),
    (
        "IMMICH_MACHINE_LEARNING_URL",
        "IMMICH_CONFIG_MACHINE_LEARNING_URLS",
    ),
];
pub const CITIES_FILE: &str = "cities500.txt";
pub const MEDIA_LOCATION_CANDIDATES: &[&str] = &["/data", "/usr/src/app/upload"];
pub const MEDIA_LOCATION_FALLBACK: &str = "/usr/src/app/upload";
pub const DEFAULT_DB_POOL_SIZE: u32 = 10;

const STRING_BOOL_TRUTHY: &[&str] = &["true", "1", "yes", "on", "y", "enabled"];
const STRING_BOOL_FALSY: &[&str] = &["false", "0", "no", "off", "n", "disabled"];

const PRODUCTION_KEYS: LicensePublicKey = LicensePublicKey {
    client: "LS0tLS1CRUdJTiBQVUJMSUMgS0VZLS0tLS0KTUlJQklqQU5CZ2txaGtpRzl3MEJBUUVGQUFPQ0FROEFNSUlCQ2dLQ0FRRUF2LzdTMzJjUkE1KysxTm5WRHNDTQpzcFAvakpISU1xT0pYRm5oNE53QTJPcHorUk1mZGNvOTJQc09naCt3d1FlRXYxVTJjMnBqelRpUS8ybHJLcS9rCnpKUmxYd2M0Y1Vlc1FETUpPRitQMnFPTlBiQUprWHZDWFlCVUxpdENJa29Md2ZoU0dOanlJS2FSRGhkL3ROeU4KOCtoTlJabllUMWhTSWo5U0NrS3hVQ096YXRQVjRtQ0RlclMrYkUrZ0VVZVdwOTlWOWF6dkYwRkltblRXcFFTdwpjOHdFWmdPTWg0c3ZoNmFpY3dkemtQQ3dFTGFrMFZhQkgzMUJFVUNRTGI5K0FJdEhBVXRKQ0t4aGI1V2pzMXM5CmJyWGZpMHZycGdjWi82RGFuWTJxZlNQem5PbXZEMkZycmxTMXE0SkpOM1ZvN1d3LzBZeS95TWNtelRXWmhHdWgKVVFJREFRQUIKLS0tLS1FTkQgUFVCTElDIEtFWS0tLS0tDQo=",
    server: "LS0tLS1CRUdJTiBQVUJMSUMgS0VZLS0tLS0KTUlJQklqQU5CZ2txaGtpRzl3MEJBUUVGQUFPQ0FROEFNSUlCQ2dLQ0FRRUFvcG5ZRGEwYS9kVTVJZUc3NGlFRQpNd2RBS2pzTmN6TGRDcVJkMVo5eTVUMndqTzdlWUlPZUpUc2wzNTBzUjBwNEtmU1VEU1h2QzlOcERwYzF0T0tsCjVzaEMvQXhwdlFBTENva0Y0anQ4dnJyZDlmQ2FYYzFUcVJiT21uaGl1Z0Q2dmtyME8vRmIzVURpM1UwVHZoUFAKbFBkdlNhd3pMcldaUExmbUhWVnJiclNLbW45SWVTZ3kwN3VrV1RJeUxzY2lOcnZuQnl3c0phUmVEdW9OV1BCSApVL21vMm1YYThtNHdNV2hpWGVoaUlPUXFNdVNVZ1BlQ3NXajhVVngxQ0dsUnpQREEwYlZOUXZlS1hXVnhjRUk2ClVMRWdKeTJGNDlsSDArYVlDbUJmN05FcjZWUTJXQjk1ZXZUS1hLdm4wcUlNN25nRmxjVUF3NmZ1VjFjTkNUSlMKNndJREFRQUIKLS0tLS1FTkQgUFVCTElDIEtFWS0tLS0tDQo=",
};

const STAGING_KEYS: LicensePublicKey = LicensePublicKey {
    client: "LS0tLS1CRUdJTiBQVUJMSUMgS0VZLS0tLS0KTUlJQklqQU5CZ2txaGtpRzl3MEJBUUVGQUFPQ0FROEFNSUlCQ2dLQ0FRRUFuSUNyTm5jbGpPSC9JdTNtWVVaRQp0dGJLV1c3OGRuajl5M0U2ekk3dU1NUndEckdYWFhkTGhkUDFxSWtlZHh0clVVeUpCMWR4R04yQW91S082MlNGCldrbU9PTmNGQlRBWFZTdjhUNVY0S0VwWnFQYWEwaXpNaGxMaE5sRXEvY1ZKdllrWlh1Z2x6b1o3cG1nbzFSdHgKam1iRm5NNzhrYTFRUUJqOVdLaEw2eWpWRUl2MDdVS0lKWHBNTnNuS2g1V083MjZhYmMzSE9udTlETjY5VnFFRQo3dGZrUnRWNmx2U1NzMkFVMngzT255cHA4ek53b0lPTWRibGsyb09aWWROZzY0Y3l2SzJoU0FlU3NVMFRyOVc5Ckgra0Y5QlNCNlk0QXl0QlVkSmkrK2pMSW5HM2Q5cU9ieFVzTlYrN05mRkF5NjJkL0xNR0xSOC9OUFc0U0s3c0MKRlFJREFRQUIKLS0tLS1FTkQgUFVCTElDIEtFWS0tLS0tDQo=",
    server: "LS0tLS1CRUdJTiBQVUJMSUMgS0VZLS0tLS0KTUlJQklqQU5CZ2txaGtpRzl3MEJBUUVGQUFPQ0FROEFNSUlCQ2dLQ0FRRUE3Sy8yd3ZLUS9NdU8ydi9MUm5saAoyUy9zTHhDOGJiTEw1UUlKOGowQ3BVZW40YURlY2dYMUpKUmtGNlpUVUtpNTdTbEhtS3RSM2JOTzJmdTBUUVg5Ck5WMEJzVzllZVB0MmlTMWl4VVFmTzRObjdvTjZzbEtac01qd29RNGtGRGFmM3VHTlZJc0dMb3UxVWRLUVhpeDEKUlRHcXVTb3NZVjNWRlk3Q1hGYTVWaENBL3poVXNsNGFuVXp3eEF6M01jUFVlTXBaenYvbVZiQlRKVzBPSytWZgpWQUJvMXdYMkVBanpBekVHVzQ3Vko4czhnMnQrNHNPaHFBNStMQjBKVzlORUg5QUpweGZzWE4zSzVtM00yNUJVClZXcTlRYStIdHRENnJ0bnAvcUFweXVkWUdwZk9HYTRCUlZTR1MxMURZM0xrb2FlRzYwUEU5NHpoYjduOHpMWkgKelFJREFRQUIKLS0tLS1FTkQgUFVCTElDIEtFWS0tLS0tDQo=",
};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct EnvError(pub String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LicensePublicKey {
    pub client: &'static str,
    pub server: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeprecatedConfigVariable {
    pub name: String,
    pub replacement: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BuildMetadata {
    pub build: Option<String>,
    pub build_url: Option<String>,
    pub build_image: Option<String>,
    pub build_image_url: Option<String>,
    pub repository: Option<String>,
    pub repository_url: Option<String>,
    pub source_ref: Option<String>,
    pub source_commit: Option<String>,
    pub source_url: Option<String>,
    pub third_party_source_url: Option<String>,
    pub third_party_bug_feature_url: Option<String>,
    pub third_party_documentation_url: Option<String>,
    pub third_party_support_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DatabaseConnection {
    Url {
        url: String,
    },
    Parts {
        host: String,
        port: u16,
        username: String,
        password: String,
        database: String,
        ssl: Option<DatabaseSslMode>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatabaseEnv {
    pub connection: DatabaseConnection,
    pub skip_migrations: bool,
    pub vector_extension: Option<DatabaseExtension>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HelmetFile {
    Disabled,
    Default,
    Path(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeodataPaths {
    pub date_file: String,
    pub admin1: String,
    pub admin2: String,
    pub cities500: String,
    pub country_info: String,
    pub natural_earth_countries_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebPaths {
    pub root: String,
    pub index_html: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResourcePaths {
    pub lock_file: String,
    pub geodata: GeodataPaths,
    pub web: WebPaths,
    pub core_plugin: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TelemetryEnv {
    pub api_port: u16,
    pub microservices_port: u16,
    pub metrics: Vec<ImmichTelemetry>,
}

impl TelemetryEnv {
    pub fn host_metrics(&self) -> bool {
        self.metrics.contains(&ImmichTelemetry::Host)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageEnv {
    pub ignore_mount_check_errors: bool,
    pub media_location: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalPluginsEnv {
    pub allow: bool,
    pub install_folder: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RsEnv {
    pub readonly_media: bool,
    pub validate_responses: bool,
    pub api_db_pool: u32,
    pub jobs_db_pool: u32,
    pub ml_embedded: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Env {
    pub host: Option<String>,
    pub port: u16,
    pub environment: ImmichEnvironment,
    pub config_file: Option<String>,
    pub config_overrides: BTreeMap<String, String>,
    pub deprecated_config_variables: Vec<DeprecatedConfigVariable>,
    pub log_level: Option<LogLevel>,
    pub log_format: LogFormat,
    pub build_metadata: BuildMetadata,
    pub database: DatabaseEnv,
    pub helmet_file: HelmetFile,
    pub license_public_key: LicensePublicKey,
    pub version_check_url: &'static str,
    pub trusted_proxies: Vec<String>,
    pub resource_paths: ResourcePaths,
    pub setup_allow: bool,
    pub telemetry: TelemetryEnv,
    pub storage: StorageEnv,
    pub workers: Vec<ImmichWorker>,
    pub external_plugins: ExternalPluginsEnv,
    pub no_color: bool,
    pub rs: RsEnv,
}

impl Env {
    pub fn from_process() -> Result<Self, EnvError> {
        Self::from_vars(
            std::env::vars_os().filter_map(|(key, value)| {
                Some((key.into_string().ok()?, value.into_string().ok()?))
            }),
        )
    }

    pub fn from_vars<I, K, V>(vars: I) -> Result<Self, EnvError>
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<String>,
        V: Into<String>,
    {
        let ordered: Vec<(String, String)> = vars
            .into_iter()
            .map(|(k, v)| (k.into(), v.into()))
            .collect();
        build(&ordered)
    }

    pub fn is_dev(&self) -> bool {
        self.environment == ImmichEnvironment::Development
    }

    pub fn is_production(&self) -> bool {
        self.environment == ImmichEnvironment::Production
    }

    pub fn detect_media_location(&self) -> String {
        detect_media_location(self.storage.media_location.as_deref(), |path| path.exists())
    }
}

pub fn detect_media_location(
    media_location: Option<&str>,
    exists: impl Fn(&Path) -> bool,
) -> String {
    if let Some(location) = media_location.filter(|location| !location.is_empty()) {
        return location.to_owned();
    }

    let targets: Vec<&str> = MEDIA_LOCATION_CANDIDATES
        .iter()
        .copied()
        .filter(|candidate| exists(Path::new(candidate)))
        .collect();

    match targets.as_slice() {
        [single] => (*single).to_owned(),
        _ => MEDIA_LOCATION_FALLBACK.to_owned(),
    }
}

struct Dto {
    api_metrics_port: Option<i64>,
    build_data: Option<String>,
    build: Option<String>,
    build_url: Option<String>,
    build_image: Option<String>,
    build_image_url: Option<String>,
    config_file: Option<String>,
    config_logging_level: Option<LogLevel>,
    helmet_file: Option<String>,
    env: Option<ImmichEnvironment>,
    host: Option<String>,
    ignore_mount_check_errors: Option<bool>,
    log_format: Option<LogFormat>,
    media_location: Option<String>,
    microservices_metrics_port: Option<i64>,
    allow_external_plugins: Option<bool>,
    plugins_install_folder: Option<String>,
    port: Option<i64>,
    repository: Option<String>,
    repository_url: Option<String>,
    source_ref: Option<String>,
    source_commit: Option<String>,
    source_url: Option<String>,
    telemetry_include: Option<String>,
    telemetry_exclude: Option<String>,
    third_party_source_url: Option<String>,
    third_party_bug_feature_url: Option<String>,
    third_party_documentation_url: Option<String>,
    third_party_support_url: Option<String>,
    allow_setup: Option<bool>,
    trusted_proxies: Option<Vec<String>>,
    workers_include: Option<String>,
    workers_exclude: Option<String>,
    db_database_name: Option<String>,
    db_hostname: Option<String>,
    db_password: Option<String>,
    db_port: Option<i64>,
    db_skip_migrations: Option<bool>,
    db_ssl_mode: Option<DatabaseSslMode>,
    db_url: Option<String>,
    db_username: Option<String>,
    db_vector_extension: Option<DatabaseExtension>,
    no_color: Option<String>,
    redis_url: Option<String>,
    rs_readonly_media: Option<bool>,
    rs_validate_responses: Option<bool>,
    rs_api_db_pool: Option<i64>,
    rs_jobs_db_pool: Option<i64>,
    rs_ml_embedded: Option<bool>,
}

struct Parser<'a> {
    vars: &'a HashMap<String, String>,
    issues: Vec<(String, String)>,
}

impl<'a> Parser<'a> {
    fn raw(&self, key: &str) -> Option<&'a str> {
        self.vars.get(key).map(String::as_str)
    }

    fn issue(&mut self, key: &str, message: impl Into<String>) {
        self.issues.push((key.to_owned(), message.into()));
    }

    fn string(&mut self, key: &str) -> Option<String> {
        self.raw(key).map(str::to_owned)
    }

    fn absolute_path(&mut self, key: &str) -> Option<String> {
        let value = self.raw(key)?;
        if value.starts_with('/') {
            Some(value.to_owned())
        } else {
            self.issue(key, "Must be an absolute path");
            None
        }
    }

    fn int(&mut self, key: &str) -> Option<i64> {
        let value = self.raw(key)?;
        match js_number(value) {
            None => {
                self.issue(key, "Invalid input: expected number, received NaN");
                None
            }
            Some(number)
                if number.is_finite()
                    && number.fract() == 0.0
                    && number.abs() <= 9_007_199_254_740_991.0 =>
            {
                Some(number as i64)
            }
            Some(_) => {
                self.issue(key, "Invalid input: expected int, received number");
                None
            }
        }
    }

    fn string_bool(&mut self, key: &str) -> Option<bool> {
        let value = self.raw(key)?.to_lowercase();
        if STRING_BOOL_TRUTHY.contains(&value.as_str()) {
            return Some(true);
        }
        if STRING_BOOL_FALSY.contains(&value.as_str()) {
            return Some(false);
        }
        let options: Vec<&str> = STRING_BOOL_TRUTHY
            .iter()
            .chain(STRING_BOOL_FALSY)
            .copied()
            .collect();
        self.issue(key, invalid_option(&options));
        None
    }

    fn one_of<T: Copy + FromStr>(
        &mut self,
        key: &str,
        all: &[T],
        name: impl Fn(T) -> &'static str,
    ) -> Option<T> {
        let value = self.raw(key)?;
        if let Some(found) = all.iter().copied().find(|item| name(*item) == value) {
            return Some(found);
        }
        let options: Vec<&str> = all.iter().map(|item| name(*item)).collect();
        self.issue(key, invalid_option(&options));
        None
    }

    fn log_level_value(&mut self, key: &str, value: Option<&str>) -> Option<LogLevel> {
        let value = value?;
        match value.parse::<LogLevel>() {
            Ok(level) => Some(level),
            Err(_) => {
                let options: Vec<&str> = LogLevel::ALL.iter().map(|level| level.as_str()).collect();
                self.issue(key, invalid_option(&options));
                None
            }
        }
    }

    fn trusted_proxies(&mut self, key: &str) -> Option<Vec<String>> {
        let value = self.raw(key)?;
        if value.is_empty() {
            return None;
        }
        let items: Vec<String> = value
            .split(',')
            .map(js_trim)
            .filter(|item| !item.is_empty())
            .map(str::to_owned)
            .collect();
        if items.iter().all(|item| is_ip_or_range(item)) {
            Some(items)
        } else {
            self.issue(key, "Must be an ip address or ip address range");
            None
        }
    }
}

fn invalid_option(options: &[&str]) -> String {
    if let [single] = options {
        return format!("Invalid input: expected \"{single}\"");
    }
    let joined: Vec<String> = options
        .iter()
        .map(|option| format!("\"{option}\""))
        .collect();
    format!("Invalid option: expected one of {}", joined.join("|"))
}

fn js_trim(value: &str) -> &str {
    value.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
}

fn js_number(value: &str) -> Option<f64> {
    let trimmed = js_trim(value);
    if trimmed.is_empty() {
        return Some(0.0);
    }
    let radix = |digits: &str, radix: u32| -> Option<f64> {
        if digits.is_empty() || !digits.chars().all(|c| c.is_digit(radix)) {
            return None;
        }
        Some(digits.chars().fold(0.0, |acc, c| {
            acc * f64::from(radix) + f64::from(c.to_digit(radix).unwrap_or(0))
        }))
    };
    let lower = trimmed.to_ascii_lowercase();
    if let Some(digits) = lower.strip_prefix("0x") {
        return radix(digits, 16);
    }
    if let Some(digits) = lower.strip_prefix("0o") {
        return radix(digits, 8);
    }
    if let Some(digits) = lower.strip_prefix("0b") {
        return radix(digits, 2);
    }
    match trimmed {
        "Infinity" | "+Infinity" => return Some(f64::INFINITY),
        "-Infinity" => return Some(f64::NEG_INFINITY),
        _ => {}
    }
    let valid = trimmed
        .chars()
        .all(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-'));
    if !valid {
        return None;
    }
    trimmed.parse::<f64>().ok()
}

fn is_ip(value: &str) -> bool {
    value.parse::<IpAddr>().is_ok()
}

fn is_ip_range(value: &str) -> bool {
    let Some((ip, subnet)) = value.split_once('/') else {
        return false;
    };
    if subnet.is_empty() || subnet.len() > 3 || !subnet.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    if subnet.len() > 1 && subnet.starts_with('0') {
        return false;
    }
    let Ok(bits) = subnet.parse::<u32>() else {
        return false;
    };
    match ip.parse::<IpAddr>() {
        Ok(IpAddr::V4(_)) => bits <= 32,
        Ok(IpAddr::V6(_)) => bits <= 128,
        Err(_) => false,
    }
}

fn is_ip_or_range(value: &str) -> bool {
    is_ip_range(value) || is_ip(value)
}

fn as_set<T: Clone + PartialEq>(
    value: Option<&str>,
    defaults: &[T],
    parse: impl Fn(String) -> T,
) -> Vec<T> {
    let compact: String = value
        .unwrap_or_default()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let mut result: Vec<T> = Vec::new();
    for item in compact.split(',').filter(|item| !item.is_empty()) {
        let parsed = parse(item.to_owned());
        if !result.contains(&parsed) {
            result.push(parsed);
        }
    }
    if result.is_empty() {
        defaults.to_vec()
    } else {
        result
    }
}

fn join_path(base: &str, parts: &[&str]) -> String {
    let mut path = std::path::PathBuf::from(base);
    for part in parts {
        path.push(part);
    }
    normalize(&path.to_string_lossy())
}

fn normalize(path: &str) -> String {
    let absolute = path.starts_with('/');
    let mut segments: Vec<&str> = Vec::new();
    for segment in path.split('/') {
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
    let joined = segments.join("/");
    match (absolute, joined.is_empty()) {
        (true, _) => format!("/{joined}"),
        (false, true) => ".".to_owned(),
        (false, false) => joined,
    }
}

fn truthy(value: Option<&String>) -> Option<&String> {
    value.filter(|value| !value.is_empty())
}

fn config_overrides(
    vars: &[(String, String)],
) -> (BTreeMap<String, String>, Vec<DeprecatedConfigVariable>) {
    let lookup: HashMap<&str, &str> = vars.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    let mut overrides = BTreeMap::new();
    let deprecated: Vec<DeprecatedConfigVariable> = DEPRECATED_CONFIG_VARIABLES
        .iter()
        .filter(|(name, _)| lookup.get(name).is_some_and(|value| !value.is_empty()))
        .map(|(name, replacement)| DeprecatedConfigVariable {
            name: (*name).to_owned(),
            replacement: (*replacement).to_owned(),
        })
        .collect();

    for item in &deprecated {
        if let Some(value) = lookup.get(item.name.as_str()) {
            overrides.insert(item.replacement.clone(), (*value).to_owned());
        }
    }

    if lookup
        .get("IMMICH_LOG_LEVEL")
        .is_some_and(|value| !value.is_empty())
    {
        overrides.insert(
            "IMMICH_CONFIG_LOGGING_ENABLED".to_owned(),
            "true".to_owned(),
        );
    }

    for (name, value) in vars {
        if name.starts_with(CONFIG_ENV_PREFIX) && name != CONFIG_FILE_ENV && !value.is_empty() {
            overrides.insert(name.clone(), value.clone());
        }
    }

    (overrides, deprecated)
}

fn parse_dto(parser: &mut Parser<'_>, config_logging_level: Option<&str>) -> Dto {
    Dto {
        api_metrics_port: parser.int("IMMICH_API_METRICS_PORT"),
        build_data: parser.string("IMMICH_BUILD_DATA"),
        build: parser.string("IMMICH_BUILD"),
        build_url: parser.string("IMMICH_BUILD_URL"),
        build_image: parser.string("IMMICH_BUILD_IMAGE"),
        build_image_url: parser.string("IMMICH_BUILD_IMAGE_URL"),
        config_file: parser.string("IMMICH_CONFIG_FILE"),
        config_logging_level: parser
            .log_level_value("IMMICH_CONFIG_LOGGING_LEVEL", config_logging_level),
        helmet_file: parser.string("IMMICH_HELMET_FILE"),
        env: parser.one_of(
            "IMMICH_ENV",
            ImmichEnvironment::ALL,
            ImmichEnvironment::as_str,
        ),
        host: parser.string("IMMICH_HOST"),
        ignore_mount_check_errors: parser.string_bool("IMMICH_IGNORE_MOUNT_CHECK_ERRORS"),
        log_format: {
            let raw = parser.raw("IMMICH_LOG_LEVEL");
            parser.log_level_value("IMMICH_LOG_LEVEL", raw);
            parser.one_of("IMMICH_LOG_FORMAT", LogFormat::ALL, LogFormat::as_str)
        },
        media_location: parser.absolute_path("IMMICH_MEDIA_LOCATION"),
        microservices_metrics_port: parser.int("IMMICH_MICROSERVICES_METRICS_PORT"),
        allow_external_plugins: parser.string_bool("IMMICH_ALLOW_EXTERNAL_PLUGINS"),
        plugins_install_folder: parser.absolute_path("IMMICH_PLUGINS_INSTALL_FOLDER"),
        port: parser.int("IMMICH_PORT"),
        repository: parser.string("IMMICH_REPOSITORY"),
        repository_url: parser.string("IMMICH_REPOSITORY_URL"),
        source_ref: parser.string("IMMICH_SOURCE_REF"),
        source_commit: parser.string("IMMICH_SOURCE_COMMIT"),
        source_url: parser.string("IMMICH_SOURCE_URL"),
        telemetry_include: parser.string("IMMICH_TELEMETRY_INCLUDE"),
        telemetry_exclude: parser.string("IMMICH_TELEMETRY_EXCLUDE"),
        third_party_source_url: parser.string("IMMICH_THIRD_PARTY_SOURCE_URL"),
        third_party_bug_feature_url: parser.string("IMMICH_THIRD_PARTY_BUG_FEATURE_URL"),
        third_party_documentation_url: parser.string("IMMICH_THIRD_PARTY_DOCUMENTATION_URL"),
        third_party_support_url: parser.string("IMMICH_THIRD_PARTY_SUPPORT_URL"),
        allow_setup: parser.string_bool("IMMICH_ALLOW_SETUP"),
        trusted_proxies: parser.trusted_proxies("IMMICH_TRUSTED_PROXIES"),
        workers_include: parser.string("IMMICH_WORKERS_INCLUDE"),
        workers_exclude: parser.string("IMMICH_WORKERS_EXCLUDE"),
        db_database_name: parser.string("DB_DATABASE_NAME"),
        db_hostname: parser.string("DB_HOSTNAME"),
        db_password: parser.string("DB_PASSWORD"),
        db_port: parser.int("DB_PORT"),
        db_skip_migrations: parser.string_bool("DB_SKIP_MIGRATIONS"),
        db_ssl_mode: parser.one_of("DB_SSL_MODE", DatabaseSslMode::ALL, DatabaseSslMode::as_str),
        db_url: parser.string("DB_URL"),
        db_username: parser.string("DB_USERNAME"),
        db_vector_extension: parser.one_of(
            "DB_VECTOR_EXTENSION",
            &[DatabaseExtension::Vector, DatabaseExtension::VectorChord],
            |extension| match extension {
                DatabaseExtension::VectorChord => "vectorchord",
                _ => "pgvector",
            },
        ),
        no_color: parser.string("NO_COLOR"),
        redis_url: {
            parser.string("REDIS_HOSTNAME");
            parser.int("REDIS_PORT");
            parser.int("REDIS_DBINDEX");
            parser.string("REDIS_USERNAME");
            parser.string("REDIS_PASSWORD");
            parser.string("REDIS_SOCKET");
            parser.string("REDIS_URL")
        },
        rs_readonly_media: parser.string_bool("IMMICH_RS_READONLY_MEDIA"),
        rs_validate_responses: parser.string_bool("IMMICH_RS_VALIDATE_RESPONSES"),
        rs_api_db_pool: parser.int("IMMICH_RS_API_DB_POOL"),
        rs_jobs_db_pool: parser.int("IMMICH_RS_JOBS_DB_POOL"),
        rs_ml_embedded: parser.string_bool("IMMICH_ML_EMBEDDED"),
    }
}

fn port_or(key: &str, value: Option<i64>, default: u16, issues: &mut Vec<(String, String)>) -> u16 {
    match value {
        None | Some(0) => default,
        Some(port) => u16::try_from(port).unwrap_or_else(|_| {
            issues.push((key.to_owned(), format!("Invalid port: {port}")));
            default
        }),
    }
}

fn pool_size(key: &str, value: Option<i64>, issues: &mut Vec<(String, String)>) -> u32 {
    match value {
        None => DEFAULT_DB_POOL_SIZE,
        Some(size) => match u32::try_from(size) {
            Ok(size) if size >= 1 => size,
            _ => {
                issues.push((
                    key.to_owned(),
                    "Too small: expected number to be >=1".to_owned(),
                ));
                DEFAULT_DB_POOL_SIZE
            }
        },
    }
}

fn build(vars: &[(String, String)]) -> Result<Env, EnvError> {
    let (config_overrides, deprecated_config_variables) = config_overrides(vars);
    let lookup: HashMap<String, String> = vars.iter().cloned().collect();
    let mut parser = Parser {
        vars: &lookup,
        issues: Vec::new(),
    };
    let dto = parse_dto(
        &mut parser,
        config_overrides
            .get("IMMICH_CONFIG_LOGGING_LEVEL")
            .map(String::as_str),
    );

    let mut issues = parser.issues;
    let port = port_or("IMMICH_PORT", dto.port, 2283, &mut issues);
    let api_port = port_or(
        "IMMICH_API_METRICS_PORT",
        dto.api_metrics_port,
        8081,
        &mut issues,
    );
    let microservices_port = port_or(
        "IMMICH_MICROSERVICES_METRICS_PORT",
        dto.microservices_metrics_port,
        8082,
        &mut issues,
    );
    let db_port = port_or("DB_PORT", dto.db_port, 5432, &mut issues);
    let api_db_pool = pool_size("IMMICH_RS_API_DB_POOL", dto.rs_api_db_pool, &mut issues);
    let jobs_db_pool = pool_size("IMMICH_RS_JOBS_DB_POOL", dto.rs_jobs_db_pool, &mut issues);

    if !issues.is_empty() {
        let mut messages = vec!["Invalid environment variables: ".to_owned()];
        for (path, message) in issues {
            messages.push(format!("  - [{path}] {message}"));
        }
        return Err(EnvError(messages.join("\n")));
    }

    let included = as_set(
        dto.workers_include.as_deref(),
        &["api".to_owned(), "microservices".to_owned()],
        |s| s,
    );
    let excluded = as_set(dto.workers_exclude.as_deref(), &[], |s| s);
    let worker_names: Vec<String> = included
        .into_iter()
        .filter(|worker| !excluded.contains(worker))
        .collect();
    let mut workers = Vec::with_capacity(worker_names.len());
    for name in &worker_names {
        match name.parse::<ImmichWorker>() {
            Ok(worker) => workers.push(worker),
            Err(_) => {
                return Err(EnvError(format!(
                    "Invalid worker(s) found: {}",
                    worker_names.join(",")
                )));
            }
        }
    }

    let environment = dto.env.unwrap_or(ImmichEnvironment::Production);
    let is_prod = environment == ImmichEnvironment::Production;
    let build_folder = truthy(dto.build_data.as_ref())
        .cloned()
        .unwrap_or_else(|| "/build".to_owned());
    let geodata_folder = join_path(&build_folder, &["geodata"]);
    let web_folder = join_path(&build_folder, &["www"]);

    if let Some(redis_url) = dto.redis_url.as_deref()
        && let Some(encoded) = redis_url.strip_prefix("ioredis://")
    {
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(encoded)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok());
        if decoded.is_none() {
            return Err(EnvError("Failed to decode redis options".to_owned()));
        }
    }

    let telemetry_names: Vec<String> = if dto.telemetry_include.as_deref() == Some("all") {
        ImmichTelemetry::ALL
            .iter()
            .map(|t| t.as_str().to_owned())
            .collect()
    } else {
        as_set(dto.telemetry_include.as_deref(), &[], |s| s)
    };
    let excluded_telemetry = as_set(dto.telemetry_exclude.as_deref(), &[], |s| s);
    let mut metrics = Vec::new();
    for name in telemetry_names
        .into_iter()
        .filter(|name| !excluded_telemetry.contains(name))
    {
        match name.parse::<ImmichTelemetry>() {
            Ok(telemetry) => metrics.push(telemetry),
            Err(_) => return Err(EnvError(format!("Invalid telemetry found: {name}"))),
        }
    }

    let connection = match truthy(dto.db_url.as_ref()) {
        Some(url) => DatabaseConnection::Url { url: url.clone() },
        None => DatabaseConnection::Parts {
            host: truthy(dto.db_hostname.as_ref())
                .cloned()
                .unwrap_or_else(|| "database".to_owned()),
            port: db_port,
            username: truthy(dto.db_username.as_ref())
                .cloned()
                .unwrap_or_else(|| "postgres".to_owned()),
            password: truthy(dto.db_password.as_ref())
                .cloned()
                .unwrap_or_else(|| "postgres".to_owned()),
            database: truthy(dto.db_database_name.as_ref())
                .cloned()
                .unwrap_or_else(|| "immich".to_owned()),
            ssl: dto.db_ssl_mode,
        },
    };

    let helmet_file = match dto.helmet_file.as_deref() {
        Some("false") => HelmetFile::Disabled,
        None | Some("") | Some("true") => HelmetFile::Default,
        Some(path) => HelmetFile::Path(path.to_owned()),
    };

    Ok(Env {
        host: dto.host,
        port,
        environment,
        config_file: dto.config_file,
        config_overrides,
        deprecated_config_variables,
        log_level: dto.config_logging_level,
        log_format: dto.log_format.unwrap_or(LogFormat::Console),
        build_metadata: BuildMetadata {
            build: dto.build,
            build_url: dto.build_url,
            build_image: dto.build_image,
            build_image_url: dto.build_image_url,
            repository: dto.repository,
            repository_url: dto.repository_url,
            source_ref: dto.source_ref,
            source_commit: dto.source_commit,
            source_url: dto.source_url,
            third_party_source_url: dto.third_party_source_url,
            third_party_bug_feature_url: dto.third_party_bug_feature_url,
            third_party_documentation_url: dto.third_party_documentation_url,
            third_party_support_url: dto.third_party_support_url,
        },
        database: DatabaseEnv {
            connection,
            skip_migrations: dto.db_skip_migrations.unwrap_or(false),
            vector_extension: dto.db_vector_extension,
        },
        helmet_file,
        license_public_key: if is_prod {
            PRODUCTION_KEYS
        } else {
            STAGING_KEYS
        },
        version_check_url: if is_prod {
            "https://version.immich.cloud/version"
        } else {
            "https://version.dev.immich.cloud/version"
        },
        trusted_proxies: dto
            .trusted_proxies
            .unwrap_or_else(|| vec!["linklocal".to_owned(), "uniquelocal".to_owned()]),
        resource_paths: ResourcePaths {
            lock_file: join_path(&build_folder, &["build-lock.json"]),
            geodata: GeodataPaths {
                date_file: join_path(&geodata_folder, &["geodata-date.txt"]),
                admin1: join_path(&geodata_folder, &["admin1CodesASCII.txt"]),
                admin2: join_path(&geodata_folder, &["admin2Codes.txt"]),
                cities500: join_path(&geodata_folder, &[CITIES_FILE]),
                country_info: join_path(&geodata_folder, &["countryInfo.txt"]),
                natural_earth_countries_path: join_path(
                    &geodata_folder,
                    &["ne_10m_admin_0_countries.geojson"],
                ),
            },
            web: WebPaths {
                index_html: join_path(&web_folder, &["index.html"]),
                root: web_folder,
            },
            core_plugin: join_path(&build_folder, &["plugins", "immich-plugin-core"]),
        },
        setup_allow: dto.allow_setup.unwrap_or(true),
        telemetry: TelemetryEnv {
            api_port,
            microservices_port,
            metrics,
        },
        storage: StorageEnv {
            ignore_mount_check_errors: dto.ignore_mount_check_errors.unwrap_or(false),
            media_location: dto.media_location,
        },
        workers,
        external_plugins: ExternalPluginsEnv {
            allow: dto.allow_external_plugins.unwrap_or(false),
            install_folder: dto.plugins_install_folder,
        },
        no_color: truthy(dto.no_color.as_ref()).is_some(),
        rs: RsEnv {
            readonly_media: dto.rs_readonly_media.unwrap_or(false),
            validate_responses: dto.rs_validate_responses.unwrap_or(false),
            api_db_pool,
            jobs_db_pool,
            ml_embedded: dto.rs_ml_embedded.unwrap_or(false),
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(vars: &[(&str, &str)]) -> Result<Env, EnvError> {
        Env::from_vars(vars.iter().map(|(k, v)| (*k, *v)))
    }

    fn ok(vars: &[(&str, &str)]) -> Env {
        match env(vars) {
            Ok(env) => env,
            Err(error) => panic!("unexpected error: {error}"),
        }
    }

    fn err(vars: &[(&str, &str)]) -> String {
        match env(vars) {
            Ok(_) => panic!("expected error"),
            Err(error) => error.0,
        }
    }

    #[test]
    fn uses_defaults() {
        let env = ok(&[]);
        assert_eq!(env.host, None);
        assert_eq!(env.port, 2283);
        assert_eq!(env.environment, ImmichEnvironment::Production);
        assert_eq!(env.log_level, None);
        assert_eq!(env.log_format, LogFormat::Console);
        assert_eq!(
            env.workers,
            vec![ImmichWorker::Api, ImmichWorker::Microservices]
        );
        assert_eq!(
            env.database,
            DatabaseEnv {
                connection: DatabaseConnection::Parts {
                    host: "database".into(),
                    port: 5432,
                    username: "postgres".into(),
                    password: "postgres".into(),
                    database: "immich".into(),
                    ssl: None,
                },
                skip_migrations: false,
                vector_extension: None,
            }
        );
        assert_eq!(env.trusted_proxies, vec!["linklocal", "uniquelocal"]);
        assert_eq!(env.resource_paths.web.root, "/build/www");
        assert_eq!(env.resource_paths.web.index_html, "/build/www/index.html");
        assert_eq!(env.resource_paths.lock_file, "/build/build-lock.json");
        assert_eq!(
            env.resource_paths.geodata.cities500,
            "/build/geodata/cities500.txt"
        );
        assert_eq!(
            env.resource_paths.core_plugin,
            "/build/plugins/immich-plugin-core"
        );
        assert_eq!(env.telemetry.api_port, 8081);
        assert_eq!(env.telemetry.microservices_port, 8082);
        assert!(env.telemetry.metrics.is_empty());
        assert!(env.setup_allow);
        assert!(!env.storage.ignore_mount_check_errors);
        assert_eq!(env.storage.media_location, None);
        assert_eq!(
            env.version_check_url,
            "https://version.immich.cloud/version"
        );
        assert_eq!(env.license_public_key, PRODUCTION_KEYS);
        assert_eq!(env.helmet_file, HelmetFile::Default);
        assert_eq!(env.rs.api_db_pool, 10);
        assert_eq!(env.rs.jobs_db_pool, 10);
        assert!(!env.rs.readonly_media);
        assert!(!env.no_color);
    }

    #[test]
    fn collects_config_overrides() {
        let env = ok(&[
            ("IMMICH_CONFIG_FFMPEG_CRF", "30"),
            ("IMMICH_CONFIG_EMPTY", ""),
            ("IMMICH_CONFIG_FILE", "/config.yml"),
        ]);
        assert_eq!(
            env.config_overrides
                .get("IMMICH_CONFIG_FFMPEG_CRF")
                .map(String::as_str),
            Some("30")
        );
        assert!(!env.config_overrides.contains_key("IMMICH_CONFIG_EMPTY"));
        assert!(!env.config_overrides.contains_key("IMMICH_CONFIG_FILE"));
        assert_eq!(env.config_file.as_deref(), Some("/config.yml"));
    }

    #[test]
    fn maps_deprecated_log_level() {
        let env = ok(&[("IMMICH_LOG_LEVEL", "debug")]);
        assert_eq!(env.log_level, Some(LogLevel::Debug));
        assert_eq!(
            env.config_overrides
                .get("IMMICH_CONFIG_LOGGING_LEVEL")
                .map(String::as_str),
            Some("debug")
        );
        assert_eq!(
            env.config_overrides
                .get("IMMICH_CONFIG_LOGGING_ENABLED")
                .map(String::as_str),
            Some("true")
        );
        assert_eq!(
            env.deprecated_config_variables,
            vec![DeprecatedConfigVariable {
                name: "IMMICH_LOG_LEVEL".into(),
                replacement: "IMMICH_CONFIG_LOGGING_LEVEL".into()
            }]
        );

        let env = ok(&[
            ("IMMICH_LOG_LEVEL", "debug"),
            ("IMMICH_CONFIG_LOGGING_LEVEL", "warn"),
        ]);
        assert_eq!(env.log_level, Some(LogLevel::Warn));
        assert!(ok(&[]).deprecated_config_variables.is_empty());
    }

    #[test]
    fn rejects_invalid_values_with_node_messages() {
        assert_eq!(
            err(&[("IMMICH_MEDIA_LOCATION", "./relative")]),
            "Invalid environment variables: \n  - [IMMICH_MEDIA_LOCATION] Must be an absolute path"
        );
        assert!(
            err(&[("IMMICH_ALLOW_EXTERNAL_PLUGINS", "invalid")]).contains(
                "[IMMICH_ALLOW_EXTERNAL_PLUGINS] Invalid option: expected one of \"true\"|\"1\""
            )
        );
        assert!(
            err(&[("DB_SSL_MODE", "invalid")])
                .contains("[DB_SSL_MODE] Invalid option: expected one of")
        );
        assert!(
            err(&[("IMMICH_PORT", "abc")])
                .contains("[IMMICH_PORT] Invalid input: expected number, received NaN")
        );
        assert!(
            err(&[("IMMICH_PORT", "1.5")])
                .contains("[IMMICH_PORT] Invalid input: expected int, received number")
        );
        assert!(
            err(&[("IMMICH_TRUSTED_PROXIES", "10.0.0.0/8,nope")])
                .contains("[IMMICH_TRUSTED_PROXIES] Must be an ip address or ip address range")
        );
        assert!(err(&[("REDIS_PORT", "x")]).contains("[REDIS_PORT]"));
        let both = err(&[("IMMICH_LOG_LEVEL", "loud")]);
        assert!(both.contains("[IMMICH_CONFIG_LOGGING_LEVEL] Invalid option: expected one of \"verbose\"|\"debug\"|\"log\"|\"warn\"|\"error\"|\"fatal\""));
        assert!(both.contains("[IMMICH_LOG_LEVEL] Invalid option"));
    }

    #[test]
    fn parses_string_bools() {
        assert!(
            ok(&[("IMMICH_IGNORE_MOUNT_CHECK_ERRORS", "TRUE")])
                .storage
                .ignore_mount_check_errors
        );
        assert!(ok(&[("IMMICH_RS_READONLY_MEDIA", "1")]).rs.readonly_media);
        assert!(!ok(&[("IMMICH_ALLOW_SETUP", "off")]).setup_allow);
        assert!(
            ok(&[("DB_SKIP_MIGRATIONS", "yes")])
                .database
                .skip_migrations
        );
    }

    #[test]
    fn coerces_numbers_like_javascript() {
        assert_eq!(ok(&[("IMMICH_PORT", "")]).port, 2283);
        assert_eq!(ok(&[("IMMICH_PORT", " 2285 ")]).port, 2285);
        assert_eq!(ok(&[("IMMICH_PORT", "0x10")]).port, 16);
        assert_eq!(ok(&[("IMMICH_PORT", "1e3")]).port, 1000);
        assert_eq!(ok(&[("IMMICH_RS_API_DB_POOL", "4")]).rs.api_db_pool, 4);
        assert!(err(&[("IMMICH_RS_JOBS_DB_POOL", "0")]).contains("[IMMICH_RS_JOBS_DB_POOL]"));
    }

    #[test]
    fn handles_workers() {
        assert_eq!(
            ok(&[("IMMICH_WORKERS_INCLUDE", " api ")]).workers,
            vec![ImmichWorker::Api]
        );
        assert_eq!(
            ok(&[("IMMICH_WORKERS_EXCLUDE", "api")]).workers,
            vec![ImmichWorker::Microservices]
        );
        assert_eq!(
            err(&[("IMMICH_WORKERS_INCLUDE", "api,foo")]),
            "Invalid worker(s) found: api,foo"
        );
    }

    #[test]
    fn handles_telemetry() {
        assert_eq!(
            ok(&[("IMMICH_TELEMETRY_INCLUDE", "all")]).telemetry.metrics,
            ImmichTelemetry::ALL.to_vec()
        );
        let env = ok(&[
            ("IMMICH_TELEMETRY_INCLUDE", "all"),
            ("IMMICH_TELEMETRY_EXCLUDE", "host,io"),
        ]);
        assert_eq!(
            env.telemetry.metrics,
            vec![
                ImmichTelemetry::Api,
                ImmichTelemetry::Repo,
                ImmichTelemetry::Job
            ]
        );
        assert!(!env.telemetry.host_metrics());
        assert_eq!(
            err(&[("IMMICH_TELEMETRY_INCLUDE", "bogus")]),
            "Invalid telemetry found: bogus"
        );
    }

    #[test]
    fn handles_database_url_and_parts() {
        let env = ok(&[(
            "DB_URL",
            "postgres://postgres1:postgres2@database1:54320/immich",
        )]);
        assert_eq!(
            env.database.connection,
            DatabaseConnection::Url {
                url: "postgres://postgres1:postgres2@database1:54320/immich".into()
            }
        );
        let env = ok(&[
            ("DB_SSL_MODE", "prefer"),
            ("DB_HOSTNAME", "pg"),
            ("DB_PORT", "5440"),
        ]);
        assert!(matches!(
            env.database.connection,
            DatabaseConnection::Parts { ssl: Some(DatabaseSslMode::Prefer), port: 5440, ref host, .. } if host == "pg"
        ));
        assert_eq!(
            ok(&[("DB_VECTOR_EXTENSION", "vectorchord")])
                .database
                .vector_extension,
            Some(DatabaseExtension::VectorChord)
        );
        assert_eq!(
            ok(&[("DB_VECTOR_EXTENSION", "pgvector")])
                .database
                .vector_extension,
            Some(DatabaseExtension::Vector)
        );
        assert!(
            err(&[("DB_VECTOR_EXTENSION", "vectors")])
                .contains("expected one of \"pgvector\"|\"vectorchord\"")
        );
    }

    #[test]
    fn handles_trusted_proxies() {
        assert_eq!(
            ok(&[(
                "IMMICH_TRUSTED_PROXIES",
                "10.0.0.0/8, 127.0.0.1 ,::1,fd00::/8"
            )])
            .trusted_proxies,
            vec!["10.0.0.0/8", "127.0.0.1", "::1", "fd00::/8"]
        );
        assert_eq!(
            ok(&[("IMMICH_TRUSTED_PROXIES", "")]).trusted_proxies,
            vec!["linklocal", "uniquelocal"]
        );
        assert!(
            ok(&[("IMMICH_TRUSTED_PROXIES", ",")])
                .trusted_proxies
                .is_empty()
        );
        assert!(env(&[("IMMICH_TRUSTED_PROXIES", "10.0.0.0/33")]).is_err());
        assert!(env(&[("IMMICH_TRUSTED_PROXIES", "10.0.0.0/08")]).is_err());
    }

    #[test]
    fn handles_build_data_and_staging() {
        let env = ok(&[
            ("IMMICH_BUILD_DATA", "/tmp/build/"),
            ("IMMICH_ENV", "testing"),
        ]);
        assert_eq!(env.resource_paths.web.root, "/tmp/build/www");
        assert_eq!(env.license_public_key, STAGING_KEYS);
        assert_eq!(
            env.version_check_url,
            "https://version.dev.immich.cloud/version"
        );
        assert_eq!(
            ok(&[("IMMICH_HELMET_FILE", "false")]).helmet_file,
            HelmetFile::Disabled
        );
        assert_eq!(
            ok(&[("IMMICH_HELMET_FILE", "/h.json")]).helmet_file,
            HelmetFile::Path("/h.json".into())
        );
    }

    #[test]
    fn validates_redis_url() {
        assert!(ok(&[("REDIS_URL", "redis://localhost")]).port == 2283);
        assert_eq!(
            err(&[("REDIS_URL", "ioredis://!!!")]),
            "Failed to decode redis options"
        );
        assert!(env(&[("REDIS_URL", "ioredis://eyJob3N0IjoicmVkaXMifQ==")]).is_ok());
    }

    #[test]
    fn detects_media_location() {
        assert_eq!(detect_media_location(Some("/custom"), |_| false), "/custom");
        assert_eq!(
            detect_media_location(None, |p| p == Path::new("/data")),
            "/data"
        );
        assert_eq!(
            detect_media_location(None, |_| true),
            MEDIA_LOCATION_FALLBACK
        );
        assert_eq!(
            detect_media_location(None, |_| false),
            MEDIA_LOCATION_FALLBACK
        );
    }
}
