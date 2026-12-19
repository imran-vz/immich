use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use regex::Regex;
use serde_json::{Map, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command};
use tokio::sync::Notify;

use super::vendored::js;
use super::vendored::read_task::{self, GeoTz, Tags};

const TASK_TIMEOUT: Duration = Duration::from_secs(120);
const MAX_TASKS_PER_PROCESS: u32 = 500;
const MAX_PROC_AGE: Duration = Duration::from_secs(300);
const IDLE_CHECK_INTERVAL: Duration = Duration::from_secs(2);
const TASK_RETRIES: u32 = 1;
const SEP: char = '\u{1f}';

const UTF8_REPLACEMENT_FILTER: &str = r#"Filter=if (Image::ExifTool::IsUTF8(\$_) < 0) { my $binary; { package DB; for (my $i = 0; ; ++$i) { my @caller = caller($i); last unless @caller; next unless $caller[3] eq "Image::ExifTool::Filter"; my $arg = $DB::args[2]; if (ref($arg) && ref($$arg) eq "SCALAR") { $binary = 1; last; } } } unless ($binary) { my $raw = $_; tr/\0//d; Image::ExifTool::XMP::FixUTF8( \$_, Image::ExifTool::PackUTF8(0xfffd) ) if Image::ExifTool::IsUTF8(\$_) < 0; $_ = { "__etvInvalidUtf8V1" => { replacement => "s:" . $_, rawBase64 => "b64:" . Image::ExifTool::XMP::EncodeBase64($raw, 1) } }; } }"#;

const IMAGE_READ_ARGS: [&str; 9] = [
    "-api",
    "largefilesupport=1",
    "--ICC_Profile:DeviceManufacturer",
    "--ICC_Profile:DeviceModelName",
    "--IFD1:Orientation",
    "--MWG:Orientation",
    "--IFD1:ImageWidth",
    "--IFD1:ImageHeight",
    "--Samsung:Rotation",
];
const VIDEO_READ_ARGS: [&str; 1] = ["-ee"];
const WRITE_ARGS: [&str; 3] = ["-api", "largefilesupport=1", "-overwrite_original"];
const NUMERIC_TAGS: [&str; 10] = [
    "*Duration*",
    "GPSAltitude",
    "GPSLatitude",
    "GPSLongitude",
    "GPSPosition",
    "GeolocationPosition",
    "Orientation",
    "FocalLength",
    "FileSize",
    "Rotation",
];

