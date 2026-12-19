use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};
use std::time::Instant;

use tokio::sync::OwnedMutexGuard;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

type LockMap = HashMap<Uuid, Arc<tokio::sync::Mutex<()>>>;

static LOCKS: LazyLock<Mutex<LockMap>> = LazyLock::new(Mutex::default);

fn locks() -> MutexGuard<'static, LockMap> {
    LOCKS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

pub struct UploadLock {
    id: Uuid,
    guard: Option<OwnedMutexGuard<()>>,
}

impl Drop for UploadLock {
    fn drop(&mut self) {
        let mut map = locks();
        drop(self.guard.take());
        if map
            .get(&self.id)
            .is_some_and(|entry| Arc::strong_count(entry) == 1)
        {
            map.remove(&self.id);
        }
    }
}

pub async fn lock(id: Uuid) -> UploadLock {
    let mutex = locks().entry(id).or_default().clone();
    let guard = mutex.lock_owned().await;
    UploadLock {
        id,
        guard: Some(guard),
    }
}

struct ActiveRequest {
    token: u64,
    started: Instant,
    abort: CancellationToken,
}

static ACTIVE: LazyLock<Mutex<HashMap<String, ActiveRequest>>> = LazyLock::new(Mutex::default);
static NEXT_TOKEN: AtomicU64 = AtomicU64::new(0);

fn active() -> MutexGuard<'static, HashMap<String, ActiveRequest>> {
    ACTIVE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

pub fn request_key(user_id: Uuid, asset_id: Uuid) -> String {
    format!("{user_id}/{asset_id}")
}

pub struct RequestGuard {
    key: String,
    token: u64,
    abort: CancellationToken,
}

impl RequestGuard {
    pub fn abort(&self) -> &CancellationToken {
        &self.abort
    }
}

impl Drop for RequestGuard {
    fn drop(&mut self) {
        let mut map = active();
        if map
            .get(&self.key)
            .is_some_and(|entry| entry.token == self.token)
        {
            map.remove(&self.key);
        }
    }
}

pub fn add_request(key: String) -> RequestGuard {
    let token = NEXT_TOKEN.fetch_add(1, Ordering::Relaxed);
    let abort = CancellationToken::new();
    active().insert(
        key.clone(),
        ActiveRequest {
            token,
            started: Instant::now(),
            abort: abort.clone(),
        },
    );
    RequestGuard { key, token, abort }
}

pub fn abort_existing_request(key: &str) {
    let abort_time = Instant::now();
    if let Some(entry) = active().get(key)
        && abort_time >= entry.started
    {
        entry.abort.cancel();
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[tokio::test]
    async fn serializes_holders_and_cleans_up() {
        let id = Uuid::new_v4();
        let first = lock(id).await;
        let waiter = tokio::spawn(async move {
            let _second = lock(id).await;
        });
        tokio::time::sleep(Duration::from_millis(20)).await;
        assert!(!waiter.is_finished());
        drop(first);
        assert!(waiter.await.is_ok());
        assert!(!locks().contains_key(&id));
    }

    #[test]
    fn aborts_only_the_matching_active_request() {
        let key = request_key(Uuid::new_v4(), Uuid::new_v4());
        let first = add_request(key.clone());
        abort_existing_request("other");
        assert!(!first.abort().is_cancelled());
        abort_existing_request(&key);
        assert!(first.abort().is_cancelled());
        let second = add_request(key.clone());
        drop(first);
        assert!(active().contains_key(&key));
        drop(second);
        assert!(!active().contains_key(&key));
    }
}
