use std::collections::VecDeque;
use std::path::Path;
use std::process::Stdio;

use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::process::Command;

use super::types::TranscodeCommand;

const LOG_CONTEXT: &str = "MediaRepository";
const NICENESS: &str = "10";
const MAX_STDERR_LINES: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{message}")]
pub struct FfmpegError {
    pub message: String,
    pub stderr: String,
}

impl FfmpegError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            stderr: String::new(),
        }
    }
}

fn which(name: &str) -> Option<String> {
    let paths = std::env::var_os("PATH")?;
    std::env::split_paths(&paths)
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.is_file())
        .map(|candidate| candidate.to_string_lossy().into_owned())
}

fn resolve_binary(env: &str, name: &str) -> String {
    std::env::var(env)
        .ok()
        .filter(|path| !path.is_empty() && Path::new(path).exists())
        .or_else(|| which(name))
        .unwrap_or_default()
}

pub fn ffmpeg_path() -> String {
    resolve_binary("FFMPEG_PATH", "ffmpeg")
}

pub fn ffprobe_path() -> String {
    resolve_binary("FFPROBE_PATH", "ffprobe")
}

pub fn split_options(options: &[String]) -> Vec<String> {
    options
        .iter()
        .flat_map(|option| {
            let parts: Vec<&str> = option.split(' ').collect();
            if parts.len() == 2 {
                vec![parts[0].to_owned(), parts[1].to_owned()]
            } else {
                vec![option.clone()]
            }
        })
        .collect()
}

fn is_file_target(target: &str) -> bool {
    let bytes = target.as_bytes();
    let letters = bytes
        .iter()
        .take_while(|byte| byte.is_ascii_alphabetic())
        .count();
    let has_protocol = letters >= 2 && bytes.get(letters) == Some(&b':');
    !has_protocol || target[..letters].eq_ignore_ascii_case("file")
}

pub fn transcode_args(
    input: &str,
    output: &str,
    command: &TranscodeCommand,
    extra: &[&str],
) -> Vec<String> {
    let mut args = split_options(&command.input_options);
    args.push("-i".to_owned());
    args.push(input.to_owned());
    if is_file_target(output) {
        args.push("-y".to_owned());
    }
    args.extend(split_options(&command.output_options));
    args.extend(extra.iter().map(|value| (*value).to_owned()));
    args.push(output.to_owned());
    args
}

pub fn stream_args(input: &str, command: &TranscodeCommand) -> Vec<String> {
    let mut args = split_options(&command.input_options);
    args.push("-i".to_owned());
    args.push(input.to_owned());
    args.extend(split_options(&command.output_options));
    args.push("pipe:1".to_owned());
    args
}

pub fn first_pass_args(input: &str, output: &str, command: &TranscodeCommand) -> Vec<String> {
    transcode_args(
        input,
        "/dev/null",
        command,
        &["-pass", "1", "-passlogfile", output, "-f", "null"],
    )
}

pub fn second_pass_args(input: &str, output: &str, command: &TranscodeCommand) -> Vec<String> {
    transcode_args(
        input,
        output,
        command,
        &["-pass", "2", "-passlogfile", output],
    )
}

pub fn nice_args(args: &[String]) -> Vec<String> {
    let mut full = vec!["-n".to_owned(), NICENESS.to_owned(), ffmpeg_path()];
    full.extend(args.iter().cloned());
    full
}

pub fn ffmpeg_extract_frame_args(input: &str, command: &TranscodeCommand) -> Vec<String> {
    stream_args(input, command)
}

pub fn extract_error(stderr: &str) -> String {
    let mut messages: Vec<&str> = Vec::new();
    for line in split_lines(stderr) {
        if line.starts_with(' ') || line.starts_with('[') {
            messages.clear();
        } else {
            messages.push(line);
        }
    }
    messages.join("\n")
}

