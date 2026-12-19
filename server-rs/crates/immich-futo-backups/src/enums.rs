macro_rules! string_enum {
    ($name:ident { $($variant:ident => $value:literal),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
        pub enum $name {
            $(#[serde(rename = $value)] $variant),+
        }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            pub const fn as_str(self) -> &'static str {
                match self {
                    $($name::$variant => $value),+
                }
            }

            pub fn parse(value: &str) -> Option<Self> {
                match value {
                    $($value => Some($name::$variant),)+
                    _ => None,
                }
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.as_str())
            }
        }
    };
}


string_enum!(CookieName {
    NextUrl => "sdk-next",
    OidcState => "sdk-oidc-state",
    OidcCodeVerifier => "sdk-oidc-code-verifier",
    SessionToken => "sdk-session",
    YuccaAccessToken => "yucca-access-token",
    YuccaOidcState => "yucca-oidc-state",
    YuccaOidcCodeVerifier => "yucca-oidc-code-verifier",
});

pub const IMMICH_MAINTENANCE_TOKEN_COOKIE: &str = "immich_maintenance_token";

string_enum!(TicketAction {
    DeleteRepository => "repository.delete",
    DisableWorm => "repository.disable-worm",
});

string_enum!(ConfigurationKey {
    EncryptionKey => "encryption-key",
    OnboardedKey => "onboarded-key",
    Telemetry => "telemetry",
    SkippedOnboardingExtraConfig => "skipped-onboarding-extra-config",
    IgnoredImmichDatabaseDumpWarning => "ignored-immich-database-dump-warning",
    ResticOptionRestConnections => "restic-o-rest-connections",
    SessionSecret => "session-secret",
    StatePath => "state-path",
    Throttle => "throttle",
    SupportMode => "support-mode",
    RestoreAwaitingContinue => "restore-awaiting-continue",
    InstallationId => "installation-id",
});

string_enum!(ConnectionsSource {
    Override => "override",
    WellKnown => "well-known",
    Cores => "cores",
});

string_enum!(BackendType {
    Yucca => "yucca",
    Local => "local",
    S3 => "s3",
});

string_enum!(TaskStatus {
    Incomplete => "incomplete",
    Complete => "complete",
    Warn => "warn",
    Failed => "failed",
    Cancelled => "cancelled",
});

string_enum!(JobName {
    RepositoryBackup => "repository-backup",
    RepositoryPrune => "repository-prune",
    RepositoryRestore => "repository-restore",
    RepositoryRestoreFromPoint => "repository-restore-from-point",
    RepositorySnapshotForget => "repository-snapshot-forget",
    RepositorySyncMetrics => "repository-sync-metrics",
});

string_enum!(JobStatus {
    Queued => "queued",
    Running => "running",
    Complete => "complete",
    Warn => "warn",
    Failed => "failed",
    Cancelled => "cancelled",
    Incomplete => "incomplete",
});

impl JobStatus {
    pub const fn is_finished(self) -> bool {
        matches!(
            self,
            JobStatus::Complete
                | JobStatus::Warn
                | JobStatus::Failed
                | JobStatus::Cancelled
                | JobStatus::Incomplete
        )
    }

    pub const fn is_active(self) -> bool {
        matches!(self, JobStatus::Queued | JobStatus::Running)
    }
}

string_enum!(InternalEvent {
    ModuleConfigUpdated => "yucca.moduleConfig.updated",
    CloudBackendConnected => "yucca.cloudBackend.connected",
});

string_enum!(RepositoryUnreadableReason {
    WrongKey => "wrong-key",
    NotARepository => "not-a-repository",
    Unknown => "unknown",
});

string_enum!(DeviceFlowFailureReason {
    NotConnected => "NOT_CONNECTED",
    DeviceFlowFailed => "DEVICE_FLOW_FAILED",
    WrongAccount => "WRONG_ACCOUNT",
    Unknown => "UNKNOWN",
});

string_enum!(DeviceFlowPollStatus {
    Pending => "PENDING",
    SlowDown => "SLOW_DOWN",
    Success => "SUCCESS",
    Failure => "FAILURE",
});

string_enum!(BootstrapStatus {
    NotReady => "not-ready",
    Ready => "ready",
    Error => "error",
});

string_enum!(TelemetryLevel {
    Full => "full",
    None => "none",
});

string_enum!(BillingStatus {
    New => "new",
    Active => "active",
    Inactive => "inactive",
});

string_enum!(BillingRoute {
    ProviderMerchant => "provider_merchant",
    SelfManaged => "self_managed",
});

string_enum!(BillingInactiveReason {
    PaymentFailed => "payment_failed",
    Cancelled => "cancelled",
});

string_enum!(BillingPaymentStatus {
    Active => "active",
    RequiresAction => "requires_action",
});

string_enum!(BillingPaymentMethodStatus {
    Replaced => "replaced",
    RequiresAction => "requires_action",
});
