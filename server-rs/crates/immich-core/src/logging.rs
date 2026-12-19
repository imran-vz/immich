use std::fmt::{self, Write as _};
use std::sync::{Arc, RwLock};

use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id};
use tracing::subscriber::Interest;
use tracing::{Event, Level, Metadata, Subscriber};
use tracing_subscriber::fmt::format::Writer;
use tracing_subscriber::fmt::writer::MakeWriterExt;
use tracing_subscriber::fmt::{FmtContext, FormatEvent, FormatFields};
use tracing_subscriber::layer::{Context, Layered, SubscriberExt};
use tracing_subscriber::registry::LookupSpan;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{Layer, Registry, reload};

use crate::enums::{LogFormat, LogLevel};
use crate::env::Env;

pub const FATAL_FIELD: &str = "fatal";
pub const CORRELATION_ID_FIELD: &str = "correlation_id";
pub const DEFAULT_LOG_LEVEL: LogLevel = LogLevel::Log;

static APP_NAME: RwLock<Option<String>> = RwLock::new(None);

#[macro_export]
macro_rules! fatal {
    (target: $target:expr, $($arg:tt)+) => {
        $crate::logging::reexport::error!(target: $target, fatal = true, $($arg)+)
    };
    ($($arg:tt)+) => {
        $crate::logging::reexport::error!(fatal = true, $($arg)+)
    };
}

#[macro_export]
macro_rules! verbose {
    ($($arg:tt)+) => {
        $crate::logging::reexport::trace!($($arg)+)
    };
}

pub mod reexport {
    pub use tracing::{error, trace};
}

#[derive(Debug, thiserror::Error)]
pub enum LoggingError {
    #[error("failed to install the global logger: {0}")]
    Init(#[from] tracing_subscriber::util::TryInitError),
    #[error("failed to change the log level: {0}")]
    Reload(#[from] reload::Error),
}

pub fn set_app_name(name: &str) {
    let mut chars = name.chars();
    let capitalized = match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    };
    if let Ok(mut guard) = APP_NAME.write() {
        *guard = Some(capitalized);
    }
}

fn app_name() -> Option<String> {
    APP_NAME.read().ok().and_then(|guard| guard.clone())
}

pub fn tracing_level(level: LogLevel) -> Level {
    match level {
        LogLevel::Verbose => Level::TRACE,
        LogLevel::Debug => Level::DEBUG,
        LogLevel::Log => Level::INFO,
        LogLevel::Warn => Level::WARN,
        LogLevel::Error | LogLevel::Fatal => Level::ERROR,
    }
}

fn is_fatal(metadata: &Metadata<'_>) -> bool {
    metadata.fields().field(FATAL_FIELD).is_some()
}

fn event_log_level(metadata: &Metadata<'_>) -> LogLevel {
    match *metadata.level() {
        Level::TRACE => LogLevel::Verbose,
        Level::DEBUG => LogLevel::Debug,
        Level::INFO => LogLevel::Log,
        Level::WARN => LogLevel::Warn,
        Level::ERROR if is_fatal(metadata) => LogLevel::Fatal,
        Level::ERROR => LogLevel::Error,
    }
}

fn is_immich_target(target: &str) -> bool {
    target.starts_with("immich")
        || target
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_uppercase())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LevelFilter {
    level: Option<LogLevel>,
}

impl LevelFilter {
    pub fn new(level: Option<LogLevel>) -> Self {
        Self { level }
    }

    pub fn level(&self) -> Option<LogLevel> {
        self.level
    }

    pub fn is_enabled(&self, level: LogLevel) -> bool {
        self.level.is_some_and(|minimum| level >= minimum)
    }

    fn allows(&self, metadata: &Metadata<'_>) -> bool {
        if metadata.is_span() {
            return true;
        }
        let level = event_log_level(metadata);
        if !is_immich_target(metadata.target()) && level < LogLevel::Warn {
            return false;
        }
        self.is_enabled(level)
    }
}

impl<S: Subscriber> Layer<S> for LevelFilter {
    fn register_callsite(&self, metadata: &'static Metadata<'static>) -> Interest {
        if self.allows(metadata) {
            Interest::always()
        } else {
            Interest::never()
        }
    }

    fn enabled(&self, metadata: &Metadata<'_>, _: Context<'_, S>) -> bool {
        self.allows(metadata)
    }

    fn max_level_hint(&self) -> Option<tracing::level_filters::LevelFilter> {
        Some(match self.level {
            None => tracing::level_filters::LevelFilter::OFF,
            Some(level) => tracing::level_filters::LevelFilter::from_level(tracing_level(level)),
        })
    }
}

#[derive(Debug, Clone)]
struct SpanCorrelationId(String);

#[derive(Default)]
struct CorrelationVisitor(Option<String>);

impl Visit for CorrelationVisitor {
    fn record_str(&mut self, field: &Field, value: &str) {
        if field.name() == CORRELATION_ID_FIELD {
            self.0 = Some(value.to_owned());
        }
    }

    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        if field.name() == CORRELATION_ID_FIELD {
            self.0 = Some(format!("{value:?}"));
        }
    }
}

