#![allow(
    clippy::large_enum_variant,
    clippy::enum_variant_names,
    clippy::upper_case_acronyms
)]
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ActivityCreateDto {
    #[serde(rename = "albumId")]
    pub album_id: ::uuid::Uuid,
    #[serde(rename = "assetId", default, skip_serializing_if = "Option::is_none")]
    pub asset_id: Option<::uuid::Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    pub r#type: ReactionType,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ActivityResponseDto {
    pub id: ::uuid::Uuid,
    #[serde(rename = "assetId")]
    pub asset_id: Option<::uuid::Uuid>,
    #[serde(rename = "createdAt")]
    pub created_at: crate::js::JsDate,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub comment: Option<Option<String>>,
    pub r#type: ReactionType,
    pub user: UserResponseDto,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ActivityStatisticsResponseDto {
    pub comments: i64,
    pub likes: i64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AddUsersDto {
    #[serde(rename = "albumUsers")]
    pub album_users: Vec<AlbumUserAddDto>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigAppriseDto {
    pub enabled: bool,
    pub url: String,
    #[serde(rename = "configId")]
    pub config_id: String,
    pub username: String,
    pub password: String,
    pub timeout: i64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigBackupsDto {
    pub database: AdminConfigDatabaseBackupDto,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigClipDto {
    pub enabled: bool,
    #[serde(rename = "modelName")]
    pub model_name: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigDatabaseBackupDto {
    pub enabled: bool,
    #[serde(rename = "cronExpression")]
    pub cron_expression: String,
    #[serde(rename = "keepLastAmount")]
    pub keep_last_amount: i64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigDto {
    pub backup: AdminConfigBackupsDto,
    pub upload: AdminConfigUploadDto,
    pub ffmpeg: AdminConfigFFmpegDto,
    #[serde(rename = "integrityChecks")]
    pub integrity_checks: AdminConfigIntegrityChecksDto,
    pub job: AdminConfigJobDto,
    pub logging: AdminConfigLoggingDto,
    #[serde(rename = "machineLearning")]
    pub machine_learning: AdminConfigMachineLearningDto,
    pub map: AdminConfigMapDto,
    #[serde(rename = "reverseGeocoding")]
    pub reverse_geocoding: AdminConfigReverseGeocodingDto,
    pub metadata: AdminConfigMetadataDto,
    pub oauth: AdminConfigOAuthDto,
    pub passkey: AdminConfigPasskeyDto,
    #[serde(rename = "passwordLogin")]
    pub password_login: AdminConfigPasswordLoginDto,
    #[serde(rename = "storageTemplate")]
    pub storage_template: AdminConfigStorageTemplateDto,
    pub image: AdminConfigImageDto,
    #[serde(rename = "newVersionCheck")]
    pub new_version_check: AdminConfigNewVersionCheckDto,
    #[serde(rename = "nightlyTasks")]
    pub nightly_tasks: AdminConfigNightlyTasksDto,
    pub trash: AdminConfigTrashDto,
    pub theme: AdminConfigThemeDto,
    pub library: AdminConfigLibraryDto,
    pub notifications: AdminConfigNotificationsDto,
    pub templates: AdminConfigTemplatesDto,
    pub server: AdminConfigServerDto,
    pub user: AdminConfigUserDto,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigDuplicateDetectionDto {
    pub enabled: bool,
    #[serde(rename = "maxDistance", serialize_with = "crate::js::number")]
    pub max_distance: f64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigFFmpegDto {
    pub crf: i64,
    pub threads: i64,
    pub preset: String,
    #[serde(rename = "targetVideoCodec")]
    pub target_video_codec: VideoCodec,
    #[serde(rename = "acceptedVideoCodecs")]
    pub accepted_video_codecs: Vec<VideoCodec>,
    #[serde(rename = "targetAudioCodec")]
    pub target_audio_codec: AudioCodec,
    #[serde(rename = "acceptedAudioCodecs")]
    pub accepted_audio_codecs: Vec<AudioCodec>,
    #[serde(rename = "acceptedContainers")]
    pub accepted_containers: Vec<VideoContainer>,
    #[serde(rename = "targetResolution")]
    pub target_resolution: String,
    #[serde(rename = "maxBitrate")]
    pub max_bitrate: String,
    pub bframes: i64,
    pub refs: i64,
    #[serde(rename = "gopSize")]
    pub gop_size: i64,
    #[serde(rename = "temporalAQ")]
    pub temporal_aq: bool,
    #[serde(rename = "cqMode")]
    pub cq_mode: CQMode,
    #[serde(rename = "twoPass")]
    pub two_pass: bool,
    #[serde(rename = "preferredHwDevice")]
    pub preferred_hw_device: String,
    pub transcode: TranscodePolicy,
    pub accel: TranscodeHWAccel,
    #[serde(rename = "accelDecode")]
    pub accel_decode: bool,
    pub tonemap: ToneMapping,
    pub realtime: AdminConfigFFmpegRealtimeDto,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigFFmpegRealtimeDto {
    pub enabled: bool,
    #[serde(rename = "videoCodecs")]
    pub video_codecs: Vec<VideoCodec>,
    pub resolutions: Vec<HlsVideoResolution>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigFacesDto {
    pub import: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigFacialRecognitionDto {
    pub enabled: bool,
    #[serde(rename = "modelName")]
    pub model_name: String,
    #[serde(rename = "minScore", serialize_with = "crate::js::number")]
    pub min_score: f64,
    #[serde(rename = "maxDistance", serialize_with = "crate::js::number")]
    pub max_distance: f64,
    #[serde(rename = "minFaces")]
    pub min_faces: i64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigFieldDto {
    pub key: String,
    #[serde(rename = "envName")]
    pub env_name: String,
    pub value: ::serde_json::Value,
    pub sources: Vec<AdminConfigFieldSourceDto>,
    #[serde(rename = "isEditable")]
    pub is_editable: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigFieldSourceDto {
    pub source: ConfigSource,
    pub value: ::serde_json::Value,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigGeneratedFullsizeImageDto {
    pub enabled: bool,
    pub format: ImageFormat,
    pub quality: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progressive: Option<bool>,
    pub effort: ImageEffort,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigGeneratedImageDto {
    pub format: ImageFormat,
    pub quality: i64,
    pub size: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progressive: Option<bool>,
    pub effort: ImageEffort,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigImageDto {
    pub thumbnail: AdminConfigGeneratedImageDto,
    pub preview: AdminConfigGeneratedImageDto,
    pub fullsize: AdminConfigGeneratedFullsizeImageDto,
    pub colorspace: Colorspace,
    #[serde(rename = "extractEmbedded")]
    pub extract_embedded: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigIntegrityChecksDto {
    #[serde(rename = "missingFiles")]
    pub missing_files: AdminConfigIntegrityJobDto,
    #[serde(rename = "untrackedFiles")]
    pub untracked_files: AdminConfigIntegrityJobDto,
    #[serde(rename = "checksumFiles")]
    pub checksum_files: AdminConfigIntegrityChecksumJobDto,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigIntegrityChecksumJobDto {
    pub enabled: bool,
    #[serde(rename = "cronExpression")]
    pub cron_expression: String,
    #[serde(rename = "timeLimit")]
    pub time_limit: i64,
    #[serde(rename = "percentageLimit", serialize_with = "crate::js::number")]
    pub percentage_limit: f64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigIntegrityJobDto {
    pub enabled: bool,
    #[serde(rename = "cronExpression")]
    pub cron_expression: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigJobDto {
    #[serde(rename = "thumbnailGeneration")]
    pub thumbnail_generation: AdminConfigJobSettingsDto,
    #[serde(rename = "metadataExtraction")]
    pub metadata_extraction: AdminConfigJobSettingsDto,
    #[serde(rename = "videoConversion")]
    pub video_conversion: AdminConfigJobSettingsDto,
    #[serde(rename = "faceDetection")]
    pub face_detection: AdminConfigJobSettingsDto,
    #[serde(rename = "smartSearch")]
    pub smart_search: AdminConfigJobSettingsDto,
    #[serde(rename = "backgroundTask")]
    pub background_task: AdminConfigJobSettingsDto,
    pub migration: AdminConfigJobSettingsDto,
    pub search: AdminConfigJobSettingsDto,
    pub sidecar: AdminConfigJobSettingsDto,
    pub library: AdminConfigJobSettingsDto,
    pub notifications: AdminConfigJobSettingsDto,
    pub ocr: AdminConfigJobSettingsDto,
    pub workflow: AdminConfigJobSettingsDto,
    pub editor: AdminConfigJobSettingsDto,
    #[serde(rename = "integrityCheck")]
    pub integrity_check: AdminConfigJobSettingsDto,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigJobSettingsDto {
    pub concurrency: i64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigLibraryDto {
    pub scan: AdminConfigLibraryScanDto,
    pub watch: AdminConfigLibraryWatchDto,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigLibraryScanDto {
    pub enabled: bool,
    #[serde(rename = "cronExpression")]
    pub cron_expression: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigLibraryWatchDto {
    pub enabled: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigLoggingDto {
    pub enabled: bool,
    pub level: LogLevel,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigMachineLearningAvailabilityChecksDto {
    pub enabled: bool,
    pub timeout: i64,
    pub interval: i64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigMachineLearningDto {
    pub enabled: bool,
    pub urls: Vec<String>,
    #[serde(rename = "availabilityChecks")]
    pub availability_checks: AdminConfigMachineLearningAvailabilityChecksDto,
    pub clip: AdminConfigClipDto,
    #[serde(rename = "duplicateDetection")]
    pub duplicate_detection: AdminConfigDuplicateDetectionDto,
    #[serde(rename = "facialRecognition")]
    pub facial_recognition: AdminConfigFacialRecognitionDto,
    pub ocr: AdminConfigOcrDto,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigMapDto {
    pub enabled: bool,
    #[serde(rename = "lightStyle")]
    pub light_style: String,
    #[serde(rename = "darkStyle")]
    pub dark_style: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigMetadataDto {
    pub faces: AdminConfigFacesDto,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigNewVersionCheckDto {
    pub enabled: bool,
    pub channel: ReleaseChannel,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigNightlyTasksDto {
    #[serde(rename = "startTime")]
    pub start_time: String,
    #[serde(rename = "databaseCleanup")]
    pub database_cleanup: bool,
    #[serde(rename = "missingThumbnails")]
    pub missing_thumbnails: bool,
    #[serde(rename = "clusterNewFaces")]
    pub cluster_new_faces: bool,
    #[serde(rename = "generateMemories")]
    pub generate_memories: bool,
    #[serde(rename = "syncQuotaUsage")]
    pub sync_quota_usage: bool,
    #[serde(rename = "removeStaleUploads")]
    pub remove_stale_uploads: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigNotificationsDto {
    pub smtp: AdminConfigSmtpDto,
    pub apprise: AdminConfigAppriseDto,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigOAuthDto {
    #[serde(rename = "autoLaunch")]
    pub auto_launch: bool,
    #[serde(rename = "autoRegister")]
    pub auto_register: bool,
    #[serde(rename = "buttonText")]
    pub button_text: String,
    #[serde(rename = "clientId")]
    pub client_id: String,
    #[serde(rename = "clientSecret")]
    pub client_secret: String,
    #[serde(rename = "tokenEndpointAuthMethod")]
    pub token_endpoint_auth_method: OAuthTokenEndpointAuthMethod,
    pub timeout: i64,
    #[serde(rename = "allowInsecureRequests")]
    pub allow_insecure_requests: bool,
    #[serde(rename = "defaultStorageQuota")]
    pub default_storage_quota: Option<i64>,
    pub enabled: bool,
    #[serde(rename = "issuerUrl")]
    pub issuer_url: String,
    #[serde(
        rename = "accountManagementUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub account_management_url: Option<String>,
    pub scope: String,
    pub prompt: String,
    #[serde(rename = "endSessionEndpoint")]
    pub end_session_endpoint: String,
    #[serde(rename = "signingAlgorithm")]
    pub signing_algorithm: String,
    #[serde(rename = "profileSigningAlgorithm")]
    pub profile_signing_algorithm: String,
    #[serde(rename = "storageLabelClaim")]
    pub storage_label_claim: String,
    #[serde(rename = "storageQuotaClaim")]
    pub storage_quota_claim: String,
    #[serde(rename = "roleClaim")]
    pub role_claim: String,
    #[serde(rename = "mobileOverrideEnabled")]
    pub mobile_override_enabled: bool,
    #[serde(rename = "mobileRedirectUri")]
    pub mobile_redirect_uri: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigOcrDto {
    pub enabled: bool,
    #[serde(rename = "modelName")]
    pub model_name: String,
    #[serde(rename = "maxResolution")]
    pub max_resolution: i64,
    #[serde(rename = "minDetectionScore", serialize_with = "crate::js::number")]
    pub min_detection_score: f64,
    #[serde(rename = "minRecognitionScore", serialize_with = "crate::js::number")]
    pub min_recognition_score: f64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigPasskeyDto {
    pub enabled: bool,
    pub domain: Option<String>,
    #[serde(rename = "additionalDomains")]
    pub additional_domains: Vec<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigPasswordLoginDto {
    pub enabled: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigReverseGeocodingDto {
    pub enabled: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigServerDto {
    #[serde(rename = "externalDomain")]
    pub external_domain: String,
    #[serde(rename = "loginPageMessage")]
    pub login_page_message: String,
    #[serde(rename = "publicUsers")]
    pub public_users: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigSmtpDto {
    pub enabled: bool,
    pub from: String,
    #[serde(rename = "replyTo")]
    pub reply_to: String,
    pub transport: AdminConfigSmtpTransportDto,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigSmtpTransportDto {
    #[serde(rename = "ignoreCert")]
    pub ignore_cert: bool,
    pub host: String,
    pub port: i64,
    pub secure: bool,
    pub username: String,
    pub password: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigStorageTemplateDto {
    pub enabled: bool,
    #[serde(rename = "hashVerificationEnabled")]
    pub hash_verification_enabled: bool,
    pub template: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigTemplateEmailsDto {
    #[serde(rename = "welcomeTemplate")]
    pub welcome_template: String,
    #[serde(rename = "albumInviteTemplate")]
    pub album_invite_template: String,
    #[serde(rename = "albumUpdateTemplate")]
    pub album_update_template: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigTemplatesDto {
    pub email: AdminConfigTemplateEmailsDto,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigThemeDto {
    #[serde(rename = "customCss")]
    pub custom_css: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigTrashDto {
    pub enabled: bool,
    pub days: i64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigUploadDto {
    #[serde(rename = "maxSize")]
    pub max_size: Option<i64>,
    #[serde(rename = "minSize")]
    pub min_size: i64,
    #[serde(rename = "maxAppendSize")]
    pub max_append_size: Option<i64>,
    #[serde(rename = "minAppendSize")]
    pub min_append_size: Option<i64>,
    #[serde(rename = "maxAge")]
    pub max_age: i64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminConfigUserDto {
    #[serde(rename = "deleteDelay")]
    pub delete_delay: i64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AdminOnboardingUpdateDto {
    #[serde(rename = "isOnboarded")]
    pub is_onboarded: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AlbumContributionResponseDto {
    #[serde(rename = "assetCount")]
    pub asset_count: i64,
    #[serde(rename = "userId")]
    pub user_id: ::uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AlbumResponseDto {
    #[serde(rename = "albumName")]
    pub album_name: String,
    pub description: Option<String>,
    #[serde(rename = "albumThumbnailAssetId")]
    pub album_thumbnail_asset_id: Option<::uuid::Uuid>,
    #[serde(rename = "createdAt")]
    pub created_at: crate::js::JsDate,
    #[serde(rename = "updatedAt")]
    pub updated_at: crate::js::JsDate,
    pub id: ::uuid::Uuid,
    #[serde(rename = "albumUsers")]
    pub album_users: Vec<AlbumUserResponseDto>,
    pub shared: bool,
    #[serde(rename = "hasSharedLink")]
    pub has_shared_link: bool,
    #[serde(rename = "startDate", default, skip_serializing_if = "Option::is_none")]
    pub start_date: Option<crate::js::JsDate>,
    #[serde(rename = "endDate", default, skip_serializing_if = "Option::is_none")]
    pub end_date: Option<crate::js::JsDate>,
    #[serde(rename = "assetCount")]
    pub asset_count: i64,
    #[serde(rename = "isActivityEnabled")]
    pub is_activity_enabled: bool,
    #[serde(rename = "isPinned")]
    pub is_pinned: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<AssetOrder>,
    #[serde(
        rename = "lastModifiedAssetTimestamp",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub last_modified_asset_timestamp: Option<crate::js::JsDate>,
    #[serde(
        rename = "contributorCounts",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub contributor_counts: Option<Vec<ContributorCountResponseDto>>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AlbumStatisticsResponseDto {
    pub owned: i64,
    pub shared: i64,
    #[serde(rename = "notShared")]
    pub not_shared: i64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AlbumUserAddDto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<AlbumUserRole>,
    #[serde(rename = "userId")]
    pub user_id: ::uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AlbumUserCreateDto {
    pub role: AlbumUserRole,
    #[serde(rename = "userId")]
    pub user_id: ::uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AlbumUserResponseDto {
    pub user: UserResponseDto,
    pub role: AlbumUserRole,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum AlbumUserRole {
    #[serde(rename = "editor")]
    Editor,
    #[serde(rename = "owner")]
    Owner,
    #[serde(rename = "viewer")]
    Viewer,
}
impl AlbumUserRole {
    pub const ALL: &'static [AlbumUserRole] = &[
        AlbumUserRole::Editor,
        AlbumUserRole::Owner,
        AlbumUserRole::Viewer,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            AlbumUserRole::Editor => "editor",
            AlbumUserRole::Owner => "owner",
            AlbumUserRole::Viewer => "viewer",
        }
    }
}
impl ::std::fmt::Display for AlbumUserRole {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for AlbumUserRole {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "editor" => Ok(AlbumUserRole::Editor),
            "owner" => Ok(AlbumUserRole::Owner),
            "viewer" => Ok(AlbumUserRole::Viewer),
            _ => Err(crate::enums::UnknownVariant::new("AlbumUserRole", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AlbumsAddAssetsDto {
    #[serde(rename = "albumIds")]
    pub album_ids: Vec<::uuid::Uuid>,
    #[serde(rename = "assetIds")]
    pub asset_ids: Vec<::uuid::Uuid>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AlbumsAddAssetsResponseDto {
    pub success: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<BulkIdErrorReason>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AlbumsResponse {
    #[serde(rename = "defaultAssetOrder")]
    pub default_asset_order: AssetOrder,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AlbumsUpdate {
    #[serde(
        rename = "defaultAssetOrder",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub default_asset_order: Option<AssetOrder>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ApiKeyCreateDto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub permissions: Vec<Permission>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ApiKeyCreateResponseDto {
    pub id: ::uuid::Uuid,
    pub name: String,
    #[serde(rename = "createdAt")]
    pub created_at: crate::js::JsDate,
    #[serde(rename = "updatedAt")]
    pub updated_at: crate::js::JsDate,
    pub permissions: Vec<Permission>,
    pub secret: String,
    #[serde(rename = "apiKey")]
    pub api_key: ApiKeyResponseDto,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ApiKeyResponseDto {
    pub id: ::uuid::Uuid,
    pub name: String,
    #[serde(rename = "createdAt")]
    pub created_at: crate::js::JsDate,
    #[serde(rename = "updatedAt")]
    pub updated_at: crate::js::JsDate,
    pub permissions: Vec<Permission>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ApiKeyUpdateDto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Vec<Permission>>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AppriseNotificationsResponse {
    pub enabled: bool,
    #[serde(rename = "albumInvite")]
    pub album_invite: bool,
    #[serde(rename = "albumUpdate")]
    pub album_update: bool,
    pub urls: Vec<String>,
    #[serde(rename = "useServerConfig")]
    pub use_server_config: bool,
    pub tag: String,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AppriseNotificationsUpdate {
    #[serde(
        rename = "albumInvite",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub album_invite: Option<bool>,
    #[serde(
        rename = "albumUpdate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub album_update: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub urls: Option<Vec<String>>,
    #[serde(
        rename = "useServerConfig",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub use_server_config: Option<bool>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AppriseTagsResponseDto {
    pub enabled: bool,
    pub tags: Vec<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetBulkDeleteDto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub force: Option<bool>,
    pub ids: Vec<::uuid::Uuid>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetBulkUpdateDto {
    #[serde(
        rename = "dateTimeOriginal",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub date_time_original: Option<String>,
    #[serde(
        rename = "dateTimeRelative",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub date_time_relative: Option<i64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub description: Option<Option<String>>,
    #[serde(
        rename = "duplicateId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub duplicate_id: Option<Option<String>>,
    pub ids: Vec<::uuid::Uuid>,
    #[serde(
        rename = "isFavorite",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_favorite: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::js::number"
    )]
    pub latitude: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::js::number"
    )]
    pub longitude: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub rating: Option<Option<i64>>,
    #[serde(rename = "timeZone", default, skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visibility: Option<AssetVisibility>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetBulkUploadCheckDto {
    pub assets: Vec<AssetBulkUploadCheckItem>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetBulkUploadCheckItem {
    pub checksum: String,
    pub id: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetBulkUploadCheckResponseDto {
    pub results: Vec<AssetBulkUploadCheckResult>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetBulkUploadCheckResult {
    pub id: String,
    pub action: AssetUploadAction,
    #[serde(rename = "assetId", default, skip_serializing_if = "Option::is_none")]
    pub asset_id: Option<::uuid::Uuid>,
    #[serde(rename = "isTrashed", default, skip_serializing_if = "Option::is_none")]
    pub is_trashed: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<AssetRejectReason>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetCopyDto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub albums: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub favorite: Option<bool>,
    #[serde(
        rename = "sharedLinks",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub shared_links: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sidecar: Option<bool>,
    #[serde(rename = "sourceId")]
    pub source_id: ::uuid::Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stack: Option<bool>,
    #[serde(rename = "targetId")]
    pub target_id: ::uuid::Uuid,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum AssetEditAction {
    #[serde(rename = "crop")]
    Crop,
    #[serde(rename = "rotate")]
    Rotate,
    #[serde(rename = "mirror")]
    Mirror,
}
impl AssetEditAction {
    pub const ALL: &'static [AssetEditAction] = &[
        AssetEditAction::Crop,
        AssetEditAction::Rotate,
        AssetEditAction::Mirror,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            AssetEditAction::Crop => "crop",
            AssetEditAction::Rotate => "rotate",
            AssetEditAction::Mirror => "mirror",
        }
    }
}
impl ::std::fmt::Display for AssetEditAction {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for AssetEditAction {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "crop" => Ok(AssetEditAction::Crop),
            "rotate" => Ok(AssetEditAction::Rotate),
            "mirror" => Ok(AssetEditAction::Mirror),
            _ => Err(crate::enums::UnknownVariant::new("AssetEditAction", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
#[serde(untagged)]
pub enum AssetEditActionItemDtoParameters {
    CropParameters(CropParameters),
    RotateParameters(RotateParameters),
    MirrorParameters(MirrorParameters),
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetEditActionItemDto {
    pub action: AssetEditAction,
    pub parameters: AssetEditActionItemDtoParameters,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
#[serde(untagged)]
pub enum AssetEditActionItemResponseDtoParameters {
    CropParameters(CropParameters),
    RotateParameters(RotateParameters),
    MirrorParameters(MirrorParameters),
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetEditActionItemResponseDto {
    pub id: ::uuid::Uuid,
    pub action: AssetEditAction,
    pub parameters: AssetEditActionItemResponseDtoParameters,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetEditsCreateDto {
    pub edits: Vec<AssetEditActionItemDto>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetEditsResponseDto {
    #[serde(rename = "assetId")]
    pub asset_id: ::uuid::Uuid,
    pub edits: Vec<AssetEditActionItemResponseDto>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetFaceCreateDto {
    #[serde(rename = "assetId")]
    pub asset_id: ::uuid::Uuid,
    pub height: i64,
    #[serde(rename = "imageHeight")]
    pub image_height: i64,
    #[serde(rename = "imageWidth")]
    pub image_width: i64,
    #[serde(rename = "personId")]
    pub person_id: ::uuid::Uuid,
    #[serde(rename = "userId", default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<::uuid::Uuid>,
    pub width: i64,
    pub x: i64,
    pub y: i64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetFaceDeleteDto {
    pub force: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetFaceResponseDto {
    #[serde(rename = "boundingBoxX1")]
    pub bounding_box_x1: i64,
    #[serde(rename = "boundingBoxX2")]
    pub bounding_box_x2: i64,
    #[serde(rename = "boundingBoxY1")]
    pub bounding_box_y1: i64,
    #[serde(rename = "boundingBoxY2")]
    pub bounding_box_y2: i64,
    pub id: ::uuid::Uuid,
    #[serde(rename = "imageHeight")]
    pub image_height: i64,
    #[serde(rename = "imageWidth")]
    pub image_width: i64,
    pub person: Option<PersonResponseDto>,
    #[serde(
        rename = "sourceType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub source_type: Option<SourceType>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetFaceUpdateDto {
    pub data: Vec<AssetFaceUpdateItem>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetFaceUpdateItem {
    #[serde(rename = "assetId")]
    pub asset_id: ::uuid::Uuid,
    #[serde(rename = "personId")]
    pub person_id: ::uuid::Uuid,
    #[serde(rename = "userId", default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<::uuid::Uuid>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetFileResponseDto {
    pub id: ::uuid::Uuid,
    #[serde(rename = "createdAt")]
    pub created_at: crate::js::JsDate,
    #[serde(rename = "updatedAt")]
    pub updated_at: crate::js::JsDate,
    pub r#type: AssetFileType,
    pub path: String,
    #[serde(rename = "isEdited")]
    pub is_edited: bool,
    #[serde(rename = "isProgressive")]
    pub is_progressive: bool,
    #[serde(rename = "isTransparent")]
    pub is_transparent: bool,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum AssetFileType {
    #[serde(rename = "fullsize")]
    Fullsize,
    #[serde(rename = "preview")]
    Preview,
    #[serde(rename = "thumbnail")]
    Thumbnail,
    #[serde(rename = "sidecar")]
    Sidecar,
    #[serde(rename = "encoded_video")]
    EncodedVideo,
}
impl AssetFileType {
    pub const ALL: &'static [AssetFileType] = &[
        AssetFileType::Fullsize,
        AssetFileType::Preview,
        AssetFileType::Thumbnail,
        AssetFileType::Sidecar,
        AssetFileType::EncodedVideo,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            AssetFileType::Fullsize => "fullsize",
            AssetFileType::Preview => "preview",
            AssetFileType::Thumbnail => "thumbnail",
            AssetFileType::Sidecar => "sidecar",
            AssetFileType::EncodedVideo => "encoded_video",
        }
    }
}
impl ::std::fmt::Display for AssetFileType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for AssetFileType {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "fullsize" => Ok(AssetFileType::Fullsize),
            "preview" => Ok(AssetFileType::Preview),
            "thumbnail" => Ok(AssetFileType::Thumbnail),
            "sidecar" => Ok(AssetFileType::Sidecar),
            "encoded_video" => Ok(AssetFileType::EncodedVideo),
            _ => Err(crate::enums::UnknownVariant::new("AssetFileType", value)),
        }
    }
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum AssetIdErrorReason {
    #[serde(rename = "duplicate")]
    Duplicate,
    #[serde(rename = "no_permission")]
    NoPermission,
    #[serde(rename = "not_found")]
    NotFound,
}
impl AssetIdErrorReason {
    pub const ALL: &'static [AssetIdErrorReason] = &[
        AssetIdErrorReason::Duplicate,
        AssetIdErrorReason::NoPermission,
        AssetIdErrorReason::NotFound,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            AssetIdErrorReason::Duplicate => "duplicate",
            AssetIdErrorReason::NoPermission => "no_permission",
            AssetIdErrorReason::NotFound => "not_found",
        }
    }
}
impl ::std::fmt::Display for AssetIdErrorReason {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for AssetIdErrorReason {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "duplicate" => Ok(AssetIdErrorReason::Duplicate),
            "no_permission" => Ok(AssetIdErrorReason::NoPermission),
            "not_found" => Ok(AssetIdErrorReason::NotFound),
            _ => Err(crate::enums::UnknownVariant::new(
                "AssetIdErrorReason",
                value,
            )),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetIdsDto {
    #[serde(rename = "assetIds")]
    pub asset_ids: Vec<::uuid::Uuid>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetIdsResponseDto {
    #[serde(rename = "assetId")]
    pub asset_id: ::uuid::Uuid,
    pub success: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<AssetIdErrorReason>,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum AssetJobName {
    #[serde(rename = "refresh-faces")]
    RefreshFaces,
    #[serde(rename = "refresh-metadata")]
    RefreshMetadata,
    #[serde(rename = "regenerate-thumbnail")]
    RegenerateThumbnail,
    #[serde(rename = "transcode-video")]
    TranscodeVideo,
}
impl AssetJobName {
    pub const ALL: &'static [AssetJobName] = &[
        AssetJobName::RefreshFaces,
        AssetJobName::RefreshMetadata,
        AssetJobName::RegenerateThumbnail,
        AssetJobName::TranscodeVideo,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            AssetJobName::RefreshFaces => "refresh-faces",
            AssetJobName::RefreshMetadata => "refresh-metadata",
            AssetJobName::RegenerateThumbnail => "regenerate-thumbnail",
            AssetJobName::TranscodeVideo => "transcode-video",
        }
    }
}
impl ::std::fmt::Display for AssetJobName {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for AssetJobName {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "refresh-faces" => Ok(AssetJobName::RefreshFaces),
            "refresh-metadata" => Ok(AssetJobName::RefreshMetadata),
            "regenerate-thumbnail" => Ok(AssetJobName::RegenerateThumbnail),
            "transcode-video" => Ok(AssetJobName::TranscodeVideo),
            _ => Err(crate::enums::UnknownVariant::new("AssetJobName", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetJobsDto {
    #[serde(rename = "assetIds")]
    pub asset_ids: Vec<::uuid::Uuid>,
    pub name: AssetJobName,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetMediaCreateDto {
    #[serde(rename = "assetData", default)]
    pub asset_data: crate::js::BinaryField,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
    #[serde(rename = "fileCreatedAt")]
    pub file_created_at: crate::js::JsDate,
    #[serde(rename = "fileModifiedAt")]
    pub file_modified_at: crate::js::JsDate,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    #[serde(
        rename = "isFavorite",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_favorite: Option<bool>,
    #[serde(
        rename = "livePhotoVideoId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub live_photo_video_id: Option<::uuid::Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Vec<AssetMetadataUpsertItemDto>>,
    #[serde(
        rename = "sidecarData",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub sidecar_data: Option<crate::js::BinaryField>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visibility: Option<AssetVisibility>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetMediaResponseDto {
    pub id: ::uuid::Uuid,
    pub status: AssetMediaStatus,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum AssetMediaSize {
    #[serde(rename = "fullsize")]
    Fullsize,
    #[serde(rename = "preview")]
    Preview,
    #[serde(rename = "thumbnail")]
    Thumbnail,
}
impl AssetMediaSize {
    pub const ALL: &'static [AssetMediaSize] = &[
        AssetMediaSize::Fullsize,
        AssetMediaSize::Preview,
        AssetMediaSize::Thumbnail,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            AssetMediaSize::Fullsize => "fullsize",
            AssetMediaSize::Preview => "preview",
            AssetMediaSize::Thumbnail => "thumbnail",
        }
    }
}
impl ::std::fmt::Display for AssetMediaSize {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for AssetMediaSize {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "fullsize" => Ok(AssetMediaSize::Fullsize),
            "preview" => Ok(AssetMediaSize::Preview),
            "thumbnail" => Ok(AssetMediaSize::Thumbnail),
            _ => Err(crate::enums::UnknownVariant::new("AssetMediaSize", value)),
        }
    }
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum AssetMediaStatus {
    #[serde(rename = "created")]
    Created,
    #[serde(rename = "duplicate")]
    Duplicate,
}
impl AssetMediaStatus {
    pub const ALL: &'static [AssetMediaStatus] =
        &[AssetMediaStatus::Created, AssetMediaStatus::Duplicate];
    pub const fn as_str(self) -> &'static str {
        match self {
            AssetMediaStatus::Created => "created",
            AssetMediaStatus::Duplicate => "duplicate",
        }
    }
}
impl ::std::fmt::Display for AssetMediaStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for AssetMediaStatus {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "created" => Ok(AssetMediaStatus::Created),
            "duplicate" => Ok(AssetMediaStatus::Duplicate),
            _ => Err(crate::enums::UnknownVariant::new("AssetMediaStatus", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetMetadataBulkDeleteDto {
    pub items: Vec<AssetMetadataBulkDeleteItemDto>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetMetadataBulkDeleteItemDto {
    #[serde(rename = "assetId")]
    pub asset_id: ::uuid::Uuid,
    pub key: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetMetadataBulkResponseDto {
    #[serde(rename = "assetId")]
    pub asset_id: ::uuid::Uuid,
    pub key: String,
    pub value: ::indexmap::IndexMap<String, ::serde_json::Value>,
    #[serde(rename = "updatedAt")]
    pub updated_at: crate::js::JsDate,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetMetadataBulkUpsertDto {
    pub items: Vec<AssetMetadataBulkUpsertItemDto>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetMetadataBulkUpsertItemDto {
    #[serde(rename = "assetId")]
    pub asset_id: ::uuid::Uuid,
    pub key: String,
    pub value: ::indexmap::IndexMap<String, ::serde_json::Value>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetMetadataResponseDto {
    pub key: String,
    pub value: ::indexmap::IndexMap<String, ::serde_json::Value>,
    #[serde(rename = "updatedAt")]
    pub updated_at: crate::js::JsDate,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetMetadataUpsertDto {
    pub items: Vec<AssetMetadataUpsertItemDto>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetMetadataUpsertItemDto {
    pub key: String,
    pub value: ::indexmap::IndexMap<String, ::serde_json::Value>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetOcrResponseDto {
    #[serde(rename = "assetId")]
    pub asset_id: ::uuid::Uuid,
    #[serde(rename = "boxScore", serialize_with = "crate::js::number")]
    pub box_score: f64,
    pub id: ::uuid::Uuid,
    pub text: String,
    #[serde(rename = "textScore", serialize_with = "crate::js::number")]
    pub text_score: f64,
    #[serde(serialize_with = "crate::js::number")]
    pub x1: f64,
    #[serde(serialize_with = "crate::js::number")]
    pub x2: f64,
    #[serde(serialize_with = "crate::js::number")]
    pub x3: f64,
    #[serde(serialize_with = "crate::js::number")]
    pub x4: f64,
    #[serde(serialize_with = "crate::js::number")]
    pub y1: f64,
    #[serde(serialize_with = "crate::js::number")]
    pub y2: f64,
    #[serde(serialize_with = "crate::js::number")]
    pub y3: f64,
    #[serde(serialize_with = "crate::js::number")]
    pub y4: f64,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum AssetOrder {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}
impl AssetOrder {
    pub const ALL: &'static [AssetOrder] = &[AssetOrder::Asc, AssetOrder::Desc];
    pub const fn as_str(self) -> &'static str {
        match self {
            AssetOrder::Asc => "asc",
            AssetOrder::Desc => "desc",
        }
    }
}
impl ::std::fmt::Display for AssetOrder {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for AssetOrder {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "asc" => Ok(AssetOrder::Asc),
            "desc" => Ok(AssetOrder::Desc),
            _ => Err(crate::enums::UnknownVariant::new("AssetOrder", value)),
        }
    }
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum AssetOrderBy {
    #[serde(rename = "takenAt")]
    TakenAt,
    #[serde(rename = "createdAt")]
    CreatedAt,
}
impl AssetOrderBy {
    pub const ALL: &'static [AssetOrderBy] = &[AssetOrderBy::TakenAt, AssetOrderBy::CreatedAt];
    pub const fn as_str(self) -> &'static str {
        match self {
            AssetOrderBy::TakenAt => "takenAt",
            AssetOrderBy::CreatedAt => "createdAt",
        }
    }
}
impl ::std::fmt::Display for AssetOrderBy {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for AssetOrderBy {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "takenAt" => Ok(AssetOrderBy::TakenAt),
            "createdAt" => Ok(AssetOrderBy::CreatedAt),
            _ => Err(crate::enums::UnknownVariant::new("AssetOrderBy", value)),
        }
    }
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum AssetRejectReason {
    #[serde(rename = "duplicate")]
    Duplicate,
    #[serde(rename = "unsupported-format")]
    UnsupportedFormat,
}
impl AssetRejectReason {
    pub const ALL: &'static [AssetRejectReason] = &[
        AssetRejectReason::Duplicate,
        AssetRejectReason::UnsupportedFormat,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            AssetRejectReason::Duplicate => "duplicate",
            AssetRejectReason::UnsupportedFormat => "unsupported-format",
        }
    }
}
impl ::std::fmt::Display for AssetRejectReason {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for AssetRejectReason {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "duplicate" => Ok(AssetRejectReason::Duplicate),
            "unsupported-format" => Ok(AssetRejectReason::UnsupportedFormat),
            _ => Err(crate::enums::UnknownVariant::new(
                "AssetRejectReason",
                value,
            )),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetResponseDto {
    pub id: ::uuid::Uuid,
    #[serde(rename = "createdAt")]
    pub created_at: crate::js::JsDate,
    #[serde(rename = "ownerId")]
    pub owner_id: ::uuid::Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<UserResponseDto>,
    #[serde(
        rename = "libraryId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub library_id: Option<Option<::uuid::Uuid>>,
    pub r#type: AssetTypeEnum,
    #[serde(rename = "originalPath")]
    pub original_path: String,
    #[serde(rename = "originalFileName")]
    pub original_file_name: String,
    #[serde(
        rename = "originalMimeType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub original_mime_type: Option<String>,
    pub thumbhash: Option<String>,
    #[serde(rename = "fileCreatedAt")]
    pub file_created_at: crate::js::JsDate,
    #[serde(rename = "fileModifiedAt")]
    pub file_modified_at: crate::js::JsDate,
    #[serde(rename = "localDateTime")]
    pub local_date_time: crate::js::JsDate,
    #[serde(rename = "updatedAt")]
    pub updated_at: crate::js::JsDate,
    #[serde(rename = "isFavorite")]
    pub is_favorite: bool,
    #[serde(rename = "isArchived")]
    pub is_archived: bool,
    #[serde(rename = "isTrashed")]
    pub is_trashed: bool,
    pub visibility: AssetVisibility,
    pub duration: Option<i64>,
    #[serde(rename = "exifInfo", default, skip_serializing_if = "Option::is_none")]
    pub exif_info: Option<ExifResponseDto>,
    #[serde(
        rename = "livePhotoVideoId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub live_photo_video_id: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<TagResponseDto>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub people: Option<Vec<PersonResponseDto>>,
    pub checksum: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub stack: Option<Option<AssetStackResponseDto>>,
    #[serde(rename = "isOffline")]
    pub is_offline: bool,
    #[serde(rename = "hasMetadata")]
    pub has_metadata: bool,
    #[serde(
        rename = "duplicateId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub duplicate_id: Option<Option<::uuid::Uuid>>,
    pub width: Option<i64>,
    pub height: Option<i64>,
    #[serde(rename = "isEdited")]
    pub is_edited: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetStackResponseDto {
    pub id: ::uuid::Uuid,
    #[serde(rename = "primaryAssetId")]
    pub primary_asset_id: ::uuid::Uuid,
    #[serde(rename = "assetCount")]
    pub asset_count: i64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AssetStatsResponseDto {
    pub images: i64,
    pub videos: i64,
    pub total: i64,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum AssetTypeEnum {
    #[serde(rename = "IMAGE")]
    Image,
    #[serde(rename = "VIDEO")]
    Video,
    #[serde(rename = "AUDIO")]
    Audio,
    #[serde(rename = "OTHER")]
    Other,
}
impl AssetTypeEnum {
    pub const ALL: &'static [AssetTypeEnum] = &[
        AssetTypeEnum::Image,
        AssetTypeEnum::Video,
        AssetTypeEnum::Audio,
        AssetTypeEnum::Other,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            AssetTypeEnum::Image => "IMAGE",
            AssetTypeEnum::Video => "VIDEO",
            AssetTypeEnum::Audio => "AUDIO",
            AssetTypeEnum::Other => "OTHER",
        }
    }
}
impl ::std::fmt::Display for AssetTypeEnum {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for AssetTypeEnum {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "IMAGE" => Ok(AssetTypeEnum::Image),
            "VIDEO" => Ok(AssetTypeEnum::Video),
            "AUDIO" => Ok(AssetTypeEnum::Audio),
            "OTHER" => Ok(AssetTypeEnum::Other),
            _ => Err(crate::enums::UnknownVariant::new("AssetTypeEnum", value)),
        }
    }
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum AssetUploadAction {
    #[serde(rename = "accept")]
    Accept,
    #[serde(rename = "reject")]
    Reject,
}
impl AssetUploadAction {
    pub const ALL: &'static [AssetUploadAction] =
        &[AssetUploadAction::Accept, AssetUploadAction::Reject];
    pub const fn as_str(self) -> &'static str {
        match self {
            AssetUploadAction::Accept => "accept",
            AssetUploadAction::Reject => "reject",
        }
    }
}
impl ::std::fmt::Display for AssetUploadAction {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for AssetUploadAction {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "accept" => Ok(AssetUploadAction::Accept),
            "reject" => Ok(AssetUploadAction::Reject),
            _ => Err(crate::enums::UnknownVariant::new(
                "AssetUploadAction",
                value,
            )),
        }
    }
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum AssetVisibility {
    #[serde(rename = "archive")]
    Archive,
    #[serde(rename = "timeline")]
    Timeline,
    #[serde(rename = "hidden")]
    Hidden,
    #[serde(rename = "locked")]
    Locked,
}
impl AssetVisibility {
    pub const ALL: &'static [AssetVisibility] = &[
        AssetVisibility::Archive,
        AssetVisibility::Timeline,
        AssetVisibility::Hidden,
        AssetVisibility::Locked,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            AssetVisibility::Archive => "archive",
            AssetVisibility::Timeline => "timeline",
            AssetVisibility::Hidden => "hidden",
            AssetVisibility::Locked => "locked",
        }
    }
}
impl ::std::fmt::Display for AssetVisibility {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for AssetVisibility {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "archive" => Ok(AssetVisibility::Archive),
            "timeline" => Ok(AssetVisibility::Timeline),
            "hidden" => Ok(AssetVisibility::Hidden),
            "locked" => Ok(AssetVisibility::Locked),
            _ => Err(crate::enums::UnknownVariant::new("AssetVisibility", value)),
        }
    }
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum AudioCodec {
    #[serde(rename = "mp3")]
    Mp3,
    #[serde(rename = "aac")]
    Aac,
    #[serde(rename = "opus")]
    Opus,
    #[serde(rename = "pcm_s16le")]
    PcmS16le,
}
impl AudioCodec {
    pub const ALL: &'static [AudioCodec] = &[
        AudioCodec::Mp3,
        AudioCodec::Aac,
        AudioCodec::Opus,
        AudioCodec::PcmS16le,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            AudioCodec::Mp3 => "mp3",
            AudioCodec::Aac => "aac",
            AudioCodec::Opus => "opus",
            AudioCodec::PcmS16le => "pcm_s16le",
        }
    }
}
impl ::std::fmt::Display for AudioCodec {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for AudioCodec {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "mp3" => Ok(AudioCodec::Mp3),
            "aac" => Ok(AudioCodec::Aac),
            "opus" => Ok(AudioCodec::Opus),
            "pcm_s16le" => Ok(AudioCodec::PcmS16le),
            _ => Err(crate::enums::UnknownVariant::new("AudioCodec", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AuthCodeCreateDto {
    #[serde(rename = "codeChallenge")]
    pub code_challenge: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AuthCodeExchangeDto {
    pub code: String,
    #[serde(rename = "codeVerifier")]
    pub code_verifier: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AuthCodeResponseDto {
    pub code: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AuthStatusResponseDto {
    #[serde(rename = "pinCode")]
    pub pin_code: bool,
    pub password: bool,
    #[serde(rename = "isElevated")]
    pub is_elevated: bool,
    #[serde(rename = "expiresAt", default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    #[serde(
        rename = "pinExpiresAt",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub pin_expires_at: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AvatarUpdate {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<UserAvatarColor>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct BoolFilter {
    pub eq: bool,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum BulkIdErrorReason {
    #[serde(rename = "duplicate")]
    Duplicate,
    #[serde(rename = "no_permission")]
    NoPermission,
    #[serde(rename = "not_found")]
    NotFound,
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "validation")]
    Validation,
}
impl BulkIdErrorReason {
    pub const ALL: &'static [BulkIdErrorReason] = &[
        BulkIdErrorReason::Duplicate,
        BulkIdErrorReason::NoPermission,
        BulkIdErrorReason::NotFound,
        BulkIdErrorReason::Unknown,
        BulkIdErrorReason::Validation,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            BulkIdErrorReason::Duplicate => "duplicate",
            BulkIdErrorReason::NoPermission => "no_permission",
            BulkIdErrorReason::NotFound => "not_found",
            BulkIdErrorReason::Unknown => "unknown",
            BulkIdErrorReason::Validation => "validation",
        }
    }
}
impl ::std::fmt::Display for BulkIdErrorReason {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for BulkIdErrorReason {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "duplicate" => Ok(BulkIdErrorReason::Duplicate),
            "no_permission" => Ok(BulkIdErrorReason::NoPermission),
            "not_found" => Ok(BulkIdErrorReason::NotFound),
            "unknown" => Ok(BulkIdErrorReason::Unknown),
            "validation" => Ok(BulkIdErrorReason::Validation),
            _ => Err(crate::enums::UnknownVariant::new(
                "BulkIdErrorReason",
                value,
            )),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct BulkIdResponseDto {
    pub id: ::uuid::Uuid,
    pub success: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<BulkIdErrorReason>,
    #[serde(
        rename = "errorMessage",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub error_message: Option<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct BulkIdsDto {
    pub ids: Vec<::uuid::Uuid>,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum CQMode {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "cqp")]
    Cqp,
    #[serde(rename = "icq")]
    Icq,
}
impl CQMode {
    pub const ALL: &'static [CQMode] = &[CQMode::Auto, CQMode::Cqp, CQMode::Icq];
    pub const fn as_str(self) -> &'static str {
        match self {
            CQMode::Auto => "auto",
            CQMode::Cqp => "cqp",
            CQMode::Icq => "icq",
        }
    }
}
impl ::std::fmt::Display for CQMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for CQMode {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "auto" => Ok(CQMode::Auto),
            "cqp" => Ok(CQMode::Cqp),
            "icq" => Ok(CQMode::Icq),
            _ => Err(crate::enums::UnknownVariant::new("CQMode", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct CalendarHeatmapResponseDtoSeriesItem {
    pub date: String,
    pub count: i64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct CalendarHeatmapResponseDto {
    pub from: String,
    pub to: String,
    pub series: Vec<CalendarHeatmapResponseDtoSeriesItem>,
    #[serde(rename = "totalCount")]
    pub total_count: i64,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum CalendarHeatmapType {
    #[serde(rename = "Upload")]
    Upload,
    #[serde(rename = "Taken")]
    Taken,
}
impl CalendarHeatmapType {
    pub const ALL: &'static [CalendarHeatmapType] =
        &[CalendarHeatmapType::Upload, CalendarHeatmapType::Taken];
    pub const fn as_str(self) -> &'static str {
        match self {
            CalendarHeatmapType::Upload => "Upload",
            CalendarHeatmapType::Taken => "Taken",
        }
    }
}
impl ::std::fmt::Display for CalendarHeatmapType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for CalendarHeatmapType {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "Upload" => Ok(CalendarHeatmapType::Upload),
            "Taken" => Ok(CalendarHeatmapType::Taken),
            _ => Err(crate::enums::UnknownVariant::new(
                "CalendarHeatmapType",
                value,
            )),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct CastResponse {
    #[serde(rename = "gCastEnabled")]
    pub g_cast_enabled: bool,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct CastUpdate {
    #[serde(
        rename = "gCastEnabled",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub g_cast_enabled: Option<bool>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ChangePasswordDto {
    #[serde(
        rename = "invalidateSessions",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub invalidate_sessions: Option<bool>,
    #[serde(rename = "newPassword")]
    pub new_password: String,
    pub password: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ClusterGroupRequestCreateDto {
    #[serde(rename = "userId")]
    pub user_id: ::uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ClusterGroupRequestResponseDto {
    #[serde(rename = "clusterGroupId")]
    pub cluster_group_id: ::uuid::Uuid,
    #[serde(rename = "createdAt")]
    pub created_at: crate::js::JsDate,
    pub id: ::uuid::Uuid,
    #[serde(rename = "userId")]
    pub user_id: ::uuid::Uuid,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum Colorspace {
    #[serde(rename = "srgb")]
    Srgb,
    #[serde(rename = "p3")]
    P3,
}
impl Colorspace {
    pub const ALL: &'static [Colorspace] = &[Colorspace::Srgb, Colorspace::P3];
    pub const fn as_str(self) -> &'static str {
        match self {
            Colorspace::Srgb => "srgb",
            Colorspace::P3 => "p3",
        }
    }
}
impl ::std::fmt::Display for Colorspace {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for Colorspace {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "srgb" => Ok(Colorspace::Srgb),
            "p3" => Ok(Colorspace::P3),
            _ => Err(crate::enums::UnknownVariant::new("Colorspace", value)),
        }
    }
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum ConfigSource {
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "database")]
    Database,
    #[serde(rename = "file")]
    File,
    #[serde(rename = "env")]
    Env,
}
impl ConfigSource {
    pub const ALL: &'static [ConfigSource] = &[
        ConfigSource::Default,
        ConfigSource::Database,
        ConfigSource::File,
        ConfigSource::Env,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            ConfigSource::Default => "default",
            ConfigSource::Database => "database",
            ConfigSource::File => "file",
            ConfigSource::Env => "env",
        }
    }
}
impl ::std::fmt::Display for ConfigSource {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for ConfigSource {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "default" => Ok(ConfigSource::Default),
            "database" => Ok(ConfigSource::Database),
            "file" => Ok(ConfigSource::File),
            "env" => Ok(ConfigSource::Env),
            _ => Err(crate::enums::UnknownVariant::new("ConfigSource", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ContributorCountResponseDto {
    #[serde(rename = "userId")]
    pub user_id: ::uuid::Uuid,
    #[serde(rename = "assetCount")]
    pub asset_count: i64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct CreateAlbumDto {
    #[serde(rename = "albumName")]
    pub album_name: String,
    #[serde(
        rename = "albumUsers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub album_users: Option<Vec<AlbumUserCreateDto>>,
    #[serde(rename = "assetIds", default, skip_serializing_if = "Option::is_none")]
    pub asset_ids: Option<Vec<::uuid::Uuid>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub description: Option<Option<String>>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct CreateLibraryDto {
    #[serde(
        rename = "exclusionPatterns",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub exclusion_patterns: Option<Vec<String>>,
    #[serde(
        rename = "importPaths",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub import_paths: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(rename = "ownerId")]
    pub owner_id: ::uuid::Uuid,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct CreateProfileImageDto {
    #[serde(default)]
    pub file: crate::js::BinaryField,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct CreateProfileImageResponseDto {
    #[serde(rename = "profileChangedAt")]
    pub profile_changed_at: crate::js::JsDate,
    #[serde(rename = "profileImagePath")]
    pub profile_image_path: String,
    #[serde(rename = "userId")]
    pub user_id: ::uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct CropParameters {
    pub height: i64,
    pub width: i64,
    pub x: i64,
    pub y: i64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DatabaseBackupDeleteDto {
    pub backups: Vec<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DatabaseBackupDto {
    pub filename: String,
    pub filesize: i64,
    pub timezone: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DatabaseBackupListResponseDto {
    pub backups: Vec<DatabaseBackupDto>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DatabaseBackupUploadDto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<crate::js::BinaryField>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DateFilter {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eq: Option<crate::js::JsDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gt: Option<crate::js::JsDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gte: Option<crate::js::JsDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lt: Option<crate::js::JsDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lte: Option<crate::js::JsDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ne: Option<crate::js::JsDate>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DateFilterNullable {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub eq: Option<Option<crate::js::JsDate>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gt: Option<crate::js::JsDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gte: Option<crate::js::JsDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lt: Option<crate::js::JsDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lte: Option<crate::js::JsDate>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub ne: Option<Option<crate::js::JsDate>>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DownloadArchiveDto {
    #[serde(
        rename = "archiveName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub archive_name: Option<String>,
    #[serde(rename = "assetIds")]
    pub asset_ids: Vec<::uuid::Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edited: Option<bool>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DownloadArchiveInfo {
    pub size: i64,
    #[serde(rename = "assetIds")]
    pub asset_ids: Vec<::uuid::Uuid>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DownloadInfoDto {
    #[serde(rename = "albumId", default, skip_serializing_if = "Option::is_none")]
    pub album_id: Option<::uuid::Uuid>,
    #[serde(
        rename = "archiveSize",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub archive_size: Option<i64>,
    #[serde(rename = "assetIds", default, skip_serializing_if = "Option::is_none")]
    pub asset_ids: Option<Vec<::uuid::Uuid>>,
    #[serde(rename = "userId", default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<::uuid::Uuid>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DownloadResponse {
    #[serde(rename = "archiveSize")]
    pub archive_size: i64,
    #[serde(rename = "includeEmbeddedVideos")]
    pub include_embedded_videos: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DownloadResponseDto {
    #[serde(rename = "totalSize")]
    pub total_size: i64,
    pub archives: Vec<DownloadArchiveInfo>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DownloadUpdate {
    #[serde(
        rename = "archiveSize",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub archive_size: Option<i64>,
    #[serde(
        rename = "includeEmbeddedVideos",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub include_embedded_videos: Option<bool>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DuplicateResolveDto {
    pub groups: Vec<DuplicateResolveGroupDto>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DuplicateResolveGroupDto {
    #[serde(rename = "duplicateId")]
    pub duplicate_id: ::uuid::Uuid,
    #[serde(rename = "keepAssetIds")]
    pub keep_asset_ids: Vec<::uuid::Uuid>,
    #[serde(rename = "trashAssetIds")]
    pub trash_asset_ids: Vec<::uuid::Uuid>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DuplicateResponseDto {
    pub assets: Vec<AssetResponseDto>,
    #[serde(rename = "duplicateId")]
    pub duplicate_id: ::uuid::Uuid,
    #[serde(rename = "suggestedKeepAssetIds")]
    pub suggested_keep_asset_ids: Vec<::uuid::Uuid>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct EmailNotificationsResponse {
    pub enabled: bool,
    #[serde(rename = "albumInvite")]
    pub album_invite: bool,
    #[serde(rename = "albumUpdate")]
    pub album_update: bool,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct EmailNotificationsUpdate {
    #[serde(
        rename = "albumInvite",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub album_invite: Option<bool>,
    #[serde(
        rename = "albumUpdate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub album_update: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum EmailTemplate {
    #[serde(rename = "test")]
    Test,
    #[serde(rename = "welcome")]
    Welcome,
    #[serde(rename = "reset-password")]
    ResetPassword,
    #[serde(rename = "album-invite")]
    AlbumInvite,
    #[serde(rename = "album-update")]
    AlbumUpdate,
}
impl EmailTemplate {
    pub const ALL: &'static [EmailTemplate] = &[
        EmailTemplate::Test,
        EmailTemplate::Welcome,
        EmailTemplate::ResetPassword,
        EmailTemplate::AlbumInvite,
        EmailTemplate::AlbumUpdate,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            EmailTemplate::Test => "test",
            EmailTemplate::Welcome => "welcome",
            EmailTemplate::ResetPassword => "reset-password",
            EmailTemplate::AlbumInvite => "album-invite",
            EmailTemplate::AlbumUpdate => "album-update",
        }
    }
}
impl ::std::fmt::Display for EmailTemplate {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for EmailTemplate {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "test" => Ok(EmailTemplate::Test),
            "welcome" => Ok(EmailTemplate::Welcome),
            "reset-password" => Ok(EmailTemplate::ResetPassword),
            "album-invite" => Ok(EmailTemplate::AlbumInvite),
            "album-update" => Ok(EmailTemplate::AlbumUpdate),
            _ => Err(crate::enums::UnknownVariant::new("EmailTemplate", value)),
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct EnumFilterAssetType {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eq: Option<AssetTypeEnum>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#in: Option<Vec<AssetTypeEnum>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ne: Option<AssetTypeEnum>,
    #[serde(rename = "notIn", default, skip_serializing_if = "Option::is_none")]
    pub not_in: Option<Vec<AssetTypeEnum>>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct EnumFilterAssetVisibility {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eq: Option<AssetVisibility>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#in: Option<Vec<AssetVisibility>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ne: Option<AssetVisibility>,
    #[serde(rename = "notIn", default, skip_serializing_if = "Option::is_none")]
    pub not_in: Option<Vec<AssetVisibility>>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ExifResponseDto {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub make: Option<Option<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub model: Option<Option<String>>,
    #[serde(
        rename = "exifImageWidth",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub exif_image_width: Option<Option<i64>>,
    #[serde(
        rename = "exifImageHeight",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub exif_image_height: Option<Option<i64>>,
    #[serde(
        rename = "fileSizeInByte",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub file_size_in_byte: Option<Option<i64>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub orientation: Option<Option<String>>,
    #[serde(
        rename = "dateTimeOriginal",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub date_time_original: Option<Option<crate::js::JsDate>>,
    #[serde(
        rename = "modifyDate",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub modify_date: Option<Option<crate::js::JsDate>>,
    #[serde(
        rename = "timeZone",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub time_zone: Option<Option<String>>,
    #[serde(
        rename = "lensModel",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub lens_model: Option<Option<String>>,
    #[serde(
        rename = "fNumber",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option",
        serialize_with = "crate::js::number"
    )]
    pub f_number: Option<Option<f64>>,
    #[serde(
        rename = "focalLength",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option",
        serialize_with = "crate::js::number"
    )]
    pub focal_length: Option<Option<f64>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub iso: Option<Option<i64>>,
    #[serde(
        rename = "exposureTime",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub exposure_time: Option<Option<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option",
        serialize_with = "crate::js::number"
    )]
    pub latitude: Option<Option<f64>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option",
        serialize_with = "crate::js::number"
    )]
    pub longitude: Option<Option<f64>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub city: Option<Option<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub state: Option<Option<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub country: Option<Option<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub description: Option<Option<String>>,
    #[serde(
        rename = "projectionType",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub projection_type: Option<Option<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub rating: Option<Option<i64>>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct FaceDto {
    pub id: ::uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct FoldersResponse {
    pub enabled: bool,
    #[serde(rename = "sidebarWeb")]
    pub sidebar_web: bool,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct FoldersUpdate {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(
        rename = "sidebarWeb",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub sidebar_web: Option<bool>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum HlsVideoResolution {
    V480,
    V720,
    V1080,
    V1440,
    V2160,
}
impl HlsVideoResolution {
    pub const ALL: &'static [HlsVideoResolution] = &[
        HlsVideoResolution::V480,
        HlsVideoResolution::V720,
        HlsVideoResolution::V1080,
        HlsVideoResolution::V1440,
        HlsVideoResolution::V2160,
    ];
    pub const fn as_i64(self) -> i64 {
        match self {
            HlsVideoResolution::V480 => 480i64,
            HlsVideoResolution::V720 => 720i64,
            HlsVideoResolution::V1080 => 1080i64,
            HlsVideoResolution::V1440 => 1440i64,
            HlsVideoResolution::V2160 => 2160i64,
        }
    }
    pub const fn from_i64(value: i64) -> Option<Self> {
        match value {
            480i64 => Some(HlsVideoResolution::V480),
            720i64 => Some(HlsVideoResolution::V720),
            1080i64 => Some(HlsVideoResolution::V1080),
            1440i64 => Some(HlsVideoResolution::V1440),
            2160i64 => Some(HlsVideoResolution::V2160),
            _ => None,
        }
    }
}
impl ::std::fmt::Display for HlsVideoResolution {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        write!(f, "{}", self.as_i64())
    }
}
impl ::std::str::FromStr for HlsVideoResolution {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value
            .parse::<i64>()
            .ok()
            .and_then(Self::from_i64)
            .ok_or_else(|| crate::enums::UnknownVariant::new("HlsVideoResolution", value))
    }
}
impl ::serde::Serialize for HlsVideoResolution {
    fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i64(self.as_i64())
    }
}
impl<'de> ::serde::Deserialize<'de> for HlsVideoResolution {
    fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = <i64 as ::serde::Deserialize>::deserialize(deserializer)?;
        Self::from_i64(value).ok_or_else(|| {
            <D::Error as ::serde::de::Error>::custom(crate::enums::UnknownVariant::new(
                "HlsVideoResolution",
                &value.to_string(),
            ))
        })
    }
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct IdFilter {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eq: Option<::uuid::Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ne: Option<::uuid::Uuid>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct IdFilterNullable {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub eq: Option<Option<::uuid::Uuid>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub ne: Option<Option<::uuid::Uuid>>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct IdsFilter {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub all: Option<Vec<::uuid::Uuid>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub any: Option<Vec<::uuid::Uuid>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub none: Option<Vec<::uuid::Uuid>>,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum ImageEffort {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
    #[serde(rename = "max")]
    Max,
}
impl ImageEffort {
    pub const ALL: &'static [ImageEffort] = &[
        ImageEffort::Low,
        ImageEffort::Medium,
        ImageEffort::High,
        ImageEffort::Max,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            ImageEffort::Low => "low",
            ImageEffort::Medium => "medium",
            ImageEffort::High => "high",
            ImageEffort::Max => "max",
        }
    }
}
impl ::std::fmt::Display for ImageEffort {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for ImageEffort {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "low" => Ok(ImageEffort::Low),
            "medium" => Ok(ImageEffort::Medium),
            "high" => Ok(ImageEffort::High),
            "max" => Ok(ImageEffort::Max),
            _ => Err(crate::enums::UnknownVariant::new("ImageEffort", value)),
        }
    }
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum ImageFormat {
    #[serde(rename = "jpeg")]
    Jpeg,
    #[serde(rename = "jxl")]
    Jxl,
    #[serde(rename = "webp")]
    Webp,
}
impl ImageFormat {
    pub const ALL: &'static [ImageFormat] =
        &[ImageFormat::Jpeg, ImageFormat::Jxl, ImageFormat::Webp];
    pub const fn as_str(self) -> &'static str {
        match self {
            ImageFormat::Jpeg => "jpeg",
            ImageFormat::Jxl => "jxl",
            ImageFormat::Webp => "webp",
        }
    }
}
impl ::std::fmt::Display for ImageFormat {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for ImageFormat {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "jpeg" => Ok(ImageFormat::Jpeg),
            "jxl" => Ok(ImageFormat::Jxl),
            "webp" => Ok(ImageFormat::Webp),
            _ => Err(crate::enums::UnknownVariant::new("ImageFormat", value)),
        }
    }
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum IntegrityReport {
    #[serde(rename = "untracked_file")]
    UntrackedFile,
    #[serde(rename = "missing_file")]
    MissingFile,
    #[serde(rename = "checksum_mismatch")]
    ChecksumMismatch,
}
impl IntegrityReport {
    pub const ALL: &'static [IntegrityReport] = &[
        IntegrityReport::UntrackedFile,
        IntegrityReport::MissingFile,
        IntegrityReport::ChecksumMismatch,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            IntegrityReport::UntrackedFile => "untracked_file",
            IntegrityReport::MissingFile => "missing_file",
            IntegrityReport::ChecksumMismatch => "checksum_mismatch",
        }
    }
}
impl ::std::fmt::Display for IntegrityReport {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for IntegrityReport {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "untracked_file" => Ok(IntegrityReport::UntrackedFile),
            "missing_file" => Ok(IntegrityReport::MissingFile),
            "checksum_mismatch" => Ok(IntegrityReport::ChecksumMismatch),
            _ => Err(crate::enums::UnknownVariant::new("IntegrityReport", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct IntegrityReportResponseDtoItemsItem {
    pub id: ::uuid::Uuid,
    pub path: String,
    pub r#type: IntegrityReport,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct IntegrityReportResponseDto {
    pub items: Vec<IntegrityReportResponseDtoItemsItem>,
    #[serde(
        rename = "nextCursor",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub next_cursor: Option<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct IntegrityReportSummaryResponseDto {
    pub untracked_file: i64,
    pub missing_file: i64,
    pub checksum_mismatch: i64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct JobCreateDto {
    pub name: ManualJobName,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum JobName {
    #[serde(rename = "AssetDelete")]
    AssetDelete,
    #[serde(rename = "AssetDeleteCheck")]
    AssetDeleteCheck,
    #[serde(rename = "AssetDetectFacesQueueAll")]
    AssetDetectFacesQueueAll,
    #[serde(rename = "AssetDetectFaces")]
    AssetDetectFaces,
    #[serde(rename = "AssetDetectDuplicatesQueueAll")]
    AssetDetectDuplicatesQueueAll,
    #[serde(rename = "AssetDetectDuplicates")]
    AssetDetectDuplicates,
    #[serde(rename = "AssetEditThumbnailGeneration")]
    AssetEditThumbnailGeneration,
    #[serde(rename = "AssetEncodeVideoQueueAll")]
    AssetEncodeVideoQueueAll,
    #[serde(rename = "AssetEncodeVideo")]
    AssetEncodeVideo,
    #[serde(rename = "AssetEmptyTrash")]
    AssetEmptyTrash,
    #[serde(rename = "AssetExtractMetadataQueueAll")]
    AssetExtractMetadataQueueAll,
    #[serde(rename = "AssetExtractMetadata")]
    AssetExtractMetadata,
    #[serde(rename = "AssetFileMigration")]
    AssetFileMigration,
    #[serde(rename = "AssetGenerateThumbnailsQueueAll")]
    AssetGenerateThumbnailsQueueAll,
    #[serde(rename = "AssetGenerateThumbnails")]
    AssetGenerateThumbnails,
    #[serde(rename = "AssetUploadCleanup")]
    AssetUploadCleanup,
    #[serde(rename = "AssetUploadCleanupQueueAll")]
    AssetUploadCleanupQueueAll,
    #[serde(rename = "AuditTableCleanup")]
    AuditTableCleanup,
    #[serde(rename = "AuthChallengeCleanup")]
    AuthChallengeCleanup,
    #[serde(rename = "DatabaseBackup")]
    DatabaseBackup,
    #[serde(rename = "FacialRecognitionQueueAll")]
    FacialRecognitionQueueAll,
    #[serde(rename = "FacialRecognition")]
    FacialRecognition,
    #[serde(rename = "FileDelete")]
    FileDelete,
    #[serde(rename = "FileMigrationQueueAll")]
    FileMigrationQueueAll,
    #[serde(rename = "LibraryDeleteCheck")]
    LibraryDeleteCheck,
    #[serde(rename = "LibraryDelete")]
    LibraryDelete,
    #[serde(rename = "LibraryOfflineAssets")]
    LibraryOfflineAssets,
    #[serde(rename = "LibrarySyncFilesQueueAll")]
    LibrarySyncFilesQueueAll,
    #[serde(rename = "LibrarySyncFiles")]
    LibrarySyncFiles,
    #[serde(rename = "LibraryScanQueueAll")]
    LibraryScanQueueAll,
    #[serde(rename = "HlsSessionCleanup")]
    HlsSessionCleanup,
    #[serde(rename = "MemoryCleanup")]
    MemoryCleanup,
    #[serde(rename = "MemoryGenerate")]
    MemoryGenerate,
    #[serde(rename = "NotificationsCleanup")]
    NotificationsCleanup,
    #[serde(rename = "NotifyUserSignup")]
    NotifyUserSignup,
    #[serde(rename = "NotifyAlbumInvite")]
    NotifyAlbumInvite,
    #[serde(rename = "NotifyAlbumUpdate")]
    NotifyAlbumUpdate,
    #[serde(rename = "UserDelete")]
    UserDelete,
    #[serde(rename = "UserDeleteCheck")]
    UserDeleteCheck,
    #[serde(rename = "UserSyncUsage")]
    UserSyncUsage,
    #[serde(rename = "PersonCleanup")]
    PersonCleanup,
    #[serde(rename = "PersonFileMigration")]
    PersonFileMigration,
    #[serde(rename = "PersonGenerateThumbnail")]
    PersonGenerateThumbnail,
    #[serde(rename = "SessionCleanup")]
    SessionCleanup,
    #[serde(rename = "SendMail")]
    SendMail,
    #[serde(rename = "SendApprise")]
    SendApprise,
    #[serde(rename = "SidecarQueueAll")]
    SidecarQueueAll,
    #[serde(rename = "SidecarCheck")]
    SidecarCheck,
    #[serde(rename = "SidecarWrite")]
    SidecarWrite,
    #[serde(rename = "SmartSearchQueueAll")]
    SmartSearchQueueAll,
    #[serde(rename = "SmartSearch")]
    SmartSearch,
    #[serde(rename = "StorageTemplateMigration")]
    StorageTemplateMigration,
    #[serde(rename = "StorageTemplateMigrationSingle")]
    StorageTemplateMigrationSingle,
    #[serde(rename = "TagCleanup")]
    TagCleanup,
    #[serde(rename = "VersionCheck")]
    VersionCheck,
    #[serde(rename = "OcrQueueAll")]
    OcrQueueAll,
    #[serde(rename = "Ocr")]
    Ocr,
    #[serde(rename = "WorkflowAssetTrigger")]
    WorkflowAssetTrigger,
    #[serde(rename = "IntegrityUntrackedFilesQueueAll")]
    IntegrityUntrackedFilesQueueAll,
    #[serde(rename = "IntegrityUntrackedFiles")]
    IntegrityUntrackedFiles,
    #[serde(rename = "IntegrityUntrackedRefresh")]
    IntegrityUntrackedRefresh,
    #[serde(rename = "IntegrityMissingFilesQueueAll")]
    IntegrityMissingFilesQueueAll,
    #[serde(rename = "IntegrityMissingFiles")]
    IntegrityMissingFiles,
    #[serde(rename = "IntegrityMissingFilesRefresh")]
    IntegrityMissingFilesRefresh,
    #[serde(rename = "IntegrityChecksumFiles")]
    IntegrityChecksumFiles,
    #[serde(rename = "IntegrityChecksumFilesRefresh")]
    IntegrityChecksumFilesRefresh,
    #[serde(rename = "IntegrityDeleteReportType")]
    IntegrityDeleteReportType,
    #[serde(rename = "IntegrityDeleteReports")]
    IntegrityDeleteReports,
}
impl JobName {
    pub const ALL: &'static [JobName] = &[
        JobName::AssetDelete,
        JobName::AssetDeleteCheck,
        JobName::AssetDetectFacesQueueAll,
        JobName::AssetDetectFaces,
        JobName::AssetDetectDuplicatesQueueAll,
        JobName::AssetDetectDuplicates,
        JobName::AssetEditThumbnailGeneration,
        JobName::AssetEncodeVideoQueueAll,
        JobName::AssetEncodeVideo,
        JobName::AssetEmptyTrash,
        JobName::AssetExtractMetadataQueueAll,
        JobName::AssetExtractMetadata,
        JobName::AssetFileMigration,
        JobName::AssetGenerateThumbnailsQueueAll,
        JobName::AssetGenerateThumbnails,
        JobName::AssetUploadCleanup,
        JobName::AssetUploadCleanupQueueAll,
        JobName::AuditTableCleanup,
        JobName::AuthChallengeCleanup,
        JobName::DatabaseBackup,
        JobName::FacialRecognitionQueueAll,
        JobName::FacialRecognition,
        JobName::FileDelete,
        JobName::FileMigrationQueueAll,
        JobName::LibraryDeleteCheck,
        JobName::LibraryDelete,
        JobName::LibraryOfflineAssets,
        JobName::LibrarySyncFilesQueueAll,
        JobName::LibrarySyncFiles,
        JobName::LibraryScanQueueAll,
        JobName::HlsSessionCleanup,
        JobName::MemoryCleanup,
        JobName::MemoryGenerate,
        JobName::NotificationsCleanup,
        JobName::NotifyUserSignup,
        JobName::NotifyAlbumInvite,
        JobName::NotifyAlbumUpdate,
        JobName::UserDelete,
        JobName::UserDeleteCheck,
        JobName::UserSyncUsage,
        JobName::PersonCleanup,
        JobName::PersonFileMigration,
        JobName::PersonGenerateThumbnail,
        JobName::SessionCleanup,
        JobName::SendMail,
        JobName::SendApprise,
        JobName::SidecarQueueAll,
        JobName::SidecarCheck,
        JobName::SidecarWrite,
        JobName::SmartSearchQueueAll,
        JobName::SmartSearch,
        JobName::StorageTemplateMigration,
        JobName::StorageTemplateMigrationSingle,
        JobName::TagCleanup,
        JobName::VersionCheck,
        JobName::OcrQueueAll,
        JobName::Ocr,
        JobName::WorkflowAssetTrigger,
        JobName::IntegrityUntrackedFilesQueueAll,
        JobName::IntegrityUntrackedFiles,
        JobName::IntegrityUntrackedRefresh,
        JobName::IntegrityMissingFilesQueueAll,
        JobName::IntegrityMissingFiles,
        JobName::IntegrityMissingFilesRefresh,
        JobName::IntegrityChecksumFiles,
        JobName::IntegrityChecksumFilesRefresh,
        JobName::IntegrityDeleteReportType,
        JobName::IntegrityDeleteReports,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            JobName::AssetDelete => "AssetDelete",
            JobName::AssetDeleteCheck => "AssetDeleteCheck",
            JobName::AssetDetectFacesQueueAll => "AssetDetectFacesQueueAll",
            JobName::AssetDetectFaces => "AssetDetectFaces",
            JobName::AssetDetectDuplicatesQueueAll => "AssetDetectDuplicatesQueueAll",
            JobName::AssetDetectDuplicates => "AssetDetectDuplicates",
            JobName::AssetEditThumbnailGeneration => "AssetEditThumbnailGeneration",
            JobName::AssetEncodeVideoQueueAll => "AssetEncodeVideoQueueAll",
            JobName::AssetEncodeVideo => "AssetEncodeVideo",
            JobName::AssetEmptyTrash => "AssetEmptyTrash",
            JobName::AssetExtractMetadataQueueAll => "AssetExtractMetadataQueueAll",
            JobName::AssetExtractMetadata => "AssetExtractMetadata",
            JobName::AssetFileMigration => "AssetFileMigration",
            JobName::AssetGenerateThumbnailsQueueAll => "AssetGenerateThumbnailsQueueAll",
            JobName::AssetGenerateThumbnails => "AssetGenerateThumbnails",
            JobName::AssetUploadCleanup => "AssetUploadCleanup",
            JobName::AssetUploadCleanupQueueAll => "AssetUploadCleanupQueueAll",
            JobName::AuditTableCleanup => "AuditTableCleanup",
            JobName::AuthChallengeCleanup => "AuthChallengeCleanup",
            JobName::DatabaseBackup => "DatabaseBackup",
            JobName::FacialRecognitionQueueAll => "FacialRecognitionQueueAll",
            JobName::FacialRecognition => "FacialRecognition",
            JobName::FileDelete => "FileDelete",
            JobName::FileMigrationQueueAll => "FileMigrationQueueAll",
            JobName::LibraryDeleteCheck => "LibraryDeleteCheck",
            JobName::LibraryDelete => "LibraryDelete",
            JobName::LibraryOfflineAssets => "LibraryOfflineAssets",
            JobName::LibrarySyncFilesQueueAll => "LibrarySyncFilesQueueAll",
            JobName::LibrarySyncFiles => "LibrarySyncFiles",
            JobName::LibraryScanQueueAll => "LibraryScanQueueAll",
            JobName::HlsSessionCleanup => "HlsSessionCleanup",
            JobName::MemoryCleanup => "MemoryCleanup",
            JobName::MemoryGenerate => "MemoryGenerate",
            JobName::NotificationsCleanup => "NotificationsCleanup",
            JobName::NotifyUserSignup => "NotifyUserSignup",
            JobName::NotifyAlbumInvite => "NotifyAlbumInvite",
            JobName::NotifyAlbumUpdate => "NotifyAlbumUpdate",
            JobName::UserDelete => "UserDelete",
            JobName::UserDeleteCheck => "UserDeleteCheck",
            JobName::UserSyncUsage => "UserSyncUsage",
            JobName::PersonCleanup => "PersonCleanup",
            JobName::PersonFileMigration => "PersonFileMigration",
            JobName::PersonGenerateThumbnail => "PersonGenerateThumbnail",
            JobName::SessionCleanup => "SessionCleanup",
            JobName::SendMail => "SendMail",
            JobName::SendApprise => "SendApprise",
            JobName::SidecarQueueAll => "SidecarQueueAll",
            JobName::SidecarCheck => "SidecarCheck",
            JobName::SidecarWrite => "SidecarWrite",
            JobName::SmartSearchQueueAll => "SmartSearchQueueAll",
            JobName::SmartSearch => "SmartSearch",
            JobName::StorageTemplateMigration => "StorageTemplateMigration",
            JobName::StorageTemplateMigrationSingle => "StorageTemplateMigrationSingle",
            JobName::TagCleanup => "TagCleanup",
            JobName::VersionCheck => "VersionCheck",
            JobName::OcrQueueAll => "OcrQueueAll",
            JobName::Ocr => "Ocr",
            JobName::WorkflowAssetTrigger => "WorkflowAssetTrigger",
            JobName::IntegrityUntrackedFilesQueueAll => "IntegrityUntrackedFilesQueueAll",
            JobName::IntegrityUntrackedFiles => "IntegrityUntrackedFiles",
            JobName::IntegrityUntrackedRefresh => "IntegrityUntrackedRefresh",
            JobName::IntegrityMissingFilesQueueAll => "IntegrityMissingFilesQueueAll",
            JobName::IntegrityMissingFiles => "IntegrityMissingFiles",
            JobName::IntegrityMissingFilesRefresh => "IntegrityMissingFilesRefresh",
            JobName::IntegrityChecksumFiles => "IntegrityChecksumFiles",
            JobName::IntegrityChecksumFilesRefresh => "IntegrityChecksumFilesRefresh",
            JobName::IntegrityDeleteReportType => "IntegrityDeleteReportType",
            JobName::IntegrityDeleteReports => "IntegrityDeleteReports",
        }
    }
}
impl ::std::fmt::Display for JobName {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for JobName {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "AssetDelete" => Ok(JobName::AssetDelete),
            "AssetDeleteCheck" => Ok(JobName::AssetDeleteCheck),
            "AssetDetectFacesQueueAll" => Ok(JobName::AssetDetectFacesQueueAll),
            "AssetDetectFaces" => Ok(JobName::AssetDetectFaces),
            "AssetDetectDuplicatesQueueAll" => Ok(JobName::AssetDetectDuplicatesQueueAll),
            "AssetDetectDuplicates" => Ok(JobName::AssetDetectDuplicates),
            "AssetEditThumbnailGeneration" => Ok(JobName::AssetEditThumbnailGeneration),
            "AssetEncodeVideoQueueAll" => Ok(JobName::AssetEncodeVideoQueueAll),
            "AssetEncodeVideo" => Ok(JobName::AssetEncodeVideo),
            "AssetEmptyTrash" => Ok(JobName::AssetEmptyTrash),
            "AssetExtractMetadataQueueAll" => Ok(JobName::AssetExtractMetadataQueueAll),
            "AssetExtractMetadata" => Ok(JobName::AssetExtractMetadata),
            "AssetFileMigration" => Ok(JobName::AssetFileMigration),
            "AssetGenerateThumbnailsQueueAll" => Ok(JobName::AssetGenerateThumbnailsQueueAll),
            "AssetGenerateThumbnails" => Ok(JobName::AssetGenerateThumbnails),
            "AssetUploadCleanup" => Ok(JobName::AssetUploadCleanup),
            "AssetUploadCleanupQueueAll" => Ok(JobName::AssetUploadCleanupQueueAll),
            "AuditTableCleanup" => Ok(JobName::AuditTableCleanup),
            "AuthChallengeCleanup" => Ok(JobName::AuthChallengeCleanup),
            "DatabaseBackup" => Ok(JobName::DatabaseBackup),
            "FacialRecognitionQueueAll" => Ok(JobName::FacialRecognitionQueueAll),
            "FacialRecognition" => Ok(JobName::FacialRecognition),
            "FileDelete" => Ok(JobName::FileDelete),
            "FileMigrationQueueAll" => Ok(JobName::FileMigrationQueueAll),
            "LibraryDeleteCheck" => Ok(JobName::LibraryDeleteCheck),
            "LibraryDelete" => Ok(JobName::LibraryDelete),
            "LibraryOfflineAssets" => Ok(JobName::LibraryOfflineAssets),
            "LibrarySyncFilesQueueAll" => Ok(JobName::LibrarySyncFilesQueueAll),
            "LibrarySyncFiles" => Ok(JobName::LibrarySyncFiles),
            "LibraryScanQueueAll" => Ok(JobName::LibraryScanQueueAll),
            "HlsSessionCleanup" => Ok(JobName::HlsSessionCleanup),
            "MemoryCleanup" => Ok(JobName::MemoryCleanup),
            "MemoryGenerate" => Ok(JobName::MemoryGenerate),
            "NotificationsCleanup" => Ok(JobName::NotificationsCleanup),
            "NotifyUserSignup" => Ok(JobName::NotifyUserSignup),
            "NotifyAlbumInvite" => Ok(JobName::NotifyAlbumInvite),
            "NotifyAlbumUpdate" => Ok(JobName::NotifyAlbumUpdate),
            "UserDelete" => Ok(JobName::UserDelete),
            "UserDeleteCheck" => Ok(JobName::UserDeleteCheck),
            "UserSyncUsage" => Ok(JobName::UserSyncUsage),
            "PersonCleanup" => Ok(JobName::PersonCleanup),
            "PersonFileMigration" => Ok(JobName::PersonFileMigration),
            "PersonGenerateThumbnail" => Ok(JobName::PersonGenerateThumbnail),
            "SessionCleanup" => Ok(JobName::SessionCleanup),
            "SendMail" => Ok(JobName::SendMail),
            "SendApprise" => Ok(JobName::SendApprise),
            "SidecarQueueAll" => Ok(JobName::SidecarQueueAll),
            "SidecarCheck" => Ok(JobName::SidecarCheck),
            "SidecarWrite" => Ok(JobName::SidecarWrite),
            "SmartSearchQueueAll" => Ok(JobName::SmartSearchQueueAll),
            "SmartSearch" => Ok(JobName::SmartSearch),
            "StorageTemplateMigration" => Ok(JobName::StorageTemplateMigration),
            "StorageTemplateMigrationSingle" => Ok(JobName::StorageTemplateMigrationSingle),
            "TagCleanup" => Ok(JobName::TagCleanup),
            "VersionCheck" => Ok(JobName::VersionCheck),
            "OcrQueueAll" => Ok(JobName::OcrQueueAll),
            "Ocr" => Ok(JobName::Ocr),
            "WorkflowAssetTrigger" => Ok(JobName::WorkflowAssetTrigger),
            "IntegrityUntrackedFilesQueueAll" => Ok(JobName::IntegrityUntrackedFilesQueueAll),
            "IntegrityUntrackedFiles" => Ok(JobName::IntegrityUntrackedFiles),
            "IntegrityUntrackedRefresh" => Ok(JobName::IntegrityUntrackedRefresh),
            "IntegrityMissingFilesQueueAll" => Ok(JobName::IntegrityMissingFilesQueueAll),
            "IntegrityMissingFiles" => Ok(JobName::IntegrityMissingFiles),
            "IntegrityMissingFilesRefresh" => Ok(JobName::IntegrityMissingFilesRefresh),
            "IntegrityChecksumFiles" => Ok(JobName::IntegrityChecksumFiles),
            "IntegrityChecksumFilesRefresh" => Ok(JobName::IntegrityChecksumFilesRefresh),
            "IntegrityDeleteReportType" => Ok(JobName::IntegrityDeleteReportType),
            "IntegrityDeleteReports" => Ok(JobName::IntegrityDeleteReports),
            _ => Err(crate::enums::UnknownVariant::new("JobName", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct LibraryResponseDto {
    pub id: ::uuid::Uuid,
    #[serde(rename = "ownerId")]
    pub owner_id: ::uuid::Uuid,
    pub name: String,
    #[serde(rename = "createdAt")]
    pub created_at: crate::js::JsDate,
    #[serde(rename = "updatedAt")]
    pub updated_at: crate::js::JsDate,
    #[serde(rename = "refreshedAt")]
    pub refreshed_at: Option<crate::js::JsDate>,
    #[serde(rename = "assetCount")]
    pub asset_count: i64,
    #[serde(rename = "importPaths")]
    pub import_paths: Vec<String>,
    #[serde(rename = "exclusionPatterns")]
    pub exclusion_patterns: Vec<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct LibraryStatsResponseDto {
    pub photos: i64,
    pub videos: i64,
    pub usage: i64,
    pub total: i64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct LicenseKeyDto {
    #[serde(rename = "activationKey")]
    pub activation_key: String,
    #[serde(rename = "licenseKey")]
    pub license_key: String,
}
pub type LicenseResponseDto = UserLicense;
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum LogLevel {
    #[serde(rename = "verbose")]
    Verbose,
    #[serde(rename = "debug")]
    Debug,
    #[serde(rename = "log")]
    Log,
    #[serde(rename = "warn")]
    Warn,
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "fatal")]
    Fatal,
}
impl LogLevel {
    pub const ALL: &'static [LogLevel] = &[
        LogLevel::Verbose,
        LogLevel::Debug,
        LogLevel::Log,
        LogLevel::Warn,
        LogLevel::Error,
        LogLevel::Fatal,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            LogLevel::Verbose => "verbose",
            LogLevel::Debug => "debug",
            LogLevel::Log => "log",
            LogLevel::Warn => "warn",
            LogLevel::Error => "error",
            LogLevel::Fatal => "fatal",
        }
    }
}
impl ::std::fmt::Display for LogLevel {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for LogLevel {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "verbose" => Ok(LogLevel::Verbose),
            "debug" => Ok(LogLevel::Debug),
            "log" => Ok(LogLevel::Log),
            "warn" => Ok(LogLevel::Warn),
            "error" => Ok(LogLevel::Error),
            "fatal" => Ok(LogLevel::Fatal),
            _ => Err(crate::enums::UnknownVariant::new("LogLevel", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct LoginCredentialDto {
    pub email: String,
    pub password: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct LoginResponseDto {
    #[serde(rename = "accessToken")]
    pub access_token: String,
    #[serde(rename = "userId")]
    pub user_id: ::uuid::Uuid,
    #[serde(rename = "userEmail")]
    pub user_email: String,
    pub name: Option<String>,
    #[serde(rename = "isAdmin")]
    pub is_admin: bool,
    #[serde(rename = "profileImagePath")]
    pub profile_image_path: Option<String>,
    #[serde(rename = "shouldChangePassword")]
    pub should_change_password: bool,
    #[serde(rename = "isOnboarded")]
    pub is_onboarded: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct LogoutResponseDto {
    pub successful: bool,
    #[serde(rename = "redirectUri")]
    pub redirect_uri: String,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum MaintenanceAction {
    #[serde(rename = "start")]
    Start,
    #[serde(rename = "end")]
    End,
    #[serde(rename = "select_database_restore")]
    SelectDatabaseRestore,
    #[serde(rename = "restore_database")]
    RestoreDatabase,
    #[serde(rename = "rollback")]
    Rollback,
}
impl MaintenanceAction {
    pub const ALL: &'static [MaintenanceAction] = &[
        MaintenanceAction::Start,
        MaintenanceAction::End,
        MaintenanceAction::SelectDatabaseRestore,
        MaintenanceAction::RestoreDatabase,
        MaintenanceAction::Rollback,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            MaintenanceAction::Start => "start",
            MaintenanceAction::End => "end",
            MaintenanceAction::SelectDatabaseRestore => "select_database_restore",
            MaintenanceAction::RestoreDatabase => "restore_database",
            MaintenanceAction::Rollback => "rollback",
        }
    }
}
impl ::std::fmt::Display for MaintenanceAction {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for MaintenanceAction {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "start" => Ok(MaintenanceAction::Start),
            "end" => Ok(MaintenanceAction::End),
            "select_database_restore" => Ok(MaintenanceAction::SelectDatabaseRestore),
            "restore_database" => Ok(MaintenanceAction::RestoreDatabase),
            "rollback" => Ok(MaintenanceAction::Rollback),
            _ => Err(crate::enums::UnknownVariant::new(
                "MaintenanceAction",
                value,
            )),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct MaintenanceAuthDto {
    pub username: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct MaintenanceDetectInstallResponseDto {
    pub storage: Vec<MaintenanceDetectInstallStorageFolderDto>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct MaintenanceDetectInstallStorageFolderDto {
    pub folder: StorageFolder,
    pub readable: bool,
    pub writable: bool,
    pub files: i64,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct MaintenanceLoginDto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct MaintenanceStatusResponseDto {
    pub active: bool,
    pub action: MaintenanceAction,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(
        rename = "futoBackupsJobId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub futo_backups_job_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<String>,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum ManualJobName {
    #[serde(rename = "person-cleanup")]
    PersonCleanup,
    #[serde(rename = "tag-cleanup")]
    TagCleanup,
    #[serde(rename = "user-cleanup")]
    UserCleanup,
    #[serde(rename = "memory-cleanup")]
    MemoryCleanup,
    #[serde(rename = "memory-create")]
    MemoryCreate,
    #[serde(rename = "backup-database")]
    BackupDatabase,
    #[serde(rename = "integrity-missing-files")]
    IntegrityMissingFiles,
    #[serde(rename = "integrity-untracked-files")]
    IntegrityUntrackedFiles,
    #[serde(rename = "integrity-checksum-mismatch")]
    IntegrityChecksumMismatch,
    #[serde(rename = "integrity-missing-files-refresh")]
    IntegrityMissingFilesRefresh,
    #[serde(rename = "integrity-untracked-files-refresh")]
    IntegrityUntrackedFilesRefresh,
    #[serde(rename = "integrity-checksum-mismatch-refresh")]
    IntegrityChecksumMismatchRefresh,
    #[serde(rename = "integrity-missing-files-delete-all")]
    IntegrityMissingFilesDeleteAll,
    #[serde(rename = "integrity-untracked-files-delete-all")]
    IntegrityUntrackedFilesDeleteAll,
    #[serde(rename = "integrity-checksum-mismatch-delete-all")]
    IntegrityChecksumMismatchDeleteAll,
}
impl ManualJobName {
    pub const ALL: &'static [ManualJobName] = &[
        ManualJobName::PersonCleanup,
        ManualJobName::TagCleanup,
        ManualJobName::UserCleanup,
        ManualJobName::MemoryCleanup,
        ManualJobName::MemoryCreate,
        ManualJobName::BackupDatabase,
        ManualJobName::IntegrityMissingFiles,
        ManualJobName::IntegrityUntrackedFiles,
        ManualJobName::IntegrityChecksumMismatch,
        ManualJobName::IntegrityMissingFilesRefresh,
        ManualJobName::IntegrityUntrackedFilesRefresh,
        ManualJobName::IntegrityChecksumMismatchRefresh,
        ManualJobName::IntegrityMissingFilesDeleteAll,
        ManualJobName::IntegrityUntrackedFilesDeleteAll,
        ManualJobName::IntegrityChecksumMismatchDeleteAll,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            ManualJobName::PersonCleanup => "person-cleanup",
            ManualJobName::TagCleanup => "tag-cleanup",
            ManualJobName::UserCleanup => "user-cleanup",
            ManualJobName::MemoryCleanup => "memory-cleanup",
            ManualJobName::MemoryCreate => "memory-create",
            ManualJobName::BackupDatabase => "backup-database",
            ManualJobName::IntegrityMissingFiles => "integrity-missing-files",
            ManualJobName::IntegrityUntrackedFiles => "integrity-untracked-files",
            ManualJobName::IntegrityChecksumMismatch => "integrity-checksum-mismatch",
            ManualJobName::IntegrityMissingFilesRefresh => "integrity-missing-files-refresh",
            ManualJobName::IntegrityUntrackedFilesRefresh => "integrity-untracked-files-refresh",
            ManualJobName::IntegrityChecksumMismatchRefresh => {
                "integrity-checksum-mismatch-refresh"
            }
            ManualJobName::IntegrityMissingFilesDeleteAll => "integrity-missing-files-delete-all",
            ManualJobName::IntegrityUntrackedFilesDeleteAll => {
                "integrity-untracked-files-delete-all"
            }
            ManualJobName::IntegrityChecksumMismatchDeleteAll => {
                "integrity-checksum-mismatch-delete-all"
            }
        }
    }
}
impl ::std::fmt::Display for ManualJobName {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for ManualJobName {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "person-cleanup" => Ok(ManualJobName::PersonCleanup),
            "tag-cleanup" => Ok(ManualJobName::TagCleanup),
            "user-cleanup" => Ok(ManualJobName::UserCleanup),
            "memory-cleanup" => Ok(ManualJobName::MemoryCleanup),
            "memory-create" => Ok(ManualJobName::MemoryCreate),
            "backup-database" => Ok(ManualJobName::BackupDatabase),
            "integrity-missing-files" => Ok(ManualJobName::IntegrityMissingFiles),
            "integrity-untracked-files" => Ok(ManualJobName::IntegrityUntrackedFiles),
            "integrity-checksum-mismatch" => Ok(ManualJobName::IntegrityChecksumMismatch),
            "integrity-missing-files-refresh" => Ok(ManualJobName::IntegrityMissingFilesRefresh),
            "integrity-untracked-files-refresh" => {
                Ok(ManualJobName::IntegrityUntrackedFilesRefresh)
            }
            "integrity-checksum-mismatch-refresh" => {
                Ok(ManualJobName::IntegrityChecksumMismatchRefresh)
            }
            "integrity-missing-files-delete-all" => {
                Ok(ManualJobName::IntegrityMissingFilesDeleteAll)
            }
            "integrity-untracked-files-delete-all" => {
                Ok(ManualJobName::IntegrityUntrackedFilesDeleteAll)
            }
            "integrity-checksum-mismatch-delete-all" => {
                Ok(ManualJobName::IntegrityChecksumMismatchDeleteAll)
            }
            _ => Err(crate::enums::UnknownVariant::new("ManualJobName", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct MapMarkerResponseDto {
    pub id: ::uuid::Uuid,
    #[serde(serialize_with = "crate::js::number")]
    pub lat: f64,
    #[serde(serialize_with = "crate::js::number")]
    pub lon: f64,
    pub city: Option<String>,
    pub state: Option<String>,
    pub country: Option<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct MapReverseGeocodeResponseDto {
    pub country: Option<String>,
    pub state: Option<String>,
    pub city: Option<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct MemoriesResponse {
    pub enabled: bool,
    pub duration: i64,
    #[serde(rename = "sidebarWeb")]
    pub sidebar_web: bool,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct MemoriesUpdate {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(
        rename = "sidebarWeb",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub sidebar_web: Option<bool>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct MemoryCreateDto {
    #[serde(rename = "assetIds", default, skip_serializing_if = "Option::is_none")]
    pub asset_ids: Option<Vec<::uuid::Uuid>>,
    pub data: MemoryDataDto,
    #[serde(rename = "hideAt", default, skip_serializing_if = "Option::is_none")]
    pub hide_at: Option<crate::js::JsDate>,
    #[serde(rename = "isSaved", default, skip_serializing_if = "Option::is_none")]
    pub is_saved: Option<bool>,
    #[serde(rename = "memoryAt")]
    pub memory_at: crate::js::JsDate,
    #[serde(rename = "seenAt", default, skip_serializing_if = "Option::is_none")]
    pub seen_at: Option<crate::js::JsDate>,
    #[serde(rename = "showAt", default, skip_serializing_if = "Option::is_none")]
    pub show_at: Option<crate::js::JsDate>,
    pub r#type: MemoryType,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct MemoryDataDto {
    pub year: i64,
    #[serde(rename = "personId", default, skip_serializing_if = "Option::is_none")]
    pub person_id: Option<::uuid::Uuid>,
    #[serde(
        rename = "personName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub person_name: Option<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct MemoryResponseDto {
    pub id: ::uuid::Uuid,
    #[serde(rename = "createdAt")]
    pub created_at: crate::js::JsDate,
    #[serde(rename = "updatedAt")]
    pub updated_at: crate::js::JsDate,
    #[serde(rename = "memoryAt")]
    pub memory_at: crate::js::JsDate,
    #[serde(rename = "seenAt", default, skip_serializing_if = "Option::is_none")]
    pub seen_at: Option<crate::js::JsDate>,
    #[serde(rename = "ownerId")]
    pub owner_id: ::uuid::Uuid,
    pub r#type: MemoryType,
    pub data: MemoryDataDto,
    #[serde(rename = "isSaved")]
    pub is_saved: bool,
    pub assets: Vec<AssetResponseDto>,
    #[serde(rename = "deletedAt", default, skip_serializing_if = "Option::is_none")]
    pub deleted_at: Option<crate::js::JsDate>,
    #[serde(rename = "hideAt", default, skip_serializing_if = "Option::is_none")]
    pub hide_at: Option<crate::js::JsDate>,
    #[serde(rename = "showAt", default, skip_serializing_if = "Option::is_none")]
    pub show_at: Option<crate::js::JsDate>,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum MemorySearchOrder {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
    #[serde(rename = "random")]
    Random,
}
impl MemorySearchOrder {
    pub const ALL: &'static [MemorySearchOrder] = &[
        MemorySearchOrder::Asc,
        MemorySearchOrder::Desc,
        MemorySearchOrder::Random,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            MemorySearchOrder::Asc => "asc",
            MemorySearchOrder::Desc => "desc",
            MemorySearchOrder::Random => "random",
        }
    }
}
impl ::std::fmt::Display for MemorySearchOrder {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for MemorySearchOrder {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "asc" => Ok(MemorySearchOrder::Asc),
            "desc" => Ok(MemorySearchOrder::Desc),
            "random" => Ok(MemorySearchOrder::Random),
            _ => Err(crate::enums::UnknownVariant::new(
                "MemorySearchOrder",
                value,
            )),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct MemoryStatisticsResponseDto {
    pub total: i64,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum MemoryType {
    #[serde(rename = "on_this_day")]
    OnThisDay,
    #[serde(rename = "birthday")]
    Birthday,
}
impl MemoryType {
    pub const ALL: &'static [MemoryType] = &[MemoryType::OnThisDay, MemoryType::Birthday];
    pub const fn as_str(self) -> &'static str {
        match self {
            MemoryType::OnThisDay => "on_this_day",
            MemoryType::Birthday => "birthday",
        }
    }
}
impl ::std::fmt::Display for MemoryType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for MemoryType {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "on_this_day" => Ok(MemoryType::OnThisDay),
            "birthday" => Ok(MemoryType::Birthday),
            _ => Err(crate::enums::UnknownVariant::new("MemoryType", value)),
        }
    }
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum MemoryTypeV1 {
    #[serde(rename = "on_this_day")]
    OnThisDay,
}
impl MemoryTypeV1 {
    pub const ALL: &'static [MemoryTypeV1] = &[MemoryTypeV1::OnThisDay];
    pub const fn as_str(self) -> &'static str {
        match self {
            MemoryTypeV1::OnThisDay => "on_this_day",
        }
    }
}
impl ::std::fmt::Display for MemoryTypeV1 {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for MemoryTypeV1 {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "on_this_day" => Ok(MemoryTypeV1::OnThisDay),
            _ => Err(crate::enums::UnknownVariant::new("MemoryTypeV1", value)),
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct MemoryUpdateDto {
    #[serde(rename = "isSaved", default, skip_serializing_if = "Option::is_none")]
    pub is_saved: Option<bool>,
    #[serde(rename = "memoryAt", default, skip_serializing_if = "Option::is_none")]
    pub memory_at: Option<crate::js::JsDate>,
    #[serde(rename = "seenAt", default, skip_serializing_if = "Option::is_none")]
    pub seen_at: Option<crate::js::JsDate>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct MergePersonDto {
    pub ids: Vec<::uuid::Uuid>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct MetadataSearchDto {
    #[serde(rename = "albumIds", default, skip_serializing_if = "Option::is_none")]
    pub album_ids: Option<Vec<::uuid::Uuid>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checksum: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub city: Option<Option<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub country: Option<Option<String>>,
    #[serde(
        rename = "createdAfter",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub created_after: Option<crate::js::JsDate>,
    #[serde(
        rename = "createdBefore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub created_before: Option<crate::js::JsDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(
        rename = "encodedVideoPath",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub encoded_video_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<SearchFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<::uuid::Uuid>,
    #[serde(rename = "isEncoded", default, skip_serializing_if = "Option::is_none")]
    pub is_encoded: Option<bool>,
    #[serde(
        rename = "isFavorite",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_favorite: Option<bool>,
    #[serde(rename = "isMotion", default, skip_serializing_if = "Option::is_none")]
    pub is_motion: Option<bool>,
    #[serde(
        rename = "isNotInAlbum",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_not_in_album: Option<bool>,
    #[serde(rename = "isOffline", default, skip_serializing_if = "Option::is_none")]
    pub is_offline: Option<bool>,
    #[serde(
        rename = "lensModel",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub lens_model: Option<Option<String>>,
    #[serde(
        rename = "libraryId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub library_id: Option<Option<::uuid::Uuid>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub make: Option<Option<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub model: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ocr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<AssetOrder>,
    #[serde(rename = "orderBy", default, skip_serializing_if = "Option::is_none")]
    pub order_by: Option<SearchOrder>,
    #[serde(
        rename = "originalFileName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub original_file_name: Option<String>,
    #[serde(
        rename = "originalPath",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub original_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(rename = "personIds", default, skip_serializing_if = "Option::is_none")]
    pub person_ids: Option<Vec<::uuid::Uuid>>,
    #[serde(
        rename = "previewPath",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub preview_path: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub rating: Option<Option<i64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub state: Option<Option<String>>,
    #[serde(
        rename = "tagIds",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub tag_ids: Option<Option<Vec<::uuid::Uuid>>>,
    #[serde(
        rename = "takenAfter",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub taken_after: Option<crate::js::JsDate>,
    #[serde(
        rename = "takenBefore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub taken_before: Option<crate::js::JsDate>,
    #[serde(
        rename = "thumbnailPath",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub thumbnail_path: Option<String>,
    #[serde(
        rename = "trashedAfter",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub trashed_after: Option<crate::js::JsDate>,
    #[serde(
        rename = "trashedBefore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub trashed_before: Option<crate::js::JsDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<AssetTypeEnum>,
    #[serde(
        rename = "updatedAfter",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub updated_after: Option<crate::js::JsDate>,
    #[serde(
        rename = "updatedBefore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub updated_before: Option<crate::js::JsDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visibility: Option<AssetVisibility>,
    #[serde(
        rename = "withDeleted",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub with_deleted: Option<bool>,
    #[serde(rename = "withExif", default, skip_serializing_if = "Option::is_none")]
    pub with_exif: Option<bool>,
    #[serde(
        rename = "withPeople",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub with_people: Option<bool>,
    #[serde(
        rename = "withStacked",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub with_stacked: Option<bool>,
}
impl MetadataSearchDto {
    pub const DEPRECATED_FIELDS: &'static [&'static str] = &[
        "albumIds",
        "checksum",
        "city",
        "country",
        "createdAfter",
        "createdBefore",
        "description",
        "encodedVideoPath",
        "id",
        "isEncoded",
        "isFavorite",
        "isMotion",
        "isNotInAlbum",
        "isOffline",
        "lensModel",
        "libraryId",
        "make",
        "model",
        "ocr",
        "order",
        "originalFileName",
        "originalPath",
        "page",
        "personIds",
        "previewPath",
        "rating",
        "state",
        "tagIds",
        "takenAfter",
        "takenBefore",
        "thumbnailPath",
        "trashedAfter",
        "trashedBefore",
        "type",
        "updatedAfter",
        "updatedBefore",
        "visibility",
        "withDeleted",
    ];
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum MirrorAxis {
    #[serde(rename = "horizontal")]
    Horizontal,
    #[serde(rename = "vertical")]
    Vertical,
}
impl MirrorAxis {
    pub const ALL: &'static [MirrorAxis] = &[MirrorAxis::Horizontal, MirrorAxis::Vertical];
    pub const fn as_str(self) -> &'static str {
        match self {
            MirrorAxis::Horizontal => "horizontal",
            MirrorAxis::Vertical => "vertical",
        }
    }
}
impl ::std::fmt::Display for MirrorAxis {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for MirrorAxis {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "horizontal" => Ok(MirrorAxis::Horizontal),
            "vertical" => Ok(MirrorAxis::Vertical),
            _ => Err(crate::enums::UnknownVariant::new("MirrorAxis", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct MirrorParameters {
    pub axis: MirrorAxis,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct NotificationCreateDto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<::indexmap::IndexMap<String, ::serde_json::Value>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub description: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<NotificationLevel>,
    #[serde(
        rename = "readAt",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub read_at: Option<Option<crate::js::JsDate>>,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<NotificationType>,
    #[serde(rename = "userId")]
    pub user_id: ::uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct NotificationDeleteAllDto {
    pub ids: Vec<::uuid::Uuid>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct NotificationDto {
    pub id: ::uuid::Uuid,
    #[serde(rename = "createdAt")]
    pub created_at: crate::js::JsDate,
    pub level: NotificationLevel,
    pub r#type: NotificationType,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<::indexmap::IndexMap<String, ::serde_json::Value>>,
    #[serde(rename = "readAt", default, skip_serializing_if = "Option::is_none")]
    pub read_at: Option<crate::js::JsDate>,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum NotificationLevel {
    #[serde(rename = "success")]
    Success,
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "warning")]
    Warning,
    #[serde(rename = "info")]
    Info,
}
impl NotificationLevel {
    pub const ALL: &'static [NotificationLevel] = &[
        NotificationLevel::Success,
        NotificationLevel::Error,
        NotificationLevel::Warning,
        NotificationLevel::Info,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            NotificationLevel::Success => "success",
            NotificationLevel::Error => "error",
            NotificationLevel::Warning => "warning",
            NotificationLevel::Info => "info",
        }
    }
}
impl ::std::fmt::Display for NotificationLevel {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for NotificationLevel {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "success" => Ok(NotificationLevel::Success),
            "error" => Ok(NotificationLevel::Error),
            "warning" => Ok(NotificationLevel::Warning),
            "info" => Ok(NotificationLevel::Info),
            _ => Err(crate::enums::UnknownVariant::new(
                "NotificationLevel",
                value,
            )),
        }
    }
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum NotificationType {
    #[serde(rename = "JobFailed")]
    JobFailed,
    #[serde(rename = "BackupFailed")]
    BackupFailed,
    #[serde(rename = "SystemMessage")]
    SystemMessage,
    #[serde(rename = "AlbumInvite")]
    AlbumInvite,
    #[serde(rename = "AlbumUpdate")]
    AlbumUpdate,
    #[serde(rename = "ClusterGroupRequest")]
    ClusterGroupRequest,
    #[serde(rename = "Custom")]
    Custom,
}
impl NotificationType {
    pub const ALL: &'static [NotificationType] = &[
        NotificationType::JobFailed,
        NotificationType::BackupFailed,
        NotificationType::SystemMessage,
        NotificationType::AlbumInvite,
        NotificationType::AlbumUpdate,
        NotificationType::ClusterGroupRequest,
        NotificationType::Custom,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            NotificationType::JobFailed => "JobFailed",
            NotificationType::BackupFailed => "BackupFailed",
            NotificationType::SystemMessage => "SystemMessage",
            NotificationType::AlbumInvite => "AlbumInvite",
            NotificationType::AlbumUpdate => "AlbumUpdate",
            NotificationType::ClusterGroupRequest => "ClusterGroupRequest",
            NotificationType::Custom => "Custom",
        }
    }
}
impl ::std::fmt::Display for NotificationType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for NotificationType {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "JobFailed" => Ok(NotificationType::JobFailed),
            "BackupFailed" => Ok(NotificationType::BackupFailed),
            "SystemMessage" => Ok(NotificationType::SystemMessage),
            "AlbumInvite" => Ok(NotificationType::AlbumInvite),
            "AlbumUpdate" => Ok(NotificationType::AlbumUpdate),
            "ClusterGroupRequest" => Ok(NotificationType::ClusterGroupRequest),
            "Custom" => Ok(NotificationType::Custom),
            _ => Err(crate::enums::UnknownVariant::new("NotificationType", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct NotificationUpdateAllDto {
    pub ids: Vec<::uuid::Uuid>,
    #[serde(
        rename = "readAt",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub read_at: Option<Option<crate::js::JsDate>>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct NotificationUpdateDto {
    #[serde(
        rename = "readAt",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub read_at: Option<Option<crate::js::JsDate>>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct NumberFilter {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::js::number"
    )]
    pub eq: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::js::number"
    )]
    pub gt: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::js::number"
    )]
    pub gte: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::js::number"
    )]
    pub r#in: Option<Vec<f64>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::js::number"
    )]
    pub lt: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::js::number"
    )]
    pub lte: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::js::number"
    )]
    pub ne: Option<f64>,
    #[serde(
        rename = "notIn",
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::js::number"
    )]
    pub not_in: Option<Vec<f64>>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct NumberFilterNullable {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option",
        serialize_with = "crate::js::number"
    )]
    pub eq: Option<Option<f64>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::js::number"
    )]
    pub gt: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::js::number"
    )]
    pub gte: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::js::number"
    )]
    pub r#in: Option<Vec<f64>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::js::number"
    )]
    pub lt: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::js::number"
    )]
    pub lte: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option",
        serialize_with = "crate::js::number"
    )]
    pub ne: Option<Option<f64>>,
    #[serde(
        rename = "notIn",
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::js::number"
    )]
    pub not_in: Option<Vec<f64>>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct OAuthAuthorizeResponseDto {
    pub url: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct OAuthBackchannelLogoutDto {
    pub logout_token: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct OAuthCallbackDto {
    #[serde(
        rename = "codeVerifier",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub code_verifier: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    pub url: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct OAuthConfigDto {
    #[serde(
        rename = "codeChallenge",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub code_challenge: Option<String>,
    #[serde(rename = "redirectUri")]
    pub redirect_uri: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum OAuthTokenEndpointAuthMethod {
    #[serde(rename = "client_secret_post")]
    ClientSecretPost,
    #[serde(rename = "client_secret_basic")]
    ClientSecretBasic,
}
impl OAuthTokenEndpointAuthMethod {
    pub const ALL: &'static [OAuthTokenEndpointAuthMethod] = &[
        OAuthTokenEndpointAuthMethod::ClientSecretPost,
        OAuthTokenEndpointAuthMethod::ClientSecretBasic,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            OAuthTokenEndpointAuthMethod::ClientSecretPost => "client_secret_post",
            OAuthTokenEndpointAuthMethod::ClientSecretBasic => "client_secret_basic",
        }
    }
}
impl ::std::fmt::Display for OAuthTokenEndpointAuthMethod {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for OAuthTokenEndpointAuthMethod {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "client_secret_post" => Ok(OAuthTokenEndpointAuthMethod::ClientSecretPost),
            "client_secret_basic" => Ok(OAuthTokenEndpointAuthMethod::ClientSecretBasic),
            _ => Err(crate::enums::UnknownVariant::new(
                "OAuthTokenEndpointAuthMethod",
                value,
            )),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct OnboardingDto {
    #[serde(rename = "isOnboarded")]
    pub is_onboarded: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct OnboardingResponseDto {
    #[serde(rename = "isOnboarded")]
    pub is_onboarded: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PartnerCreateDto {
    #[serde(rename = "sharedWithId")]
    pub shared_with_id: ::uuid::Uuid,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum PartnerDirection {
    #[serde(rename = "shared-by")]
    SharedBy,
    #[serde(rename = "shared-with")]
    SharedWith,
}
impl PartnerDirection {
    pub const ALL: &'static [PartnerDirection] =
        &[PartnerDirection::SharedBy, PartnerDirection::SharedWith];
    pub const fn as_str(self) -> &'static str {
        match self {
            PartnerDirection::SharedBy => "shared-by",
            PartnerDirection::SharedWith => "shared-with",
        }
    }
}
impl ::std::fmt::Display for PartnerDirection {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for PartnerDirection {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "shared-by" => Ok(PartnerDirection::SharedBy),
            "shared-with" => Ok(PartnerDirection::SharedWith),
            _ => Err(crate::enums::UnknownVariant::new("PartnerDirection", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PartnerResponseDto {
    pub id: ::uuid::Uuid,
    pub email: String,
    pub name: Option<String>,
    #[serde(rename = "profileImagePath")]
    pub profile_image_path: Option<String>,
    #[serde(rename = "avatarColor")]
    pub avatar_color: UserAvatarColor,
    #[serde(rename = "profileChangedAt")]
    pub profile_changed_at: crate::js::RawOrJsDate,
    #[serde(
        rename = "inTimeline",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub in_timeline: Option<bool>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PartnerUpdateDto {
    #[serde(rename = "inTimeline")]
    pub in_timeline: bool,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PasskeyAuthenticationFinishDtoResponseResponse {
    #[serde(
        rename = "userHandle",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_handle: Option<String>,
    #[serde(flatten)]
    pub additional_properties: ::indexmap::IndexMap<String, ::serde_json::Value>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PasskeyAuthenticationFinishDtoResponse {
    pub id: String,
    pub response: PasskeyAuthenticationFinishDtoResponseResponse,
    #[serde(flatten)]
    pub additional_properties: ::indexmap::IndexMap<String, ::serde_json::Value>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PasskeyAuthenticationFinishDto {
    pub response: PasskeyAuthenticationFinishDtoResponse,
}
pub type PasskeyAuthenticationOptionsDto = ::indexmap::IndexMap<String, ::serde_json::Value>;
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PasskeyRegistrationFinishDto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub response: ::serde_json::Value,
}
pub type PasskeyRegistrationOptionsDto = ::indexmap::IndexMap<String, ::serde_json::Value>;
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PasskeyResponseDto {
    pub id: ::uuid::Uuid,
    pub name: Option<String>,
    #[serde(rename = "createdAt")]
    pub created_at: crate::js::JsDate,
    #[serde(rename = "updatedAt")]
    pub updated_at: crate::js::JsDate,
    #[serde(rename = "usedAt")]
    pub used_at: Option<crate::js::JsDate>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PasskeyUpdateDto {
    pub name: Option<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PeopleDeleteDto {
    pub ids: Vec<::uuid::Uuid>,
    #[serde(rename = "userId", default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PeopleResponse {
    pub enabled: bool,
    #[serde(rename = "sidebarWeb")]
    pub sidebar_web: bool,
    #[serde(
        rename = "minimumFaces",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub minimum_faces: Option<i64>,
    #[serde(rename = "updateStrategy")]
    pub update_strategy: PersonUpdateStrategy,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PeopleResponseDto {
    pub people: Vec<PersonResponseDto>,
    #[serde(
        rename = "hasNextPage",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub has_next_page: Option<bool>,
    pub total: i64,
    pub hidden: i64,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PeopleUpdate {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(
        rename = "minimumFaces",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub minimum_faces: Option<i64>,
    #[serde(
        rename = "sidebarWeb",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub sidebar_web: Option<bool>,
    #[serde(
        rename = "updateStrategy",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub update_strategy: Option<PersonUpdateStrategy>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PeopleUpdateDto {
    pub people: Vec<PeopleUpdateItem>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PeopleUpdateItem {
    #[serde(
        rename = "birthDate",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub birth_date: Option<Option<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub color: Option<Option<String>>,
    #[serde(
        rename = "featureFaceAssetId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub feature_face_asset_id: Option<::uuid::Uuid>,
    pub id: ::uuid::Uuid,
    #[serde(
        rename = "isFavorite",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_favorite: Option<bool>,
    #[serde(rename = "isHidden", default, skip_serializing_if = "Option::is_none")]
    pub is_hidden: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub name: Option<Option<String>>,
    #[serde(rename = "userId", default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<::uuid::Uuid>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PeopleUserResponseDto {
    #[serde(rename = "avatarColor")]
    pub avatar_color: UserAvatarColor,
    pub email: String,
    pub id: ::uuid::Uuid,
    pub name: Option<String>,
    #[serde(rename = "profileChangedAt")]
    pub profile_changed_at: crate::js::JsDate,
    #[serde(rename = "profileImagePath")]
    pub profile_image_path: Option<String>,
    pub role: PersonUserRole,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PeopleUsersUpsertDto {
    #[serde(rename = "personIds", default, skip_serializing_if = "Option::is_none")]
    pub person_ids: Option<Vec<::uuid::Uuid>>,
    pub role: PersonUserRole,
    #[serde(rename = "sharedWithIds")]
    pub shared_with_ids: Vec<::uuid::Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<PeopleUsersUpsertType>,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum PeopleUsersUpsertType {
    #[serde(rename = "everyone")]
    Everyone,
}
impl PeopleUsersUpsertType {
    pub const ALL: &'static [PeopleUsersUpsertType] = &[PeopleUsersUpsertType::Everyone];
    pub const fn as_str(self) -> &'static str {
        match self {
            PeopleUsersUpsertType::Everyone => "everyone",
        }
    }
}
impl ::std::fmt::Display for PeopleUsersUpsertType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for PeopleUsersUpsertType {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "everyone" => Ok(PeopleUsersUpsertType::Everyone),
            _ => Err(crate::enums::UnknownVariant::new(
                "PeopleUsersUpsertType",
                value,
            )),
        }
    }
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum Permission {
    #[serde(rename = "all")]
    All,
    #[serde(rename = "activity.create")]
    ActivityCreate,
    #[serde(rename = "activity.read")]
    ActivityRead,
    #[serde(rename = "activity.update")]
    ActivityUpdate,
    #[serde(rename = "activity.delete")]
    ActivityDelete,
    #[serde(rename = "activity.statistics")]
    ActivityStatistics,
    #[serde(rename = "apiKey.create")]
    ApiKeyCreate,
    #[serde(rename = "apiKey.read")]
    ApiKeyRead,
    #[serde(rename = "apiKey.update")]
    ApiKeyUpdate,
    #[serde(rename = "apiKey.delete")]
    ApiKeyDelete,
    #[serde(rename = "apiKey.rotate")]
    ApiKeyRotate,
    #[serde(rename = "asset.read")]
    AssetRead,
    #[serde(rename = "asset.update")]
    AssetUpdate,
    #[serde(rename = "asset.delete")]
    AssetDelete,
    #[serde(rename = "asset.statistics")]
    AssetStatistics,
    #[serde(rename = "asset.share")]
    AssetShare,
    #[serde(rename = "asset.view")]
    AssetView,
    #[serde(rename = "asset.download")]
    AssetDownload,
    #[serde(rename = "asset.upload")]
    AssetUpload,
    #[serde(rename = "asset.copy")]
    AssetCopy,
    #[serde(rename = "asset.derive")]
    AssetDerive,
    #[serde(rename = "assetFile.read")]
    AssetFileRead,
    #[serde(rename = "assetFile.delete")]
    AssetFileDelete,
    #[serde(rename = "assetFile.download")]
    AssetFileDownload,
    #[serde(rename = "asset.edit.get")]
    AssetEditGet,
    #[serde(rename = "asset.edit.create")]
    AssetEditCreate,
    #[serde(rename = "asset.edit.delete")]
    AssetEditDelete,
    #[serde(rename = "album.create")]
    AlbumCreate,
    #[serde(rename = "album.read")]
    AlbumRead,
    #[serde(rename = "album.update")]
    AlbumUpdate,
    #[serde(rename = "album.delete")]
    AlbumDelete,
    #[serde(rename = "album.statistics")]
    AlbumStatistics,
    #[serde(rename = "album.share")]
    AlbumShare,
    #[serde(rename = "album.download")]
    AlbumDownload,
    #[serde(rename = "albumAsset.create")]
    AlbumAssetCreate,
    #[serde(rename = "albumAsset.delete")]
    AlbumAssetDelete,
    #[serde(rename = "albumUser.create")]
    AlbumUserCreate,
    #[serde(rename = "albumUser.update")]
    AlbumUserUpdate,
    #[serde(rename = "albumUser.delete")]
    AlbumUserDelete,
    #[serde(rename = "auth.changePassword")]
    AuthChangePassword,
    #[serde(rename = "authDevice.delete")]
    AuthDeviceDelete,
    #[serde(rename = "archive.read")]
    ArchiveRead,
    #[serde(rename = "backup.list")]
    BackupList,
    #[serde(rename = "backup.download")]
    BackupDownload,
    #[serde(rename = "backup.upload")]
    BackupUpload,
    #[serde(rename = "backup.delete")]
    BackupDelete,
    #[serde(rename = "clusterGroup.read")]
    ClusterGroupRead,
    #[serde(rename = "clusterGroup.leave")]
    ClusterGroupLeave,
    #[serde(rename = "clusterGroup.admin")]
    ClusterGroupAdmin,
    #[serde(rename = "clusterGroupRequest.create")]
    ClusterGroupRequestCreate,
    #[serde(rename = "clusterGroupRequest.read")]
    ClusterGroupRequestRead,
    #[serde(rename = "clusterGroupRequest.delete")]
    ClusterGroupRequestDelete,
    #[serde(rename = "adminConfig.read")]
    AdminConfigRead,
    #[serde(rename = "adminConfig.update")]
    AdminConfigUpdate,
    #[serde(rename = "userConfig.read")]
    UserConfigRead,
    #[serde(rename = "duplicate.read")]
    DuplicateRead,
    #[serde(rename = "duplicate.delete")]
    DuplicateDelete,
    #[serde(rename = "face.create")]
    FaceCreate,
    #[serde(rename = "face.read")]
    FaceRead,
    #[serde(rename = "face.update")]
    FaceUpdate,
    #[serde(rename = "face.delete")]
    FaceDelete,
    #[serde(rename = "folder.read")]
    FolderRead,
    #[serde(rename = "job.create")]
    JobCreate,
    #[serde(rename = "job.read")]
    JobRead,
    #[serde(rename = "library.create")]
    LibraryCreate,
    #[serde(rename = "library.read")]
    LibraryRead,
    #[serde(rename = "library.update")]
    LibraryUpdate,
    #[serde(rename = "library.delete")]
    LibraryDelete,
    #[serde(rename = "library.statistics")]
    LibraryStatistics,
    #[serde(rename = "timeline.read")]
    TimelineRead,
    #[serde(rename = "timeline.download")]
    TimelineDownload,
    #[serde(rename = "maintenance")]
    Maintenance,
    #[serde(rename = "map.read")]
    MapRead,
    #[serde(rename = "map.search")]
    MapSearch,
    #[serde(rename = "memory.create")]
    MemoryCreate,
    #[serde(rename = "memory.read")]
    MemoryRead,
    #[serde(rename = "memory.update")]
    MemoryUpdate,
    #[serde(rename = "memory.delete")]
    MemoryDelete,
    #[serde(rename = "memory.statistics")]
    MemoryStatistics,
    #[serde(rename = "memoryAsset.create")]
    MemoryAssetCreate,
    #[serde(rename = "memoryAsset.delete")]
    MemoryAssetDelete,
    #[serde(rename = "notification.create")]
    NotificationCreate,
    #[serde(rename = "notification.read")]
    NotificationRead,
    #[serde(rename = "notification.update")]
    NotificationUpdate,
    #[serde(rename = "notification.delete")]
    NotificationDelete,
    #[serde(rename = "partner.create")]
    PartnerCreate,
    #[serde(rename = "partner.read")]
    PartnerRead,
    #[serde(rename = "partner.update")]
    PartnerUpdate,
    #[serde(rename = "partner.delete")]
    PartnerDelete,
    #[serde(rename = "passkey.read")]
    PasskeyRead,
    #[serde(rename = "passkey.update")]
    PasskeyUpdate,
    #[serde(rename = "passkey.delete")]
    PasskeyDelete,
    #[serde(rename = "person.create")]
    PersonCreate,
    #[serde(rename = "person.read")]
    PersonRead,
    #[serde(rename = "person.update")]
    PersonUpdate,
    #[serde(rename = "person.delete")]
    PersonDelete,
    #[serde(rename = "person.statistics")]
    PersonStatistics,
    #[serde(rename = "person.merge")]
    PersonMerge,
    #[serde(rename = "person.reassign")]
    PersonReassign,
    #[serde(rename = "pinCode.create")]
    PinCodeCreate,
    #[serde(rename = "pinCode.update")]
    PinCodeUpdate,
    #[serde(rename = "pinCode.delete")]
    PinCodeDelete,
    #[serde(rename = "plugin.create")]
    PluginCreate,
    #[serde(rename = "plugin.read")]
    PluginRead,
    #[serde(rename = "plugin.update")]
    PluginUpdate,
    #[serde(rename = "plugin.delete")]
    PluginDelete,
    #[serde(rename = "server.about")]
    ServerAbout,
    #[serde(rename = "server.apkLinks")]
    ServerApkLinks,
    #[serde(rename = "server.storage")]
    ServerStorage,
    #[serde(rename = "server.statistics")]
    ServerStatistics,
    #[serde(rename = "server.versionCheck")]
    ServerVersionCheck,
    #[serde(rename = "serverLicense.read")]
    ServerLicenseRead,
    #[serde(rename = "serverLicense.update")]
    ServerLicenseUpdate,
    #[serde(rename = "serverLicense.delete")]
    ServerLicenseDelete,
    #[serde(rename = "session.create")]
    SessionCreate,
    #[serde(rename = "session.read")]
    SessionRead,
    #[serde(rename = "session.update")]
    SessionUpdate,
    #[serde(rename = "session.delete")]
    SessionDelete,
    #[serde(rename = "session.lock")]
    SessionLock,
    #[serde(rename = "sharedLink.create")]
    SharedLinkCreate,
    #[serde(rename = "sharedLink.read")]
    SharedLinkRead,
    #[serde(rename = "sharedLink.update")]
    SharedLinkUpdate,
    #[serde(rename = "sharedLink.delete")]
    SharedLinkDelete,
    #[serde(rename = "stack.create")]
    StackCreate,
    #[serde(rename = "stack.read")]
    StackRead,
    #[serde(rename = "stack.update")]
    StackUpdate,
    #[serde(rename = "stack.delete")]
    StackDelete,
    #[serde(rename = "sync.stream")]
    SyncStream,
    #[serde(rename = "syncCheckpoint.read")]
    SyncCheckpointRead,
    #[serde(rename = "syncCheckpoint.update")]
    SyncCheckpointUpdate,
    #[serde(rename = "syncCheckpoint.delete")]
    SyncCheckpointDelete,
    #[serde(rename = "systemConfig.read")]
    SystemConfigRead,
    #[serde(rename = "systemConfig.update")]
    SystemConfigUpdate,
    #[serde(rename = "systemMetadata.read")]
    SystemMetadataRead,
    #[serde(rename = "systemMetadata.update")]
    SystemMetadataUpdate,
    #[serde(rename = "tag.create")]
    TagCreate,
    #[serde(rename = "tag.read")]
    TagRead,
    #[serde(rename = "tag.update")]
    TagUpdate,
    #[serde(rename = "tag.delete")]
    TagDelete,
    #[serde(rename = "tag.asset")]
    TagAsset,
    #[serde(rename = "user.read")]
    UserRead,
    #[serde(rename = "user.update")]
    UserUpdate,
    #[serde(rename = "userLicense.create")]
    UserLicenseCreate,
    #[serde(rename = "userLicense.read")]
    UserLicenseRead,
    #[serde(rename = "userLicense.update")]
    UserLicenseUpdate,
    #[serde(rename = "userLicense.delete")]
    UserLicenseDelete,
    #[serde(rename = "userOnboarding.read")]
    UserOnboardingRead,
    #[serde(rename = "userOnboarding.update")]
    UserOnboardingUpdate,
    #[serde(rename = "userOnboarding.delete")]
    UserOnboardingDelete,
    #[serde(rename = "userPreference.read")]
    UserPreferenceRead,
    #[serde(rename = "userPreference.update")]
    UserPreferenceUpdate,
    #[serde(rename = "userProfileImage.create")]
    UserProfileImageCreate,
    #[serde(rename = "userProfileImage.read")]
    UserProfileImageRead,
    #[serde(rename = "userProfileImage.update")]
    UserProfileImageUpdate,
    #[serde(rename = "userProfileImage.delete")]
    UserProfileImageDelete,
    #[serde(rename = "queue.read")]
    QueueRead,
    #[serde(rename = "queue.update")]
    QueueUpdate,
    #[serde(rename = "queueJob.create")]
    QueueJobCreate,
    #[serde(rename = "queueJob.read")]
    QueueJobRead,
    #[serde(rename = "queueJob.update")]
    QueueJobUpdate,
    #[serde(rename = "queueJob.delete")]
    QueueJobDelete,
    #[serde(rename = "workflow.create")]
    WorkflowCreate,
    #[serde(rename = "workflow.read")]
    WorkflowRead,
    #[serde(rename = "workflow.update")]
    WorkflowUpdate,
    #[serde(rename = "workflow.delete")]
    WorkflowDelete,
    #[serde(rename = "workflow.logs")]
    WorkflowLogs,
    #[serde(rename = "adminUser.create")]
    AdminUserCreate,
    #[serde(rename = "adminUser.read")]
    AdminUserRead,
    #[serde(rename = "adminUser.update")]
    AdminUserUpdate,
    #[serde(rename = "adminUser.delete")]
    AdminUserDelete,
    #[serde(rename = "adminSession.read")]
    AdminSessionRead,
    #[serde(rename = "adminAuth.unlinkAll")]
    AdminAuthUnlinkAll,
}
impl Permission {
    pub const ALL: &'static [Permission] = &[
        Permission::All,
        Permission::ActivityCreate,
        Permission::ActivityRead,
        Permission::ActivityUpdate,
        Permission::ActivityDelete,
        Permission::ActivityStatistics,
        Permission::ApiKeyCreate,
        Permission::ApiKeyRead,
        Permission::ApiKeyUpdate,
        Permission::ApiKeyDelete,
        Permission::ApiKeyRotate,
        Permission::AssetRead,
        Permission::AssetUpdate,
        Permission::AssetDelete,
        Permission::AssetStatistics,
        Permission::AssetShare,
        Permission::AssetView,
        Permission::AssetDownload,
        Permission::AssetUpload,
        Permission::AssetCopy,
        Permission::AssetDerive,
        Permission::AssetFileRead,
        Permission::AssetFileDelete,
        Permission::AssetFileDownload,
        Permission::AssetEditGet,
        Permission::AssetEditCreate,
        Permission::AssetEditDelete,
        Permission::AlbumCreate,
        Permission::AlbumRead,
        Permission::AlbumUpdate,
        Permission::AlbumDelete,
        Permission::AlbumStatistics,
        Permission::AlbumShare,
        Permission::AlbumDownload,
        Permission::AlbumAssetCreate,
        Permission::AlbumAssetDelete,
        Permission::AlbumUserCreate,
        Permission::AlbumUserUpdate,
        Permission::AlbumUserDelete,
        Permission::AuthChangePassword,
        Permission::AuthDeviceDelete,
        Permission::ArchiveRead,
        Permission::BackupList,
        Permission::BackupDownload,
        Permission::BackupUpload,
        Permission::BackupDelete,
        Permission::ClusterGroupRead,
        Permission::ClusterGroupLeave,
        Permission::ClusterGroupAdmin,
        Permission::ClusterGroupRequestCreate,
        Permission::ClusterGroupRequestRead,
        Permission::ClusterGroupRequestDelete,
        Permission::AdminConfigRead,
        Permission::AdminConfigUpdate,
        Permission::UserConfigRead,
        Permission::DuplicateRead,
        Permission::DuplicateDelete,
        Permission::FaceCreate,
        Permission::FaceRead,
        Permission::FaceUpdate,
        Permission::FaceDelete,
        Permission::FolderRead,
        Permission::JobCreate,
        Permission::JobRead,
        Permission::LibraryCreate,
        Permission::LibraryRead,
        Permission::LibraryUpdate,
        Permission::LibraryDelete,
        Permission::LibraryStatistics,
        Permission::TimelineRead,
        Permission::TimelineDownload,
        Permission::Maintenance,
        Permission::MapRead,
        Permission::MapSearch,
        Permission::MemoryCreate,
        Permission::MemoryRead,
        Permission::MemoryUpdate,
        Permission::MemoryDelete,
        Permission::MemoryStatistics,
        Permission::MemoryAssetCreate,
        Permission::MemoryAssetDelete,
        Permission::NotificationCreate,
        Permission::NotificationRead,
        Permission::NotificationUpdate,
        Permission::NotificationDelete,
        Permission::PartnerCreate,
        Permission::PartnerRead,
        Permission::PartnerUpdate,
        Permission::PartnerDelete,
        Permission::PasskeyRead,
        Permission::PasskeyUpdate,
        Permission::PasskeyDelete,
        Permission::PersonCreate,
        Permission::PersonRead,
        Permission::PersonUpdate,
        Permission::PersonDelete,
        Permission::PersonStatistics,
        Permission::PersonMerge,
        Permission::PersonReassign,
        Permission::PinCodeCreate,
        Permission::PinCodeUpdate,
        Permission::PinCodeDelete,
        Permission::PluginCreate,
        Permission::PluginRead,
        Permission::PluginUpdate,
        Permission::PluginDelete,
        Permission::ServerAbout,
        Permission::ServerApkLinks,
        Permission::ServerStorage,
        Permission::ServerStatistics,
        Permission::ServerVersionCheck,
        Permission::ServerLicenseRead,
        Permission::ServerLicenseUpdate,
        Permission::ServerLicenseDelete,
        Permission::SessionCreate,
        Permission::SessionRead,
        Permission::SessionUpdate,
        Permission::SessionDelete,
        Permission::SessionLock,
        Permission::SharedLinkCreate,
        Permission::SharedLinkRead,
        Permission::SharedLinkUpdate,
        Permission::SharedLinkDelete,
        Permission::StackCreate,
        Permission::StackRead,
        Permission::StackUpdate,
        Permission::StackDelete,
        Permission::SyncStream,
        Permission::SyncCheckpointRead,
        Permission::SyncCheckpointUpdate,
        Permission::SyncCheckpointDelete,
        Permission::SystemConfigRead,
        Permission::SystemConfigUpdate,
        Permission::SystemMetadataRead,
        Permission::SystemMetadataUpdate,
        Permission::TagCreate,
        Permission::TagRead,
        Permission::TagUpdate,
        Permission::TagDelete,
        Permission::TagAsset,
        Permission::UserRead,
        Permission::UserUpdate,
        Permission::UserLicenseCreate,
        Permission::UserLicenseRead,
        Permission::UserLicenseUpdate,
        Permission::UserLicenseDelete,
        Permission::UserOnboardingRead,
        Permission::UserOnboardingUpdate,
        Permission::UserOnboardingDelete,
        Permission::UserPreferenceRead,
        Permission::UserPreferenceUpdate,
        Permission::UserProfileImageCreate,
        Permission::UserProfileImageRead,
        Permission::UserProfileImageUpdate,
        Permission::UserProfileImageDelete,
        Permission::QueueRead,
        Permission::QueueUpdate,
        Permission::QueueJobCreate,
        Permission::QueueJobRead,
        Permission::QueueJobUpdate,
        Permission::QueueJobDelete,
        Permission::WorkflowCreate,
        Permission::WorkflowRead,
        Permission::WorkflowUpdate,
        Permission::WorkflowDelete,
        Permission::WorkflowLogs,
        Permission::AdminUserCreate,
        Permission::AdminUserRead,
        Permission::AdminUserUpdate,
        Permission::AdminUserDelete,
        Permission::AdminSessionRead,
        Permission::AdminAuthUnlinkAll,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            Permission::All => "all",
            Permission::ActivityCreate => "activity.create",
            Permission::ActivityRead => "activity.read",
            Permission::ActivityUpdate => "activity.update",
            Permission::ActivityDelete => "activity.delete",
            Permission::ActivityStatistics => "activity.statistics",
            Permission::ApiKeyCreate => "apiKey.create",
            Permission::ApiKeyRead => "apiKey.read",
            Permission::ApiKeyUpdate => "apiKey.update",
            Permission::ApiKeyDelete => "apiKey.delete",
            Permission::ApiKeyRotate => "apiKey.rotate",
            Permission::AssetRead => "asset.read",
            Permission::AssetUpdate => "asset.update",
            Permission::AssetDelete => "asset.delete",
            Permission::AssetStatistics => "asset.statistics",
            Permission::AssetShare => "asset.share",
            Permission::AssetView => "asset.view",
            Permission::AssetDownload => "asset.download",
            Permission::AssetUpload => "asset.upload",
            Permission::AssetCopy => "asset.copy",
            Permission::AssetDerive => "asset.derive",
            Permission::AssetFileRead => "assetFile.read",
            Permission::AssetFileDelete => "assetFile.delete",
            Permission::AssetFileDownload => "assetFile.download",
            Permission::AssetEditGet => "asset.edit.get",
            Permission::AssetEditCreate => "asset.edit.create",
            Permission::AssetEditDelete => "asset.edit.delete",
            Permission::AlbumCreate => "album.create",
            Permission::AlbumRead => "album.read",
            Permission::AlbumUpdate => "album.update",
            Permission::AlbumDelete => "album.delete",
            Permission::AlbumStatistics => "album.statistics",
            Permission::AlbumShare => "album.share",
            Permission::AlbumDownload => "album.download",
            Permission::AlbumAssetCreate => "albumAsset.create",
            Permission::AlbumAssetDelete => "albumAsset.delete",
            Permission::AlbumUserCreate => "albumUser.create",
            Permission::AlbumUserUpdate => "albumUser.update",
            Permission::AlbumUserDelete => "albumUser.delete",
            Permission::AuthChangePassword => "auth.changePassword",
            Permission::AuthDeviceDelete => "authDevice.delete",
            Permission::ArchiveRead => "archive.read",
            Permission::BackupList => "backup.list",
            Permission::BackupDownload => "backup.download",
            Permission::BackupUpload => "backup.upload",
            Permission::BackupDelete => "backup.delete",
            Permission::ClusterGroupRead => "clusterGroup.read",
            Permission::ClusterGroupLeave => "clusterGroup.leave",
            Permission::ClusterGroupAdmin => "clusterGroup.admin",
            Permission::ClusterGroupRequestCreate => "clusterGroupRequest.create",
            Permission::ClusterGroupRequestRead => "clusterGroupRequest.read",
            Permission::ClusterGroupRequestDelete => "clusterGroupRequest.delete",
            Permission::AdminConfigRead => "adminConfig.read",
            Permission::AdminConfigUpdate => "adminConfig.update",
            Permission::UserConfigRead => "userConfig.read",
            Permission::DuplicateRead => "duplicate.read",
            Permission::DuplicateDelete => "duplicate.delete",
            Permission::FaceCreate => "face.create",
            Permission::FaceRead => "face.read",
            Permission::FaceUpdate => "face.update",
            Permission::FaceDelete => "face.delete",
            Permission::FolderRead => "folder.read",
            Permission::JobCreate => "job.create",
            Permission::JobRead => "job.read",
            Permission::LibraryCreate => "library.create",
            Permission::LibraryRead => "library.read",
            Permission::LibraryUpdate => "library.update",
            Permission::LibraryDelete => "library.delete",
            Permission::LibraryStatistics => "library.statistics",
            Permission::TimelineRead => "timeline.read",
            Permission::TimelineDownload => "timeline.download",
            Permission::Maintenance => "maintenance",
            Permission::MapRead => "map.read",
            Permission::MapSearch => "map.search",
            Permission::MemoryCreate => "memory.create",
            Permission::MemoryRead => "memory.read",
            Permission::MemoryUpdate => "memory.update",
            Permission::MemoryDelete => "memory.delete",
            Permission::MemoryStatistics => "memory.statistics",
            Permission::MemoryAssetCreate => "memoryAsset.create",
            Permission::MemoryAssetDelete => "memoryAsset.delete",
            Permission::NotificationCreate => "notification.create",
            Permission::NotificationRead => "notification.read",
            Permission::NotificationUpdate => "notification.update",
            Permission::NotificationDelete => "notification.delete",
            Permission::PartnerCreate => "partner.create",
            Permission::PartnerRead => "partner.read",
            Permission::PartnerUpdate => "partner.update",
            Permission::PartnerDelete => "partner.delete",
            Permission::PasskeyRead => "passkey.read",
            Permission::PasskeyUpdate => "passkey.update",
            Permission::PasskeyDelete => "passkey.delete",
            Permission::PersonCreate => "person.create",
            Permission::PersonRead => "person.read",
            Permission::PersonUpdate => "person.update",
            Permission::PersonDelete => "person.delete",
            Permission::PersonStatistics => "person.statistics",
            Permission::PersonMerge => "person.merge",
            Permission::PersonReassign => "person.reassign",
            Permission::PinCodeCreate => "pinCode.create",
            Permission::PinCodeUpdate => "pinCode.update",
            Permission::PinCodeDelete => "pinCode.delete",
            Permission::PluginCreate => "plugin.create",
            Permission::PluginRead => "plugin.read",
            Permission::PluginUpdate => "plugin.update",
            Permission::PluginDelete => "plugin.delete",
            Permission::ServerAbout => "server.about",
            Permission::ServerApkLinks => "server.apkLinks",
            Permission::ServerStorage => "server.storage",
            Permission::ServerStatistics => "server.statistics",
            Permission::ServerVersionCheck => "server.versionCheck",
            Permission::ServerLicenseRead => "serverLicense.read",
            Permission::ServerLicenseUpdate => "serverLicense.update",
            Permission::ServerLicenseDelete => "serverLicense.delete",
            Permission::SessionCreate => "session.create",
            Permission::SessionRead => "session.read",
            Permission::SessionUpdate => "session.update",
            Permission::SessionDelete => "session.delete",
            Permission::SessionLock => "session.lock",
            Permission::SharedLinkCreate => "sharedLink.create",
            Permission::SharedLinkRead => "sharedLink.read",
            Permission::SharedLinkUpdate => "sharedLink.update",
            Permission::SharedLinkDelete => "sharedLink.delete",
            Permission::StackCreate => "stack.create",
            Permission::StackRead => "stack.read",
            Permission::StackUpdate => "stack.update",
            Permission::StackDelete => "stack.delete",
            Permission::SyncStream => "sync.stream",
            Permission::SyncCheckpointRead => "syncCheckpoint.read",
            Permission::SyncCheckpointUpdate => "syncCheckpoint.update",
            Permission::SyncCheckpointDelete => "syncCheckpoint.delete",
            Permission::SystemConfigRead => "systemConfig.read",
            Permission::SystemConfigUpdate => "systemConfig.update",
            Permission::SystemMetadataRead => "systemMetadata.read",
            Permission::SystemMetadataUpdate => "systemMetadata.update",
            Permission::TagCreate => "tag.create",
            Permission::TagRead => "tag.read",
            Permission::TagUpdate => "tag.update",
            Permission::TagDelete => "tag.delete",
            Permission::TagAsset => "tag.asset",
            Permission::UserRead => "user.read",
            Permission::UserUpdate => "user.update",
            Permission::UserLicenseCreate => "userLicense.create",
            Permission::UserLicenseRead => "userLicense.read",
            Permission::UserLicenseUpdate => "userLicense.update",
            Permission::UserLicenseDelete => "userLicense.delete",
            Permission::UserOnboardingRead => "userOnboarding.read",
            Permission::UserOnboardingUpdate => "userOnboarding.update",
            Permission::UserOnboardingDelete => "userOnboarding.delete",
            Permission::UserPreferenceRead => "userPreference.read",
            Permission::UserPreferenceUpdate => "userPreference.update",
            Permission::UserProfileImageCreate => "userProfileImage.create",
            Permission::UserProfileImageRead => "userProfileImage.read",
            Permission::UserProfileImageUpdate => "userProfileImage.update",
            Permission::UserProfileImageDelete => "userProfileImage.delete",
            Permission::QueueRead => "queue.read",
            Permission::QueueUpdate => "queue.update",
            Permission::QueueJobCreate => "queueJob.create",
            Permission::QueueJobRead => "queueJob.read",
            Permission::QueueJobUpdate => "queueJob.update",
            Permission::QueueJobDelete => "queueJob.delete",
            Permission::WorkflowCreate => "workflow.create",
            Permission::WorkflowRead => "workflow.read",
            Permission::WorkflowUpdate => "workflow.update",
            Permission::WorkflowDelete => "workflow.delete",
            Permission::WorkflowLogs => "workflow.logs",
            Permission::AdminUserCreate => "adminUser.create",
            Permission::AdminUserRead => "adminUser.read",
            Permission::AdminUserUpdate => "adminUser.update",
            Permission::AdminUserDelete => "adminUser.delete",
            Permission::AdminSessionRead => "adminSession.read",
            Permission::AdminAuthUnlinkAll => "adminAuth.unlinkAll",
        }
    }
}
impl ::std::fmt::Display for Permission {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for Permission {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "all" => Ok(Permission::All),
            "activity.create" => Ok(Permission::ActivityCreate),
            "activity.read" => Ok(Permission::ActivityRead),
            "activity.update" => Ok(Permission::ActivityUpdate),
            "activity.delete" => Ok(Permission::ActivityDelete),
            "activity.statistics" => Ok(Permission::ActivityStatistics),
            "apiKey.create" => Ok(Permission::ApiKeyCreate),
            "apiKey.read" => Ok(Permission::ApiKeyRead),
            "apiKey.update" => Ok(Permission::ApiKeyUpdate),
            "apiKey.delete" => Ok(Permission::ApiKeyDelete),
            "apiKey.rotate" => Ok(Permission::ApiKeyRotate),
            "asset.read" => Ok(Permission::AssetRead),
            "asset.update" => Ok(Permission::AssetUpdate),
            "asset.delete" => Ok(Permission::AssetDelete),
            "asset.statistics" => Ok(Permission::AssetStatistics),
            "asset.share" => Ok(Permission::AssetShare),
            "asset.view" => Ok(Permission::AssetView),
            "asset.download" => Ok(Permission::AssetDownload),
            "asset.upload" => Ok(Permission::AssetUpload),
            "asset.copy" => Ok(Permission::AssetCopy),
            "asset.derive" => Ok(Permission::AssetDerive),
            "assetFile.read" => Ok(Permission::AssetFileRead),
            "assetFile.delete" => Ok(Permission::AssetFileDelete),
            "assetFile.download" => Ok(Permission::AssetFileDownload),
            "asset.edit.get" => Ok(Permission::AssetEditGet),
            "asset.edit.create" => Ok(Permission::AssetEditCreate),
            "asset.edit.delete" => Ok(Permission::AssetEditDelete),
            "album.create" => Ok(Permission::AlbumCreate),
            "album.read" => Ok(Permission::AlbumRead),
            "album.update" => Ok(Permission::AlbumUpdate),
            "album.delete" => Ok(Permission::AlbumDelete),
            "album.statistics" => Ok(Permission::AlbumStatistics),
            "album.share" => Ok(Permission::AlbumShare),
            "album.download" => Ok(Permission::AlbumDownload),
            "albumAsset.create" => Ok(Permission::AlbumAssetCreate),
            "albumAsset.delete" => Ok(Permission::AlbumAssetDelete),
            "albumUser.create" => Ok(Permission::AlbumUserCreate),
            "albumUser.update" => Ok(Permission::AlbumUserUpdate),
            "albumUser.delete" => Ok(Permission::AlbumUserDelete),
            "auth.changePassword" => Ok(Permission::AuthChangePassword),
            "authDevice.delete" => Ok(Permission::AuthDeviceDelete),
            "archive.read" => Ok(Permission::ArchiveRead),
            "backup.list" => Ok(Permission::BackupList),
            "backup.download" => Ok(Permission::BackupDownload),
            "backup.upload" => Ok(Permission::BackupUpload),
            "backup.delete" => Ok(Permission::BackupDelete),
            "clusterGroup.read" => Ok(Permission::ClusterGroupRead),
            "clusterGroup.leave" => Ok(Permission::ClusterGroupLeave),
            "clusterGroup.admin" => Ok(Permission::ClusterGroupAdmin),
            "clusterGroupRequest.create" => Ok(Permission::ClusterGroupRequestCreate),
            "clusterGroupRequest.read" => Ok(Permission::ClusterGroupRequestRead),
            "clusterGroupRequest.delete" => Ok(Permission::ClusterGroupRequestDelete),
            "adminConfig.read" => Ok(Permission::AdminConfigRead),
            "adminConfig.update" => Ok(Permission::AdminConfigUpdate),
            "userConfig.read" => Ok(Permission::UserConfigRead),
            "duplicate.read" => Ok(Permission::DuplicateRead),
            "duplicate.delete" => Ok(Permission::DuplicateDelete),
            "face.create" => Ok(Permission::FaceCreate),
            "face.read" => Ok(Permission::FaceRead),
            "face.update" => Ok(Permission::FaceUpdate),
            "face.delete" => Ok(Permission::FaceDelete),
            "folder.read" => Ok(Permission::FolderRead),
            "job.create" => Ok(Permission::JobCreate),
            "job.read" => Ok(Permission::JobRead),
            "library.create" => Ok(Permission::LibraryCreate),
            "library.read" => Ok(Permission::LibraryRead),
            "library.update" => Ok(Permission::LibraryUpdate),
            "library.delete" => Ok(Permission::LibraryDelete),
            "library.statistics" => Ok(Permission::LibraryStatistics),
            "timeline.read" => Ok(Permission::TimelineRead),
            "timeline.download" => Ok(Permission::TimelineDownload),
            "maintenance" => Ok(Permission::Maintenance),
            "map.read" => Ok(Permission::MapRead),
            "map.search" => Ok(Permission::MapSearch),
            "memory.create" => Ok(Permission::MemoryCreate),
            "memory.read" => Ok(Permission::MemoryRead),
            "memory.update" => Ok(Permission::MemoryUpdate),
            "memory.delete" => Ok(Permission::MemoryDelete),
            "memory.statistics" => Ok(Permission::MemoryStatistics),
            "memoryAsset.create" => Ok(Permission::MemoryAssetCreate),
            "memoryAsset.delete" => Ok(Permission::MemoryAssetDelete),
            "notification.create" => Ok(Permission::NotificationCreate),
            "notification.read" => Ok(Permission::NotificationRead),
            "notification.update" => Ok(Permission::NotificationUpdate),
            "notification.delete" => Ok(Permission::NotificationDelete),
            "partner.create" => Ok(Permission::PartnerCreate),
            "partner.read" => Ok(Permission::PartnerRead),
            "partner.update" => Ok(Permission::PartnerUpdate),
            "partner.delete" => Ok(Permission::PartnerDelete),
            "passkey.read" => Ok(Permission::PasskeyRead),
            "passkey.update" => Ok(Permission::PasskeyUpdate),
            "passkey.delete" => Ok(Permission::PasskeyDelete),
            "person.create" => Ok(Permission::PersonCreate),
            "person.read" => Ok(Permission::PersonRead),
            "person.update" => Ok(Permission::PersonUpdate),
            "person.delete" => Ok(Permission::PersonDelete),
            "person.statistics" => Ok(Permission::PersonStatistics),
            "person.merge" => Ok(Permission::PersonMerge),
            "person.reassign" => Ok(Permission::PersonReassign),
            "pinCode.create" => Ok(Permission::PinCodeCreate),
            "pinCode.update" => Ok(Permission::PinCodeUpdate),
            "pinCode.delete" => Ok(Permission::PinCodeDelete),
            "plugin.create" => Ok(Permission::PluginCreate),
            "plugin.read" => Ok(Permission::PluginRead),
            "plugin.update" => Ok(Permission::PluginUpdate),
            "plugin.delete" => Ok(Permission::PluginDelete),
            "server.about" => Ok(Permission::ServerAbout),
            "server.apkLinks" => Ok(Permission::ServerApkLinks),
            "server.storage" => Ok(Permission::ServerStorage),
            "server.statistics" => Ok(Permission::ServerStatistics),
            "server.versionCheck" => Ok(Permission::ServerVersionCheck),
            "serverLicense.read" => Ok(Permission::ServerLicenseRead),
            "serverLicense.update" => Ok(Permission::ServerLicenseUpdate),
            "serverLicense.delete" => Ok(Permission::ServerLicenseDelete),
            "session.create" => Ok(Permission::SessionCreate),
            "session.read" => Ok(Permission::SessionRead),
            "session.update" => Ok(Permission::SessionUpdate),
            "session.delete" => Ok(Permission::SessionDelete),
            "session.lock" => Ok(Permission::SessionLock),
            "sharedLink.create" => Ok(Permission::SharedLinkCreate),
            "sharedLink.read" => Ok(Permission::SharedLinkRead),
            "sharedLink.update" => Ok(Permission::SharedLinkUpdate),
            "sharedLink.delete" => Ok(Permission::SharedLinkDelete),
            "stack.create" => Ok(Permission::StackCreate),
            "stack.read" => Ok(Permission::StackRead),
            "stack.update" => Ok(Permission::StackUpdate),
            "stack.delete" => Ok(Permission::StackDelete),
            "sync.stream" => Ok(Permission::SyncStream),
            "syncCheckpoint.read" => Ok(Permission::SyncCheckpointRead),
            "syncCheckpoint.update" => Ok(Permission::SyncCheckpointUpdate),
            "syncCheckpoint.delete" => Ok(Permission::SyncCheckpointDelete),
            "systemConfig.read" => Ok(Permission::SystemConfigRead),
            "systemConfig.update" => Ok(Permission::SystemConfigUpdate),
            "systemMetadata.read" => Ok(Permission::SystemMetadataRead),
            "systemMetadata.update" => Ok(Permission::SystemMetadataUpdate),
            "tag.create" => Ok(Permission::TagCreate),
            "tag.read" => Ok(Permission::TagRead),
            "tag.update" => Ok(Permission::TagUpdate),
            "tag.delete" => Ok(Permission::TagDelete),
            "tag.asset" => Ok(Permission::TagAsset),
            "user.read" => Ok(Permission::UserRead),
            "user.update" => Ok(Permission::UserUpdate),
            "userLicense.create" => Ok(Permission::UserLicenseCreate),
            "userLicense.read" => Ok(Permission::UserLicenseRead),
            "userLicense.update" => Ok(Permission::UserLicenseUpdate),
            "userLicense.delete" => Ok(Permission::UserLicenseDelete),
            "userOnboarding.read" => Ok(Permission::UserOnboardingRead),
            "userOnboarding.update" => Ok(Permission::UserOnboardingUpdate),
            "userOnboarding.delete" => Ok(Permission::UserOnboardingDelete),
            "userPreference.read" => Ok(Permission::UserPreferenceRead),
            "userPreference.update" => Ok(Permission::UserPreferenceUpdate),
            "userProfileImage.create" => Ok(Permission::UserProfileImageCreate),
            "userProfileImage.read" => Ok(Permission::UserProfileImageRead),
            "userProfileImage.update" => Ok(Permission::UserProfileImageUpdate),
            "userProfileImage.delete" => Ok(Permission::UserProfileImageDelete),
            "queue.read" => Ok(Permission::QueueRead),
            "queue.update" => Ok(Permission::QueueUpdate),
            "queueJob.create" => Ok(Permission::QueueJobCreate),
            "queueJob.read" => Ok(Permission::QueueJobRead),
            "queueJob.update" => Ok(Permission::QueueJobUpdate),
            "queueJob.delete" => Ok(Permission::QueueJobDelete),
            "workflow.create" => Ok(Permission::WorkflowCreate),
            "workflow.read" => Ok(Permission::WorkflowRead),
            "workflow.update" => Ok(Permission::WorkflowUpdate),
            "workflow.delete" => Ok(Permission::WorkflowDelete),
            "workflow.logs" => Ok(Permission::WorkflowLogs),
            "adminUser.create" => Ok(Permission::AdminUserCreate),
            "adminUser.read" => Ok(Permission::AdminUserRead),
            "adminUser.update" => Ok(Permission::AdminUserUpdate),
            "adminUser.delete" => Ok(Permission::AdminUserDelete),
            "adminSession.read" => Ok(Permission::AdminSessionRead),
            "adminAuth.unlinkAll" => Ok(Permission::AdminAuthUnlinkAll),
            _ => Err(crate::enums::UnknownVariant::new("Permission", value)),
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PersonCreateDto {
    #[serde(
        rename = "birthDate",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub birth_date: Option<Option<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub color: Option<Option<String>>,
    #[serde(
        rename = "isFavorite",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_favorite: Option<bool>,
    #[serde(rename = "isHidden", default, skip_serializing_if = "Option::is_none")]
    pub is_hidden: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub name: Option<Option<String>>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PersonDeleteDto {
    #[serde(rename = "userId", default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PersonOtherResponseDto {
    #[serde(rename = "birthDate")]
    pub birth_date: Option<String>,
    pub name: Option<String>,
    pub role: PersonUserRole,
    #[serde(rename = "sharedById")]
    pub shared_by_id: ::uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PersonResponseDto {
    pub id: ::uuid::Uuid,
    pub name: Option<String>,
    #[serde(rename = "birthDate")]
    pub birth_date: Option<String>,
    #[serde(rename = "thumbnailPath")]
    pub thumbnail_path: Option<String>,
    #[serde(rename = "isHidden")]
    pub is_hidden: bool,
    #[serde(
        rename = "isFavorite",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_favorite: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<crate::js::JsDate>,
    #[serde(rename = "otherPeople")]
    pub other_people: Vec<PersonOtherResponseDto>,
    #[serde(rename = "sharedBy")]
    pub shared_by: Vec<PeopleUserResponseDto>,
    #[serde(rename = "sharedWith")]
    pub shared_with: Vec<PeopleUserResponseDto>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PersonStatisticsResponseDto {
    pub assets: i64,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PersonUpdateDto {
    #[serde(
        rename = "birthDate",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub birth_date: Option<Option<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub color: Option<Option<String>>,
    #[serde(
        rename = "featureFaceAssetId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub feature_face_asset_id: Option<::uuid::Uuid>,
    #[serde(
        rename = "isFavorite",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_favorite: Option<bool>,
    #[serde(rename = "isHidden", default, skip_serializing_if = "Option::is_none")]
    pub is_hidden: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub name: Option<Option<String>>,
    #[serde(rename = "userId", default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<::uuid::Uuid>,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum PersonUpdateStrategy {
    #[serde(rename = "self")]
    SelfValue,
    #[serde(rename = "everyone")]
    Everyone,
}
impl PersonUpdateStrategy {
    pub const ALL: &'static [PersonUpdateStrategy] = &[
        PersonUpdateStrategy::SelfValue,
        PersonUpdateStrategy::Everyone,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            PersonUpdateStrategy::SelfValue => "self",
            PersonUpdateStrategy::Everyone => "everyone",
        }
    }
}
impl ::std::fmt::Display for PersonUpdateStrategy {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for PersonUpdateStrategy {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "self" => Ok(PersonUpdateStrategy::SelfValue),
            "everyone" => Ok(PersonUpdateStrategy::Everyone),
            _ => Err(crate::enums::UnknownVariant::new(
                "PersonUpdateStrategy",
                value,
            )),
        }
    }
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum PersonUserRole {
    #[serde(rename = "read")]
    Read,
    #[serde(rename = "write")]
    Write,
    #[serde(rename = "admin")]
    Admin,
}
impl PersonUserRole {
    pub const ALL: &'static [PersonUserRole] = &[
        PersonUserRole::Read,
        PersonUserRole::Write,
        PersonUserRole::Admin,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            PersonUserRole::Read => "read",
            PersonUserRole::Write => "write",
            PersonUserRole::Admin => "admin",
        }
    }
}
impl ::std::fmt::Display for PersonUserRole {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for PersonUserRole {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "read" => Ok(PersonUserRole::Read),
            "write" => Ok(PersonUserRole::Write),
            "admin" => Ok(PersonUserRole::Admin),
            _ => Err(crate::enums::UnknownVariant::new("PersonUserRole", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PersonUsersDeleteDtoItem {
    #[serde(rename = "personId")]
    pub person_id: ::uuid::Uuid,
    #[serde(
        rename = "sharedById",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub shared_by_id: Option<::uuid::Uuid>,
    #[serde(rename = "sharedWithId")]
    pub shared_with_id: ::uuid::Uuid,
}
pub type PersonUsersDeleteDto = Vec<PersonUsersDeleteDtoItem>;
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PersonUsersResponseDtoItem {
    #[serde(rename = "personId")]
    pub person_id: ::uuid::Uuid,
    pub role: PersonUserRole,
    #[serde(rename = "sharedBy")]
    pub shared_by: UserResponseDto,
    #[serde(rename = "sharedById")]
    pub shared_by_id: ::uuid::Uuid,
    #[serde(rename = "sharedWith")]
    pub shared_with: UserResponseDto,
    #[serde(rename = "sharedWithId")]
    pub shared_with_id: ::uuid::Uuid,
}
pub type PersonUsersResponseDto = Vec<PersonUsersResponseDtoItem>;
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PinCodeChangeDto {
    #[serde(rename = "newPinCode")]
    pub new_pin_code: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    #[serde(rename = "pinCode", default, skip_serializing_if = "Option::is_none")]
    pub pin_code: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PinCodeResetDto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    #[serde(rename = "pinCode", default, skip_serializing_if = "Option::is_none")]
    pub pin_code: Option<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PinCodeSetupDto {
    #[serde(rename = "pinCode")]
    pub pin_code: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PlacesResponseDto {
    pub name: String,
    #[serde(serialize_with = "crate::js::number")]
    pub latitude: f64,
    #[serde(serialize_with = "crate::js::number")]
    pub longitude: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub admin1name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub admin2name: Option<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PluginMethodResponseDto {
    pub key: String,
    pub name: String,
    pub title: String,
    #[serde(rename = "hostFunctions")]
    pub host_functions: bool,
    #[serde(rename = "uiHints")]
    pub ui_hints: Vec<String>,
    pub description: String,
    pub types: Vec<WorkflowType>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<::indexmap::IndexMap<String, ::serde_json::Value>>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PluginResponseDto {
    pub id: ::uuid::Uuid,
    pub name: String,
    pub title: String,
    pub description: String,
    pub author: String,
    pub version: String,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
    pub methods: Vec<PluginMethodResponseDto>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PluginTemplateResponseDto {
    pub key: String,
    pub title: String,
    pub description: String,
    pub trigger: WorkflowTrigger,
    pub steps: Vec<PluginTemplateStepResponseDto>,
    #[serde(rename = "uiHints")]
    pub ui_hints: Vec<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PluginTemplateStepResponseDto {
    pub method: String,
    pub config: Option<::indexmap::IndexMap<String, ::serde_json::Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PublicConfigDto {
    pub ffmpeg: PublicConfigFFmpegDto,
    pub map: PublicConfigMapDto,
    pub oauth: PublicConfigOAuthDto,
    pub passkey: PublicConfigPasskeyDto,
    #[serde(rename = "passwordLogin")]
    pub password_login: PublicConfigPasswordLoginDto,
    pub server: PublicConfigServerDto,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PublicConfigFFmpegDto {
    pub realtime: PublicConfigFFmpegRealtimeDto,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PublicConfigFFmpegRealtimeDto {
    pub enabled: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PublicConfigMapDto {
    pub enabled: bool,
    #[serde(rename = "lightStyle")]
    pub light_style: String,
    #[serde(rename = "darkStyle")]
    pub dark_style: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PublicConfigOAuthDto {
    #[serde(rename = "autoLaunch")]
    pub auto_launch: bool,
    #[serde(rename = "buttonText")]
    pub button_text: String,
    pub enabled: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PublicConfigPasskeyDto {
    pub enabled: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PublicConfigPasswordLoginDto {
    pub enabled: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PublicConfigServerDto {
    #[serde(rename = "loginPageMessage")]
    pub login_page_message: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PurchaseResponse {
    #[serde(rename = "showSupportBadge")]
    pub show_support_badge: bool,
    #[serde(rename = "hideBuyButtonUntil")]
    pub hide_buy_button_until: String,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PurchaseUpdate {
    #[serde(
        rename = "hideBuyButtonUntil",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub hide_buy_button_until: Option<String>,
    #[serde(
        rename = "showSupportBadge",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub show_support_badge: Option<bool>,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum QueueCommand {
    #[serde(rename = "start")]
    Start,
    #[serde(rename = "pause")]
    Pause,
    #[serde(rename = "resume")]
    Resume,
    #[serde(rename = "empty")]
    Empty,
    #[serde(rename = "clear-failed")]
    ClearFailed,
}
impl QueueCommand {
    pub const ALL: &'static [QueueCommand] = &[
        QueueCommand::Start,
        QueueCommand::Pause,
        QueueCommand::Resume,
        QueueCommand::Empty,
        QueueCommand::ClearFailed,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            QueueCommand::Start => "start",
            QueueCommand::Pause => "pause",
            QueueCommand::Resume => "resume",
            QueueCommand::Empty => "empty",
            QueueCommand::ClearFailed => "clear-failed",
        }
    }
}
impl ::std::fmt::Display for QueueCommand {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for QueueCommand {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "start" => Ok(QueueCommand::Start),
            "pause" => Ok(QueueCommand::Pause),
            "resume" => Ok(QueueCommand::Resume),
            "empty" => Ok(QueueCommand::Empty),
            "clear-failed" => Ok(QueueCommand::ClearFailed),
            _ => Err(crate::enums::UnknownVariant::new("QueueCommand", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct QueueCommandDto {
    pub command: QueueCommand,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub force: Option<bool>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct QueueDeleteDto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed: Option<bool>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct QueueJobResponseDto {
    pub data: ::indexmap::IndexMap<String, ::serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub name: JobName,
    pub timestamp: i64,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum QueueJobStatus {
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "delayed")]
    Delayed,
    #[serde(rename = "waiting")]
    Waiting,
}
impl QueueJobStatus {
    pub const ALL: &'static [QueueJobStatus] = &[
        QueueJobStatus::Active,
        QueueJobStatus::Failed,
        QueueJobStatus::Completed,
        QueueJobStatus::Delayed,
        QueueJobStatus::Waiting,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            QueueJobStatus::Active => "active",
            QueueJobStatus::Failed => "failed",
            QueueJobStatus::Completed => "completed",
            QueueJobStatus::Delayed => "delayed",
            QueueJobStatus::Waiting => "waiting",
        }
    }
}
impl ::std::fmt::Display for QueueJobStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for QueueJobStatus {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "active" => Ok(QueueJobStatus::Active),
            "failed" => Ok(QueueJobStatus::Failed),
            "completed" => Ok(QueueJobStatus::Completed),
            "delayed" => Ok(QueueJobStatus::Delayed),
            "waiting" => Ok(QueueJobStatus::Waiting),
            _ => Err(crate::enums::UnknownVariant::new("QueueJobStatus", value)),
        }
    }
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum QueueName {
    #[serde(rename = "thumbnailGeneration")]
    ThumbnailGeneration,
    #[serde(rename = "metadataExtraction")]
    MetadataExtraction,
    #[serde(rename = "videoConversion")]
    VideoConversion,
    #[serde(rename = "faceDetection")]
    FaceDetection,
    #[serde(rename = "facialRecognition")]
    FacialRecognition,
    #[serde(rename = "smartSearch")]
    SmartSearch,
    #[serde(rename = "duplicateDetection")]
    DuplicateDetection,
    #[serde(rename = "backgroundTask")]
    BackgroundTask,
    #[serde(rename = "storageTemplateMigration")]
    StorageTemplateMigration,
    #[serde(rename = "migration")]
    Migration,
    #[serde(rename = "search")]
    Search,
    #[serde(rename = "sidecar")]
    Sidecar,
    #[serde(rename = "library")]
    Library,
    #[serde(rename = "notifications")]
    Notifications,
    #[serde(rename = "backupDatabase")]
    BackupDatabase,
    #[serde(rename = "ocr")]
    Ocr,
    #[serde(rename = "workflow")]
    Workflow,
    #[serde(rename = "integrityCheck")]
    IntegrityCheck,
    #[serde(rename = "editor")]
    Editor,
}
impl QueueName {
    pub const ALL: &'static [QueueName] = &[
        QueueName::ThumbnailGeneration,
        QueueName::MetadataExtraction,
        QueueName::VideoConversion,
        QueueName::FaceDetection,
        QueueName::FacialRecognition,
        QueueName::SmartSearch,
        QueueName::DuplicateDetection,
        QueueName::BackgroundTask,
        QueueName::StorageTemplateMigration,
        QueueName::Migration,
        QueueName::Search,
        QueueName::Sidecar,
        QueueName::Library,
        QueueName::Notifications,
        QueueName::BackupDatabase,
        QueueName::Ocr,
        QueueName::Workflow,
        QueueName::IntegrityCheck,
        QueueName::Editor,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            QueueName::ThumbnailGeneration => "thumbnailGeneration",
            QueueName::MetadataExtraction => "metadataExtraction",
            QueueName::VideoConversion => "videoConversion",
            QueueName::FaceDetection => "faceDetection",
            QueueName::FacialRecognition => "facialRecognition",
            QueueName::SmartSearch => "smartSearch",
            QueueName::DuplicateDetection => "duplicateDetection",
            QueueName::BackgroundTask => "backgroundTask",
            QueueName::StorageTemplateMigration => "storageTemplateMigration",
            QueueName::Migration => "migration",
            QueueName::Search => "search",
            QueueName::Sidecar => "sidecar",
            QueueName::Library => "library",
            QueueName::Notifications => "notifications",
            QueueName::BackupDatabase => "backupDatabase",
            QueueName::Ocr => "ocr",
            QueueName::Workflow => "workflow",
            QueueName::IntegrityCheck => "integrityCheck",
            QueueName::Editor => "editor",
        }
    }
}
impl ::std::fmt::Display for QueueName {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for QueueName {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "thumbnailGeneration" => Ok(QueueName::ThumbnailGeneration),
            "metadataExtraction" => Ok(QueueName::MetadataExtraction),
            "videoConversion" => Ok(QueueName::VideoConversion),
            "faceDetection" => Ok(QueueName::FaceDetection),
            "facialRecognition" => Ok(QueueName::FacialRecognition),
            "smartSearch" => Ok(QueueName::SmartSearch),
            "duplicateDetection" => Ok(QueueName::DuplicateDetection),
            "backgroundTask" => Ok(QueueName::BackgroundTask),
            "storageTemplateMigration" => Ok(QueueName::StorageTemplateMigration),
            "migration" => Ok(QueueName::Migration),
            "search" => Ok(QueueName::Search),
            "sidecar" => Ok(QueueName::Sidecar),
            "library" => Ok(QueueName::Library),
            "notifications" => Ok(QueueName::Notifications),
            "backupDatabase" => Ok(QueueName::BackupDatabase),
            "ocr" => Ok(QueueName::Ocr),
            "workflow" => Ok(QueueName::Workflow),
            "integrityCheck" => Ok(QueueName::IntegrityCheck),
            "editor" => Ok(QueueName::Editor),
            _ => Err(crate::enums::UnknownVariant::new("QueueName", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct QueueResponseDto {
    pub name: QueueName,
    #[serde(rename = "isPaused")]
    pub is_paused: bool,
    pub statistics: QueueStatisticsDto,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct QueueResponseLegacyDto {
    #[serde(rename = "queueStatus")]
    pub queue_status: QueueStatusLegacyDto,
    #[serde(rename = "jobCounts")]
    pub job_counts: QueueStatisticsDto,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct QueueStatisticsDto {
    pub active: i64,
    pub completed: i64,
    pub failed: i64,
    pub delayed: i64,
    pub waiting: i64,
    pub paused: i64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct QueueStatusLegacyDto {
    #[serde(rename = "isPaused")]
    pub is_paused: bool,
    #[serde(rename = "isActive")]
    pub is_active: bool,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct QueueUpdateDto {
    #[serde(rename = "isPaused", default, skip_serializing_if = "Option::is_none")]
    pub is_paused: Option<bool>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct QueuesResponseLegacyDto {
    #[serde(rename = "thumbnailGeneration")]
    pub thumbnail_generation: QueueResponseLegacyDto,
    #[serde(rename = "metadataExtraction")]
    pub metadata_extraction: QueueResponseLegacyDto,
    #[serde(rename = "videoConversion")]
    pub video_conversion: QueueResponseLegacyDto,
    #[serde(rename = "faceDetection")]
    pub face_detection: QueueResponseLegacyDto,
    #[serde(rename = "facialRecognition")]
    pub facial_recognition: QueueResponseLegacyDto,
    #[serde(rename = "smartSearch")]
    pub smart_search: QueueResponseLegacyDto,
    #[serde(rename = "duplicateDetection")]
    pub duplicate_detection: QueueResponseLegacyDto,
    #[serde(rename = "backgroundTask")]
    pub background_task: QueueResponseLegacyDto,
    #[serde(rename = "storageTemplateMigration")]
    pub storage_template_migration: QueueResponseLegacyDto,
    pub migration: QueueResponseLegacyDto,
    pub search: QueueResponseLegacyDto,
    pub sidecar: QueueResponseLegacyDto,
    pub library: QueueResponseLegacyDto,
    pub notifications: QueueResponseLegacyDto,
    #[serde(rename = "backupDatabase")]
    pub backup_database: QueueResponseLegacyDto,
    pub ocr: QueueResponseLegacyDto,
    pub workflow: QueueResponseLegacyDto,
    #[serde(rename = "integrityCheck")]
    pub integrity_check: QueueResponseLegacyDto,
    pub editor: QueueResponseLegacyDto,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct RandomSearchDto {
    #[serde(rename = "albumIds", default, skip_serializing_if = "Option::is_none")]
    pub album_ids: Option<Vec<::uuid::Uuid>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub city: Option<Option<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub country: Option<Option<String>>,
    #[serde(
        rename = "createdAfter",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub created_after: Option<crate::js::JsDate>,
    #[serde(
        rename = "createdBefore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub created_before: Option<crate::js::JsDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<SearchFilter>,
    #[serde(rename = "isEncoded", default, skip_serializing_if = "Option::is_none")]
    pub is_encoded: Option<bool>,
    #[serde(
        rename = "isFavorite",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_favorite: Option<bool>,
    #[serde(rename = "isMotion", default, skip_serializing_if = "Option::is_none")]
    pub is_motion: Option<bool>,
    #[serde(
        rename = "isNotInAlbum",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_not_in_album: Option<bool>,
    #[serde(rename = "isOffline", default, skip_serializing_if = "Option::is_none")]
    pub is_offline: Option<bool>,
    #[serde(
        rename = "lensModel",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub lens_model: Option<Option<String>>,
    #[serde(
        rename = "libraryId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub library_id: Option<Option<::uuid::Uuid>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub make: Option<Option<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub model: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ocr: Option<String>,
    #[serde(rename = "personIds", default, skip_serializing_if = "Option::is_none")]
    pub person_ids: Option<Vec<::uuid::Uuid>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub rating: Option<Option<i64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub state: Option<Option<String>>,
    #[serde(
        rename = "tagIds",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub tag_ids: Option<Option<Vec<::uuid::Uuid>>>,
    #[serde(
        rename = "takenAfter",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub taken_after: Option<crate::js::JsDate>,
    #[serde(
        rename = "takenBefore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub taken_before: Option<crate::js::JsDate>,
    #[serde(
        rename = "trashedAfter",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub trashed_after: Option<crate::js::JsDate>,
    #[serde(
        rename = "trashedBefore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub trashed_before: Option<crate::js::JsDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<AssetTypeEnum>,
    #[serde(
        rename = "updatedAfter",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub updated_after: Option<crate::js::JsDate>,
    #[serde(
        rename = "updatedBefore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub updated_before: Option<crate::js::JsDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visibility: Option<AssetVisibility>,
    #[serde(
        rename = "withDeleted",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub with_deleted: Option<bool>,
    #[serde(rename = "withExif", default, skip_serializing_if = "Option::is_none")]
    pub with_exif: Option<bool>,
    #[serde(
        rename = "withPeople",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub with_people: Option<bool>,
    #[serde(
        rename = "withStacked",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub with_stacked: Option<bool>,
}
impl RandomSearchDto {
    pub const DEPRECATED_FIELDS: &'static [&'static str] = &[
        "albumIds",
        "city",
        "country",
        "createdAfter",
        "createdBefore",
        "isEncoded",
        "isFavorite",
        "isMotion",
        "isNotInAlbum",
        "isOffline",
        "lensModel",
        "libraryId",
        "make",
        "model",
        "ocr",
        "personIds",
        "rating",
        "state",
        "tagIds",
        "takenAfter",
        "takenBefore",
        "trashedAfter",
        "trashedBefore",
        "type",
        "updatedAfter",
        "updatedBefore",
        "visibility",
        "withDeleted",
    ];
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct RatingsResponse {
    pub enabled: bool,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct RatingsUpdate {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum ReactionLevel {
    #[serde(rename = "album")]
    Album,
    #[serde(rename = "asset")]
    Asset,
}
impl ReactionLevel {
    pub const ALL: &'static [ReactionLevel] = &[ReactionLevel::Album, ReactionLevel::Asset];
    pub const fn as_str(self) -> &'static str {
        match self {
            ReactionLevel::Album => "album",
            ReactionLevel::Asset => "asset",
        }
    }
}
impl ::std::fmt::Display for ReactionLevel {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for ReactionLevel {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "album" => Ok(ReactionLevel::Album),
            "asset" => Ok(ReactionLevel::Asset),
            _ => Err(crate::enums::UnknownVariant::new("ReactionLevel", value)),
        }
    }
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum ReactionType {
    #[serde(rename = "comment")]
    Comment,
    #[serde(rename = "like")]
    Like,
}
impl ReactionType {
    pub const ALL: &'static [ReactionType] = &[ReactionType::Comment, ReactionType::Like];
    pub const fn as_str(self) -> &'static str {
        match self {
            ReactionType::Comment => "comment",
            ReactionType::Like => "like",
        }
    }
}
impl ::std::fmt::Display for ReactionType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for ReactionType {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "comment" => Ok(ReactionType::Comment),
            "like" => Ok(ReactionType::Like),
            _ => Err(crate::enums::UnknownVariant::new("ReactionType", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct RecentlyAddedResponse {
    #[serde(rename = "sidebarWeb")]
    pub sidebar_web: bool,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct RecentlyAddedUpdate {
    #[serde(
        rename = "sidebarWeb",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub sidebar_web: Option<bool>,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum ReleaseChannel {
    #[serde(rename = "stable")]
    Stable,
    #[serde(rename = "releaseCandidate")]
    ReleaseCandidate,
}
impl ReleaseChannel {
    pub const ALL: &'static [ReleaseChannel] =
        &[ReleaseChannel::Stable, ReleaseChannel::ReleaseCandidate];
    pub const fn as_str(self) -> &'static str {
        match self {
            ReleaseChannel::Stable => "stable",
            ReleaseChannel::ReleaseCandidate => "releaseCandidate",
        }
    }
}
impl ::std::fmt::Display for ReleaseChannel {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for ReleaseChannel {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "stable" => Ok(ReleaseChannel::Stable),
            "releaseCandidate" => Ok(ReleaseChannel::ReleaseCandidate),
            _ => Err(crate::enums::UnknownVariant::new("ReleaseChannel", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ReleaseEventV1 {
    #[serde(rename = "checkedAt")]
    pub checked_at: String,
    #[serde(rename = "isAvailable")]
    pub is_available: bool,
    #[serde(rename = "releaseVersion")]
    pub release_version: ServerVersionResponseDto,
    #[serde(rename = "serverVersion")]
    pub server_version: ServerVersionResponseDto,
    pub r#type: Option<ReleaseType>,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum ReleaseType {
    #[serde(rename = "major")]
    Major,
    #[serde(rename = "premajor")]
    Premajor,
    #[serde(rename = "minor")]
    Minor,
    #[serde(rename = "preminor")]
    Preminor,
    #[serde(rename = "patch")]
    Patch,
    #[serde(rename = "prepatch")]
    Prepatch,
    #[serde(rename = "prerelease")]
    Prerelease,
}
impl ReleaseType {
    pub const ALL: &'static [ReleaseType] = &[
        ReleaseType::Major,
        ReleaseType::Premajor,
        ReleaseType::Minor,
        ReleaseType::Preminor,
        ReleaseType::Patch,
        ReleaseType::Prepatch,
        ReleaseType::Prerelease,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            ReleaseType::Major => "major",
            ReleaseType::Premajor => "premajor",
            ReleaseType::Minor => "minor",
            ReleaseType::Preminor => "preminor",
            ReleaseType::Patch => "patch",
            ReleaseType::Prepatch => "prepatch",
            ReleaseType::Prerelease => "prerelease",
        }
    }
}
impl ::std::fmt::Display for ReleaseType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for ReleaseType {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "major" => Ok(ReleaseType::Major),
            "premajor" => Ok(ReleaseType::Premajor),
            "minor" => Ok(ReleaseType::Minor),
            "preminor" => Ok(ReleaseType::Preminor),
            "patch" => Ok(ReleaseType::Patch),
            "prepatch" => Ok(ReleaseType::Prepatch),
            "prerelease" => Ok(ReleaseType::Prerelease),
            _ => Err(crate::enums::UnknownVariant::new("ReleaseType", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ReverseGeocodingStateResponseDto {
    #[serde(rename = "lastUpdate")]
    pub last_update: Option<String>,
    #[serde(rename = "lastImportFileName")]
    pub last_import_file_name: Option<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct RotateParameters {
    pub angle: i64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SearchAssetResponseDto {
    pub count: i64,
    pub items: Vec<AssetResponseDto>,
    #[serde(rename = "nextPage")]
    pub next_page: Option<String>,
    #[serde(rename = "nextCursor")]
    pub next_cursor: Option<String>,
}
impl SearchAssetResponseDto {
    pub const DEPRECATED_FIELDS: &'static [&'static str] = &["nextPage"];
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SearchExploreItem {
    pub value: String,
    pub data: AssetResponseDto,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SearchExploreResponseDto {
    #[serde(rename = "fieldName")]
    pub field_name: String,
    pub items: Vec<SearchExploreItem>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SearchFilter {
    #[serde(rename = "albumIds", default, skip_serializing_if = "Option::is_none")]
    pub album_ids: Option<IdsFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checksum: Option<StringFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub city: Option<StringFilterNullable>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<StringFilterNullable>,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<StringPatternFilter>,
    #[serde(
        rename = "encodedVideoPath",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub encoded_video_path: Option<StringFilter>,
    #[serde(
        rename = "fileSizeInBytes",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub file_size_in_bytes: Option<NumberFilter>,
    #[serde(rename = "hasAlbums", default, skip_serializing_if = "Option::is_none")]
    pub has_albums: Option<BoolFilter>,
    #[serde(rename = "hasPeople", default, skip_serializing_if = "Option::is_none")]
    pub has_people: Option<BoolFilter>,
    #[serde(rename = "hasTags", default, skip_serializing_if = "Option::is_none")]
    pub has_tags: Option<BoolFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<IdFilter>,
    #[serde(rename = "isEncoded", default, skip_serializing_if = "Option::is_none")]
    pub is_encoded: Option<BoolFilter>,
    #[serde(
        rename = "isFavorite",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_favorite: Option<BoolFilter>,
    #[serde(rename = "isMotion", default, skip_serializing_if = "Option::is_none")]
    pub is_motion: Option<BoolFilter>,
    #[serde(rename = "isOffline", default, skip_serializing_if = "Option::is_none")]
    pub is_offline: Option<BoolFilter>,
    #[serde(rename = "lensModel", default, skip_serializing_if = "Option::is_none")]
    pub lens_model: Option<StringFilterNullable>,
    #[serde(rename = "libraryId", default, skip_serializing_if = "Option::is_none")]
    pub library_id: Option<IdFilterNullable>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub make: Option<StringFilterNullable>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<StringFilterNullable>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ocr: Option<StringSimilarityFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub or: Option<Vec<SearchFilterBranch>>,
    #[serde(
        rename = "originalFileName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub original_file_name: Option<StringPatternFilter>,
    #[serde(
        rename = "originalPath",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub original_path: Option<StringPatternFilter>,
    #[serde(rename = "personIds", default, skip_serializing_if = "Option::is_none")]
    pub person_ids: Option<IdsFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<NumberFilterNullable>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<StringFilterNullable>,
    #[serde(rename = "tagIds", default, skip_serializing_if = "Option::is_none")]
    pub tag_ids: Option<IdsFilter>,
    #[serde(rename = "takenAt", default, skip_serializing_if = "Option::is_none")]
    pub taken_at: Option<DateFilter>,
    #[serde(rename = "trashedAt", default, skip_serializing_if = "Option::is_none")]
    pub trashed_at: Option<DateFilterNullable>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<EnumFilterAssetType>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visibility: Option<EnumFilterAssetVisibility>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SearchFilterBranch {
    #[serde(rename = "albumIds", default, skip_serializing_if = "Option::is_none")]
    pub album_ids: Option<IdsFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checksum: Option<StringFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub city: Option<StringFilterNullable>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<StringFilterNullable>,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<StringPatternFilter>,
    #[serde(
        rename = "encodedVideoPath",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub encoded_video_path: Option<StringFilter>,
    #[serde(
        rename = "fileSizeInBytes",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub file_size_in_bytes: Option<NumberFilter>,
    #[serde(rename = "hasAlbums", default, skip_serializing_if = "Option::is_none")]
    pub has_albums: Option<BoolFilter>,
    #[serde(rename = "hasPeople", default, skip_serializing_if = "Option::is_none")]
    pub has_people: Option<BoolFilter>,
    #[serde(rename = "hasTags", default, skip_serializing_if = "Option::is_none")]
    pub has_tags: Option<BoolFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<IdFilter>,
    #[serde(rename = "isEncoded", default, skip_serializing_if = "Option::is_none")]
    pub is_encoded: Option<BoolFilter>,
    #[serde(
        rename = "isFavorite",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_favorite: Option<BoolFilter>,
    #[serde(rename = "isMotion", default, skip_serializing_if = "Option::is_none")]
    pub is_motion: Option<BoolFilter>,
    #[serde(rename = "isOffline", default, skip_serializing_if = "Option::is_none")]
    pub is_offline: Option<BoolFilter>,
    #[serde(rename = "lensModel", default, skip_serializing_if = "Option::is_none")]
    pub lens_model: Option<StringFilterNullable>,
    #[serde(rename = "libraryId", default, skip_serializing_if = "Option::is_none")]
    pub library_id: Option<IdFilterNullable>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub make: Option<StringFilterNullable>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<StringFilterNullable>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ocr: Option<StringSimilarityFilter>,
    #[serde(
        rename = "originalFileName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub original_file_name: Option<StringPatternFilter>,
    #[serde(
        rename = "originalPath",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub original_path: Option<StringPatternFilter>,
    #[serde(rename = "personIds", default, skip_serializing_if = "Option::is_none")]
    pub person_ids: Option<IdsFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<NumberFilterNullable>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<StringFilterNullable>,
    #[serde(rename = "tagIds", default, skip_serializing_if = "Option::is_none")]
    pub tag_ids: Option<IdsFilter>,
    #[serde(rename = "takenAt", default, skip_serializing_if = "Option::is_none")]
    pub taken_at: Option<DateFilter>,
    #[serde(rename = "trashedAt", default, skip_serializing_if = "Option::is_none")]
    pub trashed_at: Option<DateFilterNullable>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<EnumFilterAssetType>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visibility: Option<EnumFilterAssetVisibility>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SearchOrder {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<AssetOrder>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<SearchOrderField>,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum SearchOrderField {
    #[serde(rename = "fileCreatedAt")]
    FileCreatedAt,
    #[serde(rename = "localDateTime")]
    LocalDateTime,
    #[serde(rename = "fileSizeInBytes")]
    FileSizeInBytes,
    #[serde(rename = "rating")]
    Rating,
}
impl SearchOrderField {
    pub const ALL: &'static [SearchOrderField] = &[
        SearchOrderField::FileCreatedAt,
        SearchOrderField::LocalDateTime,
        SearchOrderField::FileSizeInBytes,
        SearchOrderField::Rating,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            SearchOrderField::FileCreatedAt => "fileCreatedAt",
            SearchOrderField::LocalDateTime => "localDateTime",
            SearchOrderField::FileSizeInBytes => "fileSizeInBytes",
            SearchOrderField::Rating => "rating",
        }
    }
}
impl ::std::fmt::Display for SearchOrderField {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for SearchOrderField {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "fileCreatedAt" => Ok(SearchOrderField::FileCreatedAt),
            "localDateTime" => Ok(SearchOrderField::LocalDateTime),
            "fileSizeInBytes" => Ok(SearchOrderField::FileSizeInBytes),
            "rating" => Ok(SearchOrderField::Rating),
            _ => Err(crate::enums::UnknownVariant::new("SearchOrderField", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SearchResponseDto {
    pub assets: SearchAssetResponseDto,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SearchStatisticsResponseDto {
    pub total: i64,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum SearchSuggestionType {
    #[serde(rename = "country")]
    Country,
    #[serde(rename = "state")]
    State,
    #[serde(rename = "city")]
    City,
    #[serde(rename = "camera-make")]
    CameraMake,
    #[serde(rename = "camera-model")]
    CameraModel,
    #[serde(rename = "camera-lens-model")]
    CameraLensModel,
}
impl SearchSuggestionType {
    pub const ALL: &'static [SearchSuggestionType] = &[
        SearchSuggestionType::Country,
        SearchSuggestionType::State,
        SearchSuggestionType::City,
        SearchSuggestionType::CameraMake,
        SearchSuggestionType::CameraModel,
        SearchSuggestionType::CameraLensModel,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            SearchSuggestionType::Country => "country",
            SearchSuggestionType::State => "state",
            SearchSuggestionType::City => "city",
            SearchSuggestionType::CameraMake => "camera-make",
            SearchSuggestionType::CameraModel => "camera-model",
            SearchSuggestionType::CameraLensModel => "camera-lens-model",
        }
    }
}
impl ::std::fmt::Display for SearchSuggestionType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for SearchSuggestionType {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "country" => Ok(SearchSuggestionType::Country),
            "state" => Ok(SearchSuggestionType::State),
            "city" => Ok(SearchSuggestionType::City),
            "camera-make" => Ok(SearchSuggestionType::CameraMake),
            "camera-model" => Ok(SearchSuggestionType::CameraModel),
            "camera-lens-model" => Ok(SearchSuggestionType::CameraLensModel),
            _ => Err(crate::enums::UnknownVariant::new(
                "SearchSuggestionType",
                value,
            )),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ServerAboutResponseDto {
    pub version: String,
    #[serde(rename = "versionUrl")]
    pub version_url: String,
    pub licensed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build: Option<String>,
    #[serde(rename = "buildUrl", default, skip_serializing_if = "Option::is_none")]
    pub build_url: Option<String>,
    #[serde(
        rename = "buildImage",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub build_image: Option<String>,
    #[serde(
        rename = "buildImageUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub build_image_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    #[serde(
        rename = "repositoryUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub repository_url: Option<String>,
    #[serde(rename = "sourceRef", default, skip_serializing_if = "Option::is_none")]
    pub source_ref: Option<String>,
    #[serde(
        rename = "sourceCommit",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub source_commit: Option<String>,
    #[serde(rename = "sourceUrl", default, skip_serializing_if = "Option::is_none")]
    pub source_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nodejs: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exiftool: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ffmpeg: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub libvips: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub imagemagick: Option<String>,
    #[serde(
        rename = "thirdPartyBugFeatureUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub third_party_bug_feature_url: Option<String>,
    #[serde(
        rename = "thirdPartyDocumentationUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub third_party_documentation_url: Option<String>,
    #[serde(
        rename = "thirdPartySourceUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub third_party_source_url: Option<String>,
    #[serde(
        rename = "thirdPartySupportUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub third_party_support_url: Option<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ServerApkLinksDto {
    pub arm64v8a: String,
    pub armeabiv7a: String,
    pub universal: String,
    pub x86_64: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ServerConfigDto {
    #[serde(rename = "loginPageMessage")]
    pub login_page_message: String,
    #[serde(rename = "trashDays")]
    pub trash_days: i64,
    #[serde(rename = "userDeleteDelay")]
    pub user_delete_delay: i64,
    #[serde(rename = "oauthButtonText")]
    pub oauth_button_text: String,
    #[serde(
        rename = "oauthAccountManagementUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub oauth_account_management_url: Option<String>,
    #[serde(rename = "isInitialized")]
    pub is_initialized: bool,
    #[serde(rename = "isOnboarded")]
    pub is_onboarded: bool,
    #[serde(rename = "externalDomain")]
    pub external_domain: String,
    #[serde(rename = "publicUsers")]
    pub public_users: bool,
    #[serde(rename = "mapDarkStyleUrl")]
    pub map_dark_style_url: String,
    #[serde(rename = "mapLightStyleUrl")]
    pub map_light_style_url: String,
    #[serde(rename = "maintenanceMode")]
    pub maintenance_mode: bool,
    #[serde(rename = "minFaces")]
    pub min_faces: i64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ServerFeatureLevel {
    FeatureLevel,
    Passkeys,
    SyncPendingReset,
    AlbumPinning,
    ResumableUploads,
}
impl ServerFeatureLevel {
    pub const ALL: &'static [ServerFeatureLevel] = &[
        ServerFeatureLevel::FeatureLevel,
        ServerFeatureLevel::Passkeys,
        ServerFeatureLevel::SyncPendingReset,
        ServerFeatureLevel::AlbumPinning,
        ServerFeatureLevel::ResumableUploads,
    ];
    pub const fn as_i64(self) -> i64 {
        match self {
            ServerFeatureLevel::FeatureLevel => 1i64,
            ServerFeatureLevel::Passkeys => 2i64,
            ServerFeatureLevel::SyncPendingReset => 3i64,
            ServerFeatureLevel::AlbumPinning => 4i64,
            ServerFeatureLevel::ResumableUploads => 5i64,
        }
    }
    pub const fn from_i64(value: i64) -> Option<Self> {
        match value {
            1i64 => Some(ServerFeatureLevel::FeatureLevel),
            2i64 => Some(ServerFeatureLevel::Passkeys),
            3i64 => Some(ServerFeatureLevel::SyncPendingReset),
            4i64 => Some(ServerFeatureLevel::AlbumPinning),
            5i64 => Some(ServerFeatureLevel::ResumableUploads),
            _ => None,
        }
    }
}
impl ::std::fmt::Display for ServerFeatureLevel {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        write!(f, "{}", self.as_i64())
    }
}
impl ::std::str::FromStr for ServerFeatureLevel {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value
            .parse::<i64>()
            .ok()
            .and_then(Self::from_i64)
            .ok_or_else(|| crate::enums::UnknownVariant::new("ServerFeatureLevel", value))
    }
}
impl ::serde::Serialize for ServerFeatureLevel {
    fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i64(self.as_i64())
    }
}
impl<'de> ::serde::Deserialize<'de> for ServerFeatureLevel {
    fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = <i64 as ::serde::Deserialize>::deserialize(deserializer)?;
        Self::from_i64(value).ok_or_else(|| {
            <D::Error as ::serde::de::Error>::custom(crate::enums::UnknownVariant::new(
                "ServerFeatureLevel",
                &value.to_string(),
            ))
        })
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ServerFeaturesDto {
    #[serde(rename = "smartSearch")]
    pub smart_search: bool,
    #[serde(rename = "facialRecognition")]
    pub facial_recognition: bool,
    #[serde(rename = "duplicateDetection")]
    pub duplicate_detection: bool,
    pub map: bool,
    #[serde(rename = "reverseGeocoding")]
    pub reverse_geocoding: bool,
    #[serde(rename = "importFaces")]
    pub import_faces: bool,
    pub sidecar: bool,
    pub search: bool,
    pub trash: bool,
    pub oauth: bool,
    #[serde(rename = "oauthAutoLaunch")]
    pub oauth_auto_launch: bool,
    pub ocr: bool,
    #[serde(rename = "passwordLogin")]
    pub password_login: bool,
    #[serde(rename = "configFile")]
    pub config_file: bool,
    pub email: bool,
    #[serde(rename = "realtimeTranscoding")]
    pub realtime_transcoding: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ServerMediaTypesResponseDto {
    pub video: Vec<String>,
    pub image: Vec<String>,
    pub sidecar: Vec<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ServerPingResponse {
    pub res: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ServerStatsResponseDto {
    pub photos: i64,
    pub videos: i64,
    pub usage: i64,
    #[serde(rename = "usagePhotos")]
    pub usage_photos: i64,
    #[serde(rename = "usageVideos")]
    pub usage_videos: i64,
    #[serde(rename = "usageByUser")]
    pub usage_by_user: Vec<UsageByUserDto>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ServerStorageResponseDto {
    #[serde(rename = "diskAvailable")]
    pub disk_available: String,
    #[serde(rename = "diskSize")]
    pub disk_size: String,
    #[serde(rename = "diskUse")]
    pub disk_use: String,
    #[serde(rename = "diskAvailableRaw")]
    pub disk_available_raw: i64,
    #[serde(rename = "diskSizeRaw")]
    pub disk_size_raw: i64,
    #[serde(rename = "diskUseRaw")]
    pub disk_use_raw: i64,
    #[serde(rename = "diskUsagePercentage", serialize_with = "crate::js::number")]
    pub disk_usage_percentage: f64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ServerVersionHistoryResponseDto {
    pub id: ::uuid::Uuid,
    #[serde(rename = "createdAt")]
    pub created_at: crate::js::JsDate,
    pub version: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ServerVersionResponseDto {
    pub major: i64,
    pub minor: i64,
    pub patch: i64,
    pub prerelease: Option<i64>,
    #[serde(rename = "featureLevel")]
    pub feature_level: i64,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SessionCreateDto {
    #[serde(
        rename = "deviceOS",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub device_os: Option<Option<String>>,
    #[serde(
        rename = "deviceType",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub device_type: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SessionCreateResponseDto {
    pub id: ::uuid::Uuid,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
    #[serde(rename = "expiresAt", default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    pub current: bool,
    #[serde(rename = "appVersion")]
    pub app_version: Option<String>,
    #[serde(rename = "deviceOS")]
    pub device_os: Option<String>,
    #[serde(rename = "deviceType")]
    pub device_type: Option<String>,
    #[serde(rename = "isPendingSyncReset")]
    pub is_pending_sync_reset: bool,
    pub token: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SessionResponseDto {
    pub id: ::uuid::Uuid,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
    #[serde(rename = "expiresAt", default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    pub current: bool,
    #[serde(rename = "appVersion")]
    pub app_version: Option<String>,
    #[serde(rename = "deviceOS")]
    pub device_os: Option<String>,
    #[serde(rename = "deviceType")]
    pub device_type: Option<String>,
    #[serde(rename = "isPendingSyncReset")]
    pub is_pending_sync_reset: bool,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SessionUnlockDto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    #[serde(rename = "pinCode", default, skip_serializing_if = "Option::is_none")]
    pub pin_code: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SessionUpdateDto {
    #[serde(
        rename = "isPendingSyncReset",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_pending_sync_reset: Option<bool>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SetMaintenanceModeDto {
    pub action: MaintenanceAction,
    #[serde(
        rename = "restoreBackupFilename",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub restore_backup_filename: Option<String>,
    #[serde(
        rename = "rollbackRepositoryId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub rollback_repository_id: Option<String>,
    #[serde(
        rename = "rollbackSnapshotId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub rollback_snapshot_id: Option<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SharedLinkCreateDto {
    #[serde(rename = "albumId", default, skip_serializing_if = "Option::is_none")]
    pub album_id: Option<::uuid::Uuid>,
    #[serde(
        rename = "allowDownload",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub allow_download: Option<bool>,
    #[serde(
        rename = "allowUpload",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub allow_upload: Option<bool>,
    #[serde(rename = "assetIds", default, skip_serializing_if = "Option::is_none")]
    pub asset_ids: Option<Vec<::uuid::Uuid>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub description: Option<Option<String>>,
    #[serde(
        rename = "expiresAt",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub expires_at: Option<Option<crate::js::JsDate>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub password: Option<Option<String>>,
    #[serde(
        rename = "showMetadata",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub show_metadata: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub slug: Option<Option<String>>,
    pub r#type: SharedLinkType,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SharedLinkEditDto {
    #[serde(
        rename = "allowDownload",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub allow_download: Option<bool>,
    #[serde(
        rename = "allowUpload",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub allow_upload: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub description: Option<Option<String>>,
    #[serde(
        rename = "expiresAt",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub expires_at: Option<Option<crate::js::JsDate>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub password: Option<Option<String>>,
    #[serde(
        rename = "showMetadata",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub show_metadata: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub slug: Option<Option<String>>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SharedLinkLoginDto {
    pub password: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SharedLinkResponseDto {
    pub id: ::uuid::Uuid,
    pub description: Option<String>,
    pub password: Option<String>,
    #[serde(rename = "userId")]
    pub user_id: ::uuid::Uuid,
    pub key: String,
    pub r#type: SharedLinkType,
    #[serde(rename = "createdAt")]
    pub created_at: crate::js::JsDate,
    #[serde(rename = "expiresAt")]
    pub expires_at: Option<crate::js::JsDate>,
    pub assets: Vec<AssetResponseDto>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub album: Option<AlbumResponseDto>,
    #[serde(rename = "allowUpload")]
    pub allow_upload: bool,
    #[serde(rename = "allowDownload")]
    pub allow_download: bool,
    #[serde(rename = "showMetadata")]
    pub show_metadata: bool,
    pub slug: Option<String>,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum SharedLinkType {
    #[serde(rename = "ALBUM")]
    Album,
    #[serde(rename = "INDIVIDUAL")]
    Individual,
}
impl SharedLinkType {
    pub const ALL: &'static [SharedLinkType] = &[SharedLinkType::Album, SharedLinkType::Individual];
    pub const fn as_str(self) -> &'static str {
        match self {
            SharedLinkType::Album => "ALBUM",
            SharedLinkType::Individual => "INDIVIDUAL",
        }
    }
}
impl ::std::fmt::Display for SharedLinkType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for SharedLinkType {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "ALBUM" => Ok(SharedLinkType::Album),
            "INDIVIDUAL" => Ok(SharedLinkType::Individual),
            _ => Err(crate::enums::UnknownVariant::new("SharedLinkType", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SharedLinksResponse {
    pub enabled: bool,
    #[serde(rename = "sidebarWeb")]
    pub sidebar_web: bool,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SharedLinksUpdate {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(
        rename = "sidebarWeb",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub sidebar_web: Option<bool>,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum SharingDirection {
    #[serde(rename = "shared-by")]
    SharedBy,
    #[serde(rename = "shared-with")]
    SharedWith,
}
impl SharingDirection {
    pub const ALL: &'static [SharingDirection] =
        &[SharingDirection::SharedBy, SharingDirection::SharedWith];
    pub const fn as_str(self) -> &'static str {
        match self {
            SharingDirection::SharedBy => "shared-by",
            SharingDirection::SharedWith => "shared-with",
        }
    }
}
impl ::std::fmt::Display for SharingDirection {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for SharingDirection {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "shared-by" => Ok(SharingDirection::SharedBy),
            "shared-with" => Ok(SharingDirection::SharedWith),
            _ => Err(crate::enums::UnknownVariant::new("SharingDirection", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SignUpDto {
    pub email: String,
    pub name: Option<String>,
    pub password: String,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SmartSearchDto {
    #[serde(rename = "albumIds", default, skip_serializing_if = "Option::is_none")]
    pub album_ids: Option<Vec<::uuid::Uuid>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub city: Option<Option<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub country: Option<Option<String>>,
    #[serde(
        rename = "createdAfter",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub created_after: Option<crate::js::JsDate>,
    #[serde(
        rename = "createdBefore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub created_before: Option<crate::js::JsDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<SearchFilter>,
    #[serde(rename = "isEncoded", default, skip_serializing_if = "Option::is_none")]
    pub is_encoded: Option<bool>,
    #[serde(
        rename = "isFavorite",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_favorite: Option<bool>,
    #[serde(rename = "isMotion", default, skip_serializing_if = "Option::is_none")]
    pub is_motion: Option<bool>,
    #[serde(
        rename = "isNotInAlbum",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_not_in_album: Option<bool>,
    #[serde(rename = "isOffline", default, skip_serializing_if = "Option::is_none")]
    pub is_offline: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(
        rename = "lensModel",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub lens_model: Option<Option<String>>,
    #[serde(
        rename = "libraryId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub library_id: Option<Option<::uuid::Uuid>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub make: Option<Option<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub model: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ocr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(rename = "personIds", default, skip_serializing_if = "Option::is_none")]
    pub person_ids: Option<Vec<::uuid::Uuid>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    #[serde(
        rename = "queryAssetId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub query_asset_id: Option<::uuid::Uuid>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub rating: Option<Option<i64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub state: Option<Option<String>>,
    #[serde(
        rename = "tagIds",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub tag_ids: Option<Option<Vec<::uuid::Uuid>>>,
    #[serde(
        rename = "takenAfter",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub taken_after: Option<crate::js::JsDate>,
    #[serde(
        rename = "takenBefore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub taken_before: Option<crate::js::JsDate>,
    #[serde(
        rename = "trashedAfter",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub trashed_after: Option<crate::js::JsDate>,
    #[serde(
        rename = "trashedBefore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub trashed_before: Option<crate::js::JsDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<AssetTypeEnum>,
    #[serde(
        rename = "updatedAfter",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub updated_after: Option<crate::js::JsDate>,
    #[serde(
        rename = "updatedBefore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub updated_before: Option<crate::js::JsDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visibility: Option<AssetVisibility>,
    #[serde(
        rename = "withDeleted",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub with_deleted: Option<bool>,
    #[serde(rename = "withExif", default, skip_serializing_if = "Option::is_none")]
    pub with_exif: Option<bool>,
}
impl SmartSearchDto {
    pub const DEPRECATED_FIELDS: &'static [&'static str] = &[
        "albumIds",
        "city",
        "country",
        "createdAfter",
        "createdBefore",
        "isEncoded",
        "isFavorite",
        "isMotion",
        "isNotInAlbum",
        "isOffline",
        "lensModel",
        "libraryId",
        "make",
        "model",
        "ocr",
        "page",
        "personIds",
        "rating",
        "state",
        "tagIds",
        "takenAfter",
        "takenBefore",
        "trashedAfter",
        "trashedBefore",
        "type",
        "updatedAfter",
        "updatedBefore",
        "visibility",
        "withDeleted",
    ];
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum SourceType {
    #[serde(rename = "machine-learning")]
    MachineLearning,
    #[serde(rename = "exif")]
    Exif,
    #[serde(rename = "manual")]
    Manual,
}
impl SourceType {
    pub const ALL: &'static [SourceType] = &[
        SourceType::MachineLearning,
        SourceType::Exif,
        SourceType::Manual,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            SourceType::MachineLearning => "machine-learning",
            SourceType::Exif => "exif",
            SourceType::Manual => "manual",
        }
    }
}
impl ::std::fmt::Display for SourceType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for SourceType {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "machine-learning" => Ok(SourceType::MachineLearning),
            "exif" => Ok(SourceType::Exif),
            "manual" => Ok(SourceType::Manual),
            _ => Err(crate::enums::UnknownVariant::new("SourceType", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct StackCreateDto {
    #[serde(rename = "assetIds")]
    pub asset_ids: Vec<::uuid::Uuid>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct StackResponseDto {
    pub id: ::uuid::Uuid,
    #[serde(rename = "primaryAssetId")]
    pub primary_asset_id: ::uuid::Uuid,
    pub assets: Vec<AssetResponseDto>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct StackUpdateDto {
    #[serde(
        rename = "primaryAssetId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub primary_asset_id: Option<::uuid::Uuid>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct StatisticsSearchDto {
    #[serde(rename = "albumIds", default, skip_serializing_if = "Option::is_none")]
    pub album_ids: Option<Vec<::uuid::Uuid>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub city: Option<Option<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub country: Option<Option<String>>,
    #[serde(
        rename = "createdAfter",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub created_after: Option<crate::js::JsDate>,
    #[serde(
        rename = "createdBefore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub created_before: Option<crate::js::JsDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<SearchFilter>,
    #[serde(rename = "isEncoded", default, skip_serializing_if = "Option::is_none")]
    pub is_encoded: Option<bool>,
    #[serde(
        rename = "isFavorite",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_favorite: Option<bool>,
    #[serde(rename = "isMotion", default, skip_serializing_if = "Option::is_none")]
    pub is_motion: Option<bool>,
    #[serde(
        rename = "isNotInAlbum",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_not_in_album: Option<bool>,
    #[serde(rename = "isOffline", default, skip_serializing_if = "Option::is_none")]
    pub is_offline: Option<bool>,
    #[serde(
        rename = "lensModel",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub lens_model: Option<Option<String>>,
    #[serde(
        rename = "libraryId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub library_id: Option<Option<::uuid::Uuid>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub make: Option<Option<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub model: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ocr: Option<String>,
    #[serde(rename = "personIds", default, skip_serializing_if = "Option::is_none")]
    pub person_ids: Option<Vec<::uuid::Uuid>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub rating: Option<Option<i64>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub state: Option<Option<String>>,
    #[serde(
        rename = "tagIds",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub tag_ids: Option<Option<Vec<::uuid::Uuid>>>,
    #[serde(
        rename = "takenAfter",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub taken_after: Option<crate::js::JsDate>,
    #[serde(
        rename = "takenBefore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub taken_before: Option<crate::js::JsDate>,
    #[serde(
        rename = "trashedAfter",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub trashed_after: Option<crate::js::JsDate>,
    #[serde(
        rename = "trashedBefore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub trashed_before: Option<crate::js::JsDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<AssetTypeEnum>,
    #[serde(
        rename = "updatedAfter",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub updated_after: Option<crate::js::JsDate>,
    #[serde(
        rename = "updatedBefore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub updated_before: Option<crate::js::JsDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visibility: Option<AssetVisibility>,
}
impl StatisticsSearchDto {
    pub const DEPRECATED_FIELDS: &'static [&'static str] = &[
        "albumIds",
        "city",
        "country",
        "createdAfter",
        "createdBefore",
        "description",
        "isEncoded",
        "isFavorite",
        "isMotion",
        "isNotInAlbum",
        "isOffline",
        "lensModel",
        "libraryId",
        "make",
        "model",
        "ocr",
        "personIds",
        "rating",
        "state",
        "tagIds",
        "takenAfter",
        "takenBefore",
        "trashedAfter",
        "trashedBefore",
        "type",
        "updatedAfter",
        "updatedBefore",
        "visibility",
    ];
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum StorageFolder {
    #[serde(rename = "encoded-video")]
    EncodedVideo,
    #[serde(rename = "library")]
    Library,
    #[serde(rename = "upload")]
    Upload,
    #[serde(rename = "profile")]
    Profile,
    #[serde(rename = "thumbs")]
    Thumbs,
    #[serde(rename = "backups")]
    Backups,
}
impl StorageFolder {
    pub const ALL: &'static [StorageFolder] = &[
        StorageFolder::EncodedVideo,
        StorageFolder::Library,
        StorageFolder::Upload,
        StorageFolder::Profile,
        StorageFolder::Thumbs,
        StorageFolder::Backups,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            StorageFolder::EncodedVideo => "encoded-video",
            StorageFolder::Library => "library",
            StorageFolder::Upload => "upload",
            StorageFolder::Profile => "profile",
            StorageFolder::Thumbs => "thumbs",
            StorageFolder::Backups => "backups",
        }
    }
}
impl ::std::fmt::Display for StorageFolder {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for StorageFolder {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "encoded-video" => Ok(StorageFolder::EncodedVideo),
            "library" => Ok(StorageFolder::Library),
            "upload" => Ok(StorageFolder::Upload),
            "profile" => Ok(StorageFolder::Profile),
            "thumbs" => Ok(StorageFolder::Thumbs),
            "backups" => Ok(StorageFolder::Backups),
            _ => Err(crate::enums::UnknownVariant::new("StorageFolder", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct StorageTemplateOptionsResponseDto {
    #[serde(rename = "secondOptions")]
    pub second_options: Vec<String>,
    #[serde(rename = "minuteOptions")]
    pub minute_options: Vec<String>,
    #[serde(rename = "dayOptions")]
    pub day_options: Vec<String>,
    #[serde(rename = "weekOptions")]
    pub week_options: Vec<String>,
    #[serde(rename = "hourOptions")]
    pub hour_options: Vec<String>,
    #[serde(rename = "yearOptions")]
    pub year_options: Vec<String>,
    #[serde(rename = "monthOptions")]
    pub month_options: Vec<String>,
    pub presets: Vec<StorageTemplatePresetDto>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct StorageTemplatePresetDto {
    pub template: String,
    pub preview: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct StorageTemplatePreviewDto {
    pub template: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct StorageTemplatePreviewResponseDto {
    pub preview: String,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct StringFilter {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#in: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ne: Option<String>,
    #[serde(rename = "notIn", default, skip_serializing_if = "Option::is_none")]
    pub not_in: Option<Vec<String>>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct StringFilterNullable {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub eq: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#in: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub ne: Option<Option<String>>,
    #[serde(rename = "notIn", default, skip_serializing_if = "Option::is_none")]
    pub not_in: Option<Vec<String>>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct StringPatternFilter {
    #[serde(rename = "endsWith", default, skip_serializing_if = "Option::is_none")]
    pub ends_with: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub eq: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#in: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub like: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub ne: Option<Option<String>>,
    #[serde(rename = "notIn", default, skip_serializing_if = "Option::is_none")]
    pub not_in: Option<Vec<String>>,
    #[serde(rename = "notLike", default, skip_serializing_if = "Option::is_none")]
    pub not_like: Option<String>,
    #[serde(
        rename = "startsWith",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub starts_with: Option<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct StringSimilarityFilter {
    pub matches: String,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncAckDeleteDto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub types: Option<Vec<SyncEntityType>>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncAckDto {
    pub ack: String,
    pub r#type: SyncEntityType,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncAckSetDto {
    pub acks: Vec<String>,
}
pub type SyncAckV1 = ::indexmap::IndexMap<String, ::serde_json::Value>;
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncAlbumDeleteV1 {
    #[serde(rename = "albumId")]
    pub album_id: ::uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncAlbumToAssetDeleteV1 {
    #[serde(rename = "albumId")]
    pub album_id: ::uuid::Uuid,
    #[serde(rename = "assetId")]
    pub asset_id: ::uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncAlbumToAssetV1 {
    #[serde(rename = "albumId")]
    pub album_id: ::uuid::Uuid,
    #[serde(rename = "assetId")]
    pub asset_id: ::uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncAlbumUserDeleteV1 {
    #[serde(rename = "albumId")]
    pub album_id: ::uuid::Uuid,
    #[serde(rename = "userId")]
    pub user_id: ::uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncAlbumUserV1 {
    #[serde(rename = "albumId")]
    pub album_id: ::uuid::Uuid,
    pub role: AlbumUserRole,
    #[serde(rename = "userId")]
    pub user_id: ::uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncAlbumV1 {
    #[serde(rename = "createdAt")]
    pub created_at: crate::js::JsDate,
    pub description: String,
    pub id: ::uuid::Uuid,
    #[serde(rename = "isActivityEnabled")]
    pub is_activity_enabled: bool,
    pub name: String,
    pub order: AssetOrder,
    #[serde(rename = "ownerId")]
    pub owner_id: ::uuid::Uuid,
    #[serde(rename = "thumbnailAssetId")]
    pub thumbnail_asset_id: Option<String>,
    #[serde(rename = "updatedAt")]
    pub updated_at: crate::js::JsDate,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncAlbumV2 {
    #[serde(rename = "createdAt")]
    pub created_at: crate::js::JsDate,
    pub description: String,
    pub id: ::uuid::Uuid,
    #[serde(rename = "isActivityEnabled")]
    pub is_activity_enabled: bool,
    pub name: String,
    pub order: AssetOrder,
    #[serde(rename = "thumbnailAssetId")]
    pub thumbnail_asset_id: Option<String>,
    #[serde(rename = "updatedAt")]
    pub updated_at: crate::js::JsDate,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncAlbumV3 {
    #[serde(rename = "createdAt")]
    pub created_at: crate::js::JsDate,
    pub description: String,
    pub id: ::uuid::Uuid,
    #[serde(rename = "isActivityEnabled")]
    pub is_activity_enabled: bool,
    #[serde(rename = "isPinned")]
    pub is_pinned: bool,
    pub name: String,
    pub order: AssetOrder,
    #[serde(rename = "thumbnailAssetId")]
    pub thumbnail_asset_id: Option<String>,
    #[serde(rename = "updatedAt")]
    pub updated_at: crate::js::JsDate,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncAssetDeleteV1 {
    #[serde(rename = "assetId")]
    pub asset_id: ::uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncAssetEditDeleteV1 {
    #[serde(rename = "editId")]
    pub edit_id: ::uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncAssetEditV1 {
    pub action: AssetEditAction,
    #[serde(rename = "assetId")]
    pub asset_id: ::uuid::Uuid,
    pub id: ::uuid::Uuid,
    pub parameters: ::indexmap::IndexMap<String, ::serde_json::Value>,
    pub sequence: i64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncAssetExifV1 {
    #[serde(rename = "assetId")]
    pub asset_id: ::uuid::Uuid,
    pub city: Option<String>,
    pub country: Option<String>,
    #[serde(rename = "dateTimeOriginal")]
    pub date_time_original: Option<crate::js::JsDate>,
    pub description: Option<String>,
    #[serde(rename = "exifImageHeight")]
    pub exif_image_height: Option<i64>,
    #[serde(rename = "exifImageWidth")]
    pub exif_image_width: Option<i64>,
    #[serde(rename = "exposureTime")]
    pub exposure_time: Option<String>,
    #[serde(rename = "fNumber", serialize_with = "crate::js::number")]
    pub f_number: Option<f64>,
    #[serde(rename = "fileSizeInByte")]
    pub file_size_in_byte: Option<i64>,
    #[serde(rename = "focalLength", serialize_with = "crate::js::number")]
    pub focal_length: Option<f64>,
    #[serde(serialize_with = "crate::js::number")]
    pub fps: Option<f64>,
    pub iso: Option<i64>,
    #[serde(serialize_with = "crate::js::number")]
    pub latitude: Option<f64>,
    #[serde(rename = "lensModel")]
    pub lens_model: Option<String>,
    #[serde(serialize_with = "crate::js::number")]
    pub longitude: Option<f64>,
    pub make: Option<String>,
    pub model: Option<String>,
    #[serde(rename = "modifyDate")]
    pub modify_date: Option<crate::js::JsDate>,
    pub orientation: Option<String>,
    #[serde(rename = "profileDescription")]
    pub profile_description: Option<String>,
    #[serde(rename = "projectionType")]
    pub projection_type: Option<String>,
    pub rating: Option<i64>,
    pub state: Option<String>,
    #[serde(rename = "timeZone")]
    pub time_zone: Option<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncAssetFaceDeleteV1 {
    #[serde(rename = "assetFaceId")]
    pub asset_face_id: ::uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncAssetFaceV1 {
    #[serde(rename = "assetId")]
    pub asset_id: ::uuid::Uuid,
    #[serde(rename = "boundingBoxX1")]
    pub bounding_box_x1: i64,
    #[serde(rename = "boundingBoxX2")]
    pub bounding_box_x2: i64,
    #[serde(rename = "boundingBoxY1")]
    pub bounding_box_y1: i64,
    #[serde(rename = "boundingBoxY2")]
    pub bounding_box_y2: i64,
    pub id: ::uuid::Uuid,
    #[serde(rename = "imageHeight")]
    pub image_height: i64,
    #[serde(rename = "imageWidth")]
    pub image_width: i64,
    #[serde(rename = "personId")]
    pub person_id: Option<String>,
    #[serde(rename = "sourceType")]
    pub source_type: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncAssetFaceV3 {
    #[serde(rename = "assetId")]
    pub asset_id: ::uuid::Uuid,
    #[serde(rename = "boundingBoxX1")]
    pub bounding_box_x1: i64,
    #[serde(rename = "boundingBoxX2")]
    pub bounding_box_x2: i64,
    #[serde(rename = "boundingBoxY1")]
    pub bounding_box_y1: i64,
    #[serde(rename = "boundingBoxY2")]
    pub bounding_box_y2: i64,
    #[serde(rename = "deletedAt")]
    pub deleted_at: Option<crate::js::JsDate>,
    pub id: ::uuid::Uuid,
    #[serde(rename = "imageHeight")]
    pub image_height: i64,
    #[serde(rename = "imageWidth")]
    pub image_width: i64,
    #[serde(rename = "isVisible")]
    pub is_visible: bool,
    #[serde(rename = "personId")]
    pub person_id: Option<String>,
    #[serde(rename = "sourceType")]
    pub source_type: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncAssetMetadataDeleteV1 {
    #[serde(rename = "assetId")]
    pub asset_id: ::uuid::Uuid,
    pub key: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncAssetMetadataV1 {
    #[serde(rename = "assetId")]
    pub asset_id: ::uuid::Uuid,
    pub key: String,
    pub value: ::indexmap::IndexMap<String, ::serde_json::Value>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncAssetOcrDeleteV1 {
    #[serde(rename = "assetId")]
    pub asset_id: String,
    #[serde(rename = "deletedAt")]
    pub deleted_at: crate::js::JsDate,
    pub id: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncAssetOcrV1 {
    #[serde(rename = "assetId")]
    pub asset_id: ::uuid::Uuid,
    #[serde(rename = "boxScore", serialize_with = "crate::js::number")]
    pub box_score: f64,
    pub id: ::uuid::Uuid,
    #[serde(rename = "isVisible")]
    pub is_visible: bool,
    pub text: String,
    #[serde(rename = "textScore", serialize_with = "crate::js::number")]
    pub text_score: f64,
    #[serde(serialize_with = "crate::js::number")]
    pub x1: f64,
    #[serde(serialize_with = "crate::js::number")]
    pub x2: f64,
    #[serde(serialize_with = "crate::js::number")]
    pub x3: f64,
    #[serde(serialize_with = "crate::js::number")]
    pub x4: f64,
    #[serde(serialize_with = "crate::js::number")]
    pub y1: f64,
    #[serde(serialize_with = "crate::js::number")]
    pub y2: f64,
    #[serde(serialize_with = "crate::js::number")]
    pub y3: f64,
    #[serde(serialize_with = "crate::js::number")]
    pub y4: f64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncAssetV1 {
    pub checksum: String,
    #[serde(rename = "createdAt")]
    pub created_at: Option<crate::js::JsDate>,
    #[serde(rename = "deletedAt")]
    pub deleted_at: Option<crate::js::JsDate>,
    pub duration: Option<String>,
    #[serde(rename = "fileCreatedAt")]
    pub file_created_at: Option<crate::js::JsDate>,
    #[serde(rename = "fileModifiedAt")]
    pub file_modified_at: Option<crate::js::JsDate>,
    pub height: Option<i64>,
    pub id: ::uuid::Uuid,
    #[serde(rename = "isEdited")]
    pub is_edited: bool,
    #[serde(rename = "isFavorite")]
    pub is_favorite: bool,
    #[serde(rename = "libraryId")]
    pub library_id: Option<String>,
    #[serde(rename = "livePhotoVideoId")]
    pub live_photo_video_id: Option<String>,
    #[serde(rename = "localDateTime")]
    pub local_date_time: Option<crate::js::JsDate>,
    #[serde(rename = "originalFileName")]
    pub original_file_name: String,
    #[serde(rename = "ownerId")]
    pub owner_id: ::uuid::Uuid,
    #[serde(rename = "stackId")]
    pub stack_id: Option<String>,
    pub thumbhash: Option<String>,
    pub r#type: AssetTypeEnum,
    pub visibility: AssetVisibility,
    pub width: Option<i64>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncAssetV2 {
    pub checksum: String,
    #[serde(rename = "createdAt")]
    pub created_at: Option<crate::js::JsDate>,
    #[serde(rename = "deletedAt")]
    pub deleted_at: Option<crate::js::JsDate>,
    pub duration: Option<i64>,
    #[serde(rename = "fileCreatedAt")]
    pub file_created_at: Option<crate::js::JsDate>,
    #[serde(rename = "fileModifiedAt")]
    pub file_modified_at: Option<crate::js::JsDate>,
    pub height: Option<i64>,
    pub id: ::uuid::Uuid,
    #[serde(rename = "isEdited")]
    pub is_edited: bool,
    #[serde(rename = "isFavorite")]
    pub is_favorite: bool,
    #[serde(rename = "libraryId")]
    pub library_id: Option<String>,
    #[serde(rename = "livePhotoVideoId")]
    pub live_photo_video_id: Option<String>,
    #[serde(rename = "localDateTime")]
    pub local_date_time: Option<crate::js::JsDate>,
    #[serde(rename = "originalFileName")]
    pub original_file_name: String,
    #[serde(rename = "ownerId")]
    pub owner_id: ::uuid::Uuid,
    #[serde(rename = "stackId")]
    pub stack_id: Option<String>,
    pub thumbhash: Option<String>,
    pub r#type: AssetTypeEnum,
    pub visibility: AssetVisibility,
    pub width: Option<i64>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncAuthUserV1 {
    #[serde(
        rename = "avatarColor",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub avatar_color: Option<Option<UserAvatarColor>>,
    #[serde(rename = "deletedAt")]
    pub deleted_at: Option<crate::js::JsDate>,
    pub email: String,
    #[serde(rename = "hasProfileImage")]
    pub has_profile_image: bool,
    pub id: ::uuid::Uuid,
    #[serde(rename = "isAdmin")]
    pub is_admin: bool,
    pub name: String,
    #[serde(rename = "oauthId")]
    pub oauth_id: String,
    #[serde(rename = "pinCode")]
    pub pin_code: Option<String>,
    #[serde(rename = "profileChangedAt")]
    pub profile_changed_at: crate::js::JsDate,
    #[serde(rename = "quotaSizeInBytes")]
    pub quota_size_in_bytes: Option<i64>,
    #[serde(rename = "quotaUsageInBytes")]
    pub quota_usage_in_bytes: i64,
    #[serde(rename = "storageLabel")]
    pub storage_label: Option<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncAuthUserV2 {
    #[serde(
        rename = "avatarColor",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub avatar_color: Option<Option<UserAvatarColor>>,
    #[serde(rename = "deletedAt")]
    pub deleted_at: Option<crate::js::JsDate>,
    pub email: String,
    #[serde(rename = "hasProfileImage")]
    pub has_profile_image: bool,
    pub id: ::uuid::Uuid,
    #[serde(rename = "isAdmin")]
    pub is_admin: bool,
    pub name: String,
    #[serde(rename = "oauthId")]
    pub oauth_id: Option<String>,
    #[serde(rename = "pinCode")]
    pub pin_code: Option<String>,
    #[serde(rename = "profileChangedAt")]
    pub profile_changed_at: crate::js::JsDate,
    #[serde(rename = "quotaSizeInBytes")]
    pub quota_size_in_bytes: Option<i64>,
    #[serde(rename = "quotaUsageInBytes")]
    pub quota_usage_in_bytes: i64,
    #[serde(rename = "storageLabel")]
    pub storage_label: Option<String>,
}
pub type SyncCompleteV1 = ::indexmap::IndexMap<String, ::serde_json::Value>;
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum SyncEntityType {
    #[serde(rename = "AuthUserV1")]
    AuthUserV1,
    #[serde(rename = "AuthUserV2")]
    AuthUserV2,
    #[serde(rename = "UserV1")]
    UserV1,
    #[serde(rename = "UserDeleteV1")]
    UserDeleteV1,
    #[serde(rename = "AssetV1")]
    AssetV1,
    #[serde(rename = "AssetV2")]
    AssetV2,
    #[serde(rename = "AssetDeleteV1")]
    AssetDeleteV1,
    #[serde(rename = "AssetExifV1")]
    AssetExifV1,
    #[serde(rename = "AssetEditV1")]
    AssetEditV1,
    #[serde(rename = "AssetEditDeleteV1")]
    AssetEditDeleteV1,
    #[serde(rename = "AssetMetadataV1")]
    AssetMetadataV1,
    #[serde(rename = "AssetMetadataDeleteV1")]
    AssetMetadataDeleteV1,
    #[serde(rename = "AssetOcrV1")]
    AssetOcrV1,
    #[serde(rename = "AssetOcrDeleteV1")]
    AssetOcrDeleteV1,
    #[serde(rename = "PartnerV1")]
    PartnerV1,
    #[serde(rename = "PartnerDeleteV1")]
    PartnerDeleteV1,
    #[serde(rename = "PartnerAssetV1")]
    PartnerAssetV1,
    #[serde(rename = "PartnerAssetV2")]
    PartnerAssetV2,
    #[serde(rename = "PartnerAssetBackfillV1")]
    PartnerAssetBackfillV1,
    #[serde(rename = "PartnerAssetBackfillV2")]
    PartnerAssetBackfillV2,
    #[serde(rename = "PartnerAssetDeleteV1")]
    PartnerAssetDeleteV1,
    #[serde(rename = "PartnerAssetExifV1")]
    PartnerAssetExifV1,
    #[serde(rename = "PartnerAssetExifBackfillV1")]
    PartnerAssetExifBackfillV1,
    #[serde(rename = "PartnerStackBackfillV1")]
    PartnerStackBackfillV1,
    #[serde(rename = "PartnerStackDeleteV1")]
    PartnerStackDeleteV1,
    #[serde(rename = "PartnerStackV1")]
    PartnerStackV1,
    #[serde(rename = "AlbumV1")]
    AlbumV1,
    #[serde(rename = "AlbumV2")]
    AlbumV2,
    #[serde(rename = "AlbumV3")]
    AlbumV3,
    #[serde(rename = "AlbumDeleteV1")]
    AlbumDeleteV1,
    #[serde(rename = "AlbumUserV1")]
    AlbumUserV1,
    #[serde(rename = "AlbumUserBackfillV1")]
    AlbumUserBackfillV1,
    #[serde(rename = "AlbumUserDeleteV1")]
    AlbumUserDeleteV1,
    #[serde(rename = "AlbumAssetCreateV1")]
    AlbumAssetCreateV1,
    #[serde(rename = "AlbumAssetCreateV2")]
    AlbumAssetCreateV2,
    #[serde(rename = "AlbumAssetUpdateV1")]
    AlbumAssetUpdateV1,
    #[serde(rename = "AlbumAssetUpdateV2")]
    AlbumAssetUpdateV2,
    #[serde(rename = "AlbumAssetBackfillV1")]
    AlbumAssetBackfillV1,
    #[serde(rename = "AlbumAssetBackfillV2")]
    AlbumAssetBackfillV2,
    #[serde(rename = "AlbumAssetExifCreateV1")]
    AlbumAssetExifCreateV1,
    #[serde(rename = "AlbumAssetExifUpdateV1")]
    AlbumAssetExifUpdateV1,
    #[serde(rename = "AlbumAssetExifBackfillV1")]
    AlbumAssetExifBackfillV1,
    #[serde(rename = "AlbumToAssetV1")]
    AlbumToAssetV1,
    #[serde(rename = "AlbumToAssetDeleteV1")]
    AlbumToAssetDeleteV1,
    #[serde(rename = "AlbumToAssetBackfillV1")]
    AlbumToAssetBackfillV1,
    #[serde(rename = "MemoryV1")]
    MemoryV1,
    #[serde(rename = "MemoryV2")]
    MemoryV2,
    #[serde(rename = "MemoryDeleteV1")]
    MemoryDeleteV1,
    #[serde(rename = "MemoryToAssetV1")]
    MemoryToAssetV1,
    #[serde(rename = "MemoryToAssetV2")]
    MemoryToAssetV2,
    #[serde(rename = "MemoryToAssetDeleteV1")]
    MemoryToAssetDeleteV1,
    #[serde(rename = "StackV1")]
    StackV1,
    #[serde(rename = "StackDeleteV1")]
    StackDeleteV1,
    #[serde(rename = "PersonV1")]
    PersonV1,
    #[serde(rename = "PersonDeleteV1")]
    PersonDeleteV1,
    #[serde(rename = "AssetFaceV1")]
    AssetFaceV1,
    #[serde(rename = "AssetFaceV2")]
    AssetFaceV2,
    #[serde(rename = "AssetFaceV3")]
    AssetFaceV3,
    #[serde(rename = "AssetFaceDeleteV1")]
    AssetFaceDeleteV1,
    #[serde(rename = "UserMetadataV1")]
    UserMetadataV1,
    #[serde(rename = "UserMetadataDeleteV1")]
    UserMetadataDeleteV1,
    #[serde(rename = "SyncAckV1")]
    SyncAckV1,
    #[serde(rename = "SyncResetV1")]
    SyncResetV1,
    #[serde(rename = "SyncCompleteV1")]
    SyncCompleteV1,
    #[serde(rename = "SyncPendingResetV1")]
    SyncPendingResetV1,
}
impl SyncEntityType {
    pub const ALL: &'static [SyncEntityType] = &[
        SyncEntityType::AuthUserV1,
        SyncEntityType::AuthUserV2,
        SyncEntityType::UserV1,
        SyncEntityType::UserDeleteV1,
        SyncEntityType::AssetV1,
        SyncEntityType::AssetV2,
        SyncEntityType::AssetDeleteV1,
        SyncEntityType::AssetExifV1,
        SyncEntityType::AssetEditV1,
        SyncEntityType::AssetEditDeleteV1,
        SyncEntityType::AssetMetadataV1,
        SyncEntityType::AssetMetadataDeleteV1,
        SyncEntityType::AssetOcrV1,
        SyncEntityType::AssetOcrDeleteV1,
        SyncEntityType::PartnerV1,
        SyncEntityType::PartnerDeleteV1,
        SyncEntityType::PartnerAssetV1,
        SyncEntityType::PartnerAssetV2,
        SyncEntityType::PartnerAssetBackfillV1,
        SyncEntityType::PartnerAssetBackfillV2,
        SyncEntityType::PartnerAssetDeleteV1,
        SyncEntityType::PartnerAssetExifV1,
        SyncEntityType::PartnerAssetExifBackfillV1,
        SyncEntityType::PartnerStackBackfillV1,
        SyncEntityType::PartnerStackDeleteV1,
        SyncEntityType::PartnerStackV1,
        SyncEntityType::AlbumV1,
        SyncEntityType::AlbumV2,
        SyncEntityType::AlbumV3,
        SyncEntityType::AlbumDeleteV1,
        SyncEntityType::AlbumUserV1,
        SyncEntityType::AlbumUserBackfillV1,
        SyncEntityType::AlbumUserDeleteV1,
        SyncEntityType::AlbumAssetCreateV1,
        SyncEntityType::AlbumAssetCreateV2,
        SyncEntityType::AlbumAssetUpdateV1,
        SyncEntityType::AlbumAssetUpdateV2,
        SyncEntityType::AlbumAssetBackfillV1,
        SyncEntityType::AlbumAssetBackfillV2,
        SyncEntityType::AlbumAssetExifCreateV1,
        SyncEntityType::AlbumAssetExifUpdateV1,
        SyncEntityType::AlbumAssetExifBackfillV1,
        SyncEntityType::AlbumToAssetV1,
        SyncEntityType::AlbumToAssetDeleteV1,
        SyncEntityType::AlbumToAssetBackfillV1,
        SyncEntityType::MemoryV1,
        SyncEntityType::MemoryV2,
        SyncEntityType::MemoryDeleteV1,
        SyncEntityType::MemoryToAssetV1,
        SyncEntityType::MemoryToAssetV2,
        SyncEntityType::MemoryToAssetDeleteV1,
        SyncEntityType::StackV1,
        SyncEntityType::StackDeleteV1,
        SyncEntityType::PersonV1,
        SyncEntityType::PersonDeleteV1,
        SyncEntityType::AssetFaceV1,
        SyncEntityType::AssetFaceV2,
        SyncEntityType::AssetFaceV3,
        SyncEntityType::AssetFaceDeleteV1,
        SyncEntityType::UserMetadataV1,
        SyncEntityType::UserMetadataDeleteV1,
        SyncEntityType::SyncAckV1,
        SyncEntityType::SyncResetV1,
        SyncEntityType::SyncCompleteV1,
        SyncEntityType::SyncPendingResetV1,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            SyncEntityType::AuthUserV1 => "AuthUserV1",
            SyncEntityType::AuthUserV2 => "AuthUserV2",
            SyncEntityType::UserV1 => "UserV1",
            SyncEntityType::UserDeleteV1 => "UserDeleteV1",
            SyncEntityType::AssetV1 => "AssetV1",
            SyncEntityType::AssetV2 => "AssetV2",
            SyncEntityType::AssetDeleteV1 => "AssetDeleteV1",
            SyncEntityType::AssetExifV1 => "AssetExifV1",
            SyncEntityType::AssetEditV1 => "AssetEditV1",
            SyncEntityType::AssetEditDeleteV1 => "AssetEditDeleteV1",
            SyncEntityType::AssetMetadataV1 => "AssetMetadataV1",
            SyncEntityType::AssetMetadataDeleteV1 => "AssetMetadataDeleteV1",
            SyncEntityType::AssetOcrV1 => "AssetOcrV1",
            SyncEntityType::AssetOcrDeleteV1 => "AssetOcrDeleteV1",
            SyncEntityType::PartnerV1 => "PartnerV1",
            SyncEntityType::PartnerDeleteV1 => "PartnerDeleteV1",
            SyncEntityType::PartnerAssetV1 => "PartnerAssetV1",
            SyncEntityType::PartnerAssetV2 => "PartnerAssetV2",
            SyncEntityType::PartnerAssetBackfillV1 => "PartnerAssetBackfillV1",
            SyncEntityType::PartnerAssetBackfillV2 => "PartnerAssetBackfillV2",
            SyncEntityType::PartnerAssetDeleteV1 => "PartnerAssetDeleteV1",
            SyncEntityType::PartnerAssetExifV1 => "PartnerAssetExifV1",
            SyncEntityType::PartnerAssetExifBackfillV1 => "PartnerAssetExifBackfillV1",
            SyncEntityType::PartnerStackBackfillV1 => "PartnerStackBackfillV1",
            SyncEntityType::PartnerStackDeleteV1 => "PartnerStackDeleteV1",
            SyncEntityType::PartnerStackV1 => "PartnerStackV1",
            SyncEntityType::AlbumV1 => "AlbumV1",
            SyncEntityType::AlbumV2 => "AlbumV2",
            SyncEntityType::AlbumV3 => "AlbumV3",
            SyncEntityType::AlbumDeleteV1 => "AlbumDeleteV1",
            SyncEntityType::AlbumUserV1 => "AlbumUserV1",
            SyncEntityType::AlbumUserBackfillV1 => "AlbumUserBackfillV1",
            SyncEntityType::AlbumUserDeleteV1 => "AlbumUserDeleteV1",
            SyncEntityType::AlbumAssetCreateV1 => "AlbumAssetCreateV1",
            SyncEntityType::AlbumAssetCreateV2 => "AlbumAssetCreateV2",
            SyncEntityType::AlbumAssetUpdateV1 => "AlbumAssetUpdateV1",
            SyncEntityType::AlbumAssetUpdateV2 => "AlbumAssetUpdateV2",
            SyncEntityType::AlbumAssetBackfillV1 => "AlbumAssetBackfillV1",
            SyncEntityType::AlbumAssetBackfillV2 => "AlbumAssetBackfillV2",
            SyncEntityType::AlbumAssetExifCreateV1 => "AlbumAssetExifCreateV1",
            SyncEntityType::AlbumAssetExifUpdateV1 => "AlbumAssetExifUpdateV1",
            SyncEntityType::AlbumAssetExifBackfillV1 => "AlbumAssetExifBackfillV1",
            SyncEntityType::AlbumToAssetV1 => "AlbumToAssetV1",
            SyncEntityType::AlbumToAssetDeleteV1 => "AlbumToAssetDeleteV1",
            SyncEntityType::AlbumToAssetBackfillV1 => "AlbumToAssetBackfillV1",
            SyncEntityType::MemoryV1 => "MemoryV1",
            SyncEntityType::MemoryV2 => "MemoryV2",
            SyncEntityType::MemoryDeleteV1 => "MemoryDeleteV1",
            SyncEntityType::MemoryToAssetV1 => "MemoryToAssetV1",
            SyncEntityType::MemoryToAssetV2 => "MemoryToAssetV2",
            SyncEntityType::MemoryToAssetDeleteV1 => "MemoryToAssetDeleteV1",
            SyncEntityType::StackV1 => "StackV1",
            SyncEntityType::StackDeleteV1 => "StackDeleteV1",
            SyncEntityType::PersonV1 => "PersonV1",
            SyncEntityType::PersonDeleteV1 => "PersonDeleteV1",
            SyncEntityType::AssetFaceV1 => "AssetFaceV1",
            SyncEntityType::AssetFaceV2 => "AssetFaceV2",
            SyncEntityType::AssetFaceV3 => "AssetFaceV3",
            SyncEntityType::AssetFaceDeleteV1 => "AssetFaceDeleteV1",
            SyncEntityType::UserMetadataV1 => "UserMetadataV1",
            SyncEntityType::UserMetadataDeleteV1 => "UserMetadataDeleteV1",
            SyncEntityType::SyncAckV1 => "SyncAckV1",
            SyncEntityType::SyncResetV1 => "SyncResetV1",
            SyncEntityType::SyncCompleteV1 => "SyncCompleteV1",
            SyncEntityType::SyncPendingResetV1 => "SyncPendingResetV1",
        }
    }
}
impl ::std::fmt::Display for SyncEntityType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for SyncEntityType {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "AuthUserV1" => Ok(SyncEntityType::AuthUserV1),
            "AuthUserV2" => Ok(SyncEntityType::AuthUserV2),
            "UserV1" => Ok(SyncEntityType::UserV1),
            "UserDeleteV1" => Ok(SyncEntityType::UserDeleteV1),
            "AssetV1" => Ok(SyncEntityType::AssetV1),
            "AssetV2" => Ok(SyncEntityType::AssetV2),
            "AssetDeleteV1" => Ok(SyncEntityType::AssetDeleteV1),
            "AssetExifV1" => Ok(SyncEntityType::AssetExifV1),
            "AssetEditV1" => Ok(SyncEntityType::AssetEditV1),
            "AssetEditDeleteV1" => Ok(SyncEntityType::AssetEditDeleteV1),
            "AssetMetadataV1" => Ok(SyncEntityType::AssetMetadataV1),
            "AssetMetadataDeleteV1" => Ok(SyncEntityType::AssetMetadataDeleteV1),
            "AssetOcrV1" => Ok(SyncEntityType::AssetOcrV1),
            "AssetOcrDeleteV1" => Ok(SyncEntityType::AssetOcrDeleteV1),
            "PartnerV1" => Ok(SyncEntityType::PartnerV1),
            "PartnerDeleteV1" => Ok(SyncEntityType::PartnerDeleteV1),
            "PartnerAssetV1" => Ok(SyncEntityType::PartnerAssetV1),
            "PartnerAssetV2" => Ok(SyncEntityType::PartnerAssetV2),
            "PartnerAssetBackfillV1" => Ok(SyncEntityType::PartnerAssetBackfillV1),
            "PartnerAssetBackfillV2" => Ok(SyncEntityType::PartnerAssetBackfillV2),
            "PartnerAssetDeleteV1" => Ok(SyncEntityType::PartnerAssetDeleteV1),
            "PartnerAssetExifV1" => Ok(SyncEntityType::PartnerAssetExifV1),
            "PartnerAssetExifBackfillV1" => Ok(SyncEntityType::PartnerAssetExifBackfillV1),
            "PartnerStackBackfillV1" => Ok(SyncEntityType::PartnerStackBackfillV1),
            "PartnerStackDeleteV1" => Ok(SyncEntityType::PartnerStackDeleteV1),
            "PartnerStackV1" => Ok(SyncEntityType::PartnerStackV1),
            "AlbumV1" => Ok(SyncEntityType::AlbumV1),
            "AlbumV2" => Ok(SyncEntityType::AlbumV2),
            "AlbumV3" => Ok(SyncEntityType::AlbumV3),
            "AlbumDeleteV1" => Ok(SyncEntityType::AlbumDeleteV1),
            "AlbumUserV1" => Ok(SyncEntityType::AlbumUserV1),
            "AlbumUserBackfillV1" => Ok(SyncEntityType::AlbumUserBackfillV1),
            "AlbumUserDeleteV1" => Ok(SyncEntityType::AlbumUserDeleteV1),
            "AlbumAssetCreateV1" => Ok(SyncEntityType::AlbumAssetCreateV1),
            "AlbumAssetCreateV2" => Ok(SyncEntityType::AlbumAssetCreateV2),
            "AlbumAssetUpdateV1" => Ok(SyncEntityType::AlbumAssetUpdateV1),
            "AlbumAssetUpdateV2" => Ok(SyncEntityType::AlbumAssetUpdateV2),
            "AlbumAssetBackfillV1" => Ok(SyncEntityType::AlbumAssetBackfillV1),
            "AlbumAssetBackfillV2" => Ok(SyncEntityType::AlbumAssetBackfillV2),
            "AlbumAssetExifCreateV1" => Ok(SyncEntityType::AlbumAssetExifCreateV1),
            "AlbumAssetExifUpdateV1" => Ok(SyncEntityType::AlbumAssetExifUpdateV1),
            "AlbumAssetExifBackfillV1" => Ok(SyncEntityType::AlbumAssetExifBackfillV1),
            "AlbumToAssetV1" => Ok(SyncEntityType::AlbumToAssetV1),
            "AlbumToAssetDeleteV1" => Ok(SyncEntityType::AlbumToAssetDeleteV1),
            "AlbumToAssetBackfillV1" => Ok(SyncEntityType::AlbumToAssetBackfillV1),
            "MemoryV1" => Ok(SyncEntityType::MemoryV1),
            "MemoryV2" => Ok(SyncEntityType::MemoryV2),
            "MemoryDeleteV1" => Ok(SyncEntityType::MemoryDeleteV1),
            "MemoryToAssetV1" => Ok(SyncEntityType::MemoryToAssetV1),
            "MemoryToAssetV2" => Ok(SyncEntityType::MemoryToAssetV2),
            "MemoryToAssetDeleteV1" => Ok(SyncEntityType::MemoryToAssetDeleteV1),
            "StackV1" => Ok(SyncEntityType::StackV1),
            "StackDeleteV1" => Ok(SyncEntityType::StackDeleteV1),
            "PersonV1" => Ok(SyncEntityType::PersonV1),
            "PersonDeleteV1" => Ok(SyncEntityType::PersonDeleteV1),
            "AssetFaceV1" => Ok(SyncEntityType::AssetFaceV1),
            "AssetFaceV2" => Ok(SyncEntityType::AssetFaceV2),
            "AssetFaceV3" => Ok(SyncEntityType::AssetFaceV3),
            "AssetFaceDeleteV1" => Ok(SyncEntityType::AssetFaceDeleteV1),
            "UserMetadataV1" => Ok(SyncEntityType::UserMetadataV1),
            "UserMetadataDeleteV1" => Ok(SyncEntityType::UserMetadataDeleteV1),
            "SyncAckV1" => Ok(SyncEntityType::SyncAckV1),
            "SyncResetV1" => Ok(SyncEntityType::SyncResetV1),
            "SyncCompleteV1" => Ok(SyncEntityType::SyncCompleteV1),
            "SyncPendingResetV1" => Ok(SyncEntityType::SyncPendingResetV1),
            _ => Err(crate::enums::UnknownVariant::new("SyncEntityType", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncMemoryAssetDeleteV1 {
    #[serde(rename = "assetId")]
    pub asset_id: ::uuid::Uuid,
    #[serde(rename = "memoryId")]
    pub memory_id: ::uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncMemoryAssetV1 {
    #[serde(rename = "assetId")]
    pub asset_id: ::uuid::Uuid,
    #[serde(rename = "memoryId")]
    pub memory_id: ::uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncMemoryDeleteV1 {
    #[serde(rename = "memoryId")]
    pub memory_id: ::uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncMemoryV1 {
    #[serde(rename = "createdAt")]
    pub created_at: crate::js::JsDate,
    pub data: ::indexmap::IndexMap<String, ::serde_json::Value>,
    #[serde(rename = "deletedAt")]
    pub deleted_at: Option<crate::js::JsDate>,
    #[serde(rename = "hideAt")]
    pub hide_at: Option<crate::js::JsDate>,
    pub id: ::uuid::Uuid,
    #[serde(rename = "isSaved")]
    pub is_saved: bool,
    #[serde(rename = "memoryAt")]
    pub memory_at: crate::js::JsDate,
    #[serde(rename = "ownerId")]
    pub owner_id: ::uuid::Uuid,
    #[serde(rename = "seenAt")]
    pub seen_at: Option<crate::js::JsDate>,
    #[serde(rename = "showAt")]
    pub show_at: Option<crate::js::JsDate>,
    pub r#type: MemoryTypeV1,
    #[serde(rename = "updatedAt")]
    pub updated_at: crate::js::JsDate,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncMemoryV2 {
    #[serde(rename = "createdAt")]
    pub created_at: crate::js::JsDate,
    pub data: ::indexmap::IndexMap<String, ::serde_json::Value>,
    #[serde(rename = "deletedAt")]
    pub deleted_at: Option<crate::js::JsDate>,
    #[serde(rename = "hideAt")]
    pub hide_at: Option<crate::js::JsDate>,
    pub id: ::uuid::Uuid,
    #[serde(rename = "isSaved")]
    pub is_saved: bool,
    #[serde(rename = "memoryAt")]
    pub memory_at: crate::js::JsDate,
    #[serde(rename = "ownerId")]
    pub owner_id: ::uuid::Uuid,
    #[serde(rename = "seenAt")]
    pub seen_at: Option<crate::js::JsDate>,
    #[serde(rename = "showAt")]
    pub show_at: Option<crate::js::JsDate>,
    pub r#type: MemoryType,
    #[serde(rename = "updatedAt")]
    pub updated_at: crate::js::JsDate,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncPartnerDeleteV1 {
    #[serde(rename = "sharedById")]
    pub shared_by_id: ::uuid::Uuid,
    #[serde(rename = "sharedWithId")]
    pub shared_with_id: ::uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncPartnerV1 {
    #[serde(rename = "inTimeline")]
    pub in_timeline: bool,
    #[serde(rename = "sharedById")]
    pub shared_by_id: ::uuid::Uuid,
    #[serde(rename = "sharedWithId")]
    pub shared_with_id: ::uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncPendingResetV1 {
    pub r#type: SyncRequestType,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncPersonDeleteV1 {
    #[serde(rename = "personId")]
    pub person_id: ::uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncPersonV1 {
    #[serde(rename = "birthDate")]
    pub birth_date: Option<crate::js::JsDate>,
    pub color: Option<String>,
    #[serde(rename = "createdAt")]
    pub created_at: crate::js::JsDate,
    #[serde(rename = "faceAssetId")]
    pub face_asset_id: Option<String>,
    pub id: ::uuid::Uuid,
    #[serde(rename = "isFavorite")]
    pub is_favorite: bool,
    #[serde(rename = "isHidden")]
    pub is_hidden: bool,
    pub name: String,
    #[serde(rename = "ownerId")]
    pub owner_id: ::uuid::Uuid,
    #[serde(rename = "updatedAt")]
    pub updated_at: crate::js::JsDate,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum SyncRequestType {
    #[serde(rename = "AlbumsV2")]
    AlbumsV2,
    #[serde(rename = "AlbumsV3")]
    AlbumsV3,
    #[serde(rename = "AlbumUsersV1")]
    AlbumUsersV1,
    #[serde(rename = "AlbumToAssetsV1")]
    AlbumToAssetsV1,
    #[serde(rename = "AlbumAssetsV2")]
    AlbumAssetsV2,
    #[serde(rename = "AlbumAssetExifsV1")]
    AlbumAssetExifsV1,
    #[serde(rename = "AssetsV2")]
    AssetsV2,
    #[serde(rename = "AssetExifsV1")]
    AssetExifsV1,
    #[serde(rename = "AssetEditsV1")]
    AssetEditsV1,
    #[serde(rename = "AssetMetadataV1")]
    AssetMetadataV1,
    #[serde(rename = "AssetOcrV1")]
    AssetOcrV1,
    #[serde(rename = "AuthUsersV1")]
    AuthUsersV1,
    #[serde(rename = "AuthUsersV2")]
    AuthUsersV2,
    #[serde(rename = "MemoriesV1")]
    MemoriesV1,
    #[serde(rename = "MemoriesV2")]
    MemoriesV2,
    #[serde(rename = "MemoryToAssetsV1")]
    MemoryToAssetsV1,
    #[serde(rename = "MemoryToAssetsV2")]
    MemoryToAssetsV2,
    #[serde(rename = "PartnersV1")]
    PartnersV1,
    #[serde(rename = "PartnerAssetsV2")]
    PartnerAssetsV2,
    #[serde(rename = "PartnerAssetExifsV1")]
    PartnerAssetExifsV1,
    #[serde(rename = "PartnerStacksV1")]
    PartnerStacksV1,
    #[serde(rename = "StacksV1")]
    StacksV1,
    #[serde(rename = "UsersV1")]
    UsersV1,
    #[serde(rename = "PeopleV1")]
    PeopleV1,
    #[serde(rename = "AssetFacesV2")]
    AssetFacesV2,
    #[serde(rename = "AssetFacesV3")]
    AssetFacesV3,
    #[serde(rename = "UserMetadataV1")]
    UserMetadataV1,
    #[serde(rename = "PendingResetV1")]
    PendingResetV1,
}
impl SyncRequestType {
    pub const ALL: &'static [SyncRequestType] = &[
        SyncRequestType::AlbumsV2,
        SyncRequestType::AlbumsV3,
        SyncRequestType::AlbumUsersV1,
        SyncRequestType::AlbumToAssetsV1,
        SyncRequestType::AlbumAssetsV2,
        SyncRequestType::AlbumAssetExifsV1,
        SyncRequestType::AssetsV2,
        SyncRequestType::AssetExifsV1,
        SyncRequestType::AssetEditsV1,
        SyncRequestType::AssetMetadataV1,
        SyncRequestType::AssetOcrV1,
        SyncRequestType::AuthUsersV1,
        SyncRequestType::AuthUsersV2,
        SyncRequestType::MemoriesV1,
        SyncRequestType::MemoriesV2,
        SyncRequestType::MemoryToAssetsV1,
        SyncRequestType::MemoryToAssetsV2,
        SyncRequestType::PartnersV1,
        SyncRequestType::PartnerAssetsV2,
        SyncRequestType::PartnerAssetExifsV1,
        SyncRequestType::PartnerStacksV1,
        SyncRequestType::StacksV1,
        SyncRequestType::UsersV1,
        SyncRequestType::PeopleV1,
        SyncRequestType::AssetFacesV2,
        SyncRequestType::AssetFacesV3,
        SyncRequestType::UserMetadataV1,
        SyncRequestType::PendingResetV1,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            SyncRequestType::AlbumsV2 => "AlbumsV2",
            SyncRequestType::AlbumsV3 => "AlbumsV3",
            SyncRequestType::AlbumUsersV1 => "AlbumUsersV1",
            SyncRequestType::AlbumToAssetsV1 => "AlbumToAssetsV1",
            SyncRequestType::AlbumAssetsV2 => "AlbumAssetsV2",
            SyncRequestType::AlbumAssetExifsV1 => "AlbumAssetExifsV1",
            SyncRequestType::AssetsV2 => "AssetsV2",
            SyncRequestType::AssetExifsV1 => "AssetExifsV1",
            SyncRequestType::AssetEditsV1 => "AssetEditsV1",
            SyncRequestType::AssetMetadataV1 => "AssetMetadataV1",
            SyncRequestType::AssetOcrV1 => "AssetOcrV1",
            SyncRequestType::AuthUsersV1 => "AuthUsersV1",
            SyncRequestType::AuthUsersV2 => "AuthUsersV2",
            SyncRequestType::MemoriesV1 => "MemoriesV1",
            SyncRequestType::MemoriesV2 => "MemoriesV2",
            SyncRequestType::MemoryToAssetsV1 => "MemoryToAssetsV1",
            SyncRequestType::MemoryToAssetsV2 => "MemoryToAssetsV2",
            SyncRequestType::PartnersV1 => "PartnersV1",
            SyncRequestType::PartnerAssetsV2 => "PartnerAssetsV2",
            SyncRequestType::PartnerAssetExifsV1 => "PartnerAssetExifsV1",
            SyncRequestType::PartnerStacksV1 => "PartnerStacksV1",
            SyncRequestType::StacksV1 => "StacksV1",
            SyncRequestType::UsersV1 => "UsersV1",
            SyncRequestType::PeopleV1 => "PeopleV1",
            SyncRequestType::AssetFacesV2 => "AssetFacesV2",
            SyncRequestType::AssetFacesV3 => "AssetFacesV3",
            SyncRequestType::UserMetadataV1 => "UserMetadataV1",
            SyncRequestType::PendingResetV1 => "PendingResetV1",
        }
    }
}
impl ::std::fmt::Display for SyncRequestType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for SyncRequestType {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "AlbumsV2" => Ok(SyncRequestType::AlbumsV2),
            "AlbumsV3" => Ok(SyncRequestType::AlbumsV3),
            "AlbumUsersV1" => Ok(SyncRequestType::AlbumUsersV1),
            "AlbumToAssetsV1" => Ok(SyncRequestType::AlbumToAssetsV1),
            "AlbumAssetsV2" => Ok(SyncRequestType::AlbumAssetsV2),
            "AlbumAssetExifsV1" => Ok(SyncRequestType::AlbumAssetExifsV1),
            "AssetsV2" => Ok(SyncRequestType::AssetsV2),
            "AssetExifsV1" => Ok(SyncRequestType::AssetExifsV1),
            "AssetEditsV1" => Ok(SyncRequestType::AssetEditsV1),
            "AssetMetadataV1" => Ok(SyncRequestType::AssetMetadataV1),
            "AssetOcrV1" => Ok(SyncRequestType::AssetOcrV1),
            "AuthUsersV1" => Ok(SyncRequestType::AuthUsersV1),
            "AuthUsersV2" => Ok(SyncRequestType::AuthUsersV2),
            "MemoriesV1" => Ok(SyncRequestType::MemoriesV1),
            "MemoriesV2" => Ok(SyncRequestType::MemoriesV2),
            "MemoryToAssetsV1" => Ok(SyncRequestType::MemoryToAssetsV1),
            "MemoryToAssetsV2" => Ok(SyncRequestType::MemoryToAssetsV2),
            "PartnersV1" => Ok(SyncRequestType::PartnersV1),
            "PartnerAssetsV2" => Ok(SyncRequestType::PartnerAssetsV2),
            "PartnerAssetExifsV1" => Ok(SyncRequestType::PartnerAssetExifsV1),
            "PartnerStacksV1" => Ok(SyncRequestType::PartnerStacksV1),
            "StacksV1" => Ok(SyncRequestType::StacksV1),
            "UsersV1" => Ok(SyncRequestType::UsersV1),
            "PeopleV1" => Ok(SyncRequestType::PeopleV1),
            "AssetFacesV2" => Ok(SyncRequestType::AssetFacesV2),
            "AssetFacesV3" => Ok(SyncRequestType::AssetFacesV3),
            "UserMetadataV1" => Ok(SyncRequestType::UserMetadataV1),
            "PendingResetV1" => Ok(SyncRequestType::PendingResetV1),
            _ => Err(crate::enums::UnknownVariant::new("SyncRequestType", value)),
        }
    }
}
pub type SyncResetV1 = ::indexmap::IndexMap<String, ::serde_json::Value>;
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncStackDeleteV1 {
    #[serde(rename = "stackId")]
    pub stack_id: ::uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncStackV1 {
    #[serde(rename = "createdAt")]
    pub created_at: crate::js::JsDate,
    pub id: ::uuid::Uuid,
    #[serde(rename = "ownerId")]
    pub owner_id: ::uuid::Uuid,
    #[serde(rename = "primaryAssetId")]
    pub primary_asset_id: ::uuid::Uuid,
    #[serde(rename = "updatedAt")]
    pub updated_at: crate::js::JsDate,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncStreamDto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reset: Option<bool>,
    pub types: Vec<SyncRequestType>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncUserDeleteV1 {
    #[serde(rename = "userId")]
    pub user_id: ::uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncUserMetadataDeleteV1 {
    pub key: UserMetadataKey,
    #[serde(rename = "userId")]
    pub user_id: ::uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncUserMetadataV1 {
    pub key: UserMetadataKey,
    #[serde(rename = "userId")]
    pub user_id: ::uuid::Uuid,
    pub value: ::indexmap::IndexMap<String, ::serde_json::Value>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SyncUserV1 {
    #[serde(
        rename = "avatarColor",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub avatar_color: Option<Option<UserAvatarColor>>,
    #[serde(rename = "deletedAt")]
    pub deleted_at: Option<crate::js::JsDate>,
    pub email: String,
    #[serde(rename = "hasProfileImage")]
    pub has_profile_image: bool,
    pub id: ::uuid::Uuid,
    pub name: String,
    #[serde(rename = "profileChangedAt")]
    pub profile_changed_at: crate::js::JsDate,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SystemConfigTemplateStorageOptionDto {
    #[serde(rename = "secondOptions")]
    pub second_options: Vec<String>,
    #[serde(rename = "minuteOptions")]
    pub minute_options: Vec<String>,
    #[serde(rename = "dayOptions")]
    pub day_options: Vec<String>,
    #[serde(rename = "weekOptions")]
    pub week_options: Vec<String>,
    #[serde(rename = "hourOptions")]
    pub hour_options: Vec<String>,
    #[serde(rename = "yearOptions")]
    pub year_options: Vec<String>,
    #[serde(rename = "monthOptions")]
    pub month_options: Vec<String>,
    #[serde(rename = "presetOptions")]
    pub preset_options: Vec<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct TagBulkAssetsDto {
    #[serde(rename = "assetIds")]
    pub asset_ids: Vec<::uuid::Uuid>,
    #[serde(rename = "tagIds")]
    pub tag_ids: Vec<::uuid::Uuid>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct TagBulkAssetsResponseDto {
    pub count: i64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct TagCreateDto {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub color: Option<Option<String>>,
    pub name: String,
    #[serde(
        rename = "parentId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub parent_id: Option<Option<::uuid::Uuid>>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct TagResponseDto {
    pub id: ::uuid::Uuid,
    #[serde(rename = "parentId", default, skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
    pub name: String,
    pub value: String,
    #[serde(rename = "createdAt")]
    pub created_at: crate::js::JsDate,
    #[serde(rename = "updatedAt")]
    pub updated_at: crate::js::JsDate,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct TagUpdateDto {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub color: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct TagUpsertDto {
    pub tags: Vec<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct TagsForAssetsDto {
    #[serde(rename = "assetIds")]
    pub asset_ids: Vec<::uuid::Uuid>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct TagsForAssetsResponseDto {
    #[serde(rename = "tagId")]
    pub tag_id: ::uuid::Uuid,
    #[serde(rename = "assetIds", default, skip_serializing_if = "Option::is_none")]
    pub asset_ids: Option<Vec<::uuid::Uuid>>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct TagsResponse {
    pub enabled: bool,
    #[serde(rename = "sidebarWeb")]
    pub sidebar_web: bool,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct TagsUpdate {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(
        rename = "sidebarWeb",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub sidebar_web: Option<bool>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct TemplateDto {
    pub template: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct TemplateResponseDto {
    pub name: String,
    pub html: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct TestEmailResponseDto {
    #[serde(rename = "messageId")]
    pub message_id: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct TimeBucketAssetResponseDto {
    pub duration: Vec<Option<i64>>,
    pub id: Vec<String>,
    pub visibility: Vec<AssetVisibility>,
    #[serde(rename = "isFavorite")]
    pub is_favorite: Vec<bool>,
    #[serde(rename = "isImage")]
    pub is_image: Vec<bool>,
    #[serde(rename = "isTrashed")]
    pub is_trashed: Vec<bool>,
    #[serde(rename = "livePhotoVideoId")]
    pub live_photo_video_id: Vec<Option<String>>,
    #[serde(rename = "fileCreatedAt")]
    pub file_created_at: Vec<String>,
    #[serde(rename = "localOffsetHours", serialize_with = "crate::js::number")]
    pub local_offset_hours: Vec<f64>,
    #[serde(rename = "createdAt")]
    pub created_at: Vec<String>,
    #[serde(rename = "ownerId")]
    pub owner_id: Vec<String>,
    #[serde(rename = "projectionType")]
    pub projection_type: Vec<Option<String>>,
    #[serde(serialize_with = "crate::js::number")]
    pub ratio: Vec<f64>,
    pub thumbhash: Vec<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub city: Option<Vec<Option<String>>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<Vec<Option<String>>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::js::number"
    )]
    pub latitude: Option<Vec<Option<f64>>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::js::number"
    )]
    pub longitude: Option<Vec<Option<f64>>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stack: Option<Vec<Option<Vec<String>>>>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct TimeBucketsResponseDto {
    #[serde(rename = "timeBucket")]
    pub time_bucket: String,
    pub count: i64,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum ToneMapping {
    #[serde(rename = "hable")]
    Hable,
    #[serde(rename = "mobius")]
    Mobius,
    #[serde(rename = "reinhard")]
    Reinhard,
    #[serde(rename = "disabled")]
    Disabled,
}
impl ToneMapping {
    pub const ALL: &'static [ToneMapping] = &[
        ToneMapping::Hable,
        ToneMapping::Mobius,
        ToneMapping::Reinhard,
        ToneMapping::Disabled,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            ToneMapping::Hable => "hable",
            ToneMapping::Mobius => "mobius",
            ToneMapping::Reinhard => "reinhard",
            ToneMapping::Disabled => "disabled",
        }
    }
}
impl ::std::fmt::Display for ToneMapping {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for ToneMapping {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "hable" => Ok(ToneMapping::Hable),
            "mobius" => Ok(ToneMapping::Mobius),
            "reinhard" => Ok(ToneMapping::Reinhard),
            "disabled" => Ok(ToneMapping::Disabled),
            _ => Err(crate::enums::UnknownVariant::new("ToneMapping", value)),
        }
    }
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum TranscodeHWAccel {
    #[serde(rename = "nvenc")]
    Nvenc,
    #[serde(rename = "qsv")]
    Qsv,
    #[serde(rename = "vaapi")]
    Vaapi,
    #[serde(rename = "rkmpp")]
    Rkmpp,
    #[serde(rename = "disabled")]
    Disabled,
}
impl TranscodeHWAccel {
    pub const ALL: &'static [TranscodeHWAccel] = &[
        TranscodeHWAccel::Nvenc,
        TranscodeHWAccel::Qsv,
        TranscodeHWAccel::Vaapi,
        TranscodeHWAccel::Rkmpp,
        TranscodeHWAccel::Disabled,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            TranscodeHWAccel::Nvenc => "nvenc",
            TranscodeHWAccel::Qsv => "qsv",
            TranscodeHWAccel::Vaapi => "vaapi",
            TranscodeHWAccel::Rkmpp => "rkmpp",
            TranscodeHWAccel::Disabled => "disabled",
        }
    }
}
impl ::std::fmt::Display for TranscodeHWAccel {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for TranscodeHWAccel {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "nvenc" => Ok(TranscodeHWAccel::Nvenc),
            "qsv" => Ok(TranscodeHWAccel::Qsv),
            "vaapi" => Ok(TranscodeHWAccel::Vaapi),
            "rkmpp" => Ok(TranscodeHWAccel::Rkmpp),
            "disabled" => Ok(TranscodeHWAccel::Disabled),
            _ => Err(crate::enums::UnknownVariant::new("TranscodeHWAccel", value)),
        }
    }
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum TranscodePolicy {
    #[serde(rename = "all")]
    All,
    #[serde(rename = "optimal")]
    Optimal,
    #[serde(rename = "bitrate")]
    Bitrate,
    #[serde(rename = "required")]
    Required,
    #[serde(rename = "disabled")]
    Disabled,
}
impl TranscodePolicy {
    pub const ALL: &'static [TranscodePolicy] = &[
        TranscodePolicy::All,
        TranscodePolicy::Optimal,
        TranscodePolicy::Bitrate,
        TranscodePolicy::Required,
        TranscodePolicy::Disabled,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            TranscodePolicy::All => "all",
            TranscodePolicy::Optimal => "optimal",
            TranscodePolicy::Bitrate => "bitrate",
            TranscodePolicy::Required => "required",
            TranscodePolicy::Disabled => "disabled",
        }
    }
}
impl ::std::fmt::Display for TranscodePolicy {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for TranscodePolicy {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "all" => Ok(TranscodePolicy::All),
            "optimal" => Ok(TranscodePolicy::Optimal),
            "bitrate" => Ok(TranscodePolicy::Bitrate),
            "required" => Ok(TranscodePolicy::Required),
            "disabled" => Ok(TranscodePolicy::Disabled),
            _ => Err(crate::enums::UnknownVariant::new("TranscodePolicy", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct TrashResponseDto {
    pub count: i64,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UpdateAlbumDto {
    #[serde(rename = "albumName", default, skip_serializing_if = "Option::is_none")]
    pub album_name: Option<String>,
    #[serde(
        rename = "albumThumbnailAssetId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub album_thumbnail_asset_id: Option<::uuid::Uuid>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub description: Option<Option<String>>,
    #[serde(
        rename = "isActivityEnabled",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_activity_enabled: Option<bool>,
    #[serde(rename = "isPinned", default, skip_serializing_if = "Option::is_none")]
    pub is_pinned: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<AssetOrder>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UpdateAlbumUserDto {
    pub role: AlbumUserRole,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UpdateAssetDto {
    #[serde(
        rename = "dateTimeOriginal",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub date_time_original: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub description: Option<Option<String>>,
    #[serde(
        rename = "isFavorite",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_favorite: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::js::number"
    )]
    pub latitude: Option<f64>,
    #[serde(
        rename = "livePhotoVideoId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub live_photo_video_id: Option<Option<::uuid::Uuid>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::js::number"
    )]
    pub longitude: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub rating: Option<Option<i64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visibility: Option<AssetVisibility>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UpdateLibraryDto {
    #[serde(
        rename = "exclusionPatterns",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub exclusion_patterns: Option<Vec<String>>,
    #[serde(
        rename = "importPaths",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub import_paths: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UploadAssetData {
    #[serde(rename = "file-created-at")]
    pub file_created_at: crate::js::JsDate,
    #[serde(rename = "file-modified-at")]
    pub file_modified_at: crate::js::JsDate,
    #[serde(
        rename = "i-cloud-id",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub i_cloud_id: Option<String>,
    #[serde(
        rename = "is-favorite",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_favorite: Option<bool>,
    #[serde(
        rename = "live-photo-video-id",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub live_photo_video_id: Option<::uuid::Uuid>,
    #[serde(rename = "original-file-name")]
    pub original_file_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visibility: Option<AssetVisibility>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UsageByUserDto {
    #[serde(rename = "userId")]
    pub user_id: ::uuid::Uuid,
    #[serde(rename = "userName")]
    pub user_name: String,
    pub photos: i64,
    pub videos: i64,
    pub usage: i64,
    #[serde(rename = "usagePhotos")]
    pub usage_photos: i64,
    #[serde(rename = "usageVideos")]
    pub usage_videos: i64,
    #[serde(rename = "quotaSizeInBytes")]
    pub quota_size_in_bytes: Option<i64>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserAdminCreateDto {
    #[serde(
        rename = "avatarColor",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub avatar_color: Option<Option<UserAvatarColor>>,
    pub email: String,
    #[serde(rename = "isAdmin", default, skip_serializing_if = "Option::is_none")]
    pub is_admin: Option<bool>,
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notify: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    #[serde(
        rename = "pinCode",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub pin_code: Option<Option<String>>,
    #[serde(
        rename = "quotaSizeInBytes",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub quota_size_in_bytes: Option<Option<i64>>,
    #[serde(
        rename = "shouldChangePassword",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub should_change_password: Option<bool>,
    #[serde(
        rename = "storageLabel",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub storage_label: Option<Option<String>>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserAdminDeleteDto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub force: Option<bool>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserAdminResponseDto {
    pub id: ::uuid::Uuid,
    pub email: String,
    pub name: Option<String>,
    #[serde(rename = "profileImagePath")]
    pub profile_image_path: Option<String>,
    #[serde(rename = "avatarColor")]
    pub avatar_color: UserAvatarColor,
    #[serde(rename = "profileChangedAt")]
    pub profile_changed_at: crate::js::JsDate,
    #[serde(rename = "clusterGroupId")]
    pub cluster_group_id: ::uuid::Uuid,
    #[serde(rename = "storageLabel")]
    pub storage_label: Option<String>,
    #[serde(rename = "shouldChangePassword")]
    pub should_change_password: bool,
    #[serde(rename = "isAdmin")]
    pub is_admin: bool,
    #[serde(rename = "createdAt")]
    pub created_at: crate::js::JsDate,
    #[serde(rename = "deletedAt")]
    pub deleted_at: Option<crate::js::JsDate>,
    #[serde(rename = "updatedAt")]
    pub updated_at: crate::js::JsDate,
    #[serde(rename = "oauthId")]
    pub oauth_id: Option<String>,
    #[serde(rename = "quotaSizeInBytes")]
    pub quota_size_in_bytes: Option<i64>,
    #[serde(rename = "quotaUsageInBytes")]
    pub quota_usage_in_bytes: Option<i64>,
    pub status: UserStatus,
    pub license: Option<UserLicense>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserAdminUpdateDto {
    #[serde(
        rename = "avatarColor",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub avatar_color: Option<Option<UserAvatarColor>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(rename = "isAdmin", default, skip_serializing_if = "Option::is_none")]
    pub is_admin: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub name: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    #[serde(
        rename = "pinCode",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub pin_code: Option<Option<String>>,
    #[serde(
        rename = "quotaSizeInBytes",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub quota_size_in_bytes: Option<Option<i64>>,
    #[serde(
        rename = "shouldChangePassword",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub should_change_password: Option<bool>,
    #[serde(
        rename = "storageLabel",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub storage_label: Option<Option<String>>,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum UserAvatarColor {
    #[serde(rename = "primary")]
    Primary,
    #[serde(rename = "pink")]
    Pink,
    #[serde(rename = "red")]
    Red,
    #[serde(rename = "yellow")]
    Yellow,
    #[serde(rename = "blue")]
    Blue,
    #[serde(rename = "green")]
    Green,
    #[serde(rename = "purple")]
    Purple,
    #[serde(rename = "orange")]
    Orange,
    #[serde(rename = "gray")]
    Gray,
    #[serde(rename = "amber")]
    Amber,
}
impl UserAvatarColor {
    pub const ALL: &'static [UserAvatarColor] = &[
        UserAvatarColor::Primary,
        UserAvatarColor::Pink,
        UserAvatarColor::Red,
        UserAvatarColor::Yellow,
        UserAvatarColor::Blue,
        UserAvatarColor::Green,
        UserAvatarColor::Purple,
        UserAvatarColor::Orange,
        UserAvatarColor::Gray,
        UserAvatarColor::Amber,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            UserAvatarColor::Primary => "primary",
            UserAvatarColor::Pink => "pink",
            UserAvatarColor::Red => "red",
            UserAvatarColor::Yellow => "yellow",
            UserAvatarColor::Blue => "blue",
            UserAvatarColor::Green => "green",
            UserAvatarColor::Purple => "purple",
            UserAvatarColor::Orange => "orange",
            UserAvatarColor::Gray => "gray",
            UserAvatarColor::Amber => "amber",
        }
    }
}
impl ::std::fmt::Display for UserAvatarColor {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for UserAvatarColor {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "primary" => Ok(UserAvatarColor::Primary),
            "pink" => Ok(UserAvatarColor::Pink),
            "red" => Ok(UserAvatarColor::Red),
            "yellow" => Ok(UserAvatarColor::Yellow),
            "blue" => Ok(UserAvatarColor::Blue),
            "green" => Ok(UserAvatarColor::Green),
            "purple" => Ok(UserAvatarColor::Purple),
            "orange" => Ok(UserAvatarColor::Orange),
            "gray" => Ok(UserAvatarColor::Gray),
            "amber" => Ok(UserAvatarColor::Amber),
            _ => Err(crate::enums::UnknownVariant::new("UserAvatarColor", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserConfigAppriseDto {
    pub enabled: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserConfigClipDto {
    pub enabled: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserConfigDto {
    pub ffmpeg: UserConfigFFmpegDto,
    #[serde(rename = "machineLearning")]
    pub machine_learning: UserConfigMachineLearningDto,
    pub map: UserConfigMapDto,
    #[serde(rename = "reverseGeocoding")]
    pub reverse_geocoding: UserConfigReverseGeocodingDto,
    pub oauth: UserConfigOAuthDto,
    pub passkey: UserConfigPasskeyDto,
    #[serde(rename = "passwordLogin")]
    pub password_login: UserConfigPasswordLoginDto,
    pub image: UserConfigImageDto,
    pub trash: UserConfigTrashDto,
    pub notifications: UserConfigNotificationsDto,
    pub server: UserConfigServerDto,
    pub user: UserConfigUserDto,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserConfigDuplicateDetectionDto {
    pub enabled: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserConfigFFmpegDto {
    pub realtime: UserConfigFFmpegRealtimeDto,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserConfigFFmpegRealtimeDto {
    pub enabled: bool,
    #[serde(rename = "videoCodecs")]
    pub video_codecs: Vec<VideoCodec>,
    pub resolutions: Vec<HlsVideoResolution>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserConfigFacialRecognitionDto {
    pub enabled: bool,
    #[serde(rename = "minFaces")]
    pub min_faces: i64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserConfigGeneratedFullsizeImageDto {
    pub enabled: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserConfigGeneratedImageDto {
    pub size: i64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserConfigImageDto {
    pub thumbnail: UserConfigGeneratedImageDto,
    pub preview: UserConfigGeneratedImageDto,
    pub fullsize: UserConfigGeneratedFullsizeImageDto,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserConfigMachineLearningDto {
    pub enabled: bool,
    pub clip: UserConfigClipDto,
    #[serde(rename = "duplicateDetection")]
    pub duplicate_detection: UserConfigDuplicateDetectionDto,
    #[serde(rename = "facialRecognition")]
    pub facial_recognition: UserConfigFacialRecognitionDto,
    pub ocr: UserConfigOcrDto,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserConfigMapDto {
    pub enabled: bool,
    #[serde(rename = "lightStyle")]
    pub light_style: String,
    #[serde(rename = "darkStyle")]
    pub dark_style: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserConfigNotificationsDto {
    pub smtp: UserConfigSmtpDto,
    pub apprise: UserConfigAppriseDto,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserConfigOAuthDto {
    #[serde(rename = "autoLaunch")]
    pub auto_launch: bool,
    #[serde(rename = "buttonText")]
    pub button_text: String,
    pub enabled: bool,
    #[serde(
        rename = "accountManagementUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub account_management_url: Option<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserConfigOcrDto {
    pub enabled: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserConfigPasskeyDto {
    pub enabled: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserConfigPasswordLoginDto {
    pub enabled: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserConfigReverseGeocodingDto {
    pub enabled: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserConfigServerDto {
    #[serde(rename = "externalDomain")]
    pub external_domain: String,
    #[serde(rename = "loginPageMessage")]
    pub login_page_message: String,
    #[serde(rename = "publicUsers")]
    pub public_users: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserConfigSmtpDto {
    pub enabled: bool,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserConfigTrashDto {
    pub enabled: bool,
    pub days: i64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserConfigUserDto {
    #[serde(rename = "deleteDelay")]
    pub delete_delay: i64,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserLicense {
    #[serde(rename = "activatedAt")]
    pub activated_at: crate::js::JsDate,
    #[serde(rename = "activationKey")]
    pub activation_key: String,
    #[serde(rename = "licenseKey")]
    pub license_key: String,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum UserMetadataKey {
    #[serde(rename = "preferences")]
    Preferences,
    #[serde(rename = "license")]
    License,
    #[serde(rename = "onboarding")]
    Onboarding,
}
impl UserMetadataKey {
    pub const ALL: &'static [UserMetadataKey] = &[
        UserMetadataKey::Preferences,
        UserMetadataKey::License,
        UserMetadataKey::Onboarding,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            UserMetadataKey::Preferences => "preferences",
            UserMetadataKey::License => "license",
            UserMetadataKey::Onboarding => "onboarding",
        }
    }
}
impl ::std::fmt::Display for UserMetadataKey {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for UserMetadataKey {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "preferences" => Ok(UserMetadataKey::Preferences),
            "license" => Ok(UserMetadataKey::License),
            "onboarding" => Ok(UserMetadataKey::Onboarding),
            _ => Err(crate::enums::UnknownVariant::new("UserMetadataKey", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserPreferencesResponseDto {
    pub albums: AlbumsResponse,
    pub folders: FoldersResponse,
    pub memories: MemoriesResponse,
    pub people: PeopleResponse,
    #[serde(rename = "sharedLinks")]
    pub shared_links: SharedLinksResponse,
    pub ratings: RatingsResponse,
    pub tags: TagsResponse,
    #[serde(rename = "emailNotifications")]
    pub email_notifications: EmailNotificationsResponse,
    #[serde(rename = "appriseNotifications")]
    pub apprise_notifications: AppriseNotificationsResponse,
    pub download: DownloadResponse,
    pub purchase: PurchaseResponse,
    pub cast: CastResponse,
    #[serde(rename = "recentlyAdded")]
    pub recently_added: RecentlyAddedResponse,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserPreferencesUpdateDto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub albums: Option<AlbumsUpdate>,
    #[serde(
        rename = "appriseNotifications",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub apprise_notifications: Option<AppriseNotificationsUpdate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar: Option<AvatarUpdate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cast: Option<CastUpdate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub download: Option<DownloadUpdate>,
    #[serde(
        rename = "emailNotifications",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub email_notifications: Option<EmailNotificationsUpdate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folders: Option<FoldersUpdate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memories: Option<MemoriesUpdate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub people: Option<PeopleUpdate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purchase: Option<PurchaseUpdate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ratings: Option<RatingsUpdate>,
    #[serde(
        rename = "recentlyAdded",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub recently_added: Option<RecentlyAddedUpdate>,
    #[serde(
        rename = "sharedLinks",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub shared_links: Option<SharedLinksUpdate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<TagsUpdate>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserResponseDto {
    pub id: ::uuid::Uuid,
    pub email: String,
    pub name: Option<String>,
    #[serde(rename = "profileImagePath")]
    pub profile_image_path: Option<String>,
    #[serde(rename = "avatarColor")]
    pub avatar_color: UserAvatarColor,
    #[serde(rename = "profileChangedAt")]
    pub profile_changed_at: crate::js::JsDate,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum UserStatus {
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "removing")]
    Removing,
    #[serde(rename = "deleted")]
    Deleted,
}
impl UserStatus {
    pub const ALL: &'static [UserStatus] = &[
        UserStatus::Active,
        UserStatus::Removing,
        UserStatus::Deleted,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            UserStatus::Active => "active",
            UserStatus::Removing => "removing",
            UserStatus::Deleted => "deleted",
        }
    }
}
impl ::std::fmt::Display for UserStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for UserStatus {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "active" => Ok(UserStatus::Active),
            "removing" => Ok(UserStatus::Removing),
            "deleted" => Ok(UserStatus::Deleted),
            _ => Err(crate::enums::UnknownVariant::new("UserStatus", value)),
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UserUpdateMeDto {
    #[serde(
        rename = "avatarColor",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub avatar_color: Option<Option<UserAvatarColor>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub name: Option<Option<String>>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ValidateAccessTokenResponseDto {
    #[serde(rename = "authStatus")]
    pub auth_status: bool,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ValidateLibraryDto {
    #[serde(
        rename = "exclusionPatterns",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub exclusion_patterns: Option<Vec<String>>,
    #[serde(
        rename = "importPaths",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub import_paths: Option<Vec<String>>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ValidateLibraryImportPathResponseDto {
    #[serde(rename = "importPath")]
    pub import_path: String,
    #[serde(rename = "isValid")]
    pub is_valid: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ValidateLibraryResponseDto {
    #[serde(
        rename = "importPaths",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub import_paths: Option<Vec<ValidateLibraryImportPathResponseDto>>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ValidationErrorResponseDto {
    pub errors: Vec<ValidationIssueDto>,
    pub message: String,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum ValidationFormat {
    #[serde(rename = "email")]
    Email,
    #[serde(rename = "url")]
    Url,
    #[serde(rename = "uuid")]
    Uuid,
    #[serde(rename = "date")]
    Date,
    #[serde(rename = "datetime")]
    Datetime,
    #[serde(rename = "regex")]
    Regex,
}
impl ValidationFormat {
    pub const ALL: &'static [ValidationFormat] = &[
        ValidationFormat::Email,
        ValidationFormat::Url,
        ValidationFormat::Uuid,
        ValidationFormat::Date,
        ValidationFormat::Datetime,
        ValidationFormat::Regex,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            ValidationFormat::Email => "email",
            ValidationFormat::Url => "url",
            ValidationFormat::Uuid => "uuid",
            ValidationFormat::Date => "date",
            ValidationFormat::Datetime => "datetime",
            ValidationFormat::Regex => "regex",
        }
    }
}
impl ::std::fmt::Display for ValidationFormat {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for ValidationFormat {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "email" => Ok(ValidationFormat::Email),
            "url" => Ok(ValidationFormat::Url),
            "uuid" => Ok(ValidationFormat::Uuid),
            "date" => Ok(ValidationFormat::Date),
            "datetime" => Ok(ValidationFormat::Datetime),
            "regex" => Ok(ValidationFormat::Regex),
            _ => Err(crate::enums::UnknownVariant::new("ValidationFormat", value)),
        }
    }
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum ValidationIssueCode {
    #[serde(rename = "invalid_type")]
    InvalidType,
    #[serde(rename = "invalid_value")]
    InvalidValue,
    #[serde(rename = "invalid_union")]
    InvalidUnion,
    #[serde(rename = "invalid_element")]
    InvalidElement,
    #[serde(rename = "invalid_key")]
    InvalidKey,
    #[serde(rename = "invalid_format")]
    InvalidFormat,
    #[serde(rename = "too_small")]
    TooSmall,
    #[serde(rename = "too_big")]
    TooBig,
    #[serde(rename = "not_multiple_of")]
    NotMultipleOf,
    #[serde(rename = "unrecognized_keys")]
    UnrecognizedKeys,
    #[serde(rename = "custom")]
    Custom,
}
impl ValidationIssueCode {
    pub const ALL: &'static [ValidationIssueCode] = &[
        ValidationIssueCode::InvalidType,
        ValidationIssueCode::InvalidValue,
        ValidationIssueCode::InvalidUnion,
        ValidationIssueCode::InvalidElement,
        ValidationIssueCode::InvalidKey,
        ValidationIssueCode::InvalidFormat,
        ValidationIssueCode::TooSmall,
        ValidationIssueCode::TooBig,
        ValidationIssueCode::NotMultipleOf,
        ValidationIssueCode::UnrecognizedKeys,
        ValidationIssueCode::Custom,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            ValidationIssueCode::InvalidType => "invalid_type",
            ValidationIssueCode::InvalidValue => "invalid_value",
            ValidationIssueCode::InvalidUnion => "invalid_union",
            ValidationIssueCode::InvalidElement => "invalid_element",
            ValidationIssueCode::InvalidKey => "invalid_key",
            ValidationIssueCode::InvalidFormat => "invalid_format",
            ValidationIssueCode::TooSmall => "too_small",
            ValidationIssueCode::TooBig => "too_big",
            ValidationIssueCode::NotMultipleOf => "not_multiple_of",
            ValidationIssueCode::UnrecognizedKeys => "unrecognized_keys",
            ValidationIssueCode::Custom => "custom",
        }
    }
}
impl ::std::fmt::Display for ValidationIssueCode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for ValidationIssueCode {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "invalid_type" => Ok(ValidationIssueCode::InvalidType),
            "invalid_value" => Ok(ValidationIssueCode::InvalidValue),
            "invalid_union" => Ok(ValidationIssueCode::InvalidUnion),
            "invalid_element" => Ok(ValidationIssueCode::InvalidElement),
            "invalid_key" => Ok(ValidationIssueCode::InvalidKey),
            "invalid_format" => Ok(ValidationIssueCode::InvalidFormat),
            "too_small" => Ok(ValidationIssueCode::TooSmall),
            "too_big" => Ok(ValidationIssueCode::TooBig),
            "not_multiple_of" => Ok(ValidationIssueCode::NotMultipleOf),
            "unrecognized_keys" => Ok(ValidationIssueCode::UnrecognizedKeys),
            "custom" => Ok(ValidationIssueCode::Custom),
            _ => Err(crate::enums::UnknownVariant::new(
                "ValidationIssueCode",
                value,
            )),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ValidationIssueDto {
    pub code: ValidationIssueCode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exact: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<ValidationFormat>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inclusive: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::js::number"
    )]
    pub maximum: Option<f64>,
    pub message: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::js::number"
    )]
    pub minimum: Option<f64>,
    pub path: Vec<String>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct VersionCheckStateResponseDto {
    #[serde(rename = "checkedAt")]
    pub checked_at: Option<String>,
    #[serde(rename = "releaseVersion")]
    pub release_version: Option<String>,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum VideoCodec {
    #[serde(rename = "h264")]
    H264,
    #[serde(rename = "hevc")]
    Hevc,
    #[serde(rename = "vp9")]
    Vp9,
    #[serde(rename = "av1")]
    Av1,
}
impl VideoCodec {
    pub const ALL: &'static [VideoCodec] = &[
        VideoCodec::H264,
        VideoCodec::Hevc,
        VideoCodec::Vp9,
        VideoCodec::Av1,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            VideoCodec::H264 => "h264",
            VideoCodec::Hevc => "hevc",
            VideoCodec::Vp9 => "vp9",
            VideoCodec::Av1 => "av1",
        }
    }
}
impl ::std::fmt::Display for VideoCodec {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for VideoCodec {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "h264" => Ok(VideoCodec::H264),
            "hevc" => Ok(VideoCodec::Hevc),
            "vp9" => Ok(VideoCodec::Vp9),
            "av1" => Ok(VideoCodec::Av1),
            _ => Err(crate::enums::UnknownVariant::new("VideoCodec", value)),
        }
    }
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum VideoContainer {
    #[serde(rename = "mov")]
    Mov,
    #[serde(rename = "mp4")]
    Mp4,
    #[serde(rename = "ogg")]
    Ogg,
    #[serde(rename = "webm")]
    Webm,
}
impl VideoContainer {
    pub const ALL: &'static [VideoContainer] = &[
        VideoContainer::Mov,
        VideoContainer::Mp4,
        VideoContainer::Ogg,
        VideoContainer::Webm,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            VideoContainer::Mov => "mov",
            VideoContainer::Mp4 => "mp4",
            VideoContainer::Ogg => "ogg",
            VideoContainer::Webm => "webm",
        }
    }
}
impl ::std::fmt::Display for VideoContainer {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for VideoContainer {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "mov" => Ok(VideoContainer::Mov),
            "mp4" => Ok(VideoContainer::Mp4),
            "ogg" => Ok(VideoContainer::Ogg),
            "webm" => Ok(VideoContainer::Webm),
            _ => Err(crate::enums::UnknownVariant::new("VideoContainer", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct WorkflowCreateDto {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub description: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logging: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub name: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steps: Option<Vec<WorkflowStepDto>>,
    pub trigger: WorkflowTrigger,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct WorkflowLogEntryDtoLastStep {
    pub index: i64,
    pub method: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct WorkflowLogEntryDto {
    pub at: crate::js::JsDate,
    pub id: ::uuid::Uuid,
    #[serde(rename = "lastStep", default, skip_serializing_if = "Option::is_none")]
    pub last_step: Option<WorkflowLogEntryDtoLastStep>,
    pub result: WorkflowResult,
    #[serde(
        rename = "triggerDataId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub trigger_data_id: Option<::uuid::Uuid>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct WorkflowResponseDto {
    pub id: ::uuid::Uuid,
    pub enabled: bool,
    pub trigger: WorkflowTrigger,
    pub logging: bool,
    pub name: Option<String>,
    pub description: Option<String>,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
    pub steps: Vec<WorkflowStepDto>,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum WorkflowResult {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "halted")]
    Halted,
    #[serde(rename = "error")]
    Error,
}
impl WorkflowResult {
    pub const ALL: &'static [WorkflowResult] = &[
        WorkflowResult::Completed,
        WorkflowResult::Halted,
        WorkflowResult::Error,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            WorkflowResult::Completed => "completed",
            WorkflowResult::Halted => "halted",
            WorkflowResult::Error => "error",
        }
    }
}
impl ::std::fmt::Display for WorkflowResult {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for WorkflowResult {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "completed" => Ok(WorkflowResult::Completed),
            "halted" => Ok(WorkflowResult::Halted),
            "error" => Ok(WorkflowResult::Error),
            _ => Err(crate::enums::UnknownVariant::new("WorkflowResult", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct WorkflowShareResponseDto {
    pub trigger: WorkflowTrigger,
    pub name: Option<String>,
    pub description: Option<String>,
    pub steps: Vec<WorkflowShareStepDto>,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct WorkflowShareStepDto {
    pub config: Option<::indexmap::IndexMap<String, ::serde_json::Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    pub method: String,
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct WorkflowStepDto {
    pub config: Option<::indexmap::IndexMap<String, ::serde_json::Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    pub method: String,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum WorkflowTrigger {
    #[serde(rename = "AssetCreate")]
    AssetCreate,
    #[serde(rename = "AssetMetadataExtraction")]
    AssetMetadataExtraction,
    #[serde(rename = "AssetOcrExtraction")]
    AssetOcrExtraction,
    #[serde(rename = "AssetTagged")]
    AssetTagged,
}
impl WorkflowTrigger {
    pub const ALL: &'static [WorkflowTrigger] = &[
        WorkflowTrigger::AssetCreate,
        WorkflowTrigger::AssetMetadataExtraction,
        WorkflowTrigger::AssetOcrExtraction,
        WorkflowTrigger::AssetTagged,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            WorkflowTrigger::AssetCreate => "AssetCreate",
            WorkflowTrigger::AssetMetadataExtraction => "AssetMetadataExtraction",
            WorkflowTrigger::AssetOcrExtraction => "AssetOcrExtraction",
            WorkflowTrigger::AssetTagged => "AssetTagged",
        }
    }
}
impl ::std::fmt::Display for WorkflowTrigger {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for WorkflowTrigger {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "AssetCreate" => Ok(WorkflowTrigger::AssetCreate),
            "AssetMetadataExtraction" => Ok(WorkflowTrigger::AssetMetadataExtraction),
            "AssetOcrExtraction" => Ok(WorkflowTrigger::AssetOcrExtraction),
            "AssetTagged" => Ok(WorkflowTrigger::AssetTagged),
            _ => Err(crate::enums::UnknownVariant::new("WorkflowTrigger", value)),
        }
    }
}
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct WorkflowTriggerResponseDto {
    pub trigger: WorkflowTrigger,
    pub types: Vec<WorkflowType>,
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub enum WorkflowType {
    #[serde(rename = "AssetV1")]
    AssetV1,
}
impl WorkflowType {
    pub const ALL: &'static [WorkflowType] = &[WorkflowType::AssetV1];
    pub const fn as_str(self) -> &'static str {
        match self {
            WorkflowType::AssetV1 => "AssetV1",
        }
    }
}
impl ::std::fmt::Display for WorkflowType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl ::std::str::FromStr for WorkflowType {
    type Err = crate::enums::UnknownVariant;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "AssetV1" => Ok(WorkflowType::AssetV1),
            _ => Err(crate::enums::UnknownVariant::new("WorkflowType", value)),
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct WorkflowUpdateDto {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub description: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logging: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::js::double_option"
    )]
    pub name: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steps: Option<Vec<WorkflowStepDto>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trigger: Option<WorkflowTrigger>,
}
