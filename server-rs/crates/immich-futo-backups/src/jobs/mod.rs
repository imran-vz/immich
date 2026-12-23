pub mod context;
pub mod handlers;
pub mod state;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures::FutureExt;
use futures::future::{BoxFuture, Shared};
use serde_json::{Value, json};
use tokio::sync::oneshot;

use crate::Orchestrator;
use crate::enums::{JobName, JobStatus};
use crate::error::{FutoError, FutoResult};
use crate::js;
use crate::repos::job::{FINISHED_STATUSES, job_field, job_id, to_job_dto};
use crate::restic::{AbortSignal, ResticErrorKind};
use context::JobContext;

const PROBE_URL: &str = "https://docs.futo.cloud/";
const PROBE_TIMEOUT: Duration = Duration::from_millis(5000);

struct Running {
    job: Value,
    signal: AbortSignal,
    ctx: Option<Arc<JobContext>>,
    last_tick: Option<u64>,
}

type Waiter = oneshot::Sender<FutoResult<Value>>;

#[derive(Default)]
pub struct JobRuntime {
    running: Mutex<Option<Running>>,
    dispatching: Mutex<Option<Shared<BoxFuture<'static, ()>>>>,
    dispatch_again: AtomicBool,
    stopped: AtomicBool,
    waiters: Mutex<HashMap<String, Vec<Waiter>>>,
    remote_progress: Mutex<HashMap<String, Value>>,
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

pub fn get_job_status(error: Option<&FutoError>) -> JobStatus {
    match error {
        None => JobStatus::Complete,
        Some(FutoError::Cancelled) => JobStatus::Cancelled,
        Some(error) if error.is_interruption() => JobStatus::Incomplete,
        Some(FutoError::Warnings(_)) => JobStatus::Warn,
        Some(FutoError::Restic(restic)) if restic.kind == ResticErrorKind::CouldNotReadSourceData => JobStatus::Warn,
        Some(_) => JobStatus::Failed,
    }
}

pub fn get_task_status(error: Option<&FutoError>) -> &'static str {
    match get_job_status(error) {
        JobStatus::Complete => "complete",
        JobStatus::Cancelled => "cancelled",
        JobStatus::Incomplete => "incomplete",
        JobStatus::Warn => "warn",
        _ => "failed",
    }
}

pub fn write_error(ctx: &JobContext, error: &FutoError) {
    if let FutoError::Warnings(errors) = error {
        for inner in errors {
            write_error(ctx, inner);
        }
        return;
    }
    if let FutoError::Restic(restic) = error
        && let Some(events) = &restic.events
    {
        for event in events {
            ctx.log(event);
        }
        return;
    }
    ctx.log(&json!({ "message_type": "error", "error": { "message": error.to_string() } }));
}

fn connectivity_regex() -> Option<regex::Regex> {
    regex::Regex::new(r"(?i)fetch failed|ConnectTimeoutError|ECONNREFUSED|ECONNRESET|ETIMEDOUT|ENOTFOUND|EAI_AGAIN|ENETUNREACH|EHOSTUNREACH|request timeout|backend unreachable|backups unreachable|backups unavailable|connection reset|connection refused|broken pipe|i/o timeout|no such host|TLS handshake timeout|unexpected HTTP response \((502|503|504)\)|\b50[234] (Bad Gateway|Service Unavailable|Gateway Timeout)\b").ok()
}

fn local_file_regex() -> Option<regex::Regex> {
    regex::Regex::new(r"(?i)permission denied|no such file or directory|operation not permitted|is a directory").ok()
}

pub fn is_connectivity_error(errors: &[String]) -> bool {
    let (Some(connectivity), Some(local)) = (connectivity_regex(), local_file_regex()) else {
        return false;
    };
    errors.iter().any(|error| connectivity.is_match(error) && !local.is_match(error))
}

async fn probe_internet() -> bool {
    let client = crate::well_known::node_client();
    crate::well_known::node_fetch(&client, reqwest::Method::GET, PROBE_URL)
        .timeout(PROBE_TIMEOUT)
        .send()
        .await
        .is_ok()
}

pub async fn explain_connectivity_failure(errors: &[String]) -> Option<&'static str> {
    if !is_connectivity_error(errors) {
        return None;
    }
    Some(if probe_internet().await {
        "Could not reach FUTO Backups; your internet connection works (docs.futo.cloud reachable), so this is likely on our side"
    } else {
        "Could not reach FUTO Backups; your internet connection also appears to be down (docs.futo.cloud unreachable)"
    })
}

