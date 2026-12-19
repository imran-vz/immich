use std::io;

use axum::body::Body;
use axum::response::Response;
use bytes::Bytes;
use futures::SinkExt;
use futures::channel::mpsc;
use http::header::CONTENT_TYPE;
use http::{HeaderValue, StatusCode};
use immich_core::{ApiError, ApiResult};
use immich_openapi::SyncStreamDto;
use tokio::sync::oneshot;

use super::stream::{Disconnected, SyncSink, stream};
use crate::{Auth, Ctx};

const LOG_CONTEXT: &str = "SyncService";
const CONTENT_TYPE_JSONLINES: &str = "application/jsonlines+json";
const CHANNEL_CAPACITY: usize = 8;
const FLUSH_THRESHOLD: usize = 64 * 1024;

struct ChannelSink {
    sender: mpsc::Sender<io::Result<Bytes>>,
    started: Option<oneshot::Sender<ApiResult<()>>>,
    buffer: Vec<u8>,
}

impl ChannelSink {
    async fn flush(&mut self) -> Result<(), Disconnected> {
        if self.buffer.is_empty() {
            return Ok(());
        }
        let chunk = Bytes::from(std::mem::take(&mut self.buffer));
        self.sender
            .send(Ok(chunk))
            .await
            .map_err(|_| Disconnected)?;
        if let Some(started) = self.started.take() {
            let _ = started.send(Ok(()));
        }
        Ok(())
    }
}

impl SyncSink for ChannelSink {
    async fn send(&mut self, line: Vec<u8>) -> Result<(), Disconnected> {
        if self.sender.is_closed() {
            return Err(Disconnected);
        }
        self.buffer.extend_from_slice(&line);
        if self.started.is_some() || self.buffer.len() >= FLUSH_THRESHOLD {
            self.flush().await?;
        }
        Ok(())
    }
}

async fn run(ctx: Ctx, auth: Auth, dto: SyncStreamDto, mut sink: ChannelSink) {
    let result = stream(&ctx, &auth, &dto, &mut sink).await;
    match result {
        Ok(()) => {
            let _ = sink.flush().await;
            if let Some(started) = sink.started.take() {
                let _ = started.send(Ok(()));
            }
        }
        Err(error) => match sink.started.take() {
            Some(started) => {
                let _ = started.send(Err(error));
            }
            None => {
                tracing::error!(target: LOG_CONTEXT, "Sync stream failed after headers were sent: {error}");
                let _ = sink
                    .sender
                    .send(Err(io::Error::other(error.to_string())))
                    .await;
            }
        },
    }
}

fn handle_error(error: ApiError) -> ApiError {
    match error {
        ApiError::Internal(error) => {
            tracing::error!(target: "GlobalExceptionFilter", "Unknown error: {error:#}\n{error:?}");
            ApiError::http(
                StatusCode::INTERNAL_SERVER_ERROR,
                immich_core::error::INTERNAL_SERVER_ERROR_MESSAGE,
            )
        }
        other => other,
    }
}

pub async fn get_sync_stream(ctx: &Ctx, auth: &Auth, dto: SyncStreamDto) -> ApiResult<Response> {
    let (sender, receiver) = mpsc::channel::<io::Result<Bytes>>(CHANNEL_CAPACITY);
    let (started_sender, started_receiver) = oneshot::channel();
    let sink = ChannelSink {
        sender,
        started: Some(started_sender),
        buffer: Vec::new(),
    };
    tokio::spawn(crate::resource::with_correlation_id(
        crate::resource::current_correlation_id(),
        run(ctx.clone(), auth.clone(), dto, sink),
    ));

    match started_receiver.await {
        Ok(Ok(())) => {}
        Ok(Err(error)) => return Err(handle_error(error)),
        Err(_) => {
            return Err(ApiError::internal(anyhow::anyhow!(
                "sync stream ended unexpectedly"
            )));
        }
    }

    let mut response = Response::new(Body::from_stream(receiver));
    *response.status_mut() = StatusCode::OK;
    response.headers_mut().insert(
        CONTENT_TYPE,
        HeaderValue::from_static(CONTENT_TYPE_JSONLINES),
    );
    Ok(response)
}