fn split_lines(value: &str) -> impl Iterator<Item = &str> {
    value.split('\n').flat_map(|line| line.split('\r'))
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct ProgressEvent {
    pub frames: Option<i64>,
    pub current_fps: Option<i64>,
}

pub fn parse_progress_line(line: &str) -> Option<ProgressEvent> {
    let mut normalized = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        normalized.push(c);
        if c == '=' {
            while chars.peek().is_some_and(|next| next.is_whitespace()) {
                chars.next();
            }
        }
    }
    let mut event = ProgressEvent::default();
    for part in normalized.trim().split(' ') {
        let (key, value) = part.split_once('=')?;
        match key {
            "frame" => event.frames = super::js::parse_int(value),
            "fps" => event.current_fps = super::js::parse_int(value),
            _ => {}
        }
    }
    Some(event)
}

struct ProgressLogger {
    frame_count: i64,
    frame_interval: i64,
    last_progress_frame: i64,
    output_text: String,
}

impl ProgressLogger {
    fn new(command: &TranscodeCommand, output: &str) -> Option<Self> {
        let frame_count = command.progress.frame_count;
        let percent = command.progress.percent_interval as f64;
        let frame_interval = (frame_count as f64 / (100.0 / percent)).ceil() as i64;
        let enabled = tracing::enabled!(target: LOG_CONTEXT, tracing::Level::DEBUG);
        if !enabled || frame_count == 0 || frame_interval == 0 {
            return None;
        }
        Some(Self {
            frame_count,
            frame_interval,
            last_progress_frame: 0,
            output_text: output.rsplit('/').next().unwrap_or(output).to_owned(),
        })
    }

    fn on_line(&mut self, line: &str) {
        let Some(event) = parse_progress_line(line) else {
            return;
        };
        let Some(frames) = event.frames else {
            return;
        };
        if frames - self.last_progress_frame < self.frame_interval {
            return;
        }
        self.last_progress_frame = frames;
        let percent = format!("{:.2}", (frames as f64 / self.frame_count as f64) * 100.0);
        let ms = match event.current_fps {
            Some(fps) if fps != 0 => {
                ((self.frame_count - frames) as f64 / fps as f64).floor() as i64 * 1000
            }
            _ => 0,
        };
        let duration = if ms == 0 {
            String::new()
        } else {
            human_duration(ms)
        };
        let estimate = if duration.is_empty() {
            String::new()
        } else {
            format!(", estimated {duration} remaining")
        };
        tracing::debug!(
            target: LOG_CONTEXT,
            "Transcoding {percent}% done{estimate} for output {}",
            self.output_text
        );
    }
}

fn human_duration(ms: i64) -> String {
    let negative = ms < 0;
    let mut rest = ms.abs();
    let units = [(3_600_000, "h"), (60_000, "m"), (1000, "s"), (1, "ms")];
    let mut parts = Vec::new();
    for (size, unit) in units {
        let value = rest / size;
        rest %= size;
        if value != 0 {
            parts.push(format!("{}{value}{unit}", if negative { "-" } else { "" }));
        }
    }
    parts.join(", ")
}

