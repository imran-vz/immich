use std::collections::{HashMap, HashSet};
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use chrono::{DateTime, TimeZone, Utc};
use croner::Cron;
use croner::parser::CronParser;
use futures::FutureExt;
use futures::future::BoxFuture;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use tokio::task::JoinHandle;

use crate::Orchestrator;
use crate::enums::JobName;
use crate::error::{FutoError, FutoResult};
use crate::jobs::state::{RESUME_HISTORY_LIMIT, get_resume_delay};
use crate::js;

const SCHEDULE_REPORT_RETRY: Duration = Duration::from_millis(15 * 60_000);
const CRON_MAX_SLEEP: Duration = Duration::from_secs(60);
const MAX_REPORTED_SCHEDULES: usize = 32;
const INTERVAL_SAMPLE_RUNS: i64 = 8;

struct CronEntry {
    expression: String,
    active: Arc<AtomicBool>,
    handle: JoinHandle<()>,
}

#[derive(Default)]
pub struct ScheduleState {
    cron_jobs: Mutex<HashMap<String, CronEntry>>,
    cron_ids: Mutex<Vec<String>>,
    cron_sync: tokio::sync::Mutex<()>,
    pending_resumes: Mutex<HashMap<String, JoinHandle<()>>>,
    reported_schedules: Mutex<HashMap<String, String>>,
    schedules_to_clear: Mutex<HashSet<String>>,
    report_retry: Mutex<Option<JoinHandle<()>>>,
    schedule_reports: tokio::sync::Mutex<()>,
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

pub fn system_timezone() -> Option<String> {
    if let Ok(tz) = std::env::var("TZ") {
        let tz = tz.trim_start_matches(':');
        if tz.is_empty() {
            return Some("UTC".to_owned());
        }
        return chrono_tz::Tz::from_str(tz)
            .ok()
            .map(|zone| zone.name().to_owned());
    }
    let resolved = std::fs::read_link("/etc/localtime")
        .ok()
        .and_then(|target| {
            let target = target.to_string_lossy().into_owned();
            target
                .split_once("zoneinfo/")
                .map(|(_, zone)| zone.to_owned())
                .filter(|zone| chrono_tz::Tz::from_str(zone).is_ok())
        });
    Some(resolved.unwrap_or_else(|| "UTC".to_owned()))
}

fn local_timezone() -> chrono_tz::Tz {
    system_timezone()
        .and_then(|zone| chrono_tz::Tz::from_str(&zone).ok())
        .unwrap_or(chrono_tz::UTC)
}

pub fn parse_cron(expression: &str) -> FutoResult<Cron> {
    CronParser::builder()
        .build()
        .parse(expression)
        .map_err(|error| FutoError::error(error.to_string()))
}

fn next_occurrence(cron: &Cron, from: DateTime<Utc>) -> Option<DateTime<Utc>> {
    let tz = local_timezone();
    cron.find_next_occurrence(&from.with_timezone(&tz), false)
        .ok()
        .map(|next| next.with_timezone(&Utc))
}

async fn sleep_until(target: DateTime<Utc>) {
    while let Ok(remaining) = (target - Utc::now()).to_std() {
        if remaining.is_zero() {
            return;
        }
        tokio::time::sleep(remaining.min(CRON_MAX_SLEEP)).await;
    }
}

fn average_interval(expression: &str) -> f64 {
    let Ok(cron) = parse_cron(expression) else {
        return f64::NAN;
    };
    let Some(start) = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).single() else {
        return f64::NAN;
    };
    let Ok(first) = cron.find_next_occurrence(&start, false) else {
        return f64::NAN;
    };
    let mut last = first;
    for _ in 1..INTERVAL_SAMPLE_RUNS {
        match cron.find_next_occurrence(&last, false) {
            Ok(next) => last = next,
            Err(_) => return f64::NAN,
        }
    }
    #[allow(clippy::cast_precision_loss)]
    let interval = (last.timestamp_millis() - first.timestamp_millis()) as f64
        / (INTERVAL_SAMPLE_RUNS - 1) as f64;
    interval
}

