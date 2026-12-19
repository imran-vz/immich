pub mod cron;
pub mod fields;
pub mod refine;
pub mod resolve;

use std::collections::BTreeMap;
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, OnceLock, RwLock};

use immich_core::enums::{ConfigVisibility, LogLevel, SystemMetadataKey};
use immich_core::env::Env;
use immich_core::error::{ApiError, ApiResult};
use immich_db::Db;
use immich_db::repos::{system_metadata as metadata_repo, user as user_repo};
use immich_openapi::{
    AdminConfigDto, AdminConfigFieldDto, AdminConfigFieldSourceDto, ConfigSource,
    SystemConfigTemplateStorageOptionDto,
};
use serde_json::{Map, Value};
use tokio::sync::{Mutex, broadcast};

use crate::ctx::Ctx;
use crate::resource::{self, ResourceEvent};
use crate::websocket::ClientEvent;
use fields::{FIELDS, get_path, set_path};
use resolve::{ConfigFile, LOG_TARGET};

static DEFAULTS: LazyLock<Arc<Value>> = LazyLock::new(|| {
    Arc::new(serde_json::from_str(include_str!("defaults.json")).unwrap_or(Value::Null))
});

static DEFAULT_CONFIG: LazyLock<Arc<ResolvedConfig>> = LazyLock::new(|| {
    let value = resolve::ordered(&DEFAULTS);
    let dto = serde_json::from_value(value.clone()).ok();
    let sources = FIELDS
        .iter()
        .map(|field| {
            vec![AdminConfigFieldSourceDto {
                source: ConfigSource::Default,
                value: get_path(&value, field.key())
                    .cloned()
                    .unwrap_or(Value::Null),
            }]
        })
        .collect();
    Arc::new(ResolvedConfig::new(value, dto, sources))
});

pub fn defaults() -> Arc<Value> {
    DEFAULTS.clone()
}

pub fn default_config() -> Arc<SystemConfig> {
    DEFAULT_CONFIG.config.clone()
}

#[derive(Debug)]
pub struct SystemConfig {
    pub value: Arc<Value>,
    pub dto: Arc<AdminConfigDto>,
}

impl SystemConfig {
    pub fn get(&self, key: &str) -> Option<&Value> {
        get_path(&self.value, key)
    }

    pub fn bool(&self, key: &str) -> bool {
        self.get(key).and_then(Value::as_bool).unwrap_or(false)
    }

    pub fn str(&self, key: &str) -> &str {
        self.get(key).and_then(Value::as_str).unwrap_or_default()
    }

    pub fn i64(&self, key: &str) -> i64 {
        self.get(key).and_then(Value::as_i64).unwrap_or_default()
    }
}

#[derive(Debug)]
pub struct ResolvedConfig {
    pub config: Arc<SystemConfig>,
    pub sources: Vec<Vec<AdminConfigFieldSourceDto>>,
}

impl ResolvedConfig {
    fn new(
        value: Value,
        dto: Option<AdminConfigDto>,
        sources: Vec<Vec<AdminConfigFieldSourceDto>>,
    ) -> Self {
        let dto = match dto {
            Some(dto) => Arc::new(dto),
            None => DEFAULT_CONFIG.config.dto.clone(),
        };
        Self {
            config: Arc::new(SystemConfig {
                value: Arc::new(value),
                dto,
            }),
            sources,
        }
    }

