pub mod schema;
pub mod wrapper;

use serde_json::Value;

pub use wrapper::{AbortSignal, ProcessObserver, ResticError, ResticErrorKind};
use wrapper::{Format, Parser, ResticCommand};

use crate::Orchestrator;
use crate::client_headers::restic_user_agent;
use crate::error::{FutoError, FutoResult};
use crate::js;
use crate::repos::config::Placement;

const DEFAULT_WALK_CONCURRENCY: f64 = 64.0;

#[derive(Default)]
pub struct ResticState {
    pub version: tokio::sync::Mutex<Option<Value>>,
}

pub type LogFn = Box<dyn FnMut(&Value) + Send>;

pub fn sampled_log_writer(mut log: LogFn) -> impl FnMut(&Value) + Send {
    let mut last_at: i64 = 0;
    let mut last_percent: f64 = -1.0;
    move |event: &Value| {
        let message_type = js::get_str(event, "message_type").unwrap_or_default();
        if message_type == "verbose_status" {
            return;
        }
        if message_type == "status" {
            let percent = js::get_f64(event, "percent_done").unwrap_or(f64::NAN);
            let now = js::now_ms();
            if percent < 1.0 && now - last_at < 1000 && (percent - last_percent).abs() < 0.01 {
                return;
            }
            last_at = now;
            last_percent = percent;
        }
        log(event);
    }
}

pub fn get_database_backup_file_name(tags: Option<&Value>, tag_name: &str) -> Option<String> {
    let prefix = format!("{tag_name}=");
    tags?
        .as_array()?
        .iter()
        .filter_map(Value::as_str)
        .find(|tag| tag.starts_with(&prefix))
        .map(|tag| tag[prefix.len()..].to_owned())
}

pub struct ExcludeScope {
    pub paths: Vec<String>,
    pub patterns: Vec<String>,
}

pub struct BackupRequest<'a> {
    pub repository: &'a str,
    pub password: &'a str,
    pub placement: &'a Placement,
    pub paths: Vec<String>,
    pub log: Option<LogFn>,
    pub signal: Option<AbortSignal>,
    pub tags: Vec<String>,
    pub parent: Option<String>,
    pub total_known: bool,
    pub exclude_scopes: Vec<ExcludeScope>,
}

pub struct RetentionPolicy {
    pub keep_last: Option<f64>,
    pub keep_within: Option<String>,
    pub keep_within_hourly: Option<String>,
    pub keep_within_daily: Option<String>,
    pub keep_within_weekly: Option<String>,
    pub keep_within_monthly: Option<String>,
    pub keep_within_yearly: Option<String>,
}

impl RetentionPolicy {
    pub fn from_value(value: &Value) -> Self {
        let text = |key: &str| value.get(key).filter(|value| !value.is_null()).map(js::to_string);
        Self {
            keep_last: value.get("keepLast").and_then(Value::as_f64),
            keep_within: text("keepWithin"),
            keep_within_hourly: text("keepWithinHourly"),
            keep_within_daily: text("keepWithinDaily"),
            keep_within_weekly: text("keepWithinWeekly"),
            keep_within_monthly: text("keepWithinMonthly"),
            keep_within_yearly: text("keepWithinYearly"),
        }
    }
}

pub fn features(version: &str) -> (bool, bool) {
    let revision = regex::Regex::new(r"\+futo\.(\d{1,6})(?:\.|$)")
        .ok()
        .and_then(|regex| regex.captures(version))
        .and_then(|captures| captures.get(1))
        .and_then(|value| value.as_str().parse::<u32>().ok());
    let revision = match revision {
        Some(revision) => revision,
        None if version.contains("+futo.") => 1,
        None => 0,
    };
    (revision >= 1, revision >= 2)
}

impl Orchestrator {
    fn cache_dir(&self) -> Option<String> {
        self.config().cache_path.map(|path| path.to_string_lossy().into_owned())
    }