pub struct CorrelationSpanLayer;

impl<S> Layer<S> for CorrelationSpanLayer
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    fn on_new_span(&self, attrs: &Attributes<'_>, id: &Id, ctx: Context<'_, S>) {
        let mut visitor = CorrelationVisitor::default();
        attrs.record(&mut visitor);
        if let (Some(value), Some(span)) = (visitor.0, ctx.span(id)) {
            span.extensions_mut().insert(SpanCorrelationId(value));
        }
    }
}

#[derive(Default)]
struct EventVisitor {
    message: String,
    fields: Vec<(&'static str, String)>,
}

impl Visit for EventVisitor {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.record(field, value.to_owned());
    }

    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        self.record(field, format!("{value:?}"));
    }
}

impl EventVisitor {
    fn record(&mut self, field: &Field, value: String) {
        match field.name() {
            "message" => self.message = value,
            FATAL_FIELD => {}
            name if name.starts_with("log.") => {}
            name => self.fields.push((name, value)),
        }
    }

    fn full_message(&self) -> String {
        let mut message = self.message.clone();
        for (name, value) in &self.fields {
            let _ = write!(message, " {name}={value}");
        }
        message
    }
}

fn context_name(target: &str) -> &str {
    if target.starts_with("immich") {
        target.rsplit("::").next().unwrap_or(target)
    } else {
        target
    }
}

fn find_correlation_id<S, N>(ctx: &FmtContext<'_, S, N>) -> Option<String>
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
{
    let scope = ctx.event_scope()?;
    for span in scope {
        if let Some(id) = span.extensions().get::<SpanCorrelationId>() {
            return Some(id.0.clone());
        }
    }
    None
}

const RESET: &str = "\u{1b}[39m";

fn level_color(level: LogLevel) -> (&'static str, &'static str) {
    match level {
        LogLevel::Verbose => ("\u{1b}[96m", RESET),
        LogLevel::Debug => ("\u{1b}[95m", RESET),
        LogLevel::Log => ("\u{1b}[32m", RESET),
        LogLevel::Warn => ("\u{1b}[33m", RESET),
        LogLevel::Error => ("\u{1b}[31m", RESET),
        LogLevel::Fatal => ("\u{1b}[1m", "\u{1b}[0m"),
    }
}

pub struct ConsoleFormat {
    color: bool,
}

impl ConsoleFormat {
    pub fn new(color: bool) -> Self {
        Self { color }
    }

    fn paint(&self, text: &str, (start, end): (&str, &str)) -> String {
        if self.color {
            format!("{start}{text}{end}")
        } else {
            text.to_owned()
        }
    }
}

pub fn format_console_line(
    level: LogLevel,
    context: Option<&str>,
    correlation_id: Option<&str>,
    message: &str,
    color: bool,
) -> String {
    let format = ConsoleFormat::new(color);
    let colors = level_color(level);
    let pid = format.paint(&format!("[Nest] {}  - ", std::process::id()), colors);
    let timestamp = chrono::Local::now().format("%m/%d/%Y, %-I:%M:%S %p");
    let label = format.paint(&format!("{:>7}", level.as_str().to_uppercase()), colors);

    let mut prefix = app_name().unwrap_or_default();
    if let Some(context) = context.filter(|context| !context.is_empty()) {
        if !prefix.is_empty() {
            prefix.push(':');
        }
        prefix.push_str(context);
    }
    if let Some(id) = correlation_id {
        prefix.push('~');
        prefix.push_str(id);
    }
    let context = if prefix.is_empty() {
        String::new()
    } else {
        format!(
            "{} ",
            format.paint(&format!("[{prefix}]"), ("\u{1b}[33m", RESET))
        )
    };
    let message = format.paint(message, colors);
    format!("{pid}{timestamp} {label} {context}{message}")
}

impl<S, N> FormatEvent<S, N> for ConsoleFormat
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
{
    fn format_event(
        &self,
        ctx: &FmtContext<'_, S, N>,
        mut writer: Writer<'_>,
        event: &Event<'_>,
    ) -> fmt::Result {
        let metadata = event.metadata();
        let mut visitor = EventVisitor::default();
        event.record(&mut visitor);
        let line = format_console_line(
            event_log_level(metadata),
            Some(context_name(metadata.target())),
            find_correlation_id(ctx).as_deref(),
            &visitor.full_message(),
            self.color,
        );
        writeln!(writer, "{line}")
    }
}

pub struct JsonFormat;

impl<S, N> FormatEvent<S, N> for JsonFormat
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
{
    fn format_event(
        &self,
        _: &FmtContext<'_, S, N>,
        mut writer: Writer<'_>,
        event: &Event<'_>,
    ) -> fmt::Result {
        let metadata = event.metadata();
        let mut visitor = EventVisitor::default();
        event.record(&mut visitor);
        let mut object = serde_json::Map::new();
        object.insert("level".into(), event_log_level(metadata).as_str().into());
        object.insert("pid".into(), std::process::id().into());
        object.insert(
            "timestamp".into(),
            chrono::Utc::now().timestamp_millis().into(),
        );
        object.insert("message".into(), visitor.full_message().into());
        object.insert("context".into(), context_name(metadata.target()).into());
        let line = serde_json::Value::Object(object).to_string();
        writeln!(writer, "{line}")
    }
}

type Base = Layered<CorrelationSpanLayer, Layered<reload::Layer<LevelFilter, Registry>, Registry>>;

#[derive(Debug, Clone)]
pub struct LogOptions {
    pub level: Option<LogLevel>,
    pub format: LogFormat,
    pub color: bool,
}

impl LogOptions {
    pub fn from_env(env: &Env) -> Self {
        Self {
            level: Some(DEFAULT_LOG_LEVEL),
            format: env.log_format,
            color: !env.no_color,
        }
    }
}

#[derive(Clone)]
pub struct LogHandle {
    handle: Arc<reload::Handle<LevelFilter, Registry>>,
}

impl fmt::Debug for LogHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LogHandle")
            .field("level", &self.level())
            .finish()
    }
}

