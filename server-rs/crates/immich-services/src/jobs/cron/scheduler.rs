use std::collections::HashMap;
use std::fmt;
use std::future::Future;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use chrono::{DateTime, Local};
use croner::Cron;
use croner::parser::{CronParser, Seconds};
use futures::future::BoxFuture;
use tokio::task::JoinHandle;

const LOG_TARGET: &str = "CronRepository";
const MAX_SLEEP: Duration = Duration::from_secs(60);

pub type TickFn = Arc<dyn Fn() -> BoxFuture<'static, ()> + Send + Sync>;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CronError {
    #[error("Invalid cron expression \"{expression}\": {reason}")]
    Invalid { expression: String, reason: String },
    #[error("A cron job with the name \"{0}\" already exists")]
    Exists(String),
    #[error("No cron job found with the name \"{0}\"")]
    NotFound(String),
}

struct Entry {
    expression: String,
    schedule: Arc<Cron>,
    on_tick: TickFn,
    task: Option<JoinHandle<()>>,
}

impl Entry {
    fn stop(&mut self) {
        if let Some(task) = self.task.take() {
            task.abort();
        }
    }

    fn start(&mut self, name: &str) {
        if self.task.is_some() {
            return;
        }
        let schedule = self.schedule.clone();
        let on_tick = self.on_tick.clone();
        let name = name.to_owned();
        self.task = Some(tokio::spawn(run(name, schedule, on_tick)));
    }
}

#[derive(Default)]
pub struct CronScheduler {
    entries: Mutex<HashMap<String, Entry>>,
}

impl fmt::Debug for CronScheduler {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names: Vec<String> = self.lock().keys().cloned().collect();
        f.debug_struct("CronScheduler")
            .field("jobs", &names)
            .finish()
    }
}

pub fn parse(expression: &str) -> Result<Cron, CronError> {
    CronParser::builder()
        .seconds(Seconds::Optional)
        .dom_and_dow(false)
        .build()
        .parse(expression)
        .map_err(|error| CronError::Invalid {
            expression: expression.to_owned(),
            reason: error.to_string(),
        })
}

pub fn next_after(schedule: &Cron, after: &DateTime<Local>) -> Option<DateTime<Local>> {
    schedule.find_next_occurrence(after, false).ok()
}

async fn sleep_until(target: DateTime<Local>) {
    loop {
        let remaining = target.signed_duration_since(Local::now());
        let Ok(remaining) = remaining.to_std() else {
            return;
        };
        if remaining.is_zero() {
            return;
        }
        tokio::time::sleep(remaining.min(MAX_SLEEP)).await;
    }
}

async fn run(name: String, schedule: Arc<Cron>, on_tick: TickFn) {
    let mut last: Option<DateTime<Local>> = None;
    loop {
        let now = Local::now();
        let from = match last {
            Some(last) if last > now => last,
            _ => now,
        };
        let Some(next) = next_after(&schedule, &from) else {
            tracing::warn!(target: LOG_TARGET, "Cron job {name} has no upcoming run");
            return;
        };
        sleep_until(next).await;
        tracing::trace!(target: LOG_TARGET, "Running cron job {name}");
        tokio::spawn(on_tick());
        last = Some(next);
    }
}

impl CronScheduler {
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, Entry>> {
        match self.entries.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        }
    }

    pub fn create<F, Fut>(
        &self,
        name: &str,
        expression: &str,
        start: bool,
        on_tick: F,
    ) -> Result<(), CronError>
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let schedule = Arc::new(parse(expression)?);
        let mut entries = self.lock();
        if entries.contains_key(name) {
            return Err(CronError::Exists(name.to_owned()));
        }
        let on_tick: TickFn = Arc::new(move || Box::pin(on_tick()));
        let mut entry = Entry {
            expression: expression.to_owned(),
            schedule,
            on_tick,
            task: None,
        };
        if start {
            entry.start(name);
        }
        entries.insert(name.to_owned(), entry);
        Ok(())
    }

    pub fn update(
        &self,
        name: &str,
        expression: Option<&str>,
        start: Option<bool>,
    ) -> Result<(), CronError> {
        let mut entries = self.lock();
        let Some(entry) = entries.get_mut(name) else {
            return Err(CronError::NotFound(name.to_owned()));
        };
        if let Some(expression) = expression.filter(|expression| !expression.is_empty()) {
            let schedule = Arc::new(parse(expression)?);
            let was_running = entry.task.is_some();
            entry.stop();
            entry.schedule = schedule;
            entry.expression = expression.to_owned();
            if was_running {
                entry.start(name);
            }
        }
        match start {
            Some(true) => entry.start(name),
            Some(false) => entry.stop(),
            None => {}
        }
        Ok(())
    }

    pub fn is_running(&self, name: &str) -> bool {
        self.lock()
            .get(name)
            .is_some_and(|entry| entry.task.is_some())
    }

    pub fn expression(&self, name: &str) -> Option<String> {
        self.lock().get(name).map(|entry| entry.expression.clone())
    }

    pub fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.lock().keys().cloned().collect();
        names.sort();
        names
    }

    pub fn stop_all(&self) {
        for entry in self.lock().values_mut() {
            entry.stop();
        }
    }
}

impl Drop for CronScheduler {
    fn drop(&mut self) {
        self.stop_all();
    }
}
