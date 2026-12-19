use std::path::Path;

use base64::Engine;
use base64::alphabet::STANDARD;
use base64::engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig};
use chrono::Utc;
use http::StatusCode;
use immich_core::enums::{DatabaseLock, ImmichWorker, SystemMetadataKey};
use immich_core::error::{ApiError, ApiResult};
use immich_core::mime_types;
use immich_db::repos::{
    server_info as server_info_repo, system_metadata as metadata_repo, user as user_repo,
    version_history as version_repo,
};
use immich_openapi::{
    JsDate, LicenseKeyDto, LicenseResponseDto, ServerAboutResponseDto, ServerApkLinksDto,
    ServerConfigDto, ServerFeaturesDto, ServerMediaTypesResponseDto, ServerStatsResponseDto,
    ServerStorageResponseDto, ServerVersionHistoryResponseDto, UsageByUserDto,
};
use rsa::RsaPublicKey;
use rsa::pkcs1v15::{Signature, VerifyingKey};
use rsa::pkcs8::DecodePublicKey;
use rsa::sha2::Sha256;
use rsa::signature::Verifier;
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::OnceCell;

use crate::ctx::Ctx;
use crate::resource::{self, ResourceEvent};
use crate::system_config::{SystemConfig, get_config};
use crate::version::{SERVER_VERSION, SemVer, server_version};

const LOG_TARGET: &str = "ServerService";
const LIBRARY_FOLDER: &str = "library";

pub fn library_base_folder(ctx: &Ctx) -> String {
    Path::new(&ctx.env.detect_media_location())
        .join(LIBRARY_FOLDER)
        .to_string_lossy()
        .into_owned()
}

pub fn as_human_readable(bytes: f64, precision: usize) -> String {
    const UNITS: [&str; 7] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB"];
    let mut magnitude = 0;
    let mut remainder = bytes;
    while remainder >= 1024.0 && magnitude + 1 < UNITS.len() {
        magnitude += 1;
        remainder /= 1024.0;
    }
    let digits = if magnitude == 0 { 0 } else { precision };
    format!("{remainder:.digits$} {}", UNITS[magnitude])
}

fn round_to(value: f64, digits: i32) -> f64 {
    let factor = 10f64.powi(digits);
    (value * factor).round() / factor
}

pub fn is_smart_search_enabled(config: &SystemConfig) -> bool {
    config.bool("machineLearning.enabled") && config.bool("machineLearning.clip.enabled")
}

pub fn is_ocr_enabled(config: &SystemConfig) -> bool {
    config.bool("machineLearning.enabled") && config.bool("machineLearning.ocr.enabled")
}

pub fn is_facial_recognition_enabled(config: &SystemConfig) -> bool {
    config.bool("machineLearning.enabled")
        && config.bool("machineLearning.facialRecognition.enabled")
}

pub fn is_duplicate_detection_enabled(config: &SystemConfig) -> bool {
    is_smart_search_enabled(config) && config.bool("machineLearning.duplicateDetection.enabled")
}

pub fn is_face_import_enabled(config: &SystemConfig) -> bool {
    config.bool("metadata.faces.import")
}

pub fn map_features(config: &SystemConfig, config_file: bool) -> ServerFeaturesDto {
    ServerFeaturesDto {
        smart_search: is_smart_search_enabled(config),
        facial_recognition: is_facial_recognition_enabled(config),
        duplicate_detection: is_duplicate_detection_enabled(config),
        map: config.bool("map.enabled"),
        reverse_geocoding: config.bool("reverseGeocoding.enabled"),
        import_faces: is_face_import_enabled(config),
        sidecar: true,
        search: true,
        trash: config.bool("trash.enabled"),
        oauth: config.bool("oauth.enabled"),
        oauth_auto_launch: config.bool("oauth.autoLaunch"),
        ocr: is_ocr_enabled(config),
        password_login: config.bool("passwordLogin.enabled"),
        config_file,
        email: config.bool("notifications.smtp.enabled"),
        realtime_transcoding: config.bool("ffmpeg.realtime.enabled"),
    }
}

fn has_config_file(ctx: &Ctx) -> bool {
    ctx.env
        .config_file
        .as_deref()
        .is_some_and(|path| !path.is_empty())
}

pub async fn get_features(ctx: &Ctx) -> ApiResult<ServerFeaturesDto> {
    let config = get_config(ctx, false).await?;
    Ok(map_features(&config, has_config_file(ctx)))
}