static WARNING_RE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)\bwarning: |\bnothing to (?:write|do)\b").ok());
static ERROR_OR_WARNING_RE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)error|warning").ok());
static ERROR_PREFIX_RE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)^error: ").ok());
static BAD_PERL_RE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)Can't locate \S+ in @INC").ok());
static VALID_TAG_NAME_RE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^[\w:*?+#^][\w:\-*?+#^]*$").ok());

fn matches(re: &LazyLock<Option<Regex>>, value: &str) -> bool {
    re.as_ref().is_some_and(|re| re.is_match(value))
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ExifToolError {
    #[error("{0}")]
    Task(String),
    #[error("{0}")]
    Process(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum WriteValue {
    Null,
    Number(f64),
    Bool(bool),
    String(String),
    List(Vec<String>),
}

#[derive(Debug, Default)]
pub struct TaskOutput {
    pub stdout: String,
    pub stderr: String,
}

impl TaskOutput {
    fn stderr_lines(&self) -> Vec<&str> {
        self.stderr
            .split('\n')
            .map(|line| js::trim(line.strip_suffix('\r').unwrap_or(line)))
            .filter(|line| !line.is_empty())
            .collect()
    }

    fn first_error(&self) -> Option<String> {
        self.stderr_lines()
            .into_iter()
            .filter(|line| !matches(&WARNING_RE, line))
            .find(|line| matches(&ERROR_OR_WARNING_RE, line))
            .map(|line| match ERROR_PREFIX_RE.as_ref() {
                Some(re) => re.replace(line, "").into_owned(),
                None => line.to_owned(),
            })
    }
}

struct Process {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    stderr: BufReader<ChildStderr>,
    tasks: u32,
    started: Instant,
}

impl Process {
    async fn end(mut self) {
        let _ = self.stdin.write_all(b"-stay_open\nFalse\n").await;
        let _ = self.stdin.flush().await;
        if tokio::time::timeout(Duration::from_secs(5), self.child.wait())
            .await
            .is_err()
        {
            let _ = self.child.kill().await;
        }
    }

    fn is_retired(&self) -> bool {
        self.tasks >= MAX_TASKS_PER_PROCESS || self.started.elapsed() >= MAX_PROC_AGE
    }

    async fn run(&mut self, command: &str, marker: &str) -> Result<TaskOutput, ExifToolError> {
        self.tasks += 1;
        self.stdin
            .write_all(command.as_bytes())
            .await
            .map_err(|error| ExifToolError::Process(error.to_string()))?;
        self.stdin
            .flush()
            .await
            .map_err(|error| ExifToolError::Process(error.to_string()))?;
        let (stdout, stderr) = tokio::try_join!(
            read_until_marker(&mut self.stdout, marker),
            read_until_marker(&mut self.stderr, marker)
        )?;
        Ok(TaskOutput { stdout, stderr })
    }
}

async fn read_until_marker<R: tokio::io::AsyncBufRead + Unpin>(
    reader: &mut R,
    marker: &str,
) -> Result<String, ExifToolError> {
    let mut output: Vec<u8> = Vec::new();
    let mut line: Vec<u8> = Vec::new();
    loop {
        line.clear();
        let read = reader
            .read_until(b'\n', &mut line)
            .await
            .map_err(|error| ExifToolError::Process(error.to_string()))?;
        if read == 0 {
            return Err(ExifToolError::Process(
                "exiftool exited unexpectedly".to_owned(),
            ));
        }
        let trimmed = line.strip_suffix(b"\n").unwrap_or(&line);
        let trimmed = trimmed.strip_suffix(b"\r").unwrap_or(trimmed);
        if trimmed == marker.as_bytes() {
            return Ok(String::from_utf8_lossy(&output).into_owned());
        }
        output.extend_from_slice(&line);
    }
}

#[derive(Debug, Default)]
struct Slots {
    running: usize,
}

pub struct ExifTool {
    path: String,
    max_procs: AtomicUsize,
    slots: Mutex<Slots>,
    notify: Notify,
    idle: Mutex<Vec<(Process, Instant)>>,
    counter: AtomicU64,
    reaper_started: std::sync::Once,
}

impl std::fmt::Debug for ExifTool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ExifTool")
            .field("path", &self.path)
            .field("max_procs", &self.max_procs.load(Ordering::Relaxed))
            .finish()
    }
}

fn default_exiftool_path() -> String {
    std::env::var("IMMICH_EXIFTOOL_PATH")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "exiftool".to_owned())
}

fn resolve_program(program: &str) -> PathBuf {
    if program.contains('/') {
        return PathBuf::from(program);
    }
    std::env::var_os("PATH")
        .and_then(|paths| {
            std::env::split_paths(&paths)
                .map(|dir| dir.join(program))
                .find(|candidate| candidate.is_file())
        })
        .unwrap_or_else(|| PathBuf::from(program))
}

static INSTANCE: LazyLock<ExifTool> = LazyLock::new(|| ExifTool::new(default_exiftool_path(), 1));

pub fn instance() -> &'static ExifTool {
    &INSTANCE
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

struct SlotGuard<'a> {
    tool: &'a ExifTool,
}

impl Drop for SlotGuard<'_> {
    fn drop(&mut self) {
        let mut slots = lock(&self.tool.slots);
        slots.running = slots.running.saturating_sub(1);
        drop(slots);
        self.tool.notify.notify_one();
    }
}

impl ExifTool {
    pub fn new(path: String, max_procs: usize) -> Self {
        Self {
            path,
            max_procs: AtomicUsize::new(max_procs.max(1)),
            slots: Mutex::new(Slots::default()),
            notify: Notify::new(),
            idle: Mutex::new(Vec::new()),
            counter: AtomicU64::new(0),
            reaper_started: std::sync::Once::new(),
        }
    }

    pub fn set_max_procs(&self, max_procs: i64) {
        let max_procs = usize::try_from(max_procs).unwrap_or(1).max(1);
        if self.max_procs.swap(max_procs, Ordering::SeqCst) != max_procs {
            self.notify.notify_waiters();
        }
    }

