use std::process::Stdio;
use std::sync::{Arc, Mutex};

use serde_json::Value;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio_util::sync::CancellationToken;

use super::schema::{self, Field, SchemaError};
use crate::error::{FutoError, FutoResult};
use crate::js;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResticErrorKind {
    CommandFailed,
    GoRuntime,
    CouldNotReadSourceData,
    RepositoryDoesNotExist,
    FailedToLock,
    WrongPassword,
    Interrupted,
    Unknown,
}

#[derive(Debug, Clone)]
pub struct ResticError {
    pub kind: ResticErrorKind,
    pub message: String,
    pub events: Option<Vec<Value>>,
}

impl ResticError {
    fn from_exit(code: Option<i32>, stderr: &str) -> Self {
        let stderr = stderr.trim_end();
        let kind = match code {
            Some(1) => ResticErrorKind::CommandFailed,
            Some(2) => ResticErrorKind::GoRuntime,
            Some(3) => ResticErrorKind::CouldNotReadSourceData,
            Some(10) => ResticErrorKind::RepositoryDoesNotExist,
            Some(11) => ResticErrorKind::FailedToLock,
            Some(12) => ResticErrorKind::WrongPassword,
            Some(130) => ResticErrorKind::Interrupted,
            _ => ResticErrorKind::Unknown,
        };
        if matches!(kind, ResticErrorKind::GoRuntime | ResticErrorKind::Unknown) {
            return Self {
                kind,
                message: stderr.to_owned(),
                events: None,
            };
        }
        let (message, events) = try_parse_error(stderr);
        Self {
            kind,
            message,
            events: Some(events),
        }
    }

    pub fn is_try_parse(&self) -> bool {
        self.events.is_some()
    }
}

fn parse_error_event(line: &str) -> Option<Value> {
    let value: Value = serde_json::from_str(line).ok()?;
    let message_type = value.get("message_type")?.as_str()?;
    match message_type {
        "exit_error" => {
            let code = value.get("code")?;
            if !code.as_f64().is_some_and(|code| code.fract() == 0.0) {
                return None;
            }
            let message = value.get("message")?.as_str()?;
            Some(js::object(vec![
                ("message_type", Value::from("exit_error")),
                ("code", code.clone()),
                ("message", Value::from(message)),
            ]))
        }
        "error" => {
            let mut entries = vec![("message_type", Some(Value::from("error")))];
            let message = value.get("message");
            if message.is_some_and(|message| !message.is_string()) {
                return None;
            }
            entries.push(("message", message.cloned()));
            let error = match value.get("error") {
                None => None,
                Some(error) => {
                    let inner = error.get("message")?.as_str()?;
                    Some(js::object(vec![("message", Value::from(inner))]))
                }
            };
            entries.push(("error", error));
            for key in ["during", "item"] {
                let field = value.get(key);
                if field.is_some_and(|field| !field.is_string()) {
                    return None;
                }
                entries.push((key, field.cloned()));
            }
            Some(js::object_skip_none(entries))
        }
        "raw" => {
            let message = value.get("message")?.as_str()?;
            Some(js::object(vec![
                ("message_type", Value::from("raw")),
                ("message", Value::from(message)),
            ]))
        }
        _ => None,
    }
}