    pub fn is_locked(&self, index: usize) -> bool {
        self.sources
            .get(index)
            .and_then(|sources| sources.last())
            .is_some_and(|last| {
                !matches!(last.source, ConfigSource::Default | ConfigSource::Database)
            })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigEventKind {
    Init,
    Update,
}

#[derive(Debug, Clone)]
pub struct ConfigEvent {
    pub kind: ConfigEventKind,
    pub old_config: Option<Arc<SystemConfig>>,
    pub new_config: Arc<SystemConfig>,
}

pub struct ConfigValidateArgs<'a> {
    pub new_config: &'a AdminConfigDto,
    pub new_value: &'a Value,
    pub old_config: &'a SystemConfig,
}

pub type ConfigValidator = Arc<dyn Fn(&ConfigValidateArgs<'_>) -> Result<(), String> + Send + Sync>;

pub type ConfigValidationFuture<'a> =
    std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'a>>;

pub type AsyncConfigValidator =
    Arc<dyn for<'a> Fn(&'a ConfigValidateArgs<'a>) -> ConfigValidationFuture<'a> + Send + Sync>;

#[derive(Clone)]
enum ValidatorFn {
    Sync(ConfigValidator),
    Async(AsyncConfigValidator),
}

#[derive(Clone)]
struct ValidatorEntry {
    label: String,
    priority: i32,
    validator: ValidatorFn,
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("{0}")]
    Invalid(String),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    #[error("{0}")]
    File(String),
}

impl From<ConfigError> for ApiError {
    fn from(error: ConfigError) -> Self {
        ApiError::internal(error)
    }
}

#[derive(Debug, Clone)]
struct Binding {
    db: Db,
    config_file: Option<String>,
    overrides: BTreeMap<String, String>,
}

const EVENT_CAPACITY: usize = 64;

pub struct SystemConfigProvider {
    binding: OnceLock<Binding>,
    build_lock: Mutex<()>,
    cache: RwLock<Option<Arc<ResolvedConfig>>>,
    generation: AtomicU64,
    events: OnceLock<broadcast::Sender<ConfigEvent>>,
    validators: RwLock<Vec<ValidatorEntry>>,
}

#[allow(non_upper_case_globals, clippy::declare_interior_mutable_const)]
pub const SystemConfigProvider: SystemConfigProvider = SystemConfigProvider::new();

impl fmt::Debug for SystemConfigProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SystemConfigProvider")
            .field("bound", &self.binding.get().is_some())
            .field("generation", &self.generation.load(Ordering::Relaxed))
            .finish()
    }
}

impl Default for SystemConfigProvider {
    fn default() -> Self {
        Self::new()
    }
}

async fn read_config_file(path: &str) -> Result<ConfigFile, ConfigError> {
    let result = match tokio::fs::read_to_string(path).await {
        Ok(text) => resolve::parse_file(&text),
        Err(error) => Err(format!("Error: {error}")),
    };
    match result {
        Ok(content) => Ok(ConfigFile {
            path: path.to_owned(),
            content,
        }),
        Err(error) => {
            tracing::error!(target: LOG_TARGET, "Unable to load configuration file: {path}");
            tracing::error!(target: LOG_TARGET, "{error}");
            Err(ConfigError::File(error))
        }
    }
}

impl SystemConfigProvider {
    pub const fn new() -> Self {
        Self {
            binding: OnceLock::new(),
            build_lock: Mutex::const_new(()),
            cache: RwLock::new(None),
            generation: AtomicU64::new(0),
            events: OnceLock::new(),
            validators: RwLock::new(Vec::new()),
        }
    }

    pub fn bind(&self, db: Db, env: &Env) {
        let _ = self.binding.set(Binding {
            db,
            config_file: env.config_file.clone().filter(|path| !path.is_empty()),
            overrides: env.config_overrides.clone(),
        });
    }

    pub fn is_bound(&self) -> bool {
        self.binding.get().is_some()
    }

    fn cached(&self) -> Option<Arc<ResolvedConfig>> {
        self.cache.read().ok().and_then(|cache| cache.clone())
    }

    fn store(&self, resolved: Arc<ResolvedConfig>) {
        if let Ok(mut cache) = self.cache.write() {
            *cache = Some(resolved);
        }
        self.generation.fetch_add(1, Ordering::SeqCst);
    }

    pub fn clear_cache(&self) {
        if let Ok(mut cache) = self.cache.write() {
            *cache = None;
        }
    }

    async fn build(&self, binding: &Binding) -> Result<ResolvedConfig, ConfigError> {
        let database =
            metadata_repo::get(&binding.db.api, SystemMetadataKey::SystemConfig.as_str()).await?;
        let file = match &binding.config_file {
            Some(path) => Some(read_config_file(path).await?),
            None => None,
        };
        let built = resolve::build(
            &DEFAULTS,
            database.as_ref(),
            file.as_ref(),
            &binding.overrides,
        )
        .map_err(ConfigError::Invalid)?;
        Ok(ResolvedConfig::new(built.value, built.dto, built.sources))
    }