    pub async fn teardown(&self) {
        let processes: Vec<Process> = lock(&self.idle)
            .drain(..)
            .map(|(process, _)| process)
            .collect();
        for process in processes {
            process.end().await;
        }
    }

    fn start_reaper(&'static self) {
        self.reaper_started.call_once(|| {
            if tokio::runtime::Handle::try_current().is_err() {
                return;
            }
            tokio::spawn(async move {
                let mut interval = tokio::time::interval(IDLE_CHECK_INTERVAL);
                loop {
                    interval.tick().await;
                    let max = self.max_procs.load(Ordering::SeqCst);
                    let retired: Vec<Process> = {
                        let mut idle = lock(&self.idle);
                        let mut keep = Vec::new();
                        let mut retired = Vec::new();
                        for (process, since) in idle.drain(..) {
                            if process.is_retired() || keep.len() >= max {
                                retired.push(process);
                            } else {
                                keep.push((process, since));
                            }
                        }
                        *idle = keep;
                        retired
                    };
                    for process in retired {
                        process.end().await;
                    }
                }
            });
        });
    }

    async fn acquire(&self) -> SlotGuard<'_> {
        loop {
            let notified = self.notify.notified();
            {
                let mut slots = lock(&self.slots);
                if slots.running < self.max_procs.load(Ordering::SeqCst) {
                    slots.running += 1;
                    return SlotGuard { tool: self };
                }
            }
            notified.await;
        }
    }

    fn spawn(&self) -> Result<Process, ExifToolError> {
        let mut command = Command::new(resolve_program(&self.path));
        command
            .args(["-stay_open", "True", "-@", "-"])
            .env_clear()
            .env("LANG", "C")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        if let Ok(home) = std::env::var("EXIFTOOL_HOME")
            && !js::blank(&home)
        {
            command.env("EXIFTOOL_HOME", home);
        }
        let mut child = command.spawn().map_err(|error| {
            ExifToolError::Process(format!("Unable to start exiftool ({}): {error}", self.path))
        })?;
        let (Some(stdin), Some(stdout), Some(stderr)) =
            (child.stdin.take(), child.stdout.take(), child.stderr.take())
        else {
            return Err(ExifToolError::Process(
                "exiftool stdio unavailable".to_owned(),
            ));
        };
        Ok(Process {
            child,
            stdin,
            stdout: BufReader::new(stdout),
            stderr: BufReader::new(stderr),
            tasks: 0,
            started: Instant::now(),
        })
    }

    fn checkout(&self) -> Result<Process, ExifToolError> {
        loop {
            let candidate = lock(&self.idle).pop();
            match candidate {
                Some((process, _)) if process.is_retired() => {
                    tokio::spawn(process.end());
                }
                Some((process, _)) => return Ok(process),
                None => return self.spawn(),
            }
        }
    }

    fn checkin(&self, process: Process) {
        if process.is_retired() {
            tokio::spawn(process.end());
            return;
        }
        lock(&self.idle).push((process, Instant::now()));
    }

    pub async fn execute(&'static self, args: &[String]) -> Result<TaskOutput, ExifToolError> {
        self.start_reaper();
        let filtered: Vec<&str> = args
            .iter()
            .map(String::as_str)
            .filter(|arg| !js::blank(arg))
            .collect();
        if let Some(bad) = filtered.iter().find(|arg| arg.contains(['\r', '\n', '\0'])) {
            return Err(ExifToolError::Task(format!(
                "Internal error: argument contains control character: {}",
                serde_json::to_string(bad).unwrap_or_default()
            )));
        }
        let _slot = self.acquire().await;
        let mut attempt = 0;
        loop {
            let id = self.counter.fetch_add(1, Ordering::Relaxed);
            let marker = format!("{{ready{id}}}");
            let mut command = filtered.join("\n");
            command.push_str("\n-ignoreMinorErrors\n-use\nMWG\n-echo4\n");
            command.push_str(&marker);
            command.push_str(&format!("\n-execute{id}\n"));
            let mut process = self.checkout()?;
            match tokio::time::timeout(TASK_TIMEOUT, process.run(&command, &marker)).await {
                Ok(Ok(output)) => {
                    if let Some(line) = output
                        .stderr_lines()
                        .into_iter()
                        .find(|line| matches(&BAD_PERL_RE, line))
                    {
                        let message = line.to_owned();
                        tokio::spawn(process.end());
                        return Err(ExifToolError::Process(message));
                    }
                    self.checkin(process);
                    return Ok(output);
                }
                Ok(Err(error)) => {
                    let _ = process.child.kill().await;
                    if attempt >= TASK_RETRIES {
                        return Err(error);
                    }
                }
                Err(_) => {
                    let _ = process.child.kill().await;
                    if attempt >= TASK_RETRIES {
                        return Err(ExifToolError::Process(format!(
                            "waited {}ms",
                            TASK_TIMEOUT.as_millis()
                        )));
                    }
                }
            }
            attempt += 1;
        }
    }

    pub async fn read_raw(
        &'static self,
        path: &str,
        is_video: bool,
    ) -> Result<Map<String, Value>, ExifToolError> {
        let output = self.execute(&read_args(path, is_video)).await?;
        let error = output.first_error();
        read_task::parse_json_output(&output.stdout)
            .map_err(|json_error| ExifToolError::Task(error.unwrap_or(json_error.0)))
    }

    pub async fn read_tags(
        &'static self,
        path: &str,
        is_video: bool,
        geo_tz: &(dyn GeoTz + Sync),
    ) -> Result<Tags, ExifToolError> {
        let raw = self.read_raw(path, is_video).await?;
        read_task::parse_tags(&raw, &absolute(path), geo_tz)
            .map_err(|error| ExifToolError::Task(error.0))
    }

    pub async fn extract_binary_tag(
        &'static self,
        path: &str,
        tag_name: &str,
    ) -> Result<Vec<u8>, ExifToolError> {
        validate_tag_name(tag_name)?;
        let args = vec![
            "-json".to_owned(),
            "-b".to_owned(),
            format!("-{tag_name}"),
            absolute(path),
        ];
        let output = self.execute(&args).await?;
        parse_binary_output(&output.stdout, tag_name, output.first_error())
    }

    pub async fn write_tags(
        &'static self,
        path: &str,
        tags: &[(String, WriteValue)],
    ) -> Result<(), ExifToolError> {
        let args = write_args(path, tags)?;
        let output = self.execute(&args).await?;
        match output.first_error() {
            Some(error) => Err(ExifToolError::Task(error)),
            None => Ok(()),
        }
    }
}