async fn run_ffmpeg(
    args: Vec<String>,
    output: &str,
    command: &TranscodeCommand,
) -> Result<(), FfmpegError> {
    let full = nice_args(&args);
    if full[2].is_empty() {
        return Err(FfmpegError::new("Cannot find ffmpeg"));
    }
    tracing::debug!(target: LOG_CONTEXT, "ffmpeg {}", full.join(" "));
    let mut child = Command::new("nice")
        .args(&full)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| FfmpegError::new(error.to_string()))?;

    let mut progress = ProgressLogger::new(command, output);
    let mut ring: VecDeque<String> = VecDeque::with_capacity(MAX_STDERR_LINES);
    if let Some(stderr) = child.stderr.take() {
        let mut reader = BufReader::new(stderr);
        let mut buffer = Vec::new();
        loop {
            buffer.clear();
            let read = read_line(&mut reader, &mut buffer).await;
            match read {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    let line = String::from_utf8_lossy(&buffer)
                        .trim_end_matches(['\r', '\n'])
                        .to_owned();
                    if let Some(progress) = progress.as_mut() {
                        progress.on_line(&line);
                    }
                    if ring.len() == MAX_STDERR_LINES {
                        ring.pop_front();
                    }
                    ring.push_back(line);
                }
            }
        }
    }

    let status = child
        .wait()
        .await
        .map_err(|error| FfmpegError::new(error.to_string()))?;
    if status.success() {
        return Ok(());
    }
    let stderr = ring
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join("\n");
    let message = match status.code() {
        Some(code) => format!("ffmpeg exited with code {code}: {}", extract_error(&stderr)),
        None => "ffmpeg was killed with signal".to_owned(),
    };
    tracing::error!(target: LOG_CONTEXT, "{}", if stderr.is_empty() { &message } else { &stderr });
    Err(FfmpegError { message, stderr })
}

async fn read_line<R: AsyncBufReadExt + Unpin>(
    reader: &mut R,
    buffer: &mut Vec<u8>,
) -> std::io::Result<usize> {
    let mut total = 0;
    loop {
        let available = reader.fill_buf().await?;
        if available.is_empty() {
            return Ok(total);
        }
        let position = available
            .iter()
            .position(|byte| *byte == b'\n' || *byte == b'\r');
        match position {
            Some(index) => {
                buffer.extend_from_slice(&available[..=index]);
                reader.consume(index + 1);
                return Ok(total + index + 1);
            }
            None => {
                let length = available.len();
                buffer.extend_from_slice(available);
                reader.consume(length);
                total += length;
            }
        }
    }
}

pub async fn transcode(
    input: &str,
    output: &str,
    command: &TranscodeCommand,
) -> Result<(), FfmpegError> {
    if !command.two_pass {
        return run_ffmpeg(transcode_args(input, output, command, &[]), output, command).await;
    }

    run_ffmpeg(
        first_pass_args(input, output, command),
        "/dev/null",
        command,
    )
    .await?;
    run_ffmpeg(second_pass_args(input, output, command), output, command).await?;
    let log = format!("{output}-0.log");
    if let Err(error) = tokio::fs::remove_file(&log).await {
        tracing::error!(target: LOG_CONTEXT, "{error}");
    }
    let mbtree = format!("{output}-0.log.mbtree");
    if let Err(error) = tokio::fs::remove_file(&mbtree).await
        && error.kind() != std::io::ErrorKind::NotFound
    {
        tracing::error!(target: LOG_CONTEXT, "{error}");
    }
    Ok(())
}

