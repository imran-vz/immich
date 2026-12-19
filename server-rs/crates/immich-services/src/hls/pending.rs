use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use tokio::sync::oneshot;

pub const TIMED_OUT: &str = "Request timed out";

type Completer = oneshot::Sender<Result<(), String>>;

struct Entry {
    generation: u64,
    completers: Vec<Completer>,
}

#[derive(Default)]
struct State {
    next_generation: u64,
    pending: HashMap<String, Entry>,
}

pub struct PendingEvents {
    timeout: Duration,
    state: Mutex<State>,
}

pub struct Waiter(oneshot::Receiver<Result<(), String>>);

impl Waiter {
    pub async fn wait(self) -> Result<(), String> {
        self.0.await.unwrap_or_else(|_| Err(TIMED_OUT.to_owned()))
    }
}

impl PendingEvents {
    pub fn new(timeout: Duration) -> Self {
        Self {
            timeout,
            state: Mutex::new(State::default()),
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        match self.state.lock() {
            Ok(state) => state,
            Err(poisoned) => poisoned.into_inner(),
        }
    }

    pub fn register(&'static self, key: &str) -> Waiter {
        let (sender, receiver) = oneshot::channel();
        let mut state = self.state();
        if let Some(entry) = state.pending.get_mut(key) {
            entry.completers.push(sender);
            return Waiter(receiver);
        }
        state.next_generation += 1;
        let generation = state.next_generation;
        state.pending.insert(
            key.to_owned(),
            Entry {
                generation,
                completers: vec![sender],
            },
        );
        drop(state);
        let key = key.to_owned();
        let timeout = self.timeout;
        tokio::spawn(async move {
            tokio::time::sleep(timeout).await;
            self.finish(&key, Some(generation), Err(TIMED_OUT.to_owned()));
        });
        Waiter(receiver)
    }

    fn finish(&self, key: &str, generation: Option<u64>, value: Result<(), String>) {
        let mut state = self.state();
        let matches = state.pending.get(key).is_some_and(|entry| {
            generation.is_none_or(|generation| entry.generation == generation)
        });
        if !matches {
            return;
        }
        let Some(entry) = state.pending.remove(key) else {
            return;
        };
        drop(state);
        for completer in entry.completers {
            let _ = completer.send(value.clone());
        }
    }

    pub fn complete(&self, key: &str, value: Result<(), String>) {
        self.finish(key, None, value);
    }

    pub fn reject_by_prefix(&self, prefix: &str, error: &str) {
        let keys: Vec<String> = self
            .state()
            .pending
            .keys()
            .filter(|key| key.starts_with(prefix))
            .cloned()
            .collect();
        for key in keys {
            self.complete(&key, Err(error.to_owned()));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::LazyLock;

    use super::*;

    static EVENTS: LazyLock<PendingEvents> =
        LazyLock::new(|| PendingEvents::new(Duration::from_millis(50)));

    #[tokio::test]
    async fn completes_rejects_and_times_out() {
        let first = EVENTS.register("a:1:0");
        let second = EVENTS.register("a:1:0");
        EVENTS.complete("a:1:0", Ok(()));
        assert_eq!(first.wait().await, Ok(()));
        assert_eq!(second.wait().await, Ok(()));

        let rejected = EVENTS.register("b:1:0");
        let kept = EVENTS.register("c:1:0");
        EVENTS.reject_by_prefix("b:", "Variant changed");
        assert_eq!(rejected.wait().await, Err("Variant changed".to_owned()));
        assert_eq!(kept.wait().await, Err(TIMED_OUT.to_owned()));
    }
}