fn absolute(path: &str) -> String {
    std::path::absolute(Path::new(path)).map_or_else(
        |_| path.to_owned(),
        |path| path.to_string_lossy().into_owned(),
    )
}

fn validate_tag_name(name: &str) -> Result<(), ExifToolError> {
    if matches(&VALID_TAG_NAME_RE, name) {
        Ok(())
    } else {
        Err(ExifToolError::Task(format!(
            "Invalid tag name: {}. Tag names must match /^[\\w:*?+#^][\\w:\\-*?+#^]*$/.",
            serde_json::to_string(name).unwrap_or_default()
        )))
    }
}

pub fn read_args(path: &str, is_video: bool) -> Vec<String> {
    let mut args: Vec<String> = vec!["-json".to_owned()];
    let read_args: &[&str] = if is_video {
        &VIDEO_READ_ARGS
    } else {
        &IMAGE_READ_ARGS
    };
    args.extend(read_args.iter().map(|arg| (*arg).to_owned()));
    args.extend(["-api".to_owned(), UTF8_REPLACEMENT_FILTER.to_owned()]);
    args.extend(
        [
            "-api",
            "struct=1",
            "-api",
            "geolocation",
            "-api",
            "keepUTCTime",
        ]
        .map(str::to_owned),
    );
    args.extend(NUMERIC_TAGS.iter().map(|tag| format!("-{tag}#")));
    args.push("-all".to_owned());
    args.push(absolute(path));
    args
}

fn decode_base64_value(value: Option<&Value>) -> Option<Vec<u8>> {
    let text = value?.as_str()?;
    let data = text.strip_prefix("base64:")?;
    Some(STANDARD.decode(data).unwrap_or_default())
}