    fn base_command(&self, command: &'static str, label: &str, format: Format, parser: Parser) -> ResticCommand {
        ResticCommand::new(command, format, parser).traced(label, restic_user_agent())
    }

    fn with_repository(
        &self,
        command: ResticCommand,
        connections: i64,
        repository: &str,
        password: &str,
    ) -> ResticCommand {
        command
            .string("option", format!("rest.connections={connections}"))
            .repository(repository)
            .opt_string("cacheDir", self.cache_dir())
            .password(password)
    }

    pub async fn restic_init(&self, repository: &str, password: &str, placement: &Placement) -> FutoResult<()> {
        let options = self.get_restic_options(placement).await?;
        let command = self.base_command("init", "init", Format::Json, Parser::Object(schema::INIT));
        self.with_repository(command, options.connections, repository, password)
            .run()
            .await?;
        Ok(())
    }

    pub async fn restic_backup(&self, request: BackupRequest<'_>) -> FutoResult<Option<Value>> {
        let options = self.get_restic_options(request.placement).await?;
        let walk_concurrency = self.walk_concurrency().await;
        let scopes: Vec<&ExcludeScope> = request.exclude_scopes.iter().filter(|scope| !scope.paths.is_empty()).collect();
        let scoped = if scopes.iter().any(|scope| !scope.patterns.is_empty()) {
            scopes
                .iter()
                .map(|scope| serde_json::json!({ "paths": scope.paths, "patterns": scope.patterns }))
                .collect()
        } else {
            Vec::new()
        };
        let mut command = self
            .base_command("backup", "backup", Format::JsonLinesNoLog, Parser::Union(schema::BACKUP_MESSAGE))
            .string("option", format!("rest.connections={}", options.connections))
            .number("packSize", options.pack_size_mib)
            .repository(request.repository)
            .opt_string("cacheDir", self.cache_dir())
            .password(request.password)
            .list("tag", request.tags)
            .string("groupBy", "paths")
            .opt_string("parent", request.parent)
            .number("walkConcurrency", walk_concurrency)
            .flag("noScan", request.total_known && walk_concurrency.unwrap_or(1.0) > 1.0)
            .trailing(request.paths)
            .flag("excludeCaches", true)
            .json_list("iexcludeScopedGlob", scoped)
            .signal(request.signal);
        if let Some(log) = request.log {
            let mut writer = sampled_log_writer(log);
            command = command.on_event(move |event| writer(event));
        }
        Ok(match command.run().await? {
            wrapper::ResticOutput::Last(last) => last,
            other => Some(other.into_value()),
        })
    }

    pub async fn walk_concurrency(&self) -> Option<f64> {
        if let Some(configured) = self.config().restic_walk_concurrency {
            return Some(f64::from(configured));
        }
        let futo_build = self
            .restic_version()
            .await
            .ok()
            .and_then(|info| js::get_str(&info, "version").map(|version| version.contains("+futo.")))
            .unwrap_or(false);
        futo_build.then_some(DEFAULT_WALK_CONCURRENCY)
    }

    pub async fn supports_scoped_excludes(&self) -> bool {
        self.restic_version()
            .await
            .ok()
            .and_then(|info| js::get_str(&info, "version").map(|version| features(version).1))
            .unwrap_or(false)
    }

    pub async fn restic_is_available(&self) -> bool {
        match self.restic_version().await {
            Ok(_) => true,
            Err(error) => !error.is_restic_not_found(),
        }
    }