pub fn try_parse_error(text: &str) -> (String, Vec<Value>) {
    let events: Vec<Value> = text
        .split('\n')
        .map(|line| {
            parse_error_event(line).unwrap_or_else(|| {
                js::object(vec![
                    ("message_type", Value::from("raw")),
                    ("message", Value::from(line)),
                ])
            })
        })
        .collect();
    let message = events
        .iter()
        .map(|event| {
            let message_type = js::get_str(event, "message_type").unwrap_or_default();
            match message_type {
                "raw" => js::get_str(event, "message").unwrap_or_default().to_owned(),
                "exit_error" => format!(
                    "Restic exited with code {}: {}",
                    event.get("code").map(js::to_string).unwrap_or_default(),
                    js::get_str(event, "message").unwrap_or_default()
                ),
                _ => {
                    let during = js::get_str(event, "during")
                        .filter(|during| !during.is_empty())
                        .map(|during| format!(" during {during}"))
                        .unwrap_or_default();
                    let item = js::get_str(event, "item")
                        .filter(|item| !item.is_empty())
                        .map(|item| format!(" on {item}"))
                        .unwrap_or_default();
                    let detail = event
                        .get("error")
                        .and_then(|error| js::get_str(error, "message"))
                        .or_else(|| js::get_str(event, "message"))
                        .unwrap_or("unknown error");
                    format!("Restic error{during}{item}: {detail}")
                }
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    (message, events)
}

#[derive(Clone, Default)]
pub struct AbortSignal {
    token: CancellationToken,
    reason: Arc<Mutex<Option<FutoError>>>,
}

impl AbortSignal {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn abort(&self, reason: FutoError) {
        if let Ok(mut current) = self.reason.lock()
            && current.is_none()
        {
            *current = Some(reason);
        }
        self.token.cancel();
    }

    pub fn aborted(&self) -> bool {
        self.token.is_cancelled()
    }

    pub fn reason(&self) -> FutoError {
        self.reason
            .lock()
            .ok()
            .and_then(|reason| reason.clone())
            .unwrap_or_else(|| FutoError::Js {
                name: "AbortError".to_owned(),
                message: "This operation was aborted".to_owned(),
            })
    }

    pub async fn cancelled(&self) {
        self.token.cancelled().await;
    }

    pub fn token(&self) -> CancellationToken {
        self.token.clone()
    }

    pub fn check(&self) -> FutoResult<()> {
        if self.aborted() { Err(self.reason()) } else { Ok(()) }
    }
}

pub trait ProcessObserver: Send + Sync {
    fn verbosity(&self) -> i64;
    fn record(&self, stream: &str, command: &str, line: &str);
}

tokio::task_local! {
    pub static SUPPORT_OBSERVER: Arc<dyn ProcessObserver>;
}

pub fn current_observer() -> Option<Arc<dyn ProcessObserver>> {
    SUPPORT_OBSERVER.try_with(Clone::clone).ok()
}

#[derive(Debug, Clone)]
pub enum ArgValue {
    Str(String),
    Bool(bool),
    Num(f64),
    Count(i64),
    Json(Value),
    List(Vec<ArgValue>),
    Undefined,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    JsonLines,
    JsonLinesNoLog,
    Json,
    Str,
    None,
}

pub enum Parser {
    Object(&'static [Field]),
    Union(&'static [&'static [Field]]),
    Array(&'static [Field]),
    Raw,
}

impl Parser {
    fn parse(&self, value: &Value) -> Result<Value, SchemaError> {
        match self {
            Parser::Object(fields) => schema::parse_object(fields, value, ""),
            Parser::Union(options) => schema::parse_union(options, value),
            Parser::Array(fields) => schema::parse_array(fields, value),
            Parser::Raw => Ok(value.clone()),
        }
    }
}

pub enum ResticOutput {
    Lines(Vec<Value>),
    Last(Option<Value>),
    Json(Value),
    Text(String),
    Nothing,
}

impl ResticOutput {
    pub fn into_value(self) -> Value {
        match self {
            ResticOutput::Lines(lines) => Value::Array(lines),
            ResticOutput::Last(last) => last.unwrap_or(Value::Null),
            ResticOutput::Json(value) => value,
            ResticOutput::Text(text) => Value::String(text),
            ResticOutput::Nothing => Value::Null,
        }
    }
}

type EventCallback = Box<dyn FnMut(&Value) + Send>;

pub struct ResticCommand {
    prefix: Option<&'static str>,
    name: &'static str,
    args: Vec<(&'static str, ArgValue)>,
    trailing: Vec<String>,
    repository: Option<String>,
    password: Option<String>,
    format: Format,
    parser: Parser,
    filter: Option<fn(&str) -> bool>,
    signal: Option<AbortSignal>,
    on_event: Option<EventCallback>,
    observer: Option<(Arc<dyn ProcessObserver>, String)>,
}

impl ResticCommand {
    pub fn new(name: &'static str, format: Format, parser: Parser) -> Self {
        Self {
            prefix: None,
            name,
            args: Vec::new(),
            trailing: Vec::new(),
            repository: None,
            password: None,
            format,
            parser,
            filter: None,
            signal: None,
            on_event: None,
            observer: None,
        }
    }

    pub fn prefixed(mut self, prefix: &'static str) -> Self {
        self.prefix = Some(prefix);
        self
    }

    pub fn filter(mut self, filter: fn(&str) -> bool) -> Self {
        self.filter = Some(filter);
        self
    }

    pub fn format(mut self, format: Format) -> Self {
        self.format = format;
        self
    }

    pub fn set(mut self, key: &'static str, value: ArgValue) -> Self {
        if let Some(entry) = self.args.iter_mut().find(|(existing, _)| *existing == key) {
            match (&mut entry.1, value) {
                (ArgValue::List(items), ArgValue::List(more)) => items.extend(more),
                (slot, value) => *slot = value,
            }
        } else {
            self.args.push((key, value));
        }
        self
    }

    pub fn string(self, key: &'static str, value: impl Into<String>) -> Self {
        self.set(key, ArgValue::Str(value.into()))
    }

    pub fn opt_string(self, key: &'static str, value: Option<impl Into<String>>) -> Self {
        let value = value.map_or(ArgValue::Undefined, |value| ArgValue::Str(value.into()));
        self.set(key, value)
    }

    pub fn flag(self, key: &'static str, value: bool) -> Self {
        self.set(key, ArgValue::Bool(value))
    }

    pub fn number(self, key: &'static str, value: Option<f64>) -> Self {
        let value = value.map_or(ArgValue::Undefined, ArgValue::Num);
        self.set(key, value)
    }

    pub fn list(self, key: &'static str, values: Vec<String>) -> Self {
        self.set(key, ArgValue::List(values.into_iter().map(ArgValue::Str).collect()))
    }

    pub fn json_list(self, key: &'static str, values: Vec<Value>) -> Self {
        self.set(key, ArgValue::List(values.into_iter().map(ArgValue::Json).collect()))
    }

    pub fn trailing(mut self, values: impl IntoIterator<Item = String>) -> Self {
        self.trailing.extend(values);
        self
    }

    pub fn repository(mut self, repository: impl Into<String>) -> Self {
        self.repository = Some(repository.into());
        self
    }

    pub fn password(mut self, password: impl Into<String>) -> Self {
        self.password = Some(password.into());
        self
    }

    pub fn signal(mut self, signal: Option<AbortSignal>) -> Self {
        self.signal = signal;
        self
    }

    pub fn on_event(mut self, callback: impl FnMut(&Value) + Send + 'static) -> Self {
        self.on_event = Some(Box::new(callback));
        self
    }

    pub fn traced(mut self, command: &str, user_agent: String) -> Self {
        self = self.string("httpUserAgent", user_agent);
        if let Some(observer) = current_observer() {
            self = self.set("verbose", ArgValue::Count(observer.verbosity()));
            self.observer = Some((observer, command.to_owned()));
        }
        self
    }

    pub fn to_args(&self) -> Vec<String> {
        let mut args = Vec::new();
        if let Some(prefix) = self.prefix {
            args.push(prefix.to_owned());
        }
        args.push(self.name.to_owned());
        args.push("--json".to_owned());
        for (key, value) in &self.args {
            let real_key = kebab(key);
            let values = match value {
                ArgValue::List(items) => items.clone(),
                other => vec![other.clone()],
            };
            for value in values {
                match value {
                    ArgValue::Str(text) => {
                        args.push(format!("--{real_key}"));
                        args.push(text);
                    }
                    ArgValue::Bool(flag) => {
                        if flag {
                            args.push(format!("--{real_key}"));
                        }
                    }
                    ArgValue::Count(count) => args.push(format!("--{real_key}={count}")),
                    ArgValue::Num(number) => {
                        if *key == "verbose" {
                            args.push(format!("--{real_key}={}", immich_openapi::js::number_to_string(number)));
                        } else {
                            args.push(format!("--{real_key}"));
                            args.push(immich_openapi::js::number_to_string(number));
                        }
                    }
                    ArgValue::Json(value) => {
                        args.push(format!("--{real_key}"));
                        args.push(js::stringify(&value));
                    }
                    ArgValue::List(_) | ArgValue::Undefined => {}
                }
            }
        }
        args.extend(self.trailing.iter().cloned());
        args
    }

    pub async fn run(mut self) -> FutoResult<ResticOutput> {
        let args = self.to_args();
        let mut command = tokio::process::Command::new("restic");
        command
            .args(&args)
            .env_clear()
            .env("PATH", std::env::var("PATH").unwrap_or_default())
            .env("HOME", std::env::var("HOME").unwrap_or_default())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        if let Some(repository) = &self.repository {
            command.env("RESTIC_REPOSITORY", repository);
        }
        if let Some(password) = &self.password {
            command.env("RESTIC_PASSWORD", password);
        }
        if let Some(signal) = &self.signal
            && signal.aborted()
        {
            return Err(signal.reason());
        }
        let mut child = match command.spawn() {
            Ok(child) => child,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Err(FutoError::restic_not_found());
            }
            Err(error) => {
                return Err(match &self.signal {
                    Some(signal) if signal.aborted() => signal.reason(),
                    _ => FutoError::from(error),
                });
            }
        };
        let pid = child.id();
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        let observer = self.observer.clone();
        let stderr_observer = observer.clone();
        let stderr_task = tokio::spawn(async move {
            let mut collected = String::new();
            if let Some(stderr) = stderr {
                let mut reader = BufReader::new(stderr);
                let mut buffer = Vec::new();
                loop {
                    buffer.clear();
                    match reader.read_until(b'\n', &mut buffer).await {
                        Ok(0) | Err(_) => break,
                        Ok(_) => {
                            let text = String::from_utf8_lossy(&buffer).into_owned();
                            if let Some((observer, command)) = &stderr_observer {
                                observer.record("stderr", command, text.trim_end_matches(['\n', '\r']));
                            }
                            collected.push_str(&text);
                        }
                    }
                }
            }
            collected
        });

        let killer = self.signal.clone().map(|signal| {
            tokio::spawn(async move {
                signal.cancelled().await;
                if let Some(pid) = pid.and_then(|pid| i32::try_from(pid).ok())
                    && let Some(pid) = rustix::process::Pid::from_raw(pid)
                {
                    let _ = rustix::process::kill_process(pid, rustix::process::Signal::TERM);
                }
            })
        });
        let format = self.format;
        let output = read_stdout(stdout, format, &self.parser, self.filter, &mut self.on_event, observer.as_ref()).await;
        if output.is_err() {
            let _ = child.start_kill();
        }
        let status = child.wait().await;
        if let Some(killer) = killer {
            killer.abort();
        }
        let stderr_text = stderr_task.await.unwrap_or_default();
        if let Some(signal) = &self.signal
            && signal.aborted()
        {
            return Err(signal.reason());
        }
        let output = output?;
        let status = status?;
        if !status.success() {
            return Err(FutoError::Restic(ResticError::from_exit(status.code(), &stderr_text)));
        }
        match (format, output) {
            (Format::Json, ResticOutput::Text(text)) => {
                let value: Value = serde_json::from_str(&text)?;
                let parsed = self.parser.parse(&value).map_err(|error| FutoError::Js {
                    name: "ZodError".to_owned(),
                    message: error.0,
                })?;
                Ok(ResticOutput::Json(parsed))
            }
            (_, output) => Ok(output),
        }
    }
}

async fn read_stdout(
    stdout: Option<tokio::process::ChildStdout>,
    format: Format,
    parser: &Parser,
    filter: Option<fn(&str) -> bool>,
    on_event: &mut Option<EventCallback>,
    observer: Option<&(Arc<dyn ProcessObserver>, String)>,
) -> FutoResult<ResticOutput> {
    let Some(stdout) = stdout else {
        return Ok(ResticOutput::Nothing);
    };
    let mut reader = BufReader::new(stdout);
    match format {
        Format::None | Format::Str | Format::Json => {
            let mut bytes = Vec::new();
            let mut buffer = Vec::new();
            loop {
                buffer.clear();
                match reader.read_until(b'\n', &mut buffer).await {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        if let Some((observer, command)) = observer {
                            observer.record(
                                "stdout",
                                command,
                                String::from_utf8_lossy(&buffer).trim_end_matches(['\n', '\r']),
                            );
                        }
                        bytes.extend_from_slice(&buffer);
                    }
                }
            }
            let text = String::from_utf8_lossy(&bytes).into_owned();
            match format {
                Format::None => Ok(ResticOutput::Nothing),
                _ => Ok(ResticOutput::Text(text)),
            }
        }
        Format::JsonLines | Format::JsonLinesNoLog => {
            let mut lines = Vec::new();
            let mut last = None;
            let mut buffer = Vec::new();
            loop {
                buffer.clear();
                let read = reader.read_until(b'\n', &mut buffer).await;
                match read {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {}
                }
                let line = buffer.strip_suffix(b"\n").unwrap_or(&buffer);
                if line.is_empty() {
                    continue;
                }
                let text = String::from_utf8_lossy(line).into_owned();
                if let Some((observer, command)) = observer {
                    observer.record("stdout", command, &text);
                }
                if filter.is_some_and(|filter| !filter(&text)) {
                    continue;
                }
                let value: Value = serde_json::from_str(&text)?;
                let parsed = parser.parse(&value).map_err(|error| FutoError::Js {
                    name: "ZodError".to_owned(),
                    message: error.0,
                })?;
                if let Some(callback) = on_event.as_mut() {
                    callback(&parsed);
                }
                if format == Format::JsonLinesNoLog {
                    last = Some(parsed);
                } else {
                    lines.push(parsed);
                }
            }
            let mut rest = Vec::new();
            let _ = reader.read_to_end(&mut rest).await;
            Ok(if format == Format::JsonLinesNoLog {
                ResticOutput::Last(last)
            } else {
                ResticOutput::Lines(lines)
            })
        }
    }
}

fn kebab(key: &str) -> String {
    let mut output = String::with_capacity(key.len() + 4);
    for character in key.chars() {
        if character.is_ascii_uppercase() {
            output.push('-');
            output.push(character.to_ascii_lowercase());
        } else {
            output.push(character);
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_args_in_insertion_order() {
        let command = ResticCommand::new("backup", Format::JsonLinesNoLog, Parser::Raw)
            .string("httpUserAgent", "ua")
            .string("option", "rest.connections=4")
            .number("packSize", None)
            .string("cacheDir", "/cache")
            .list("tag", vec![])
            .string("groupBy", "paths")
            .opt_string("parent", None::<String>)
            .number("walkConcurrency", Some(64.0))
            .flag("noScan", false)
            .flag("excludeCaches", true)
            .json_list("iexcludeScopedGlob", vec![serde_json::json!({"paths":["/a"],"patterns":["*.tmp"]})])
            .trailing(["/data".to_owned()]);
        assert_eq!(
            command.to_args(),
            vec![
                "backup",
                "--json",
                "--http-user-agent",
                "ua",
                "--option",
                "rest.connections=4",
                "--cache-dir",
                "/cache",
                "--group-by",
                "paths",
                "--walk-concurrency",
                "64",
                "--exclude-caches",
                "--iexclude-scoped-glob",
                "{\"paths\":[\"/a\"],\"patterns\":[\"*.tmp\"]}",
                "/data",
            ]
        );
    }

    #[test]
    fn parses_error_output() {
        let (message, events) = try_parse_error(
            "{\"message_type\":\"exit_error\",\"code\":10,\"message\":\"repository does not exist\"}\nplain",
        );
        assert_eq!(message, "Restic exited with code 10: repository does not exist\nplain");
        assert_eq!(events.len(), 2);
    }
}