pub fn parse_binary_output(
    stdout: &str,
    tag_name: &str,
    error: Option<String>,
) -> Result<Vec<u8>, ExifToolError> {
    match serde_json::from_str::<Value>(stdout) {
        Ok(parsed) => {
            let object = parsed
                .as_array()
                .and_then(|values| values.first())
                .and_then(Value::as_object);
            if let Some(object) = object {
                if let Some(bytes) = decode_base64_value(object.get(tag_name)) {
                    return Ok(bytes);
                }
                let lowered = tag_name.to_lowercase();
                for (key, value) in object {
                    if key.to_lowercase() == lowered
                        && let Some(bytes) = decode_base64_value(Some(value))
                    {
                        return Ok(bytes);
                    }
                }
            }
            Err(ExifToolError::Task(
                error.unwrap_or_else(|| format!("{tag_name} not found")),
            ))
        }
        Err(json_error) => Err(ExifToolError::Task(error.unwrap_or_else(|| {
            if js::blank(stdout) {
                json_error.to_string()
            } else {
                stdout.to_owned()
            }
        }))),
    }
}

fn is_html_escaped_bmp(c: char) -> bool {
    let code = u32::from(c);
    matches!(code, 0x01..=0x09 | 0x0B | 0x0C | 0x0E..=0x1F | 0x7F | 0x81 | 0x8D | 0x8F | 0x90 | 0x9D)
        || (0xA0..=0xFFFF).contains(&code)
}

fn is_js_whitespace_not_space(c: char) -> bool {
    c != ' ' && js::is_whitespace(c)
}

pub fn html_encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        let code = u32::from(c);
        if code > 0xFFFF || is_html_escaped_bmp(c) || is_js_whitespace_not_space(c) {
            out.push_str(&format!("&#{code};"));
        } else {
            out.push(c);
        }
    }
    out
}

pub fn encode_write_value(value: &WriteValue) -> String {
    match value {
        WriteValue::Null => String::new(),
        WriteValue::Number(number) => js::number_to_string(*number),
        WriteValue::Bool(true) => "True".to_owned(),
        WriteValue::Bool(false) => "False".to_owned(),
        WriteValue::String(text) => html_encode(text),
        WriteValue::List(values) => values
            .iter()
            .map(|value| html_encode(value))
            .collect::<Vec<_>>()
            .join(&SEP.to_string()),
    }
}

