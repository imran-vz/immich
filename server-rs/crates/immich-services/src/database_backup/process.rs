use std::io::Read;
use std::process::{ExitStatus, Stdio};
use std::sync::Arc;
use std::time::Duration;

use futures::TryFutureExt;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::process::{Child, Command};
use tokio::sync::mpsc;

use super::BackupError;
use super::postgres::PgLaunch;
use super::transform::{OwnerTransform, SqlProgress};

const CHUNK: usize = 64 * 1024;
pub(super) const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compression {
    pub command: String,
    pub args: Vec<String>,
}

pub fn is_command_available(command: &str) -> bool {
    let Some(path) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path)
        .filter(|directory| !directory.as_os_str().is_empty())
        .any(|directory| {
            rustix::fs::access(directory.join(command), rustix::fs::Access::EXEC_OK).is_ok()
        })
}

pub fn compression_command() -> Compression {
    if is_command_available("pigz") {
        let parallelism = std::thread::available_parallelism()
            .map(usize::from)
            .unwrap_or(1);
        let processes = ((parallelism as f64 * 0.75).floor() as usize).clamp(1, 32);
        return Compression {
            command: "pigz".to_owned(),
            args: vec![
                "--rsyncable".to_owned(),
                "--processes".to_owned(),
                processes.to_string(),
            ],
        };
    }
    Compression {
        command: "gzip".to_owned(),
        args: vec!["--rsyncable".to_owned()],
    }
}

fn postgres_command(launch: &PgLaunch) -> Command {
    let mut command = Command::new(&launch.bin);
    command.args(&launch.args).env_clear();
    if let Some(path) = std::env::var_os("PATH") {
        command.env("PATH", path);
    }
    command.env("PGPASSWORD", &launch.password);
    command
}

fn spawn(mut command: Command, name: &str) -> Result<Child, BackupError> {
    command.kill_on_drop(true).stderr(Stdio::piped());
    command.spawn().map_err(|error| {
        let code = match error.kind() {
            std::io::ErrorKind::NotFound => "ENOENT".to_owned(),
            std::io::ErrorKind::PermissionDenied => "EACCES".to_owned(),
            _ => error.to_string(),
        };
        BackupError::Message(format!("spawn {name} {code}"))
    })
}

async fn read_all(mut reader: impl AsyncRead + Unpin) -> String {
    let mut buffer = Vec::new();
    let _ = reader.read_to_end(&mut buffer).await;
    String::from_utf8_lossy(&buffer).into_owned()
}

fn exit_code(status: ExitStatus) -> String {
    status
        .code()
        .map(|code| code.to_string())
        .unwrap_or_else(|| "null".to_owned())
}

async fn wait(mut child: Child, name: &str) -> Result<(), BackupError> {
    let stderr = child.stderr.take();
    let stderr = async {
        match stderr {
            Some(stderr) => read_all(stderr).await,
            None => String::new(),
        }
    };
    let (status, stderr) = tokio::join!(child.wait(), stderr);
    let status = status.map_err(BackupError::from_display)?;
    tracing::info!(target: "ProcessRepository", "{name} exited ({})", exit_code(status));
    if status.success() {
        Ok(())
    } else {
        Err(BackupError::Message(format!(
            "{name} non-zero exit code ({})\n{stderr}",
            exit_code(status)
        )))
    }
}

async fn pump(
    mut source: impl AsyncRead + Unpin,
    mut sink: impl AsyncWrite + Unpin,
) -> Result<(), BackupError> {
    let mut buffer = vec![0u8; CHUNK];
    let mut writable = true;
    loop {
        let read = source
            .read(&mut buffer)
            .await
            .map_err(BackupError::from_display)?;
        if read == 0 {
            break;
        }
        if writable && sink.write_all(&buffer[..read]).await.is_err() {
            writable = false;
        }
    }
    if writable {
        let _ = sink.shutdown().await;
    }
    Ok(())
}

async fn write_output(
    mut source: impl AsyncRead + Unpin,
    sink: &mut (impl AsyncWrite + Unpin),
) -> std::io::Result<()> {
    tokio::io::copy(&mut source, sink).await?;
    sink.flush().await
}