pub async fn on_bootstrap(ctx: &Ctx) -> ApiResult<()> {
    let features = get_features(ctx).await?;
    if features.config_file {
        metadata_repo::set(
            &ctx.db.api,
            SystemMetadataKey::AdminOnboarding.as_str(),
            &json!({ "isOnboarded": true }),
        )
        .await?;
    }
    let features = get_features(ctx).await?;
    let serialized = serde_json::to_string(&features).unwrap_or_default();
    tracing::info!(target: LOG_TARGET, "Feature Flags: {serialized}");
    if ctx.workers().contains(&ImmichWorker::Microservices) {
        version_on_bootstrap(ctx).await?;
    }
    Ok(())
}

fn needs_new_memories(previous: &str) -> bool {
    SemVer::parse(previous).is_some_and(|version| {
        let core = (version.major, version.minor, version.patch);
        core < (1, 129, 0) || (core == (1, 129, 0) && !version.prerelease.is_empty())
    })
}

pub async fn version_on_bootstrap(ctx: &Ctx) -> ApiResult<()> {
    let db = &ctx.db;
    db.with_lock(DatabaseLock::VersionHistory, || async {
        let previous = version_repo::get_latest(&db.api).await?;
        let current = SERVER_VERSION;
        let Some(previous) = previous else {
            version_repo::create(&db.api, current).await?;
            return Ok::<(), ApiError>(());
        };
        if previous.version == current {
            return Ok(());
        }
        tracing::info!(target: "VersionService", "Adding {current} to upgrade history");
        version_repo::create(&db.api, current).await?;
        if needs_new_memories(&previous.version) {
            tracing::warn!(target: "VersionService", "Memory generation is required after upgrading from {}, but the job queue is not available yet", previous.version);
        }
        Ok(())
    })
    .await
}

pub async fn get_version_history(ctx: &Ctx) -> ApiResult<Vec<ServerVersionHistoryResponseDto>> {
    let rows = version_repo::get_all(&ctx.db.api).await?;
    Ok(rows
        .into_iter()
        .map(|row| ServerVersionHistoryResponseDto {
            id: row.id,
            created_at: JsDate::from_utc(row.created_at),
            version: row.version,
        })
        .collect())
}

pub async fn get_server_config(ctx: &Ctx) -> ApiResult<ServerConfigDto> {
    let config = get_config(ctx, false).await?;
    let is_initialized = !crate::auth::is_setup_available(ctx).await?;
    let onboarding =
        metadata_repo::get(&ctx.db.api, SystemMetadataKey::AdminOnboarding.as_str()).await?;
    let is_onboarded = onboarding
        .as_ref()
        .and_then(|value| value.get("isOnboarded"))
        .is_some_and(js_truthy);
    Ok(ServerConfigDto {
        login_page_message: config.str("server.loginPageMessage").to_owned(),
        trash_days: config.i64("trash.days"),
        user_delete_delay: config.i64("user.deleteDelay"),
        oauth_button_text: config.str("oauth.buttonText").to_owned(),
        oauth_account_management_url: Some(config.str("oauth.accountManagementUrl").to_owned()),
        is_initialized,
        is_onboarded,
        external_domain: config.str("server.externalDomain").to_owned(),
        public_users: config.bool("server.publicUsers"),
        map_dark_style_url: config.str("map.darkStyle").to_owned(),
        map_light_style_url: config.str("map.lightStyle").to_owned(),
        maintenance_mode: false,
        min_faces: config.i64("machineLearning.facialRecognition.minFaces"),
    })
}

fn js_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64().is_some_and(|n| n != 0.0 && !n.is_nan()),
        Value::String(text) => !text.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

pub async fn get_statistics(ctx: &Ctx) -> ApiResult<ServerStatsResponseDto> {
    let rows = server_info_repo::get_user_stats(&ctx.db.api).await?;
    let mut stats = ServerStatsResponseDto {
        photos: 0,
        videos: 0,
        usage: 0,
        usage_photos: 0,
        usage_videos: 0,
        usage_by_user: Vec::with_capacity(rows.len()),
    };
    for row in rows {
        stats.photos += row.photos;
        stats.videos += row.videos;
        stats.usage += row.usage;
        stats.usage_photos += row.usage_photos;
        stats.usage_videos += row.usage_videos;
        stats.usage_by_user.push(UsageByUserDto {
            user_id: row.user_id,
            user_name: row.user_name,
            photos: row.photos,
            videos: row.videos,
            usage: row.usage,
            usage_photos: row.usage_photos,
            usage_videos: row.usage_videos,
            quota_size_in_bytes: row.quota_size_in_bytes,
        });
    }
    Ok(stats)
}