fn job_update_event(job: &Value, fields: Value) -> Value {
    json!({
        "type": "JobUpdate",
        "jobId": job.get("id"),
        "repositoryId": job.get("repositoryId"),
        "job": fields,
    })
}

fn job_fields(job: &Value, extra: &[&str]) -> Value {
    let mut fields = serde_json::Map::new();
    fields.insert("name".to_owned(), job.get("name").cloned().unwrap_or(Value::Null));
    fields.insert("status".to_owned(), job.get("status").cloned().unwrap_or(Value::Null));
    for key in extra {
        if let Some(value) = job.get(*key).filter(|value| !value.is_null()) {
            fields.insert((*key).to_owned(), value.clone());
        }
    }
    Value::Object(fields)
}

impl Orchestrator {
    fn new_queued_job(name: JobName, data: Value) -> Value {
        let id = js::uuid_v4();
        json!({
            "id": id,
            "name": name.as_str(),
            "repositoryId": data.get("repositoryId").cloned().unwrap_or(Value::Null),
            "data": data,
            "status": "queued",
            "logFilePath": format!("logs/jobs/{id}.jsonl"),
        })
    }

    pub async fn jobs_start(&self) -> FutoResult<Vec<Value>> {
        self.jobs_interrupt(&["queued", "running"]).await
    }

    pub async fn jobs_take_over(&self) -> FutoResult<Vec<Value>> {
        let interrupted = self.jobs_interrupt(&["running"]).await?;
        self.jobs_dispatch();
        Ok(interrupted)
    }

    pub async fn jobs_step_down(&self) {
        let running_signal = lock(&self.jobs.running).as_ref().map(|running| running.signal.clone());
        if let Some(signal) = running_signal {
            signal.abort(FutoError::LeadershipLost);
        }
        let dispatching = lock(&self.jobs.dispatching).clone();
        if let Some(dispatching) = dispatching {
            dispatching.await;
        }
    }

    async fn jobs_interrupt(&self, statuses: &[&str]) -> FutoResult<Vec<Value>> {
        if !self.module_config.has_lock() {
            return Ok(Vec::new());
        }
        let running_id = lock(&self.jobs.running).as_ref().map(|running| job_id(&running.job));
        let interrupted = self.job_repo_interrupt(statuses, running_id.as_deref()).await?;
        for job in &interrupted {
            self.publish(job_update_event(job, job_fields(job, &["end"])));
            self.jobs_settle(job, None);
        }
        Ok(interrupted)
    }

    pub fn resolve_log_file_path(&self, job: &Value) -> PathBuf {
        crate::repos::config::state_path_join(&self.config().state_path, &job_field(job, "logFilePath"))
    }

    pub async fn jobs_get_log_file_path(&self, id: &str) -> FutoResult<Option<PathBuf>> {
        Ok(self.job_repo_find(id).await?.map(|job| self.resolve_log_file_path(&job)))
    }

    async fn create_ctx(&self, job: &Value, signal: AbortSignal) -> Arc<JobContext> {
        let path = self.resolve_log_file_path(job);
        if let Some(parent) = path.parent()
            && let Err(error) = tokio::fs::create_dir_all(parent).await
        {
            let error = FutoError::from(error);
            tracing::warn!(
                target: "Yucca/JobRepository",
                "Logging is unavailable for job {}, running it without a log {error}",
                job_id(job)
            );
            self.submit_structured_log(
                "Logging is unavailable for job",
                json!({ "jobId": job.get("id"), "error": crate::cloud::error_value(&error) }),
            );
            return JobContext::new(signal, None);
        }
        let file = std::fs::File::create(&path).ok();
        JobContext::new(signal, file)
    }

    pub async fn jobs_queue(&self, name: JobName, data: Value) -> FutoResult<String> {
        let ids = self.jobs_queue_all(vec![(name, data)]).await?;
        Ok(ids.into_iter().next().unwrap_or_default())
    }

    pub async fn jobs_queue_all(&self, items: Vec<(JobName, Value)>) -> FutoResult<Vec<String>> {
        if items.is_empty() {
            return Ok(Vec::new());
        }
        let jobs: Vec<Value> = items
            .into_iter()
            .map(|(name, data)| Self::new_queued_job(name, data))
            .collect();
        let inserted = self.job_repo_insert_queued(&jobs).await?;
        self.jobs_on_queued(&inserted);
        Ok(inserted.iter().map(job_id).collect())
    }