    pub async fn resolve(&self, with_cache: bool) -> Result<Arc<ResolvedConfig>, ConfigError> {
        let Some(binding) = self.binding.get() else {
            return Ok(DEFAULT_CONFIG.clone());
        };
        if with_cache && let Some(cached) = self.cached() {
            return Ok(cached);
        }
        let generation = self.generation.load(Ordering::SeqCst);
        let _guard = self.build_lock.lock().await;
        if generation != self.generation.load(Ordering::SeqCst)
            && let Some(cached) = self.cached()
        {
            return Ok(cached);
        }
        let resolved = Arc::new(self.build(binding).await?);
        self.store(resolved.clone());
        Ok(resolved)
    }

    pub async fn config(&self) -> Arc<SystemConfig> {
        match self.resolve(true).await {
            Ok(resolved) => resolved.config.clone(),
            Err(error) => {
                tracing::error!(target: LOG_TARGET, "Unable to load system config: {error}");
                self.cached()
                    .map(|resolved| resolved.config.clone())
                    .unwrap_or_else(default_config)
            }
        }
    }

    pub async fn config_uncached(&self) -> Result<Arc<SystemConfig>, ConfigError> {
        Ok(self.resolve(false).await?.config.clone())
    }

    pub async fn get(&self) -> Arc<Value> {
        self.config().await.value.clone()
    }

    pub async fn get_uncached(&self) -> Arc<Value> {
        match self.config_uncached().await {
            Ok(config) => config.value.clone(),
            Err(error) => {
                tracing::error!(target: LOG_TARGET, "Unable to load system config: {error}");
                self.get().await
            }
        }
    }

    pub async fn custom_css(&self) -> String {
        self.get_uncached()
            .await
            .pointer("/theme/customCss")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    }

    fn sender(&self) -> &broadcast::Sender<ConfigEvent> {
        self.events
            .get_or_init(|| broadcast::channel(EVENT_CAPACITY).0)
    }

    pub fn subscribe(&self) -> broadcast::Receiver<ConfigEvent> {
        self.sender().subscribe()
    }

    pub fn emit(&self, event: ConfigEvent) {
        let _ = self.sender().send(event);
    }

    pub fn add_validator(&self, label: impl Into<String>, validator: ConfigValidator) {
        self.insert_validator(label.into(), 0, ValidatorFn::Sync(validator));
    }

    pub fn add_async_validator(
        &self,
        label: impl Into<String>,
        priority: i32,
        validator: AsyncConfigValidator,
    ) {
        self.insert_validator(label.into(), priority, ValidatorFn::Async(validator));
    }

    fn insert_validator(&self, label: String, priority: i32, validator: ValidatorFn) {
        if let Ok(mut validators) = self.validators.write() {
            validators.retain(|entry| entry.label != label);
            let position = validators.partition_point(|entry| entry.priority <= priority);
            validators.insert(
                position,
                ValidatorEntry {
                    label,
                    priority,
                    validator,
                },
            );
        }
    }

    async fn validate(&self, args: &ConfigValidateArgs<'_>) -> Result<(), String> {
        let validators: Vec<ValidatorEntry> = self
            .validators
            .read()
            .map(|items| items.clone())
            .unwrap_or_default();
        for entry in validators {
            match entry.validator {
                ValidatorFn::Sync(validator) => validator(args)?,
                ValidatorFn::Async(validator) => validator(args).await?,
            }
        }
        Ok(())
    }

