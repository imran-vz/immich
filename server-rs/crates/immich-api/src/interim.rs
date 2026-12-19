use std::future::Future;
use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard};
use std::task::{Context, Poll, Waker};

use axum::Router;
use axum::extract::{ConnectInfo, Request};
use axum::middleware::{Next, from_fn};
use axum::response::Response;
use axum::serve::{IncomingStream, Listener};
use http::Version;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::{TcpListener, TcpStream};

#[derive(Default)]
struct State {
    pending: Vec<u8>,
    waker: Option<Waker>,
    read_waker: Option<Waker>,
    aborted: bool,
}

#[derive(Clone, Default)]
pub struct Interim {
    state: Arc<Mutex<State>>,
}

impl Interim {
    fn state(&self) -> MutexGuard<'_, State> {
        match self.state.lock() {
            Ok(state) => state,
            Err(poisoned) => poisoned.into_inner(),
        }
    }

    pub fn send(&self, status: u16, reason: &str, headers: &[(&str, String)]) {
        let mut head = format!("HTTP/1.1 {status} {reason}\r\n");
        for (name, value) in headers {
            head.push_str(&format!("{name}: {value}\r\n"));
        }
        head.push_str("\r\n");
        let mut state = self.state();
        state.pending.extend_from_slice(head.as_bytes());
        if let Some(waker) = state.waker.take() {
            waker.wake();
        }
    }

    pub fn abort(&self) {
        let mut state = self.state();
        state.aborted = true;
        if let Some(waker) = state.read_waker.take() {
            waker.wake();
        }
    }

    fn poll_aborted(&self, cx: &Context<'_>) -> bool {
        let mut state = self.state();
        if !state.aborted {
            state.read_waker = Some(cx.waker().clone());
        }
        state.aborted
    }
}

pub struct InterimIo<T> {
    io: T,
    interim: Interim,
}

impl<T: AsyncWrite + Unpin> InterimIo<T> {
    fn drain(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let mut state = self.interim.state();
        state.waker = Some(cx.waker().clone());
        while !state.pending.is_empty() {
            match Pin::new(&mut self.io).poll_write(cx, &state.pending) {
                Poll::Ready(Ok(0)) => return Poll::Ready(Err(io::ErrorKind::WriteZero.into())),
                Poll::Ready(Ok(written)) => {
                    state.pending.drain(..written);
                }
                Poll::Ready(Err(error)) => return Poll::Ready(Err(error)),
                Poll::Pending => return Poll::Pending,
            }
        }
        Poll::Ready(Ok(()))
    }
}

impl<T: AsyncRead + AsyncWrite + Unpin> AsyncRead for InterimIo<T> {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        if let Poll::Ready(Err(error)) = this.drain(cx) {
            return Poll::Ready(Err(error));
        }
        if this.interim.poll_aborted(cx) {
            return Poll::Ready(Ok(()));
        }
        Pin::new(&mut this.io).poll_read(cx, buf)
    }
}

impl<T: AsyncWrite + Unpin> AsyncWrite for InterimIo<T> {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        let this = self.get_mut();
        match this.drain(cx) {
            Poll::Ready(Ok(())) => Pin::new(&mut this.io).poll_write(cx, buf),
            Poll::Ready(Err(error)) => Poll::Ready(Err(error)),
            Poll::Pending => Poll::Pending,
        }
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        match this.drain(cx) {
            Poll::Ready(Ok(())) => Pin::new(&mut this.io).poll_flush(cx),
            other => other,
        }
    }

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        match this.drain(cx) {
            Poll::Ready(Ok(())) => Pin::new(&mut this.io).poll_shutdown(cx),
            other => other,
        }
    }
}

pub struct InterimListener(pub TcpListener);

impl Listener for InterimListener {
    type Io = InterimIo<TcpStream>;
    type Addr = SocketAddr;

    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        let (io, addr) = Listener::accept(&mut self.0).await;
        (
            InterimIo {
                io,
                interim: Interim::default(),
            },
            addr,
        )
    }

    fn local_addr(&self) -> io::Result<Self::Addr> {
        Listener::local_addr(&self.0)
    }
}

#[derive(Clone)]
pub struct Peer {
    addr: SocketAddr,
    interim: Interim,
}

impl axum::extract::connect_info::Connected<IncomingStream<'_, InterimListener>> for Peer {
    fn connect_info(stream: IncomingStream<'_, InterimListener>) -> Self {
        Self {
            addr: *stream.remote_addr(),
            interim: stream.io().interim.clone(),
        }
    }
}

async fn layer(ConnectInfo(peer): ConnectInfo<Peer>, mut request: Request, next: Next) -> Response {
    let http11 = request.version() == Version::HTTP_11;
    request.extensions_mut().insert(ConnectInfo(peer.addr));
    if http11 {
        request.extensions_mut().insert(peer.interim);
    }
    next.run(request).await
}

pub async fn serve(
    listener: TcpListener,
    router: Router,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> io::Result<()> {
    axum::serve(
        InterimListener(listener),
        router
            .layer(from_fn(layer))
            .into_make_service_with_connect_info::<Peer>(),
    )
    .with_graceful_shutdown(shutdown)
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::routing::post;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    async fn handler(request: Request) -> &'static str {
        if let Some(interim) = request.extensions().get::<Interim>() {
            interim.send(
                104,
                "Upload Resumption Supported",
                &[("Location", "/x".to_owned())],
            );
        }
        let _ = axum::body::to_bytes(request.into_body(), usize::MAX).await;
        "done"
    }

    #[tokio::test]
    async fn writes_interim_response_before_final_response() -> anyhow::Result<()> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
        let server = tokio::spawn(serve(
            listener,
            Router::new().route("/", post(handler)),
            async move {
                let _ = stopped.await;
            },
        ));
        let mut client = TcpStream::connect(addr).await?;
        client
            .write_all(b"POST / HTTP/1.1\r\nHost: x\r\nContent-Length: 4\r\n\r\n")
            .await?;
        let mut first = vec![0u8; 256];
        let read = client.read(&mut first).await?;
        let interim = String::from_utf8_lossy(&first[..read]).to_string();
        assert_eq!(
            interim,
            "HTTP/1.1 104 Upload Resumption Supported\r\nLocation: /x\r\n\r\n"
        );
        client.write_all(b"body").await?;
        let mut rest = vec![0u8; 512];
        let read = client.read(&mut rest).await?;
        let response = String::from_utf8_lossy(&rest[..read]).to_string();
        assert!(response.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(response.ends_with("done"));
        let _ = stop.send(());
        server.await??;
        Ok(())
    }
}