    pub async fn jobs_queue_unless_active(&self, name: JobName, data: Value) -> FutoResult<Option<String>> {
        let running_name = lock(&self.jobs.running).as_ref().map(|running| job_field(&running.job, "name"));
        if running_name.as_deref() == Some(name.as_str()) {
            return Ok(None);
        }
        let job = Self::new_queued_job(name, data);
        let Some(inserted) = self.job_repo_queue_unless_active(&job).await? else {
            return Ok(None);
        };
        self.jobs_on_queued(std::slice::from_ref(&inserted));
        Ok(Some(job_id(&inserted)))
    }

    fn jobs_on_queued(&self, jobs: &[Value]) {
        for job in jobs {
            self.publish(json!({ "type": "JobCreate", "job": to_job_dto(job) }));
        }
        self.jobs_dispatch();
    }

    pub async fn jobs_get(&self, id: &str) -> FutoResult<Option<Value>> {
        let Some(job) = self.jobs_find_including_running(id).await? else {
            return Ok(None);
        };
        let mut dto = to_job_dto(&job);
        if let (Some(object), Some(progress)) = (dto.as_object_mut(), self.jobs_progress(id)) {
            object.insert("progress".to_owned(), progress);
        }
        Ok(Some(dto))
    }

    pub fn jobs_progress(&self, id: &str) -> Option<Value> {
        let running = lock(&self.jobs.running);
        match running.as_ref() {
            Some(running) if job_id(&running.job) == id => {
                running.ctx.as_ref().and_then(|ctx| ctx.progress()).map(|(progress, _)| progress)
            }
            _ => lock(&self.jobs.remote_progress).get(id).cloned(),
        }
    }

    pub async fn get_backup_jobs(&self, repository_id: Option<&str>) -> FutoResult<HashMap<String, Value>> {
        let (active, finished) = self.job_repo_backup_jobs(repository_id).await?;
        let mut jobs: HashMap<String, Value> = HashMap::new();
        for job in &finished {
            jobs.insert(job_field(job, "repositoryId"), json!({ "lastFinished": to_job_dto(job) }));
        }
        for job in &active {
            let repository_id = job_field(job, "repositoryId");
            let entry = jobs.entry(repository_id).or_insert_with(|| json!({}));
            let existing_status = entry
                .get("active")
                .and_then(|active| js::get_str(active, "status"))
                .map(str::to_owned);
            let replace = match existing_status.as_deref() {
                None => true,
                Some("queued") => js::get_str(job, "status") == Some("running"),
                Some(_) => false,
            };
            if replace {
                let mut dto = to_job_dto(job);
                if let (Some(object), Some(progress)) = (dto.as_object_mut(), self.jobs_progress(&job_id(job))) {
                    object.insert("progress".to_owned(), progress);
                }
                if let Some(object) = entry.as_object_mut() {
                    object.insert("active".to_owned(), dto);
                }
            }
        }
        Ok(jobs)
    }

    pub async fn jobs_persist_running(&self) -> FutoResult<()> {
        let job = lock(&self.jobs.running).as_ref().map(|running| running.job.clone());
        if let Some(job) = job {
            self.job_repo_persist(&job).await?;
        }
        Ok(())
    }

    pub async fn jobs_get_active(&self, name: JobName) -> FutoResult<Option<Value>> {
        let running = lock(&self.jobs.running)
            .as_ref()
            .filter(|running| js::get_str(&running.job, "name") == Some(name.as_str()))
            .map(|running| running.job.clone());
        if let Some(job) = running {
            return Ok(Some(to_job_dto(&job)));
        }
        Ok(self.job_repo_active_by_name(name.as_str()).await?.map(|job| to_job_dto(&job)))
    }

    pub async fn jobs_find_including_running(&self, id: &str) -> FutoResult<Option<Value>> {
        let running = lock(&self.jobs.running)
            .as_ref()
            .filter(|running| job_id(&running.job) == id)
            .map(|running| running.job.clone());
        Ok(self.job_repo_find(id).await?.or(running))
    }