pub async fn get_video_frame(
    input: &str,
    command: &TranscodeCommand,
) -> Result<Vec<u8>, FfmpegError> {
    if command.two_pass {
        return Err(FfmpegError::new(
            "Two-pass transcoding does not support writing to a stream",
        ));
    }
    let full = nice_args(&stream_args(input, command));
    if full[2].is_empty() {
        return Err(FfmpegError::new("Cannot find ffmpeg"));
    }
    tracing::debug!(target: LOG_CONTEXT, "ffmpeg {}", full.join(" "));
    let mut child = Command::new("nice")
        .args(&full)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| FfmpegError::new(error.to_string()))?;
    let mut stdout = child.stdout.take();
    let mut stderr = child.stderr.take();
    let read_stdout = async {
        let mut data = Vec::new();
        if let Some(stdout) = stdout.as_mut() {
            stdout.read_to_end(&mut data).await.map(|_| data)
        } else {
            Ok(data)
        }
    };
    let read_stderr = async {
        let mut data = Vec::new();
        if let Some(stderr) = stderr.as_mut() {
            let _ = stderr.read_to_end(&mut data).await;
        }
        data
    };
    let (data, stderr) = tokio::join!(read_stdout, read_stderr);
    let data = data.map_err(|error| FfmpegError::new(error.to_string()))?;
    let status = child
        .wait()
        .await
        .map_err(|error| FfmpegError::new(error.to_string()))?;
    if status.success() {
        return Ok(data);
    }
    let stderr = String::from_utf8_lossy(&stderr).into_owned();
    let tail: Vec<&str> = split_lines(&stderr)
        .filter(|line| !line.is_empty())
        .collect();
    let tail = tail[tail.len().saturating_sub(MAX_STDERR_LINES)..].join("\n");
    let message = match status.code() {
        Some(code) => format!("ffmpeg exited with code {code}: {}", extract_error(&tail)),
        None => "ffmpeg was killed with signal".to_owned(),
    };
    tracing::error!(target: LOG_CONTEXT, "{}", if tail.is_empty() { &message } else { &tail });
    Err(FfmpegError {
        message,
        stderr: tail,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::video::types::Progress;

    fn command(input: &[&str], output: &[&str], two_pass: bool) -> TranscodeCommand {
        TranscodeCommand {
            input_options: input.iter().map(|value| (*value).to_owned()).collect(),
            output_options: output.iter().map(|value| (*value).to_owned()).collect(),
            two_pass,
            progress: Progress {
                frame_count: 100,
                percent_interval: 5,
            },
        }
    }

    #[test]
    fn builds_fluent_ffmpeg_argv() {
        let cmd = command(
            &["-threads", "1"],
            &["-c:v", "h264", "-vf", "scale=-2:720"],
            false,
        );
        assert_eq!(
            transcode_args("/in.mov", "/out.mp4", &cmd, &[]),
            [
                "-threads",
                "1",
                "-i",
                "/in.mov",
                "-y",
                "-c:v",
                "h264",
                "-vf",
                "scale=-2:720",
                "/out.mp4"
            ]
        );
    }

    #[test]
    fn splits_two_word_options_only() {
        let cmd = command(&[], &["-f null", "a b c", "-x"], false);
        assert_eq!(
            split_options(&cmd.output_options),
            ["-f", "null", "a b c", "-x"]
        );
    }

    #[test]
    fn builds_two_pass_argv() {
        let cmd = command(&[], &["-c:v", "libvpx-vp9"], true);
        assert_eq!(
            first_pass_args("/in", "/out.mp4", &cmd),
            [
                "-i",
                "/in",
                "-y",
                "-c:v",
                "libvpx-vp9",
                "-pass",
                "1",
                "-passlogfile",
                "/out.mp4",
                "-f",
                "null",
                "/dev/null"
            ]
        );
        assert_eq!(
            second_pass_args("/in", "/out.mp4", &cmd),
            [
                "-i",
                "/in",
                "-y",
                "-c:v",
                "libvpx-vp9",
                "-pass",
                "2",
                "-passlogfile",
                "/out.mp4",
                "/out.mp4"
            ]
        );
    }

    #[test]
    fn stream_output_has_no_overwrite_flag() {
        let cmd = command(&["-skip_frame", "nointra"], &["-frames:v", "1"], false);
        assert_eq!(
            ffmpeg_extract_frame_args("/in", &cmd),
            [
                "-skip_frame",
                "nointra",
                "-i",
                "/in",
                "-frames:v",
                "1",
                "pipe:1"
            ]
        );
    }

    #[test]
    fn extracts_trailing_error_lines() {
        let stderr = "ffmpeg version x\n  built with\n[in] bad\nError opening\nConversion failed!";
        assert_eq!(extract_error(stderr), "Error opening\nConversion failed!");
    }

    #[test]
    fn parses_progress_lines() {
        let event = parse_progress_line(
            "frame=  120 fps= 30 q=28.0 size=  512kB time=00:00:04.00 bitrate=1048.6kbits/s speed=1x",
        );
        assert_eq!(
            event,
            Some(ProgressEvent {
                frames: Some(120),
                current_fps: Some(30)
            })
        );
        assert_eq!(parse_progress_line("Stream mapping:"), None);
    }
}
