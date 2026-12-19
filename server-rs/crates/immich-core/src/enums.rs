use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown {type_name} value: {value}")]
pub struct UnknownVariant {
    pub type_name: &'static str,
    pub value: String,
}

macro_rules! string_enum {
    ($(#[$meta:meta])* $name:ident { $($variant:ident => $wire:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum $name {
            $($variant),+
        }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            pub const fn as_str(self) -> &'static str {
                match self {
                    $($name::$variant => $wire),+
                }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl FromStr for $name {
            type Err = UnknownVariant;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                match value {
                    $($wire => Ok($name::$variant),)+
                    _ => Err(UnknownVariant { type_name: stringify!($name), value: value.to_owned() }),
                }
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                self.as_str()
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let value = std::borrow::Cow::<'de, str>::deserialize(deserializer)?;
                value.parse().map_err(serde::de::Error::custom)
            }
        }
    };
}

string_enum!(AuthType {
    Password => "password",
    OAuth => "oauth",
    Passkey => "passkey",
    Code => "code",
});

string_enum!(AuthChallengeType {
    PasskeyRegistration => "PasskeyRegistration",
    PasskeyAuthentication => "PasskeyAuthentication",
    AppLogin => "AppLogin",
});

string_enum!(ImmichCookie {
    AccessToken => "immich_access_token",
    MaintenanceToken => "immich_maintenance_token",
    AuthType => "immich_auth_type",
    IsAuthenticated => "immich_is_authenticated",
    SharedLinkToken => "immich_shared_link_token",
    OAuthState => "immich_oauth_state",
    OAuthCodeVerifier => "immich_oauth_code_verifier",
});

string_enum!(ImmichHeader {
    ApiKey => "x-api-key",
    UserToken => "x-immich-user-token",
    SessionToken => "x-immich-session-token",
    SharedLinkKey => "x-immich-share-key",
    SharedLinkSlug => "x-immich-share-slug",
    Checksum => "x-immich-checksum",
    CorrelationId => "X-Correlation-ID",
    HlsInitSegment => "x-immich-hls-msn",
    HlsPosition => "x-immich-hls-pos",
    AssetData => "x-immich-asset-data",
});

impl ImmichHeader {
    pub fn header_name(self) -> http::HeaderName {
        http::HeaderName::from_static(match self {
            ImmichHeader::ApiKey => "x-api-key",
            ImmichHeader::UserToken => "x-immich-user-token",
            ImmichHeader::SessionToken => "x-immich-session-token",
            ImmichHeader::SharedLinkKey => "x-immich-share-key",
            ImmichHeader::SharedLinkSlug => "x-immich-share-slug",
            ImmichHeader::Checksum => "x-immich-checksum",
            ImmichHeader::CorrelationId => "x-correlation-id",
            ImmichHeader::HlsInitSegment => "x-immich-hls-msn",
            ImmichHeader::HlsPosition => "x-immich-hls-pos",
            ImmichHeader::AssetData => "x-immich-asset-data",
        })
    }
}

string_enum!(ImmichQuery {
    SharedLinkKey => "key",
    SharedLinkSlug => "slug",
    ApiKey => "apiKey",
    SessionKey => "sessionKey",
});

string_enum!(ChecksumAlgorithm {
    Sha1File => "sha1",
    Sha1Path => "sha1-path",
});

string_enum!(SystemMetadataKey {
    MediaLocation => "MediaLocation",
    ReverseGeocodingState => "reverse-geocoding-state",
    FacialRecognitionState => "facial-recognition-state",
    MemoriesState => "memories-state",
    AdminOnboarding => "admin-onboarding",
    MaintenanceMode => "maintenance-mode",
    Setup => "setup",
    SystemConfig => "system-config",
    SystemFlags => "system-flags",
    VersionCheckState => "version-check-state",
    License => "license",
    IntegrityChecksumCheckpoint => "integrity-checksum-checkpoint",
});

string_enum!(AssetMetadataKey {
    MobileApp => "mobile-app",
});

string_enum!(AssetStatus {
    Active => "active",
    Trashed => "trashed",
    Deleted => "deleted",
});

string_enum!(LibraryChange {
    Import => "import",
    Offline => "offline",
    Online => "online",
    Refresh => "refresh",
});

string_enum!(AssetPathType {
    Original => "original",
    EncodedVideo => "encoded_video",
});

string_enum!(PersonPathType {
    Face => "face",
});