    async fn update(&self, new_config: &Value) -> Result<Arc<ResolvedConfig>, ConfigError> {
        let Some(binding) = self.binding.get() else {
            return Ok(DEFAULT_CONFIG.clone());
        };
        let resolved = self.resolve(false).await?;
        let defaults = &*DEFAULTS;
        let mut partial = Value::Object(Map::new());
        for (index, field) in FIELDS.iter().enumerate() {
            if resolved.is_locked(index) {
                let database = resolved.sources.get(index).and_then(|sources| {
                    sources
                        .iter()
                        .find(|source| source.source == ConfigSource::Database)
                });
                if let Some(database) = database {
                    set_path(&mut partial, field.key(), database.value.clone());
                }
                continue;
            }
            let Some(value) = get_path(new_config, field.key()) else {
                continue;
            };
            let is_empty = value.is_null() || value.as_str() == Some("");
            let equal =
                get_path(defaults, field.key()).is_some_and(|default| js_equal(value, default));
            if is_empty || equal {
                continue;
            }
            set_path(&mut partial, field.key(), value.clone());
        }
        metadata_repo::set(
            &binding.db.api,
            SystemMetadataKey::SystemConfig.as_str(),
            &partial,
        )
        .await?;
        self.resolve(false).await
    }
}

pub fn js_equal(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| js_equal(a, b))
        }
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len()
                && a.iter()
                    .all(|(key, value)| b.get(key).is_some_and(|other| js_equal(value, other)))
        }
        (a, b) => a == b,
    }
}

fn normalize_numbers(value: Value) -> Value {
    match value {
        Value::Number(number) => match number.as_f64() {
            Some(float) if !number.is_i64() && !number.is_u64() => {
                immich_openapi::js::number_value(float)
            }
            _ => Value::Number(number),
        },
        Value::Array(items) => Value::Array(items.into_iter().map(normalize_numbers).collect()),
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(key, value)| (key, normalize_numbers(value)))
                .collect(),
        ),
        other => other,
    }
}

pub fn dto_to_value(dto: &AdminConfigDto) -> ApiResult<Value> {
    let mut value = normalize_numbers(serde_json::to_value(dto).map_err(ApiError::internal)?);
    for field in FIELDS.iter() {
        if get_path(&value, field.key()).is_none()
            && let Some(default) = &field.schema_default
        {
            set_path(&mut value, field.key(), default.clone());
        }
    }
    Ok(value)
}

pub fn provider(ctx: &Ctx) -> &SystemConfigProvider {
    if !ctx.config.is_bound() {
        ctx.config.bind(ctx.db.clone(), &ctx.env);
    }
    &ctx.config
}

pub async fn get_config(ctx: &Ctx, with_cache: bool) -> ApiResult<Arc<SystemConfig>> {
    let resolved = provider(ctx).resolve(with_cache).await?;
    Ok(resolved.config.clone())
}

fn is_visible(property: ConfigVisibility, visibility: ConfigVisibility) -> bool {
    let rank = |value: ConfigVisibility| match value {
        ConfigVisibility::Public => 0,
        ConfigVisibility::User => 1,
        ConfigVisibility::Admin => 2,
    };
    rank(property) <= rank(visibility)
}

pub fn project(config: &Value, visibility: ConfigVisibility) -> Value {
    let mut out = Value::Object(Map::new());
    for field in FIELDS.iter() {
        if !is_visible(field.spec.visibility, visibility) {
            continue;
        }
        if let Some(value) = get_path(config, field.key()) {
            set_path(&mut out, field.key(), value.clone());
        }
    }
    out
}

pub async fn on_bootstrap(ctx: &Ctx) -> ApiResult<()> {
    for item in &ctx.env.deprecated_config_variables {
        tracing::warn!(target: LOG_TARGET, "{} is deprecated, use {} instead", item.name, item.replacement);
    }
    let config = get_config(ctx, false).await?;
    on_config_init(ctx, &config);
    ctx.config.emit(ConfigEvent {
        kind: ConfigEventKind::Init,
        old_config: None,
        new_config: config,
    });
    Ok(())
}

pub fn on_config_init(ctx: &Ctx, config: &SystemConfig) {
    let enabled = config.bool("logging.enabled");
    let level = config.str("logging.level");
    let parsed = if enabled {
        level.parse::<LogLevel>().ok()
    } else {
        None
    };
    if let Some(log) = &ctx.log
        && let Err(error) = log.set_level(parsed)
    {
        tracing::warn!(target: LOG_TARGET, "Unable to set log level: {error}");
    }
    let shown = if enabled { level } else { "false" };
    let origin = if ctx.env.log_level.is_some() {
        "(set via IMMICH_CONFIG_LOGGING_LEVEL)"
    } else {
        "(set via system config)"
    };
    tracing::info!(target: LOG_TARGET, "LogLevel={shown} {origin}");
}

