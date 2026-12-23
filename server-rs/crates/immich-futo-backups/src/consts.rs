use std::time::Duration;

pub const ORCHESTRATION_PORT: u16 = 22_676;
pub const REPOSITORY_DEFAULT_CLOUD_UUID: &str = "d0368cdd-39ae-40e1-91d6-d81815c65c7e";
pub const YUCCA_WELL_KNOWN: &str = "https://meta.futo.cloud/.well-known/yucca.json";
pub const SESSION_TTL_MS: i64 = 30 * 24 * 60 * 60 * 1000;
pub const SUPPORT_LOG_STREAMING_FEATURE: &str = "support-log-streaming";
pub const IMMICH_DATABASE_DUMP_ALERT_FEATURE: &str = "immich-database-dump-alert";
pub const TABLE_PREFIX: &str = "futo_backups_";
pub const MIGRATION_TABLE: &str = "futo_backups_kysely_migrations";
pub const MIGRATION_LOCK_TABLE: &str = "futo_backups_kysely_migrations_lock";
pub const LOCK_HEARTBEAT: Duration = Duration::from_millis(5000);
pub const LOCK_KEEPALIVE_PROBES: u32 = 3;
pub const LEADER_LOCK: &str = "futo_backups_module_config";
pub const BOOTSTRAP_LOCK: &str = "futo_backups_bootstrap";
pub const LEADER_ELECTION_INTERVAL: Duration = Duration::from_millis(5000);
pub const CLUSTER_RECONCILE_INTERVAL: Duration = Duration::from_millis(30_000);
pub const SDK_VERSION: &str = "1.47.0";
pub const LOG_PREFIX: &str = "Yucca/";
