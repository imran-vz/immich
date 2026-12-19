use std::fmt;
use std::sync::Arc;
use std::task::{Context, Poll};

use futures::future::BoxFuture;
use http::{HeaderMap, HeaderValue, Request, Response};
use rand::RngExt;
use tower_layer::Layer;
use tower_service::Service;
use tracing::Instrument;

use crate::enums::ImmichHeader;

pub const CORRELATION_ID_LENGTH: usize = 8;
const BASE36: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CorrelationId(Arc<str>);

impl CorrelationId {
    pub fn new(value: impl Into<Arc<str>>) -> Self {
        Self(value.into())
    }

    pub fn generate() -> Self {
        let mut rng = rand::rng();
        let id: String = (0..CORRELATION_ID_LENGTH)
            .map(|_| char::from(BASE36[rng.random_range(0..BASE36.len())]))
            .collect();
        Self(id.into())
    }

    pub fn from_headers(headers: &HeaderMap) -> Option<Self> {
        let values: Vec<&str> = headers
            .get_all(ImmichHeader::CorrelationId.header_name())
            .iter()
            .filter_map(|value| value.to_str().ok())
            .collect();
        let joined = values.join(", ");
        if joined.is_empty() {
            None
        } else {
            Some(Self(joined.into()))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn header_value(&self) -> Option<HeaderValue> {
        HeaderValue::from_str(&self.0).ok()
    }
}

impl fmt::Display for CorrelationId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

pub fn layer() -> CorrelationLayer {
    CorrelationLayer
}

#[derive(Debug, Clone, Copy, Default)]
pub struct CorrelationLayer;

impl<S> Layer<S> for CorrelationLayer {
    type Service = CorrelationService<S>;

    fn layer(&self, inner: S) -> Self::Service {
        CorrelationService { inner }
    }
}

#[derive(Debug, Clone)]
pub struct CorrelationService<S> {
    inner: S,
}

impl<S, ReqBody, ResBody> Service<Request<ReqBody>> for CorrelationService<S>
where
    S: Service<Request<ReqBody>, Response = Response<ResBody>> + Send + 'static,
    S::Future: Send + 'static,
{
    type Response = Response<ResBody>;
    type Error = S::Error;
    type Future = BoxFuture<'static, Result<Self::Response, Self::Error>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, mut request: Request<ReqBody>) -> Self::Future {
        let id =
            CorrelationId::from_headers(request.headers()).unwrap_or_else(CorrelationId::generate);
        request.extensions_mut().insert(id.clone());
        let span = tracing::info_span!("request", correlation_id = %id);
        let future = self.inner.call(request);
        Box::pin(
            async move {
                let mut response = future.await?;
                if let Some(value) = id.header_value() {
                    response
                        .headers_mut()
                        .insert(ImmichHeader::CorrelationId.header_name(), value);
                }
                Ok(response)
            }
            .instrument(span),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::convert::Infallible;
    use tower::{ServiceBuilder, ServiceExt};

    async fn run(request: Request<()>) -> (Response<String>, Option<CorrelationId>) {
        let service =
            ServiceBuilder::new()
                .layer(layer())
                .service_fn(|request: Request<()>| async move {
                    let id = request.extensions().get::<CorrelationId>().cloned();
                    Ok::<_, Infallible>(Response::new(
                        id.map(|id| id.to_string()).unwrap_or_default(),
                    ))
                });
        let response = match service.oneshot(request).await {
            Ok(response) => response,
            Err(error) => match error {},
        };
        let header = response
            .headers()
            .get("X-Correlation-ID")
            .and_then(|value| value.to_str().ok())
            .map(CorrelationId::new);
        (response, header)
    }

    #[tokio::test]
    async fn echoes_incoming_header() {
        let request = Request::builder()
            .header("x-correlation-id", "abc123")
            .body(())
            .unwrap_or_default();
        let (response, header) = run(request).await;
        assert_eq!(header.as_ref().map(CorrelationId::as_str), Some("abc123"));
        assert_eq!(response.body(), "abc123");
    }

    #[tokio::test]
    async fn generates_base36_id() {
        let (response, header) = run(Request::new(())).await;
        let id = header.map(|id| id.to_string()).unwrap_or_default();
        assert_eq!(id.len(), CORRELATION_ID_LENGTH);
        assert!(id.bytes().all(|b| BASE36.contains(&b)));
        assert_eq!(response.body(), &id);
    }

    #[tokio::test]
    async fn empty_header_generates_id() {
        let request = Request::builder()
            .header("x-correlation-id", "")
            .body(())
            .unwrap_or_default();
        let (_, header) = run(request).await;
        assert_eq!(
            header.map(|id| id.to_string().len()),
            Some(CORRELATION_ID_LENGTH)
        );
    }
}