pub async fn get_admin_config(ctx: &Ctx) -> ApiResult<Value> {
    Ok(get_config(ctx, false).await?.value.as_ref().clone())
}

pub fn get_admin_config_defaults() -> Value {
    DEFAULTS.as_ref().clone()
}

pub async fn get_admin_config_fields(ctx: &Ctx) -> ApiResult<Vec<AdminConfigFieldDto>> {
    let resolved = provider(ctx).resolve(false).await?;
    Ok(FIELDS
        .iter()
        .enumerate()
        .map(|(index, field)| AdminConfigFieldDto {
            key: field.key().to_owned(),
            env_name: field.env_name.clone(),
            value: resolved
                .config
                .get(field.key())
                .cloned()
                .unwrap_or(Value::Null),
            sources: resolved.sources.get(index).cloned().unwrap_or_default(),
            is_editable: !resolved.is_locked(index),
        })
        .collect())
}

pub async fn get_user_config(ctx: &Ctx) -> ApiResult<Value> {
    let config = get_config(ctx, false).await?;
    Ok(project(&config.value, ConfigVisibility::User))
}

pub fn get_user_config_defaults() -> Value {
    project(&DEFAULTS, ConfigVisibility::User)
}

pub async fn get_public_config(ctx: &Ctx) -> ApiResult<Value> {
    let config = get_config(ctx, false).await?;
    Ok(project(&config.value, ConfigVisibility::Public))
}

pub fn get_public_config_defaults() -> Value {
    project(&DEFAULTS, ConfigVisibility::Public)
}

pub async fn update_admin_config(ctx: &Ctx, dto: AdminConfigDto) -> ApiResult<Value> {
    let new_value = dto_to_value(&dto)?;
    let issues = refine::uncovered_issues(&new_value);
    if !issues.is_empty() {
        return Err(ApiError::validation(issues));
    }

    let provider = provider(ctx);
    let old = provider.resolve(false).await?;
    let locked: Vec<&str> = FIELDS
        .iter()
        .enumerate()
        .filter(|(index, field)| {
            old.is_locked(*index)
                && !match (
                    get_path(&new_value, field.key()),
                    old.config.get(field.key()),
                ) {
                    (Some(a), Some(b)) => js_equal(a, b),
                    (None, None) => true,
                    _ => false,
                }
        })
        .map(|(_, field)| field.key())
        .collect();
    if !locked.is_empty() {
        return Err(ApiError::bad_request(format!(
            "Cannot update properties set by the config file or an environment variable: {}",
            locked.join(", ")
        )));
    }

    let args = ConfigValidateArgs {
        new_config: &dto,
        new_value: &new_value,
        old_config: &old.config,
    };
    if let Err(error) = provider.validate(&args).await {
        tracing::warn!(target: LOG_TARGET, "Unable to save system config due to a validation error: {error}");
        return Err(ApiError::bad_request(error));
    }

    let updated = provider.update(&new_value).await?;
    let admin_ids = user_repo::get_admin_ids(&ctx.db.api).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: admin_ids,
            changed: vec![resource::paths::admin_config()],
            deleted: Vec::new(),
        },
    );

    let new_config = updated.config.clone();
    on_config_update(ctx, old.config.clone(), new_config.clone());
    Ok(new_config.value.as_ref().clone())
}

pub fn on_config_update(ctx: &Ctx, old_config: Arc<SystemConfig>, new_config: Arc<SystemConfig>) {
    on_config_init(ctx, &new_config);
    ctx.ws.client_broadcast(ClientEvent::OnConfigUpdate);
    ctx.config.emit(ConfigEvent {
        kind: ConfigEventKind::Update,
        old_config: Some(old_config),
        new_config,
    });
}

pub async fn get_custom_css(ctx: &Ctx) -> ApiResult<String> {
    let config = get_config(ctx, false).await?;
    Ok(config.str("theme.customCss").to_owned())
}