string_enum!(UserPathType {
    Profile => "profile",
});

string_enum!(TranscodeTarget {
    None => "NONE",
    Audio => "AUDIO",
    Video => "VIDEO",
    All => "ALL",
});

string_enum!(RawExtractedFormat {
    Jpeg => "jpeg",
    Jxl => "jxl",
});

string_enum!(LogLevel {
    Verbose => "verbose",
    Debug => "debug",
    Log => "log",
    Warn => "warn",
    Error => "error",
    Fatal => "fatal",
});

string_enum!(LogFormat {
    Console => "console",
    Json => "json",
});

string_enum!(CacheControl {
    PrivateWithCache => "private_with_cache",
    PrivateWithoutCache => "private_without_cache",
    None => "none",
});

string_enum!(ImmichEnvironment {
    Development => "development",
    Testing => "testing",
    Production => "production",
});

string_enum!(ImmichWorker {
    Api => "api",
    Maintenance => "maintenance",
    Microservices => "microservices",
});

string_enum!(ImmichTelemetry {
    Host => "host",
    Api => "api",
    Io => "io",
    Repo => "repo",
    Job => "job",
});

string_enum!(DatabaseExtension {
    Cube => "cube",
    EarthDistance => "earthdistance",
    Vector => "vector",
    VectorChord => "vchord",
});

impl DatabaseExtension {
    pub const VECTOR_EXTENSIONS: &'static [DatabaseExtension] =
        &[DatabaseExtension::VectorChord, DatabaseExtension::Vector];

    pub const fn display_name(self) -> &'static str {
        match self {
            DatabaseExtension::Cube => "cube",
            DatabaseExtension::EarthDistance => "earthdistance",
            DatabaseExtension::Vector => "pgvector",
            DatabaseExtension::VectorChord => "VectorChord",
        }
    }
}

string_enum!(DatabaseSslMode {
    Disable => "disable",
    Allow => "allow",
    Prefer => "prefer",
    Require => "require",
    VerifyFull => "verify-full",
});

string_enum!(VectorIndex {
    Clip => "clip_index",
    Face => "face_index",
});

impl VectorIndex {
    pub const fn table(self) -> &'static str {
        match self {
            VectorIndex::Clip => "smart_search",
            VectorIndex::Face => "face_search",
        }
    }
}

string_enum!(JobStatus {
    Success => "success",
    Failed => "failed",
    Skipped => "skipped",
});

string_enum!(QueueCleanType {
    Failed => "failed",
});

string_enum!(CronJob {
    LibraryScan => "LibraryScan",
    NightlyJobs => "NightlyJobs",
    VersionCheck => "VersionCheck",
});

string_enum!(ConfigVisibility {
    Public => "Public",
    User => "User",
    Admin => "Admin",
});

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DatabaseLock {
    GeodataImport,
    Migrations,
    SystemFileMounts,
    StorageTemplateMigration,
    VersionHistory,
    CLIPDimSize,
    Library,
    NightlyJobs,
    PluginImport,
    MediaLocation,
    GetSystemConfig,
    BackupDatabase,
    MaintenanceOperation,
    MemoryCreation,
    IntegrityCheck,
    VersionCheck,
    HlsSessionCleanup,
    FacialRecognition,
    DuplicateDetection,
}