    pub async fn restic_version(&self) -> FutoResult<Value> {
        let mut cached = self.restic.version.lock().await;
        if let Some(version) = cached.as_ref() {
            return Ok(version.clone());
        }
        let output = ResticCommand::new("version", Format::Json, Parser::Object(schema::VERSION))
            .run()
            .await?
            .into_value();
        *cached = Some(output.clone());
        Ok(output)
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn restic_restore(
        &self,
        repository: &str,
        password: &str,
        placement: &Placement,
        snapshot_id: &str,
        include: Option<Vec<String>>,
        target: Option<String>,
        log: Option<LogFn>,
        signal: Option<AbortSignal>,
    ) -> FutoResult<Option<Value>> {
        let options = self.get_restic_options(placement).await?;
        let command = self.base_command("restore", "restore", Format::JsonLinesNoLog, Parser::Union(schema::RESTORE_MESSAGE));
        let mut command = self
            .with_repository(command, options.connections, repository, password)
            .trailing([snapshot_id.to_owned()])
            .list("target", vec![target.unwrap_or_else(|| "/".to_owned())])
            .signal(signal);
        if let Some(log) = log {
            let mut writer = sampled_log_writer(log);
            command = command.on_event(move |event| writer(event));
        }
        if let Some(include) = include {
            command = command.list("include", include);
        }
        Ok(match command.run().await? {
            wrapper::ResticOutput::Last(last) => last,
            other => Some(other.into_value()),
        })
    }

    pub async fn restic_ls(
        &self,
        repository: &str,
        password: &str,
        placement: &Placement,
        snapshot_id: &str,
        path: &str,
    ) -> FutoResult<Vec<Value>> {
        let options = self.get_restic_options(placement).await?;
        let command = self.base_command("ls", "ls", Format::JsonLines, Parser::Union(schema::LS_MESSAGE));
        let output = self
            .with_repository(command, options.connections, repository, password)
            .trailing([snapshot_id.to_owned(), path.to_owned()])
            .flag("noLock", true)
            .run()
            .await?;
        Ok(match output.into_value() {
            Value::Array(items) => items,
            _ => Vec::new(),
        })
    }

    pub async fn restic_stats(
        &self,
        repository: &str,
        password: &str,
        placement: &Placement,
        signal: Option<AbortSignal>,
    ) -> FutoResult<Option<Value>> {
        let options = self.get_restic_options(placement).await?;
        let command = self
            .base_command("stats", "stats", Format::JsonLinesNoLog, Parser::Object(schema::RAW_DATA))
            .filter(|line| !regex::Regex::new(r"^\[[\d:]+\]").is_ok_and(|regex| regex.is_match(line)));
        let output = self
            .with_repository(command, options.connections, repository, password)
            .signal(signal)
            .trailing(["--mode".to_owned(), "raw-data".to_owned()])
            .run()
            .await?;
        Ok(match output {
            wrapper::ResticOutput::Last(last) => last,
            other => Some(other.into_value()),
        })
    }

    pub async fn restic_snapshots(&self, repository: &str, password: &str, placement: &Placement) -> FutoResult<Vec<Value>> {
        let options = self.get_restic_options(placement).await?;
        let output = self
            .base_command("snapshots", "snapshots", Format::Json, Parser::Array(schema::SNAPSHOT))
            .string("option", format!("rest.connections={}", options.connections))
            .flag("noLock", true)
            .repository(repository)
            .opt_string("cacheDir", self.cache_dir())
            .password(password)
            .run()
            .await?;
        Ok(match output.into_value() {
            Value::Array(items) => items,
            _ => Vec::new(),
        })
    }

    pub async fn restic_snapshot(
        &self,
        repository: &str,
        password: &str,
        placement: &Placement,
        snapshot_id: &str,
        signal: Option<AbortSignal>,
    ) -> FutoResult<Vec<Value>> {
        let options = self.get_restic_options(placement).await?;
        let output = self
            .base_command("snapshots", "snapshots", Format::Json, Parser::Array(schema::SNAPSHOT))
            .string("option", format!("rest.connections={}", options.connections))
            .flag("noLock", true)
            .repository(repository)
            .opt_string("cacheDir", self.cache_dir())
            .password(password)
            .trailing([snapshot_id.to_owned()])
            .signal(signal)
            .run()
            .await?;
        Ok(match output.into_value() {
            Value::Array(items) => items,
            _ => Vec::new(),
        })
    }

    pub async fn restic_forget(
        &self,
        repository: &str,
        password: &str,
        placement: &Placement,
        snapshot_id: &str,
        prune: bool,
        signal: Option<AbortSignal>,
    ) -> FutoResult<()> {
        let options = self.get_restic_options(placement).await?;
        let command = self
            .base_command("forget", "forget", Format::None, Parser::Raw)
            .filter(|line| line.starts_with("[{"));
        self.with_repository(command, options.connections, repository, password)
            .trailing([snapshot_id.to_owned()])
            .flag("prune", prune)
            .signal(signal)
            .run()
            .await?;
        Ok(())
    }

    pub async fn restic_forget_by_policy(
        &self,
        repository: &str,
        password: &str,
        placement: &Placement,
        policy: &RetentionPolicy,
        signal: Option<AbortSignal>,
    ) -> FutoResult<Option<Value>> {
        let options = self.get_restic_options(placement).await?;
        let command = self
            .base_command("forget", "forget", Format::JsonLinesNoLog, Parser::Array(schema::FORGET_GROUP))
            .filter(|line| line.starts_with("[{"));
        let output = self
            .with_repository(command, options.connections, repository, password)
            .signal(signal)
            .string("groupBy", "paths")
            .number("keepLast", policy.keep_last)
            .opt_string("keepWithin", policy.keep_within.clone())
            .opt_string("keepWithinHourly", policy.keep_within_hourly.clone())
            .opt_string("keepWithinDaily", policy.keep_within_daily.clone())
            .opt_string("keepWithinWeekly", policy.keep_within_weekly.clone())
            .opt_string("keepWithinMonthly", policy.keep_within_monthly.clone())
            .opt_string("keepWithinYearly", policy.keep_within_yearly.clone())
            .run()
            .await?;
        Ok(match output {
            wrapper::ResticOutput::Last(last) => last,
            other => Some(other.into_value()),
        })
    }

    pub async fn restic_prune(
        &self,
        repository: &str,
        password: &str,
        placement: &Placement,
        signal: Option<AbortSignal>,
    ) -> FutoResult<String> {
        let options = self.get_restic_options(placement).await?;
        let output = self
            .base_command("prune", "prune", Format::Str, Parser::Raw)
            .string("option", format!("rest.connections={}", options.connections))
            .number("packSize", options.pack_size_mib)
            .repository(repository)
            .opt_string("cacheDir", self.cache_dir())
            .password(password)
            .signal(signal)
            .run()
            .await?;
        Ok(match output {
            wrapper::ResticOutput::Text(text) => text,
            _ => String::new(),
        })
    }

    pub async fn restic_key_list(&self, repository: &str, password: &str, placement: &Placement) -> FutoResult<Vec<Value>> {
        let options = self.get_restic_options(placement).await?;
        let command = self
            .base_command("list", "key list", Format::Json, Parser::Array(schema::KEY))
            .prefixed("key");
        let output = self
            .with_repository(command, options.connections, repository, password)
            .run()
            .await?;
        Ok(match output.into_value() {
            Value::Array(items) => items,
            _ => Vec::new(),
        })
    }

    pub async fn restic_unlock_all(&self, repository: &str, password: &str, placement: &Placement) -> FutoResult<()> {
        let options = self.get_restic_options(placement).await?;
        self.base_command("unlock", "unlock", Format::None, Parser::Raw)
            .string("option", format!("rest.connections={}", options.connections))
            .flag("removeAll", true)
            .repository(repository)
            .opt_string("cacheDir", self.cache_dir())
            .password(password)
            .run()
            .await?;
        Ok(())
    }
}

pub fn is_restic_error(error: &FutoError, kind: ResticErrorKind) -> bool {
    matches!(error, FutoError::Restic(restic) if restic.kind == kind)
}
