use std::sync::Arc;
use std::time::Duration;

use immich_db::repos::job::NOTIFY_CHANNEL;
use sqlx::postgres::PgListener;
use tokio::sync::watch;

use super::{LOG_TARGET, Shared};

const RECONNECT_DELAY: Duration = Duration::from_secs(1);

async fn stopped(shutdown: &mut watch::Receiver<bool>) {
    let _ = shutdown.wait_for(|stopped| *stopped).await;
}

async fn connect(shared: &Shared) -> Result<PgListener, sqlx::Error> {
    let mut listener = PgListener::connect_with(&shared.ctx.db.jobs).await?;
    listener.listen(NOTIFY_CHANNEL).await?;
    Ok(listener)
}

pub(crate) async fn listen(shared: Arc<Shared>, mut shutdown: watch::Receiver<bool>) {
    loop {
        if *shutdown.borrow() {
            return;
        }
        let mut listener = tokio::select! {
            () = stopped(&mut shutdown) => return,
            connected = connect(&shared) => match connected {
                Ok(listener) => listener,
                Err(error) => {
                    tracing::warn!(target: LOG_TARGET, "Unable to listen for job notifications: {error}");
                    tokio::select! {
                        () = stopped(&mut shutdown) => return,
                        () = tokio::time::sleep(RECONNECT_DELAY) => continue,
                    }
                }
            },
        };
        shared.wake_all();
        loop {
            tokio::select! {
                () = stopped(&mut shutdown) => return,
                received = listener.try_recv() => match received {
                    Ok(Some(notification)) => shared.wake(notification.payload()),
                    Ok(None) => {
                        tracing::debug!(target: LOG_TARGET, "Job notification connection lost; reconnecting");
                        shared.wake_all();
                    }
                    Err(error) => {
                        tracing::warn!(target: LOG_TARGET, "Job notification listener failed: {error}");
                        shared.wake_all();
                        break;
                    }
                },
            }
        }
        tokio::select! {
            () = stopped(&mut shutdown) => return,
            () = tokio::time::sleep(RECONNECT_DELAY) => {}
        }
    }
}
