use std::io;
use std::time::Duration;

use axum::body::Body;
use futures::StreamExt;
use tokio::io::AsyncWriteExt;
use tokio_util::sync::CancellationToken;

pub const IDLE_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug)]
pub enum PipeError {
    Aborted,
    Destroyed,
    Write(io::Error),
}

pub struct PipeOptions<'a> {
    pub abort: Option<&'a CancellationToken>,
    pub hasher: Option<&'a mut ring::digest::Context>,
    pub sync: bool,
}

pub async fn open(path: &str, append: bool, exclusive: bool) -> io::Result<tokio::fs::File> {
    let mut options = tokio::fs::OpenOptions::new();
    options.write(true);
    if append {
        options.append(true).create(true);
    } else if exclusive {
        options.create_new(true);
    } else {
        options.create(true).truncate(true);
    }
    options.open(path).await
}

async fn next_chunk(
    stream: &mut axum::body::BodyDataStream,
    abort: Option<&CancellationToken>,
) -> Result<Option<bytes::Bytes>, PipeError> {
    let read = tokio::time::timeout(IDLE_TIMEOUT, stream.next());
    let frame = match abort {
        Some(abort) => tokio::select! {
            biased;
            () = abort.cancelled() => return Err(PipeError::Aborted),
            frame = read => frame,
        },
        None => read.await,
    };
    match frame {
        Err(_) | Ok(Some(Err(_))) => Err(PipeError::Destroyed),
        Ok(None) => Ok(None),
        Ok(Some(Ok(chunk))) => Ok(Some(chunk)),
    }
}

pub async fn pipe(
    body: Body,
    mut file: tokio::fs::File,
    options: PipeOptions<'_>,
) -> Result<(), PipeError> {
    let PipeOptions {
        abort,
        mut hasher,
        sync,
    } = options;
    let mut stream = body.into_data_stream();
    let mut result = Ok(());
    loop {
        match next_chunk(&mut stream, abort).await {
            Ok(Some(chunk)) => {
                if let Some(hasher) = hasher.as_deref_mut() {
                    hasher.update(&chunk);
                }
                if let Err(error) = file.write_all(&chunk).await {
                    result = Err(PipeError::Write(error));
                    break;
                }
            }
            Ok(None) => break,
            Err(error) => {
                result = Err(error);
                break;
            }
        }
    }
    let flushed = file.flush().await;
    let synced = if sync && result.is_ok() && flushed.is_ok() {
        file.sync_all().await
    } else {
        Ok(())
    };
    drop(file);
    result?;
    flushed.map_err(PipeError::Write)?;
    synced.map_err(PipeError::Write)
}