impl DatabaseLock {
    pub const ALL: &'static [DatabaseLock] = &[
        DatabaseLock::GeodataImport,
        DatabaseLock::Migrations,
        DatabaseLock::SystemFileMounts,
        DatabaseLock::StorageTemplateMigration,
        DatabaseLock::VersionHistory,
        DatabaseLock::CLIPDimSize,
        DatabaseLock::Library,
        DatabaseLock::NightlyJobs,
        DatabaseLock::PluginImport,
        DatabaseLock::MediaLocation,
        DatabaseLock::GetSystemConfig,
        DatabaseLock::BackupDatabase,
        DatabaseLock::MaintenanceOperation,
        DatabaseLock::MemoryCreation,
        DatabaseLock::IntegrityCheck,
        DatabaseLock::VersionCheck,
        DatabaseLock::HlsSessionCleanup,
        DatabaseLock::FacialRecognition,
        DatabaseLock::DuplicateDetection,
    ];

    pub const fn id(self) -> i64 {
        match self {
            DatabaseLock::GeodataImport => 100,
            DatabaseLock::Migrations => 200,
            DatabaseLock::SystemFileMounts => 300,
            DatabaseLock::StorageTemplateMigration => 420,
            DatabaseLock::VersionHistory => 500,
            DatabaseLock::CLIPDimSize => 512,
            DatabaseLock::Library => 1337,
            DatabaseLock::NightlyJobs => 600,
            DatabaseLock::PluginImport => 666,
            DatabaseLock::MediaLocation => 700,
            DatabaseLock::GetSystemConfig => 69,
            DatabaseLock::BackupDatabase => 42,
            DatabaseLock::MaintenanceOperation => 621,
            DatabaseLock::MemoryCreation => 777,
            DatabaseLock::IntegrityCheck => 67,
            DatabaseLock::VersionCheck => 800,
            DatabaseLock::HlsSessionCleanup => 850,
            DatabaseLock::FacialRecognition => 900,
            DatabaseLock::DuplicateDetection => 1000,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            DatabaseLock::GeodataImport => "GeodataImport",
            DatabaseLock::Migrations => "Migrations",
            DatabaseLock::SystemFileMounts => "SystemFileMounts",
            DatabaseLock::StorageTemplateMigration => "StorageTemplateMigration",
            DatabaseLock::VersionHistory => "VersionHistory",
            DatabaseLock::CLIPDimSize => "CLIPDimSize",
            DatabaseLock::Library => "Library",
            DatabaseLock::NightlyJobs => "NightlyJobs",
            DatabaseLock::PluginImport => "PluginImport",
            DatabaseLock::MediaLocation => "MediaLocation",
            DatabaseLock::GetSystemConfig => "GetSystemConfig",
            DatabaseLock::BackupDatabase => "BackupDatabase",
            DatabaseLock::MaintenanceOperation => "MaintenanceOperation",
            DatabaseLock::MemoryCreation => "MemoryCreation",
            DatabaseLock::IntegrityCheck => "IntegrityCheck",
            DatabaseLock::VersionCheck => "VersionCheck",
            DatabaseLock::HlsSessionCleanup => "HlsSessionCleanup",
            DatabaseLock::FacialRecognition => "FacialRecognition",
            DatabaseLock::DuplicateDetection => "DuplicateDetection",
        }
    }
}

impl fmt::Display for DatabaseLock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

pub struct BootstrapEventPriority;

impl BootstrapEventPriority {
    pub const DATABASE_SERVICE: i32 = -200;
    pub const STORAGE_SERVICE: i32 = -195;
    pub const JOB_SERVICE: i32 = -190;
    pub const SYSTEM_CONFIG: i32 = 100;
    pub const PLUGIN_SYNC: i32 = 190;
    pub const PLUGIN_LOAD: i32 = 200;
}

pub struct ExitCode;

impl ExitCode {
    pub const APP_RESTART: i32 = 7;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_wire_strings() {
        for value in SystemMetadataKey::ALL {
            assert_eq!(value.as_str().parse::<SystemMetadataKey>(), Ok(*value));
        }
        assert_eq!(ImmichHeader::CorrelationId.as_str(), "X-Correlation-ID");
        assert_eq!(
            ImmichHeader::CorrelationId.header_name().as_str(),
            "x-correlation-id"
        );
        for header in ImmichHeader::ALL {
            assert_eq!(
                header.header_name().as_str(),
                header.as_str().to_ascii_lowercase()
            );
        }
        assert!("nope".parse::<ImmichWorker>().is_err());
    }

    #[test]
    fn serde_uses_wire_strings() {
        let json = serde_json::to_string(&SystemMetadataKey::ReverseGeocodingState).ok();
        assert_eq!(json.as_deref(), Some("\"reverse-geocoding-state\""));
        let parsed: Result<CacheControl, _> = serde_json::from_str("\"private_with_cache\"");
        assert_eq!(parsed.ok(), Some(CacheControl::PrivateWithCache));
    }

    #[test]
    fn lock_numbers_match_node() {
        assert_eq!(DatabaseLock::Migrations.id(), 200);
        assert_eq!(DatabaseLock::Library.id(), 1337);
        assert_eq!(DatabaseLock::GetSystemConfig.id(), 69);
        assert_eq!(DatabaseLock::BackupDatabase.id(), 42);
        assert_eq!(DatabaseLock::IntegrityCheck.id(), 67);
        let mut ids: Vec<i64> = DatabaseLock::ALL.iter().map(|lock| lock.id()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), DatabaseLock::ALL.len());
    }
}