pub fn get_supported_media_types() -> ServerMediaTypesResponseDto {
    ServerMediaTypesResponseDto {
        video: mime_types::keys(mime_types::VIDEO.iter()),
        image: mime_types::keys(mime_types::image()),
        sidecar: mime_types::keys(mime_types::SIDECAR.iter()),
    }
}

pub fn get_apk_links() -> ServerApkLinksDto {
    let version = server_version();
    let base_url = format!(
        "https://github.com/immich-app/immich/releases/download/v{}",
        semver_string(version)
    );
    ServerApkLinksDto {
        arm64v8a: format!("{base_url}/app-arm64-v8a-release.apk"),
        armeabiv7a: format!("{base_url}/app-armeabi-v7a-release.apk"),
        universal: format!("{base_url}/app-release.apk"),
        x86_64: format!("{base_url}/app-x86_64-release.apk"),
    }
}

fn semver_string(version: &SemVer) -> String {
    let mut out = format!("{}.{}.{}", version.major, version.minor, version.patch);
    if !version.prerelease.is_empty() {
        out.push('-');
        out.push_str(&version.prerelease.join("."));
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiskUsage {
    pub available: u64,
    pub free: u64,
    pub total: u64,
}

pub fn check_disk_usage(folder: &str) -> std::io::Result<DiskUsage> {
    let stats = rustix::fs::statvfs(folder)?;
    Ok(DiskUsage {
        available: stats.f_bavail.saturating_mul(stats.f_frsize),
        free: stats.f_bfree.saturating_mul(stats.f_frsize),
        total: stats.f_blocks.saturating_mul(stats.f_frsize),
    })
}

#[allow(clippy::cast_precision_loss, clippy::cast_possible_wrap)]
pub fn map_storage(disk: DiskUsage) -> ServerStorageResponseDto {
    let used = disk.total.saturating_sub(disk.free);
    let percentage = round_to(used as f64 / disk.total as f64 * 100.0, 2);
    ServerStorageResponseDto {
        disk_available: as_human_readable(disk.available as f64, 1),
        disk_size: as_human_readable(disk.total as f64, 1),
        disk_use: as_human_readable(used as f64, 1),
        disk_available_raw: disk.available as i64,
        disk_size_raw: disk.total as i64,
        disk_use_raw: used as i64,
        disk_usage_percentage: percentage,
    }
}

pub async fn get_storage(ctx: &Ctx) -> ApiResult<ServerStorageResponseDto> {
    let folder = library_base_folder(ctx);
    let disk = tokio::task::spawn_blocking(move || check_disk_usage(&folder))
        .await
        .map_err(ApiError::internal)??;
    Ok(map_storage(disk))
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ServerBuildVersions {
    pub nodejs: String,
    pub ffmpeg: String,
    pub libvips: String,
    pub exiftool: String,
    pub imagemagick: String,
}

#[derive(Debug, Default, Deserialize)]
struct LockfileItem {
    name: String,
    version: String,
}

#[derive(Debug, Default, Deserialize)]
struct BuildLockfile {
    #[serde(default)]
    sources: Vec<LockfileItem>,
    #[serde(default)]
    packages: Vec<LockfileItem>,
}

impl BuildLockfile {
    fn version(&self, name: &str) -> Option<String> {
        self.sources
            .iter()
            .chain(&self.packages)
            .find(|item| item.name == name)
            .map(|item| item.version.clone())
    }
}

async fn maybe_first_line(program: &str, args: &[&str]) -> String {
    match tokio::process::Command::new(program)
        .args(args)
        .output()
        .await
    {
        Ok(output) if output.status.success() => String::from_utf8_lossy(&output.stdout)
            .trim()
            .split('\n')
            .next()
            .unwrap_or_default()
            .to_owned(),
        _ => String::new(),
    }
}

async fn version_fallback(
    known: Option<String>,
    program: &str,
    args: &[&str],
    transform: impl Fn(&str) -> String,
) -> String {
    match known {
        Some(version) if !version.is_empty() => version,
        _ => transform(&maybe_first_line(program, args).await),
    }
}

static BUILD_VERSIONS: OnceCell<ServerBuildVersions> = OnceCell::const_new();

pub async fn get_build_versions(ctx: &Ctx) -> ServerBuildVersions {
    BUILD_VERSIONS
        .get_or_init(|| async {
            let path = &ctx.env.resource_paths.lock_file;
            let lockfile = match tokio::fs::read(path).await {
                Ok(bytes) => serde_json::from_slice::<BuildLockfile>(&bytes).ok(),
                Err(_) => None,
            };
            if lockfile.is_none() {
                tracing::warn!(target: "ServerInfoRepository", "Failed to read {path}");
            }
            let lockfile = lockfile.unwrap_or_default();
            let node_version = std::env::var("NODE_VERSION").ok();
            let (nodejs, ffmpeg, imagemagick, exiftool, vips) = tokio::join!(
                version_fallback(node_version, "node", &["--version"], str::to_owned),
                version_fallback(
                    lockfile.version("ffmpeg"),
                    "ffmpeg",
                    &["-version"],
                    |output| output.replace("ffmpeg version ", ""),
                ),
                version_fallback(
                    lockfile.version("imagemagick"),
                    "magick",
                    &["--version"],
                    |output| output.replace("Version: ImageMagick ", ""),
                ),
                maybe_first_line("exiftool", &["-ver"]),
                version_fallback(
                    lockfile.version("libvips"),
                    "vips",
                    &["--version"],
                    |output| output.trim_start_matches("vips-").to_owned(),
                ),
            );
            ServerBuildVersions {
                nodejs,
                exiftool,
                ffmpeg,
                libvips: vips,
                imagemagick,
            }
        })
        .await
        .clone()
}

pub async fn get_about_info(ctx: &Ctx) -> ApiResult<ServerAboutResponseDto> {
    let version = format!("v{}", semver_string(server_version()));
    let metadata = &ctx.env.build_metadata;
    let versions = get_build_versions(ctx).await;
    let licensed = metadata_repo::get(&ctx.db.api, SystemMetadataKey::License.as_str())
        .await?
        .is_some_and(|value| js_truthy(&value));
    Ok(ServerAboutResponseDto {
        version_url: format!("https://github.com/immich-app/immich/releases/tag/{version}"),
        version,
        licensed,
        build: metadata.build.clone(),
        build_url: metadata.build_url.clone(),
        build_image: metadata.build_image.clone(),
        build_image_url: metadata.build_image_url.clone(),
        repository: metadata.repository.clone(),
        repository_url: metadata.repository_url.clone(),
        source_ref: metadata.source_ref.clone(),
        source_commit: metadata.source_commit.clone(),
        source_url: metadata.source_url.clone(),
        third_party_source_url: metadata.third_party_source_url.clone(),
        third_party_bug_feature_url: metadata.third_party_bug_feature_url.clone(),
        third_party_documentation_url: metadata.third_party_documentation_url.clone(),
        third_party_support_url: metadata.third_party_support_url.clone(),
        nodejs: Some(versions.nodejs),
        ffmpeg: Some(versions.ffmpeg),
        libvips: Some(versions.libvips),
        exiftool: Some(versions.exiftool),
        imagemagick: Some(versions.imagemagick),
    })
}

pub fn decode_node_base64(input: &str) -> Option<Vec<u8>> {
    let mut cleaned: String = input
        .chars()
        .take_while(|c| *c != '=')
        .filter_map(|c| match c {
            '-' => Some('+'),
            '_' => Some('/'),
            c if c.is_ascii_alphanumeric() || c == '+' || c == '/' => Some(c),
            _ => None,
        })
        .collect();
    if cleaned.len() % 4 == 1 {
        cleaned.pop();
    }
    let engine = GeneralPurpose::new(
        &STANDARD,
        GeneralPurposeConfig::new()
            .with_decode_padding_mode(DecodePaddingMode::Indifferent)
            .with_decode_allow_trailing_bits(true),
    );
    engine.decode(cleaned).ok()
}

pub fn verify_sha256(value: &str, encrypted_value: &str, public_key: &str) -> bool {
    let Some(pem) = decode_node_base64(public_key) else {
        return false;
    };
    let Ok(pem) = String::from_utf8(pem) else {
        return false;
    };
    let Ok(key) = RsaPublicKey::from_public_key_pem(pem.trim()) else {
        return false;
    };
    let Some(signature) = decode_node_base64(encrypted_value) else {
        return false;
    };
    let Ok(signature) = Signature::try_from(signature.as_slice()) else {
        return false;
    };
    VerifyingKey::<Sha256>::new(key)
        .verify(value.as_bytes(), &signature)
        .is_ok()
}

async fn send_license_changed(ctx: &Ctx) -> ApiResult<()> {
    let admin_ids = user_repo::get_admin_ids(&ctx.db.api).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: admin_ids,
            changed: vec![
                resource::paths::server_license(),
                resource::paths::server_about(),
            ],
            deleted: Vec::new(),
        },
    );
    Ok(())
}

pub async fn delete_license(ctx: &Ctx) -> ApiResult<()> {
    metadata_repo::delete(&ctx.db.api, SystemMetadataKey::License.as_str()).await?;
    send_license_changed(ctx).await
}

pub async fn get_license(ctx: &Ctx) -> ApiResult<LicenseResponseDto> {
    let license = metadata_repo::get(&ctx.db.api, SystemMetadataKey::License.as_str()).await?;
    let Some(license) = license.filter(js_truthy) else {
        return Err(ApiError::status(StatusCode::NOT_FOUND));
    };
    serde_json::from_value(license).map_err(ApiError::internal)
}

pub async fn set_license(ctx: &Ctx, dto: LicenseKeyDto) -> ApiResult<LicenseResponseDto> {
    if !dto.license_key.starts_with("IMSV-") {
        return Err(ApiError::bad_request("Invalid license key"));
    }
    let public_key = ctx.env.license_public_key.server;
    if !verify_sha256(&dto.license_key, &dto.activation_key, public_key) {
        return Err(ApiError::bad_request("Invalid license key"));
    }
    let activated_at = JsDate::from_utc(Utc::now());
    let data = json!({
        "licenseKey": dto.license_key,
        "activationKey": dto.activation_key,
        "activatedAt": activated_at,
    });
    metadata_repo::set(&ctx.db.api, SystemMetadataKey::License.as_str(), &data).await?;
    send_license_changed(ctx).await?;
    Ok(LicenseResponseDto {
        license_key: dto.license_key,
        activation_key: dto.activation_key,
        activated_at,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use immich_core::env::Env;

    fn server_key(environment: &str) -> &'static str {
        Env::from_vars([("IMMICH_ENV", environment)])
            .map(|env| env.license_public_key.server)
            .unwrap_or_default()
    }

    const LICENSE_KEY: &str = "IMSV-6ECZ-91TE-WZRM-Q7AQ-MBN4-UW48-2CPT-71X9";
    const ACTIVATION_KEY: &str = "4kJUNUWMq13J14zqPFm1NodRcI6MV6DeOGvQNIgrM8Sc9nv669wyEVvFw1Nz4Kb1W7zLWblOtXEQzpRRqC4r4fKjewJxfbpeo9sEsqAVIfl4Ero-Vp1Dg21-sVdDGZEAy2oeTCXAyCT5d1JqrqR6N1qTAm4xOx9ujXQRFYhjRG8uwudw7_Q49pF18Tj5OEv9qCqElxztoNck4i6O_azsmsoOQrLIENIWPh3EynBN3ESpYERdCgXO8MlWeuG14_V1HbNjnJPZDuvYg__YfMzoOEtfm1sCqEaJ2Ww-BaX7yGfuCL4XsuZlCQQNHjfscy_WywVfIZPKCiW8QR74i0cSzQ";

    #[test]
    fn verifies_e2e_license_with_staging_key() {
        let staging = server_key("testing");
        let production = server_key("production");
        assert!(!staging.is_empty());
        assert_ne!(staging, production);
        assert!(verify_sha256(LICENSE_KEY, ACTIVATION_KEY, staging));
        assert!(!verify_sha256(LICENSE_KEY, ACTIVATION_KEY, production));
        assert!(!verify_sha256(
            LICENSE_KEY,
            &format!("invalid{ACTIVATION_KEY}"),
            staging
        ));
    }

    #[test]
    fn human_readable() {
        assert_eq!(as_human_readable(0.0, 1), "0 B");
        assert_eq!(as_human_readable(1023.0, 1), "1023 B");
        assert_eq!(as_human_readable(1024.0, 1), "1.0 KiB");
        assert_eq!(as_human_readable(1536.0 * 1024.0 * 1024.0, 1), "1.5 GiB");
    }

    #[test]
    fn storage_mapping() {
        let mapped = map_storage(DiskUsage {
            available: 400,
            free: 500,
            total: 1000,
        });
        assert_eq!(mapped.disk_usage_percentage, 50.0);
        assert_eq!(mapped.disk_use_raw, 500);
        assert_eq!(mapped.disk_use, "500 B");
    }

    #[test]
    fn memories_upgrade() {
        assert!(needs_new_memories("1.128.5"));
        assert!(needs_new_memories("1.129.0-rc.1"));
        assert!(!needs_new_memories("1.129.0"));
        assert!(!needs_new_memories("2.0.0"));
    }

    #[test]
    fn media_types() {
        let types = get_supported_media_types();
        assert_eq!(types.sidecar, vec![".xmp".to_owned()]);
        assert_eq!(types.video.first().map(String::as_str), Some(".3gp"));
    }
}