pub fn write_args(path: &str, tags: &[(String, WriteValue)]) -> Result<Vec<String>, ExifToolError> {
    let mut args: Vec<String> = vec![
        "-sep".to_owned(),
        SEP.to_string(),
        "-E".to_owned(),
        "-api".to_owned(),
        "struct=2".to_owned(),
    ];
    let mut fields = Vec::with_capacity(tags.len());
    for (key, value) in tags {
        validate_tag_name(key)?;
        fields.push(format!("-{key}={}", encode_write_value(value)));
    }
    if fields.is_empty() {
        fields.push("-FileName<FileName".to_owned());
    }
    args.extend(fields);
    args.extend(WRITE_ARGS.iter().map(|arg| (*arg).to_owned()));
    args.push(absolute(path));
    Ok(args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_like_exiftool_vendored() {
        assert_eq!(html_encode("Café & tea\n"), "Caf&#233; & tea&#10;");
        assert_eq!(html_encode("😀"), "&#128512;");
        assert_eq!(html_encode("\u{85}"), "\u{85}");
        assert_eq!(
            encode_write_value(&WriteValue::List(vec!["a".to_owned(), "b/c".to_owned()])),
            "a\u{1f}b/c"
        );
        assert_eq!(encode_write_value(&WriteValue::Number(1.5)), "1.5");
        assert_eq!(encode_write_value(&WriteValue::Null), "");
    }

    #[test]
    fn builds_write_args() {
        let args = write_args(
            "/a/b.jpg.xmp",
            &[
                (
                    "Description^".to_owned(),
                    WriteValue::String("hi".to_owned()),
                ),
                ("Rating^".to_owned(), WriteValue::Number(3.0)),
            ],
        )
        .unwrap_or_default();
        assert_eq!(
            args,
            [
                "-sep",
                "\u{1f}",
                "-E",
                "-api",
                "struct=2",
                "-Description^=hi",
                "-Rating^=3",
                "-api",
                "largefilesupport=1",
                "-overwrite_original",
                "/a/b.jpg.xmp"
            ]
        );
    }

    #[test]
    fn builds_read_args() {
        let args = read_args("/a/b.mp4", true);
        assert_eq!(
            &args[..4],
            ["-json", "-ee", "-api", UTF8_REPLACEMENT_FILTER]
        );
        assert_eq!(args[args.len() - 2], "-all");
        assert!(args.contains(&"-Rotation#".to_owned()));
        let args = read_args("/a/b.jpg", false);
        assert_eq!(&args[1..3], ["-api", "largefilesupport=1"]);
    }

    #[test]
    fn parses_binary_output() {
        let stdout = r#"[{"SourceFile":"/a.jpg","motionphotovideo":"base64:AAEC"}]"#;
        assert_eq!(
            parse_binary_output(stdout, "MotionPhotoVideo", None),
            Ok(vec![0, 1, 2])
        );
        assert!(parse_binary_output(r#"[{"SourceFile":"/a.jpg"}]"#, "X", None).is_err());
    }

    #[test]
    fn classifies_stderr() {
        let output = TaskOutput {
            stdout: String::new(),
            stderr: "Warning: [minor] Bad thing\nError: File not found - /x.jpg\n".to_owned(),
        };
        assert_eq!(
            output.first_error().as_deref(),
            Some("File not found - /x.jpg")
        );
    }
}

#[cfg(test)]
mod live_tests {
    use super::*;

    fn exiftool() -> Option<&'static ExifTool> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.data/exiftool/exiftool");
        if !path.is_file() {
            return None;
        }
        static TOOL: LazyLock<ExifTool> = LazyLock::new(|| {
            ExifTool::new(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../.data/exiftool/exiftool")
                    .to_string_lossy()
                    .into_owned(),
                2,
            )
        });
        Some(&TOOL)
    }

    fn asset(path: &str) -> String {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../e2e/test-assets")
            .join(path)
            .to_string_lossy()
            .into_owned()
    }

    #[tokio::test]
    async fn reads_writes_and_reports_errors() {
        let Some(tool) = exiftool() else {
            return;
        };
        let no_geo = |_: f64, _: f64| -> Result<Option<String>, String> { Ok(None) };
        let missing = tool.read_raw("/definitely/missing.jpg", false).await;
        assert!(
            matches!(missing, Err(ExifToolError::Task(ref message)) if message.contains("File not found"))
        );
        let mut handles = Vec::new();
        for _ in 0..6 {
            handles.push(tokio::spawn(async move {
                tool.read_raw(&asset("formats/jpg/el_torcal_rocks.jpg"), false)
                    .await
            }));
        }
        for handle in handles {
            let raw = handle
                .await
                .unwrap_or_else(|error| panic!("{error}"))
                .unwrap_or_else(|error| panic!("{error}"));
            assert!(raw.contains_key("ImageWidth"));
        }
        let tags = tool
            .read_tags(&asset("formats/jpg/el_torcal_rocks.jpg"), false, &no_geo)
            .await
            .unwrap_or_else(|error| panic!("{error}"));
        assert!(tags.contains_key("Make"));
        let dir = std::env::temp_dir().join(format!("immich-exiftool-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let sidecar = dir.join("a.jpg.xmp");
        let _ = std::fs::remove_file(&sidecar);
        let sidecar = sidecar.to_string_lossy().into_owned();
        tool.write_tags(
            &sidecar,
            &[
                (
                    "Description^".to_owned(),
                    WriteValue::String("Café".to_owned()),
                ),
                ("Rating^".to_owned(), WriteValue::Number(3.0)),
                (
                    "TagsList^".to_owned(),
                    WriteValue::List(vec!["a/b".to_owned(), "c".to_owned()]),
                ),
            ],
        )
        .await
        .unwrap_or_else(|error| panic!("{error}"));
        let raw = tool
            .read_raw(&sidecar, false)
            .await
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(
            raw.get("Description"),
            Some(&Value::String("Café".to_owned()))
        );
        assert_eq!(raw.get("Rating"), Some(&Value::from(3)));
        assert_eq!(raw.get("TagsList"), Some(&serde_json::json!(["a/b", "c"])));
        let _ = std::fs::remove_dir_all(&dir);
        tool.teardown().await;
    }
}