fn most_frequent(mut crons: Vec<String>, limit: usize) -> Vec<String> {
    if crons.len() <= limit {
        crons.sort();
        return crons;
    }
    let mut ranked: Vec<(String, f64)> = crons
        .into_iter()
        .map(|cron| {
            let interval = average_interval(&cron);
            (cron, interval)
        })
        .collect();
    ranked.sort_by(|a, b| {
        let by_interval = a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal);
        by_interval.then_with(|| a.0.cmp(&b.0))
    });
    let mut selected: Vec<String> = ranked
        .into_iter()
        .take(limit)
        .map(|(cron, _)| cron)
        .collect();
    selected.sort();
    selected
}

fn repositories_of(schedule: &Value) -> Vec<String> {
    schedule
        .get("repositories")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn is_paused(schedule: &Value) -> bool {
    schedule.get("paused").is_some_and(js::truthy)
}

fn no_cron_job(id: &str) -> FutoError {
    FutoError::error(format!(
        "No Cron Job was found with the given name ({id}). Check that you created one with a decorator or with the create API."
    ))
}

impl Orchestrator {
    fn track_cron_id(&self, id: &str) {
        let mut ids = lock(&self.schedules.cron_ids);
        if !ids.iter().any(|existing| existing == id) {
            ids.push(id.to_owned());
        }
    }

    fn untrack_cron_id(&self, id: &str) -> bool {
        let mut ids = lock(&self.schedules.cron_ids);
        let before = ids.len();
        ids.retain(|existing| existing != id);
        ids.len() != before
    }

    fn is_cron_id_tracked(&self, id: &str) -> bool {
        lock(&self.schedules.cron_ids)
            .iter()
            .any(|existing| existing == id)
    }

    fn delete_registered_cron_job(&self, id: &str) -> FutoResult<()> {
        let entry = lock(&self.schedules.cron_jobs)
            .remove(id)
            .ok_or_else(|| no_cron_job(id))?;
        entry.handle.abort();
        Ok(())
    }

    pub fn schedules_shutdown(&self) {
        for (_, timer) in lock(&self.schedules.pending_resumes).drain() {
            timer.abort();
        }
        if let Some(retry) = lock(&self.schedules.report_retry).take() {
            retry.abort();
        }
        for (_, entry) in lock(&self.schedules.cron_jobs).drain() {
            entry.handle.abort();
        }
    }

    pub async fn resume_interrupted_backups(&self) -> FutoResult<()> {
        if !self.module_config.has_lock() {
            return Ok(());
        }
        let result = async {
            for repository_id in self
                .job_repo_interrupted_repository_ids(JobName::RepositoryBackup.as_str())
                .await?
            {
                if !lock(&self.schedules.pending_resumes).contains_key(&repository_id) {
                    self.schedule_resume(&repository_id).await?;
                }
            }
            Ok::<(), FutoError>(())
        }
        .await;
        if let Err(error) = result {
            self.submit_structured_log(
                "Failed to look for interrupted backups",
                json!({ "error": crate::cloud::error_value(&error) }),
            );
        }
        Ok(())
    }

    async fn schedule_resume(&self, repository_id: &str) -> FutoResult<()> {
        let history = self
            .job_repo_recent(
                repository_id,
                JobName::RepositoryBackup.as_str(),
                RESUME_HISTORY_LIMIT,
            )
            .await?;
        let delay = get_resume_delay(&history);
        self.submit_structured_log(
            "Resuming interrupted backup",
            json!({ "repositoryId": repository_id, "delay": js::num(delay) }),
        );
        let weak = self.downgrade();
        let id = repository_id.to_owned();
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let wait = Duration::from_millis(delay.max(0.0) as u64);
        let timer = tokio::spawn(async move {
            tokio::time::sleep(wait).await;
            if let Some(orchestrator) = Orchestrator::upgrade(&weak) {
                orchestrator.resume_backup(&id).await;
            }
        });
        lock(&self.schedules.pending_resumes).insert(repository_id.to_owned(), timer);
        Ok(())
    }

    async fn resume_backup(&self, repository_id: &str) {
        lock(&self.schedules.pending_resumes).remove(repository_id);
        let result = async {
            if let Some(reason) = self.get_resume_skip_reason(repository_id).await? {
                self.submit_structured_log(
                    "Not resuming interrupted backup",
                    json!({ "repositoryId": repository_id, "reason": reason }),
                );
                return Ok(());
            }
            let job_id = self
                .jobs_queue(
                    JobName::RepositoryBackup,
                    json!({ "repositoryId": repository_id, "resumed": true }),
                )
                .await?;
            self.submit_structured_log(
                "Queued resumed backup",
                json!({ "repositoryId": repository_id, "jobId": job_id }),
            );
            Ok::<(), FutoError>(())
        }
        .await;
        if let Err(error) = result {
            self.submit_structured_log(
                "Failed to resume interrupted backup",
                json!({ "repositoryId": repository_id, "error": crate::cloud::error_value(&error) }),
            );
        }
    }

    async fn get_resume_skip_reason(
        &self,
        repository_id: &str,
    ) -> FutoResult<Option<&'static str>> {
        if !self.module_config.has_lock() {
            return Ok(Some("this instance is no longer the leader"));
        }
        let Some(repository) = self.repository_repo_get(repository_id).await? else {
            return Ok(Some("the repository no longer exists"));
        };
        if repository.get("restoreOnly").is_some_and(js::truthy) {
            return Ok(Some("the repository is restore-only"));
        }
        let latest = self
            .job_repo_recent(repository_id, JobName::RepositoryBackup.as_str(), 1)
            .await?;
        if latest.first().and_then(|job| js::get_str(job, "status")) != Some("incomplete") {
            return Ok(Some("another backup was queued since"));
        }
        let schedules = self.schedule_repo_get_all().await?;
        let linked: Vec<&Value> = schedules
            .iter()
            .filter(|schedule| {
                repositories_of(schedule)
                    .iter()
                    .any(|id| id == repository_id)
            })
            .collect();
        if !linked.is_empty() && linked.iter().all(|schedule| is_paused(schedule)) {
            return Ok(Some("its schedule is paused"));
        }
        Ok(None)
    }

    pub async fn report_schedules(&self) -> FutoResult<()> {
        let _reports = self.schedules.schedule_reports.lock().await;
        self.report_all_schedules().await;
        Ok(())
    }

    async fn report_all_schedules(&self) {
        let Some(timezone) = system_timezone() else {
            return;
        };
        if !self.module_config.has_lock() {
            return;
        }
        let mut reported = true;
        let result = async {
            let schedules = self.schedule_repo_get_all().await?;
            for repository in self.repository_repo_get_all().await? {
                reported = self
                    .report_schedule(&repository, &schedules, &timezone)
                    .await
                    && reported;
            }
            Ok::<(), FutoError>(())
        }
        .await;
        if let Err(error) = result {
            reported = false;
            self.submit_structured_log(
                "Failed to report backup schedules",
                json!({ "error": crate::cloud::error_value(&error) }),
            );
        }
        if !reported {
            self.retry_schedule_reports();
        }
    }

    pub async fn on_restore_only_changed(
        &self,
        repository_id: &str,
        restore_only: bool,
    ) -> FutoResult<()> {
        {
            let mut clearing = lock(&self.schedules.schedules_to_clear);
            if restore_only {
                clearing.insert(repository_id.to_owned());
            } else {
                clearing.remove(repository_id);
            }
        }
        self.report_schedules().await
    }

    fn retry_schedule_reports(&self) {
        let mut retry = lock(&self.schedules.report_retry);
        if retry.as_ref().is_some_and(|handle| !handle.is_finished()) {
            return;
        }
        let weak = self.downgrade();
        *retry = Some(tokio::spawn(async move {
            tokio::time::sleep(SCHEDULE_REPORT_RETRY).await;
            if let Some(orchestrator) = Orchestrator::upgrade(&weak) {
                *lock(&orchestrator.schedules.report_retry) = None;
                if let Err(error) = orchestrator.report_schedules().await {
                    orchestrator.submit_structured_log(
                        "Failed to report backup schedules",
                        json!({ "error": crate::cloud::error_value(&error) }),
                    );
                }
            }
        }));
    }

    async fn report_schedule(
        &self,
        repository: &Value,
        schedules: &[Value],
        timezone: &str,
    ) -> bool {
        let id = js::get_str(repository, "id").unwrap_or_default().to_owned();
        let restore_only = repository.get("restoreOnly").is_some_and(js::truthy);
        let clearing = restore_only && lock(&self.schedules.schedules_to_clear).contains(&id);
        if restore_only && !clearing {
            return true;
        }
        let report = if clearing {
            json!({ "schedules": [], "paused": false })
        } else {
            self.to_schedule_report(&id, schedules, timezone).await
        };
        let backend_id = js::get_str(repository, "backendId").unwrap_or_default();
        let remote_id = js::get_str(repository, "remoteId").unwrap_or_default();
        let key = format!("{backend_id}/{remote_id}");
        let fingerprint = js::stringify(&report);
        if lock(&self.schedules.reported_schedules).get(&key) == Some(&fingerprint) {
            lock(&self.schedules.schedules_to_clear).remove(&id);
            return true;
        }
        let backend = match self.backend_repo_get(backend_id).await {
            Ok(Some(row)) => row.backend,
            Ok(None) => None,
            Err(error) => {
                self.submit_structured_log(
                    "Failed to report backup schedule",
                    json!({ "repositoryId": id, "error": crate::cloud::error_value(&error) }),
                );
                return false;
            }
        };
        let Some(backend) =
            backend.filter(|backend| backend.is_metrics_capable() && !backend.is_signed_out())
        else {
            return true;
        };
        match backend.report_schedule(remote_id, &report).await {
            Ok(()) => {
                lock(&self.schedules.reported_schedules).insert(key, fingerprint);
                lock(&self.schedules.schedules_to_clear).remove(&id);
                true
            }
            Err(error) => {
                self.submit_structured_log(
                    "Failed to report backup schedule",
                    json!({ "repositoryId": id, "error": crate::cloud::error_value(&error) }),
                );
                false
            }
        }
    }

    async fn to_schedule_report(
        &self,
        repository_id: &str,
        schedules: &[Value],
        timezone: &str,
    ) -> Value {
        let linked: Vec<&Value> = schedules
            .iter()
            .filter(|schedule| {
                repositories_of(schedule)
                    .iter()
                    .any(|id| id == repository_id)
            })
            .collect();
        let active: Vec<&Value> = linked
            .iter()
            .copied()
            .filter(|schedule| !is_paused(schedule))
            .collect();
        let reported = if active.is_empty() { &linked } else { &active };
        let mut crons: Vec<String> = Vec::new();
        for schedule in reported {
            let cron = self
                .resolve_cron(&js::to_string(schedule.get("cron").unwrap_or(&Value::Null)))
                .await;
            if !crons.contains(&cron) {
                crons.push(cron);
            }
        }
        let entries: Vec<Value> = most_frequent(crons, MAX_REPORTED_SCHEDULES)
            .into_iter()
            .map(|cron| json!({ "cron": cron, "timezone": timezone }))
            .collect();
        json!({ "schedules": entries, "paused": !linked.is_empty() && active.is_empty() })
    }

    pub async fn schedule_bootstrap(&self) -> FutoResult<()> {
        let tracked = lock(&self.schedules.cron_ids).clone();
        for id in &tracked {
            self.delete_registered_cron_job(id)?;
        }
        lock(&self.schedules.cron_ids).clear();
        for schedule in self.schedule_repo_get_all().await? {
            self.create_cron_job(
                js::get_str(&schedule, "id").unwrap_or_default(),
                &js::to_string(schedule.get("cron").unwrap_or(&Value::Null)),
                is_paused(&schedule),
            )
            .await?;
        }
        Ok(())
    }

    pub async fn schedules_on_event(&self, event: &Value) -> FutoResult<()> {
        match js::get_str(event, "type").unwrap_or_default() {
            "ScheduleCreate" => {
                let id = event
                    .get("schedule")
                    .and_then(|schedule| js::get_str(schedule, "id"))
                    .unwrap_or_default()
                    .to_owned();
                self.sync_cron_job(&id).await
            }
            "ScheduleDelete" => {
                let id = js::get_str(event, "scheduleId")
                    .unwrap_or_default()
                    .to_owned();
                self.sync_cron_job(&id).await
            }
            "ScheduleUpdate" => {
                let schedule = event.get("schedule").and_then(Value::as_object);
                if schedule.is_some_and(|schedule| {
                    schedule.contains_key("cron") || schedule.contains_key("paused")
                }) {
                    let id = js::get_str(event, "scheduleId")
                        .unwrap_or_default()
                        .to_owned();
                    return self.sync_cron_job(&id).await;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    pub async fn schedules_reconcile(&self) -> FutoResult<()> {
        let _sync = self.schedules.cron_sync.lock().await;
        let schedules = self.schedule_repo_get_all().await?;
        let ids: HashSet<String> = schedules
            .iter()
            .filter_map(|schedule| js::get_str(schedule, "id").map(str::to_owned))
            .collect();
        let tracked = lock(&self.schedules.cron_ids).clone();
        for id in tracked.iter().filter(|id| !ids.contains(*id)) {
            self.untrack_cron_id(id);
            self.delete_registered_cron_job(id)?;
        }
        for schedule in &schedules {
            self.register_cron_job(
                js::get_str(schedule, "id").unwrap_or_default(),
                &js::to_string(schedule.get("cron").unwrap_or(&Value::Null)),
                is_paused(schedule),
            )
            .await?;
        }
        self.report_schedules().await
    }

    async fn sync_cron_job(&self, id: &str) -> FutoResult<()> {
        let _sync = self.schedules.cron_sync.lock().await;
        self.apply_cron_job(id).await?;
        self.report_schedules().await
    }

    async fn apply_cron_job(&self, id: &str) -> FutoResult<()> {
        let Some(schedule) = self.schedule_repo_get(id).await? else {
            if self.untrack_cron_id(id) {
                self.delete_registered_cron_job(id)?;
            }
            return Ok(());
        };
        self.register_cron_job(
            id,
            &js::to_string(schedule.get("cron").unwrap_or(&Value::Null)),
            is_paused(&schedule),
        )
        .await
    }

    async fn register_cron_job(&self, id: &str, cron: &str, paused: bool) -> FutoResult<()> {
        if self.is_cron_id_tracked(id) {
            return self.update_cron_job(id, cron, paused).await;
        }
        self.create_cron_job(id, cron, paused).await
    }

    async fn resolve_cron(&self, cron: &str) -> String {
        let Ok(defaults) = self.get_schedule_defaults().await else {
            return cron.to_owned();
        };
        match cron {
            "@daily" | "@weekly" | "@monthly" => js::get_str(&defaults, &cron[1..])
                .unwrap_or(cron)
                .to_owned(),
            _ => cron.to_owned(),
        }
    }

    fn spawn_cron(&self, id: &str, cron: Cron, active: Arc<AtomicBool>) -> JoinHandle<()> {
        let weak = self.downgrade();
        let id = id.to_owned();
        tokio::spawn(async move {
            let mut last: Option<DateTime<Utc>> = None;
            loop {
                let now = Utc::now();
                let from = last.filter(|last| *last > now).unwrap_or(now);
                let Some(next) = next_occurrence(&cron, from) else {
                    return;
                };
                sleep_until(next).await;
                last = Some(next);
                if !active.load(Ordering::SeqCst) {
                    continue;
                }
                let Some(orchestrator) = Orchestrator::upgrade(&weak) else {
                    return;
                };
                let id = id.clone();
                tokio::spawn(async move {
                    let shutdown = orchestrator.shutdown.clone();
                    tokio::select! {
                        () = shutdown.cancelled() => {}
                        result = orchestrator.run_schedule(&id) => {
                            if let Err(error) = result {
                                tracing::error!(target: "Yucca/ScheduleService", "Schedule {id} failed {error}");
                            }
                        }
                    }
                });
            }
        })
    }

    async fn create_cron_job(&self, id: &str, cron: &str, paused: bool) -> FutoResult<()> {
        let expression = self.resolve_cron(cron).await;
        self.track_cron_id(id);
        let parsed = parse_cron(&expression)?;
        if lock(&self.schedules.cron_jobs).contains_key(id) {
            return Err(FutoError::error(format!(
                "Cron Job with the given name ({id}) already exists. Ignored."
            )));
        }
        let active = Arc::new(AtomicBool::new(!paused));
        let handle = self.spawn_cron(id, parsed, active.clone());
        lock(&self.schedules.cron_jobs).insert(
            id.to_owned(),
            CronEntry {
                expression,
                active,
                handle,
            },
        );
        Ok(())
    }

    async fn update_cron_job(&self, id: &str, cron: &str, paused: bool) -> FutoResult<()> {
        let expression = self.resolve_cron(cron).await;
        let current = lock(&self.schedules.cron_jobs)
            .get(id)
            .map(|entry| (entry.expression.clone(), entry.active.clone()));
        let Some((current_expression, active)) = current else {
            return Err(no_cron_job(id));
        };
        if current_expression != expression {
            let parsed = parse_cron(&expression)?;
            let handle = self.spawn_cron(id, parsed, active.clone());
            if let Some(entry) = lock(&self.schedules.cron_jobs).get_mut(id) {
                entry.handle.abort();
                entry.handle = handle;
                entry.expression = expression;
            }
        }
        active.store(!paused, Ordering::SeqCst);
        Ok(())
    }

    fn run_schedule<'a>(&'a self, id: &'a str) -> BoxFuture<'a, FutoResult<()>> {
        async move { self.run_schedule_inner(id).await }.boxed()
    }

    async fn run_schedule_inner(&self, id: &str) -> FutoResult<()> {
        if !self.module_config.has_lock() {
            return Ok(());
        }
        let schedule = self
            .schedule_repo_get(id)
            .await?
            .ok_or_else(|| FutoError::not_found("Schedule not found"))?;
        let repositories = repositories_of(&schedule);
        let last_run = js::now_iso();
        self.submit_structured_log(
            &format!("Running schedule for {} repositories", repositories.len()),
            json!({ "scheduleId": id, "lastRun": last_run, "repositories": repositories }),
        );
        let mut patch = Map::new();
        patch.insert("lastRun".to_owned(), Value::String(last_run.clone()));
        self.schedule_repo_update(id, &patch).await?;
        self.publish(json!({ "type": "ScheduleUpdate", "scheduleId": id, "schedule": { "lastRun": last_run } }));
        if repositories.is_empty() {
            return Ok(());
        }
        let restore_only: HashSet<String> = self
            .repository_repo_get_all()
            .await?
            .iter()
            .filter(|repository| repository.get("restoreOnly").is_some_and(js::truthy))
            .filter_map(|repository| js::get_str(repository, "id").map(str::to_owned))
            .collect();
        let writable: Vec<&String> = repositories
            .iter()
            .filter(|id| !restore_only.contains(*id))
            .collect();
        let active = self
            .job_repo_active_repository_ids(JobName::RepositoryBackup.as_str())
            .await?;
        let skipped: Vec<&String> = writable
            .iter()
            .copied()
            .filter(|id| active.contains(id))
            .collect();
        let to_queue: Vec<(JobName, Value)> = writable
            .iter()
            .filter(|id| !active.contains(id))
            .map(|repository_id| {
                (
                    JobName::RepositoryBackup,
                    json!({ "repositoryId": repository_id }),
                )
            })
            .collect();
        let job_ids = self.jobs_queue_all(to_queue).await?;
        for repository_id in skipped {
            let result = async {
                let Some(repository) = self.repository_repo_get(repository_id).await? else {
                    return Ok(());
                };
                let backend = self
                    .backend_repo_get(js::get_str(&repository, "backendId").unwrap_or_default())
                    .await?
                    .and_then(|row| row.backend);
                if let Some(backend) = backend.filter(crate::backends::Backend::is_metrics_capable)
                {
                    backend.submit_metric_backup_end(
                        js::get_str(&repository, "remoteId").unwrap_or_default(),
                        "skipped",
                        0.0,
                    )?;
                }
                Ok::<(), FutoError>(())
            }
            .await;
            if let Err(error) = result {
                self.submit_structured_log(
                    "Failed to report skipped backup",
                    json!({ "scheduleId": id, "repositoryId": repository_id, "error": crate::cloud::error_value(&error) }),
                );
            }
        }
        futures::future::join_all(job_ids.iter().map(|job_id| self.jobs_wait(job_id))).await;
        let last_finished = js::now_iso();
        let mut patch = Map::new();
        patch.insert(
            "lastFinished".to_owned(),
            Value::String(last_finished.clone()),
        );
        self.schedule_repo_update(id, &patch).await?;
        self.submit_structured_log(
            &format!(
                "Finished running schedule for {} repositories",
                repositories.len()
            ),
            json!({ "scheduleId": id, "lastFinished": last_finished }),
        );
        self.publish(json!({
            "type": "ScheduleUpdate",
            "scheduleId": id,
            "schedule": { "lastFinished": last_finished },
        }));
        Ok(())
    }

    pub async fn create_schedule(&self, dto: &Value) -> FutoResult<Value> {
        let repositories = dto.get("repositories").ok_or_else(|| {
            FutoError::type_error("Cannot read properties of undefined (reading 'map')")
        })?;
        let repositories: Vec<String> = repositories
            .as_array()
            .ok_or_else(|| FutoError::type_error("repositories is not iterable"))?
            .iter()
            .map(js::to_string)
            .collect();
        let id = js::uuid_v4();
        let paused = dto.get("paused").and_then(Value::as_bool);
        let name = dto.get("name").cloned().unwrap_or(Value::Null);
        let cron = dto.get("cron").cloned().unwrap_or(Value::Null);
        self.schedule_repo_create(&id, &name, &cron, paused, &repositories)
            .await?;
        for repository in &repositories {
            self.schedule_repo_add_repository(&id, repository).await?;
        }
        let schedule = self
            .schedule_repo_get(&id)
            .await?
            .ok_or_else(|| FutoError::not_found("Schedule not found"))?;
        self.submit_structured_log(
            &format!("Created schedule for {} repositories", repositories.len()),
            json!({ "scheduleId": id, "repositories": repositories }),
        );
        self.publish(json!({ "type": "ScheduleCreate", "schedule": schedule }));
        self.create_cron_job(&id, &js::to_string(&cron), is_paused(&schedule))
            .await?;
        self.report_schedules().await?;
        Ok(json!({ "schedule": schedule }))
    }

    pub async fn get_schedule_defaults(&self) -> FutoResult<Value> {
        let installation_id = self.get_installation_id().await?;
        let hash = Sha256::digest(format!("backup-schedule:{installation_id}").as_bytes());
        let word = |offset: usize| {
            hash.get(offset..offset + 4)
                .and_then(|bytes| <[u8; 4]>::try_from(bytes).ok())
                .map_or(0, u32::from_be_bytes)
        };
        let minute = word(0) % 60;
        let weekday = word(4) % 7;
        let monthday = word(8) % 28 + 1;
        Ok(json!({
            "daily": format!("{minute} 3 * * *"),
            "weekly": format!("{minute} 3 * * {weekday}"),
            "monthly": format!("{minute} 3 {monthday} * *"),
        }))
    }

    pub async fn get_schedules(&self) -> FutoResult<Value> {
        let schedules = self.schedule_repo_get_all().await?;
        let defaults = self.get_schedule_defaults().await?;
        Ok(js::object_skip_none(vec![
            ("schedules", Some(Value::Array(schedules))),
            ("defaults", Some(defaults)),
            ("tz", system_timezone().map(Value::String)),
        ]))
    }

    pub async fn update_schedule(&self, schedule_id: &str, dto: &Value) -> FutoResult<Value> {
        let integration = self.integration_immich_get().await?;
        let only_paused = dto.get("paused").is_some_and(Value::is_boolean)
            && dto.as_object().is_some_and(|object| object.len() == 1);
        if integration
            .as_ref()
            .and_then(|integration| js::get_str(integration, "scheduleId"))
            == Some(schedule_id)
            && !only_paused
        {
            return Err(FutoError::bad_request(
                "Schedule managed by Immich integration",
            ));
        }
        self.apply_schedule_update(schedule_id, dto).await
    }

    pub async fn apply_schedule_update(&self, schedule_id: &str, dto: &Value) -> FutoResult<Value> {
        let linked: HashSet<String> = self
            .schedule_repo_get_repository_ids(schedule_id)
            .await?
            .into_iter()
            .collect();
        let mut set = Map::new();
        for key in ["name", "cron"] {
            if let Some(value) = dto.get(key) {
                set.insert(key.to_owned(), value.clone());
            }
        }
        if let Some(paused) = dto.get("paused").filter(|value| value.is_boolean()) {
            set.insert("paused".to_owned(), paused.clone());
        }
        if let Some(repositories) = dto.get("repositories").and_then(Value::as_array) {
            let incoming: Vec<String> = repositories.iter().map(js::to_string).collect();
            for id in incoming.iter().filter(|id| !linked.contains(*id)) {
                self.schedule_repo_add_repository(schedule_id, id).await?;
            }
            for id in linked.iter().filter(|id| !incoming.contains(id)) {
                self.schedule_repo_remove_repository(schedule_id, id)
                    .await?;
            }
            set.insert("ordering".to_owned(), Value::Array(repositories.clone()));
        }
        if set.is_empty() {
            return Err(FutoError::error("syntax error at or near \"where\""));
        }
        self.schedule_repo_update(schedule_id, &set).await?;
        let schedule = self
            .schedule_repo_get(schedule_id)
            .await?
            .ok_or_else(|| FutoError::not_found("Schedule not found"))?;
        self.submit_structured_log("Updated schedule", json!({ "scheduleId": schedule_id }));
        self.publish(
            json!({ "type": "ScheduleUpdate", "scheduleId": schedule_id, "schedule": schedule }),
        );
        self.update_cron_job(
            schedule_id,
            &js::to_string(schedule.get("cron").unwrap_or(&Value::Null)),
            is_paused(&schedule),
        )
        .await?;
        self.report_schedules().await?;
        Ok(json!({ "schedule": schedule }))
    }

    pub async fn remove_schedule(&self, schedule_id: &str) -> FutoResult<()> {
        let integration = self.integration_immich_get().await?;
        if integration
            .as_ref()
            .and_then(|integration| js::get_str(integration, "scheduleId"))
            == Some(schedule_id)
        {
            return Err(FutoError::bad_request(
                "Schedule managed by Immich integration",
            ));
        }
        self.schedule_repo_remove(schedule_id).await?;
        self.delete_registered_cron_job(schedule_id)?;
        self.untrack_cron_id(schedule_id);
        self.submit_structured_log("Deleted schedule", json!({ "scheduleId": schedule_id }));
        self.publish(json!({ "type": "ScheduleDelete", "scheduleId": schedule_id }));
        self.report_schedules().await
    }
}