pub async fn dump_to_file(
    launch: &PgLaunch,
    compression: &Compression,
    path: &str,
) -> Result<(), BackupError> {
    let mut pg_dump = postgres_command(launch);
    pg_dump.stdin(Stdio::null()).stdout(Stdio::piped());
    let mut pg_dump = spawn(pg_dump, &launch.bin)?;

    let mut gzip = Command::new(&compression.command);
    gzip.args(&compression.args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped());
    let mut gzip = spawn(gzip, &compression.command)?;

    let mut file = tokio::fs::File::create(path)
        .await
        .map_err(|error| BackupError::from_io(&error, "open", path))?;

    let (Some(dump_out), Some(gzip_in), Some(gzip_out)) =
        (pg_dump.stdout.take(), gzip.stdin.take(), gzip.stdout.take())
    else {
        return Err(BackupError::Message(
            "Unable to open process pipes".to_owned(),
        ));
    };

    let output = async {
        write_output(gzip_out, &mut file).await?;
        file.sync_all().await
    };

    tokio::try_join!(
        pump(dump_out, gzip_in),
        output.map_err(|error| BackupError::from_io(&error, "write", path)),
        wait(pg_dump, &launch.bin),
        wait(gzip, &compression.command),
    )?;
    Ok(())
}

pub enum Input {
    Text(String),
    File { path: String, gunzip: bool },
}

fn read_input(inputs: Vec<Input>, sender: &mpsc::Sender<Result<Vec<u8>, BackupError>>) {
    for input in inputs {
        match input {
            Input::Text(text) => {
                if sender.blocking_send(Ok(text.into_bytes())).is_err() {
                    return;
                }
            }
            Input::File { path, gunzip } => {
                let file = match std::fs::File::open(&path) {
                    Ok(file) => file,
                    Err(error) => {
                        let _ =
                            sender.blocking_send(Err(BackupError::from_io(&error, "open", &path)));
                        return;
                    }
                };
                let mut reader: Box<dyn Read> = if gunzip {
                    Box::new(flate2::read::MultiGzDecoder::new(std::io::BufReader::new(
                        file,
                    )))
                } else {
                    Box::new(file)
                };
                loop {
                    let mut buffer = vec![0u8; CHUNK];
                    match reader.read(&mut buffer) {
                        Ok(0) => break,
                        Ok(read) => {
                            buffer.truncate(read);
                            if sender.blocking_send(Ok(buffer)).is_err() {
                                return;
                            }
                        }
                        Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                        Err(error) => {
                            let _ = sender.blocking_send(Err(BackupError::from_display(error)));
                            return;
                        }
                    }
                }
            }
        }
    }
}

pub async fn run_psql<F>(
    launch: &PgLaunch,
    inputs: Vec<Input>,
    mut owner: Option<OwnerTransform>,
    on_progress: F,
) -> Result<Arc<SqlProgress>, BackupError>
where
    F: Fn(f64) + Send + Sync,
{
    let mut psql = postgres_command(launch);
    psql.stdin(Stdio::piped()).stdout(Stdio::piped());
    let mut psql = spawn(psql, &launch.bin)?;
    let (Some(mut stdin), Some(mut stdout)) = (psql.stdin.take(), psql.stdout.take()) else {
        return Err(BackupError::Message(
            "Unable to open process pipes".to_owned(),
        ));
    };

    let progress = Arc::new(SqlProgress::new());
    let (sender, mut receiver) = mpsc::channel(8);
    let reader = tokio::task::spawn_blocking(move || read_input(inputs, &sender));

    let source_progress = progress.clone();
    let source = async move {
        let mut writable = true;
        while let Some(chunk) = receiver.recv().await {
            let chunk = chunk?;
            let chunk = match owner.as_mut() {
                Some(owner) => owner.transform(chunk),
                None => chunk,
            };
            source_progress.on_source(&chunk);
            if writable && stdin.write_all(&chunk).await.is_err() {
                writable = false;
            }
        }
        source_progress.end_source();
        if writable {
            let _ = stdin.shutdown().await;
        }
        drop(stdin);
        Ok::<(), BackupError>(())
    };

    let sink_progress = progress.clone();
    let sink = async move {
        let mut buffer = vec![0u8; CHUNK];
        loop {
            match stdout.read(&mut buffer).await {
                Ok(0) | Err(_) => break,
                Ok(read) => sink_progress.on_sink(&buffer[..read]),
            }
        }
        Ok::<(), BackupError>(())
    };

    let ticker_progress = progress.clone();
    let ticker = async {
        let mut interval = tokio::time::interval(PROGRESS_INTERVAL);
        interval.tick().await;
        loop {
            interval.tick().await;
            if let Some(value) = ticker_progress.take_progress() {
                on_progress(value);
            }
        }
    };

    let work = async { tokio::try_join!(source, sink, wait(psql, &launch.bin)).map(|_| ()) };
    let result = tokio::select! {
        result = work => result,
        _ = ticker => Ok(()),
    };
    reader.abort();
    result.map(|()| progress)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn output_write_failures_are_reported() {
        let mut written = Vec::new();
        assert!(write_output(&b"dump"[..], &mut written).await.is_ok());
        assert_eq!(written, b"dump");

        let (mut sink, peer) = tokio::io::duplex(1);
        drop(peer);
        assert!(write_output(&b"dump"[..], &mut sink).await.is_err());
    }
}
