use tokio::sync::watch;

#[derive(Debug, Clone, Default)]
pub struct SocketGate {
    closed: watch::Sender<bool>,
}

impl SocketGate {
    pub fn close(&self) {
        self.closed.send_replace(true);
    }

    pub fn reopen(&self) {
        self.closed.send_replace(false);
    }

    pub fn is_closed(&self) -> bool {
        *self.closed.borrow()
    }

    pub async fn reopened(&self) {
        let mut receiver = self.closed.subscribe();
        if receiver.wait_for(|closed| !closed).await.is_err() {
            std::future::pending::<()>().await;
        }
    }
}