    pub async fn jobs_on_event(&self, event: &Value) -> FutoResult<()> {
        match js::get_str(event, "type").unwrap_or_default() {
            "JobCreate" => self.jobs_dispatch(),
            "JobCancel" => {
                self.jobs_abort(js::get_str(event, "jobId").unwrap_or_default());
            }
            "JobTick" => {
                let id = js::get_str(event, "jobId").unwrap_or_default().to_owned();
                let progress = event.get("progress").cloned().unwrap_or(Value::Null);
                lock(&self.jobs.remote_progress).insert(id, progress);
            }
            "JobUpdate" => {
                let status = event
                    .get("job")
                    .and_then(|job| js::get_str(job, "status"))
                    .unwrap_or_default();
                if FINISHED_STATUSES.contains(&status) {
                    let id = js::get_str(event, "jobId").unwrap_or_default().to_owned();
                    lock(&self.jobs.remote_progress).remove(&id);
                    let waiting = lock(&self.jobs.waiters).contains_key(&id);
                    if waiting && let Some(job) = self.job_repo_find(&id).await? {
                        self.jobs_settle(&job, None);
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    pub async fn jobs_reconcile(&self) -> FutoResult<()> {
        self.jobs_dispatch();
        let ids: Vec<String> = lock(&self.jobs.waiters).keys().cloned().collect();
        for id in ids {
            if let Some(job) = self.job_repo_find(&id).await? {
                self.jobs_settle(&job, None);
            }
        }
        let remote: Vec<String> = lock(&self.jobs.remote_progress).keys().cloned().collect();
        if remote.is_empty() {
            return Ok(());
        }
        let still_running = self.job_repo_running_ids(&remote).await?;
        lock(&self.jobs.remote_progress).retain(|id, _| still_running.contains(id));
        Ok(())
    }

    pub async fn jobs_cancel(&self, id: &str) -> FutoResult<()> {
        let cancelled = self.jobs_cancel_queued(Some(id), None).await?;
        if !cancelled.is_empty() {
            return Ok(());
        }
        let job = self
            .job_repo_find(id)
            .await?
            .ok_or_else(|| FutoError::not_found("Job not found"))?;
        if js::get_str(&job, "status") == Some("running") && !self.jobs_abort(id) {
            self.publish(json!({ "type": "JobCancel", "jobId": id }));
        }
        Ok(())
    }

    pub async fn jobs_cancel_all(&self, repository_id: &str) -> FutoResult<()> {
        self.jobs_cancel_queued(None, Some(repository_id)).await?;
        let running = self.job_repo_running_for_repository(repository_id).await?;
        for id in &running {
            if !self.jobs_abort(id) {
                self.publish(json!({ "type": "JobCancel", "jobId": id }));
            }
        }
        let mut stopping = running;
        let local = lock(&self.jobs.running)
            .as_ref()
            .filter(|running| js::get_str(&running.job, "repositoryId") == Some(repository_id))
            .map(|running| job_id(&running.job));
        if let Some(local) = local
            && !stopping.contains(&local)
        {
            stopping.push(local);
        }
        futures::future::join_all(stopping.iter().map(|id| self.jobs_wait(id))).await;
        Ok(())
    }

    pub async fn jobs_is_restoring_from_backend(&self, backend_id: &str) -> FutoResult<bool> {
        let running = lock(&self.jobs.running).as_ref().map(|running| running.job.clone());
        if let Some(job) = running
            && js::get_str(&job, "name") == Some(JobName::RepositoryRestoreFromPoint.as_str())
            && job.get("data").and_then(|data| js::get_str(data, "backendId")) == Some(backend_id)
        {
            return Ok(true);
        }
        self.job_repo_restoring_from_backend(backend_id).await
    }

    async fn jobs_cancel_queued(&self, id: Option<&str>, repository_id: Option<&str>) -> FutoResult<Vec<Value>> {
        let cancelled = self.job_repo_cancel_queued(id, repository_id).await?;
        for job in &cancelled {
            self.publish(job_update_event(job, job_fields(job, &["end"])));
            self.jobs_settle(job, Some(FutoError::Cancelled));
        }
        Ok(cancelled)
    }

    fn jobs_abort(&self, id: &str) -> bool {
        let running = lock(&self.jobs.running);
        match running.as_ref() {
            Some(running) if job_id(&running.job) == id => {
                running.signal.abort(FutoError::Cancelled);
                true
            }
            _ => false,
        }
    }

    pub async fn jobs_wait(&self, id: &str) -> FutoResult<Value> {
        let (sender, receiver) = oneshot::channel();
        lock(&self.jobs.waiters).entry(id.to_owned()).or_default().push(sender);
        let job = self
            .jobs_find_including_running(id)
            .await?
            .ok_or_else(|| FutoError::not_found("Job not found"))?;
        self.jobs_settle(&job, None);
        receiver
            .await
            .unwrap_or_else(|_| Err(FutoError::Shutdown))
    }

    fn jobs_settle(&self, job: &Value, error: Option<FutoError>) {
        let status = js::get_str(job, "status").unwrap_or_default();
        if status == "queued" || status == "running" {
            return;
        }
        let Some(waiters) = lock(&self.jobs.waiters).remove(&job_id(job)) else {
            return;
        };
        let result = if status == "complete" {
            Ok(job.clone())
        } else {
            Err(error.unwrap_or_else(|| {
                let dto = to_job_dto(job);
                let message = dto
                    .get("outcome")
                    .and_then(|outcome| outcome.get("errors"))
                    .and_then(Value::as_array)
                    .and_then(|errors| errors.last())
                    .map_or_else(|| status.to_owned(), js::to_string);
                FutoError::error(message)
            }))
        };
        for waiter in waiters {
            let _ = waiter.send(result.clone());
        }
    }

    pub async fn jobs_shutdown(&self) {
        self.jobs.stopped.store(true, Ordering::SeqCst);
        let signal = lock(&self.jobs.running).as_ref().map(|running| running.signal.clone());
        if let Some(signal) = signal {
            signal.abort(FutoError::Shutdown);
        }
        let dispatching = lock(&self.jobs.dispatching).clone();
        if let Some(dispatching) = dispatching {
            dispatching.await;
        }
    }

    pub fn jobs_dispatch(&self) {
        let mut dispatching = lock(&self.jobs.dispatching);
        if dispatching.is_some() {
            self.jobs.dispatch_again.store(true, Ordering::SeqCst);
            return;
        }
        if self.jobs.stopped.load(Ordering::SeqCst) || !self.module_config.has_lock() {
            return;
        }
        let (done_tx, done_rx) = oneshot::channel::<()>();
        let shared: Shared<BoxFuture<'static, ()>> = done_rx.map(|_| ()).boxed().shared();
        *dispatching = Some(shared);
        drop(dispatching);
        let orchestrator = self.clone();
        tokio::spawn(async move {
            loop {
                orchestrator.jobs_drain_queue().await;
                let mut dispatching = lock(&orchestrator.jobs.dispatching);
                if !orchestrator.jobs.dispatch_again.swap(false, Ordering::SeqCst) {
                    *dispatching = None;
                    break;
                }
            }
            let _ = done_tx.send(());
        });
    }

    async fn jobs_drain_queue(&self) {
        while !self.jobs.stopped.load(Ordering::SeqCst) && self.module_config.has_lock() {
            let job = match self.job_repo_claim().await {
                Ok(Some(job)) => job,
                Ok(None) => return,
                Err(error) => {
                    tracing::error!(target: "Yucca/JobRepository", "Failed to dispatch jobs: {error}");
                    return;
                }
            };
            self.publish(job_update_event(&job, job_fields(&job, &["start"])));
            self.jobs_run(job).await;
        }
    }

    async fn jobs_run(&self, job: Value) {
        let id = job_id(&job);
        let name = job_field(&job, "name");
        tracing::info!(target: "Yucca/JobRepository", "Running job {name} id={id}");
        let signal = AbortSignal::new();
        *lock(&self.jobs.running) = Some(Running {
            job: job.clone(),
            signal: signal.clone(),
            ctx: None,
            last_tick: None,
        });
        let ctx = self.create_ctx(&job, signal.clone()).await;
        if let Some(running) = lock(&self.jobs.running).as_mut() {
            running.ctx = Some(ctx.clone());
        }
        let log_path = self.resolve_log_file_path(&job).to_string_lossy().into_owned();
        let support = self.begin_support_session(&to_job_dto(&job), &log_path).await;
        let data = job.get("data").cloned().unwrap_or(Value::Null);
        let handler = handlers::run(self.clone(), name.clone(), data, ctx.clone());
        let result = match &support {
            Some(session) => {
                let observer: Arc<dyn crate::restic::ProcessObserver> = session.clone();
                crate::restic::wrapper::SUPPORT_OBSERVER.scope(observer, handler).await
            }
            None => handler.await,
        };
        let error = result.err();
        if let Some(error) = &error {
            write_error(&ctx, error);
            if get_job_status(Some(error)) == JobStatus::Failed
                && let Some(explanation) = explain_connectivity_failure(&ctx.errors()).await
            {
                ctx.log(&json!({ "message_type": "error", "error": { "message": explanation } }));
            }
        }
        if let Some(session) = support {
            let finished = session.finish().await;
            ctx.set_support(finished);
        }
        ctx.end();
        let status = get_job_status(error.as_ref());
        let outcome = ctx.outcome();
        let persisted = match self.job_repo_finish(&job, status.as_str(), &outcome).await {
            Ok(Some(row)) => Some(row),
            Ok(None) => self.job_repo_find(&id).await.ok().flatten(),
            Err(persist_error) => {
                tracing::error!(target: "Yucca/JobRepository", "Failed to persist job {id} {persist_error}");
                None
            }
        };
        let job = persisted.unwrap_or_else(|| {
            let mut fallback = job.clone();
            if let Some(object) = fallback.as_object_mut() {
                object.insert("status".to_owned(), Value::String(status.as_str().to_owned()));
                object.insert("outcome".to_owned(), outcome.clone());
                object.insert("end".to_owned(), Value::String(js::now_iso()));
            }
            fallback
        });
        *lock(&self.jobs.running) = None;
        let mut fields = job_fields(&job, &[]);
        if let Some(object) = fields.as_object_mut() {
            object.insert("outcome".to_owned(), outcome);
            if let Some(end) = job.get("end").filter(|end| !end.is_null()) {
                object.insert("end".to_owned(), end.clone());
            }
        }
        self.publish(job_update_event(&job, fields));
        self.jobs_settle(&job, error);
    }

    pub fn jobs_publish_progress(&self) {
        let tick = {
            let mut running = lock(&self.jobs.running);
            let Some(running) = running.as_mut() else {
                return;
            };
            let Some((progress, version)) = running.ctx.as_ref().and_then(|ctx| ctx.progress()) else {
                return;
            };
            if running.last_tick == Some(version) {
                return;
            }
            running.last_tick = Some(version);
            json!({
                "type": "JobTick",
                "jobId": running.job.get("id"),
                "repositoryId": running.job.get("repositoryId"),
                "progress": progress,
            })
        };
        self.publish(tick);
    }

    pub fn start_progress_ticker(&self) {
        let weak = self.downgrade();
        tokio::spawn(async move {
            let mut ticker = tokio::time::interval(Duration::from_secs(1));
            loop {
                ticker.tick().await;
                let Some(orchestrator) = Orchestrator::upgrade(&weak) else {
                    return;
                };
                if orchestrator.shutdown.is_cancelled() {
                    return;
                }
                orchestrator.jobs_publish_progress();
            }
        });
    }

    pub async fn job_service_bootstrap(&self) -> FutoResult<()> {
        let interrupted = self.jobs_start().await?;
        self.report_interrupted(&interrupted, "reconciled at startup").await;
        Ok(())
    }

    pub async fn job_service_take_over(&self) -> FutoResult<()> {
        let interrupted = self.jobs_take_over().await?;
        self.report_interrupted(&interrupted, "reconciled when another instance took over")
            .await;
        Ok(())
    }

    async fn report_interrupted(&self, interrupted: &[Value], reconciliation: &str) {
        for job in interrupted {
            if js::get_str(job, "name") != Some(JobName::RepositoryBackup.as_str()) {
                continue;
            }
            let repository_id = job_field(job, "repositoryId");
            let result = async {
                self.submit_structured_log(
                    "Backup finished",
                    json!({
                        "repositoryId": repository_id,
                        "lastBackupStatus": "incomplete",
                        "error": format!("Interrupted before it could report a result, {reconciliation}"),
                    }),
                );
                let Some(repository) = self.repository_repo_get(&repository_id).await? else {
                    return Ok(());
                };
                let backend = self
                    .backend_repo_get(js::get_str(&repository, "backendId").unwrap_or_default())
                    .await?;
                if let Some(backend) = backend.and_then(|row| row.backend)
                    && backend.is_metrics_capable()
                {
                    let started = job
                        .get("start")
                        .filter(|start| !start.is_null())
                        .or_else(|| job.get("queuedAt"))
                        .and_then(Value::as_str)
                        .and_then(js::parse_date)
                        .map_or(0, |date| date.timestamp_millis());
                    #[allow(clippy::cast_precision_loss)]
                    let duration = (js::now_ms() - started) as f64;
                    backend.submit_metric_backup_end(
                        js::get_str(&repository, "remoteId").unwrap_or_default(),
                        "incomplete",
                        duration,
                    )?;
                }
                Ok::<(), FutoError>(())
            }
            .await;
            if let Err(error) = result {
                self.submit_structured_log(
                    "Failed to finalise interrupted backup",
                    json!({ "repositoryId": repository_id, "error": crate::cloud::error_value(&error) }),
                );
            }
        }
    }
}