const STORAGE_PRESETS: &[&str] = &[
    "{{y}}/{{y}}-{{MM}}-{{dd}}/{{filename}}",
    "{{y}}/{{MM}}-{{dd}}/{{filename}}",
    "{{y}}/{{MMMM}}-{{dd}}/{{filename}}",
    "{{y}}/{{MM}}/{{filename}}",
    "{{y}}/{{#if album}}{{album}}{{else}}Other/{{MM}}{{/if}}/{{filename}}",
    "{{#if album}}{{album-startDate-y}}/{{album}}{{else}}{{y}}/Other/{{MM}}{{/if}}/{{filename}}",
    "{{y}}/{{MMM}}/{{filename}}",
    "{{y}}/{{MMMM}}/{{filename}}",
    "{{y}}/{{MM}}/{{dd}}/{{filename}}",
    "{{y}}/{{MMMM}}/{{dd}}/{{filename}}",
    "{{y}}/{{y}}-{{MM}}/{{y}}-{{MM}}-{{dd}}/{{filename}}",
    "{{y}}-{{MM}}-{{dd}}/{{filename}}",
    "{{y}}-{{MMM}}-{{dd}}/{{filename}}",
    "{{y}}-{{MMMM}}-{{dd}}/{{filename}}",
    "{{y}}/{{y}}-{{MM}}/{{filename}}",
    "{{y}}/{{y}}-{{WW}}/{{filename}}",
    "{{y}}/{{y}}-{{MM}}-{{dd}}/{{assetId}}",
    "{{y}}/{{y}}-{{MM}}/{{assetId}}",
    "{{y}}/{{y}}-{{WW}}/{{assetId}}",
    "{{album}}/{{filename}}",
    "{{make}}/{{model}}/{{lensModel}}/{{filename}}",
];

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

pub fn get_storage_template_options() -> SystemConfigTemplateStorageOptionDto {
    SystemConfigTemplateStorageOptionDto {
        second_options: strings(&["s", "ss", "SSS"]),
        minute_options: strings(&["m", "mm"]),
        day_options: strings(&["d", "dd"]),
        week_options: strings(&["W", "WW"]),
        hour_options: strings(&["h", "hh", "H", "HH"]),
        year_options: strings(&["y", "yy"]),
        month_options: strings(&["M", "MM", "MMM", "MMMM"]),
        preset_options: strings(STORAGE_PRESETS),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn unbound_provider_serves_defaults() {
        let provider = SystemConfigProvider::new();
        let config = provider.get().await;
        assert_eq!(
            config.pointer("/passwordLogin/enabled"),
            Some(&Value::Bool(true))
        );
        assert_eq!(provider.custom_css().await, "");
        assert!(!provider.is_bound());
    }

    #[test]
    fn projections() {
        let public = get_public_config_defaults();
        assert_eq!(
            public,
            serde_json::json!({
                "ffmpeg": { "realtime": { "enabled": false } },
                "map": {
                    "enabled": true,
                    "lightStyle": "https://tiles.immich.cloud/v1/style/light.json",
                    "darkStyle": "https://tiles.immich.cloud/v1/style/dark.json"
                },
                "oauth": { "autoLaunch": false, "buttonText": "Login with OAuth", "enabled": false },
                "passkey": { "enabled": true },
                "passwordLogin": { "enabled": true },
                "server": { "loginPageMessage": "" }
            })
        );
        let user = get_user_config_defaults();
        assert_eq!(
            user.pointer("/image"),
            Some(&serde_json::json!({
                "thumbnail": { "size": 360 },
                "preview": { "size": 1440 },
                "fullsize": { "enabled": false }
            }))
        );
        assert!(user.pointer("/oauth/clientSecret").is_none());
        assert!(user.pointer("/job").is_none());
        assert!(serde_json::from_value::<immich_openapi::UserConfigDto>(user).is_ok());
        assert!(serde_json::from_value::<immich_openapi::PublicConfigDto>(public).is_ok());
    }

    #[test]
    fn dto_round_trip_is_stable() {
        let dto = default_config().dto.clone();
        let value = dto_to_value(&dto).ok();
        assert!(value.is_some_and(|value| js_equal(&value, &DEFAULTS)));
    }
}