impl LogHandle {
    pub fn set_level(&self, level: Option<LogLevel>) -> Result<(), LoggingError> {
        self.handle
            .modify(|filter| *filter = LevelFilter::new(level))?;
        Ok(())
    }

    pub fn level(&self) -> Option<LogLevel> {
        self.handle.with_current(LevelFilter::level).ok().flatten()
    }

    pub fn effective_level(&self) -> LogLevel {
        self.level().unwrap_or(LogLevel::Fatal)
    }

    pub fn is_level_enabled(&self, level: LogLevel) -> bool {
        self.handle
            .with_current(|filter| filter.is_enabled(level))
            .unwrap_or(false)
    }
}

pub fn init(options: &LogOptions) -> Result<LogHandle, LoggingError> {
    let (filter, handle) = reload::Layer::new(LevelFilter::new(options.level));
    let writer = std::io::stderr
        .with_max_level(Level::ERROR)
        .or_else(std::io::stdout);
    let formatter: Box<dyn Layer<Base> + Send + Sync> = match options.format {
        LogFormat::Json => Box::new(
            tracing_subscriber::fmt::layer()
                .with_ansi(false)
                .with_writer(writer)
                .event_format(JsonFormat),
        ),
        LogFormat::Console => Box::new(
            tracing_subscriber::fmt::layer()
                .with_ansi(options.color)
                .with_writer(writer)
                .event_format(ConsoleFormat::new(options.color)),
        ),
    };
    Registry::default()
        .with(filter)
        .with(CorrelationSpanLayer)
        .with(formatter)
        .try_init()?;
    Ok(LogHandle {
        handle: Arc::new(handle),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_follows_immich_levels() {
        let filter = LevelFilter::new(Some(LogLevel::Log));
        assert!(!filter.is_enabled(LogLevel::Debug));
        assert!(filter.is_enabled(LogLevel::Log));
        assert!(filter.is_enabled(LogLevel::Fatal));
        let disabled = LevelFilter::new(None);
        assert!(!disabled.is_enabled(LogLevel::Fatal));
        let fatal_only = LevelFilter::new(Some(LogLevel::Fatal));
        assert!(!fatal_only.is_enabled(LogLevel::Error));
        assert!(fatal_only.is_enabled(LogLevel::Fatal));
    }

    #[test]
    fn maps_levels_to_tracing() {
        assert_eq!(tracing_level(LogLevel::Verbose), Level::TRACE);
        assert_eq!(tracing_level(LogLevel::Log), Level::INFO);
        assert_eq!(tracing_level(LogLevel::Fatal), Level::ERROR);
    }

    #[test]
    fn console_line_matches_nest_layout() {
        set_app_name("api");
        let line = format_console_line(
            LogLevel::Log,
            Some("DatabaseService"),
            Some("abcd1234"),
            "hello",
            false,
        );
        assert!(line.starts_with(&format!("[Nest] {}  - ", std::process::id())));
        assert!(line.ends_with("     LOG [Api:DatabaseService~abcd1234] hello"));
        let colored = format_console_line(LogLevel::Warn, None, None, "careful", true);
        assert!(colored.contains("\u{1b}[33m   WARN\u{1b}[39m"));
        assert_eq!(context_name("immich_db::boot"), "boot");
        assert_eq!(context_name("DatabaseService"), "DatabaseService");
    }
}
