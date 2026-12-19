use std::future::Future;
use std::path::PathBuf;
use std::sync::atomic::Ordering;

use crate::Orchestrator;
use crate::consts::{BOOTSTRAP_LOCK, LEADER_ELECTION_INTERVAL, LEADER_LOCK};
use crate::db::{self, HeldLock, LockOptions};
use crate::error::{FutoError, FutoResult, RESTIC_NOT_FOUND_MESSAGE};
use crate::module_config::ModuleConfig;


fn plural<'a>(count: i64, singular: &'a str, plural: &'a str) -> &'a str {
    if count == 1 { singular } else { plural }
}

pub async fn discard_state_cache_directory(config: &ModuleConfig) {
    let previous_cache_path = crate::repos::config::state_path_join(&config.state_path, "restic-cache");
    let same_as_cache = config
        .cache_path
        .as_ref()
        .is_some_and(|cache_path| std::path::absolute(cache_path).unwrap_or_else(|_| cache_path.clone()) == previous_cache_path);
    if !tokio::fs::try_exists(&previous_cache_path).await.unwrap_or(false) || same_as_cache {
        return;
    }
    let shown = previous_cache_path.display();
    tracing::info!(target: "Yucca/State", "Discarding the restic cache in {shown}, it will be rebuilt by restic");
    if let Err(error) = tokio::fs::remove_dir_all(&previous_cache_path).await
        && error.kind() != std::io::ErrorKind::NotFound
    {
        tracing::warn!(
            target: "Yucca/State",
            "Could not discard the restic cache in {shown}, restic will ignore it {}",
            FutoError::from(error)
        );
    }
}

impl Orchestrator {
    pub async fn bootstrap_application(&self) {
        if let Err(error) = self.bootstrap_steps().await {
            tracing::error!(target: "Yucca/BootstrapService", "Failed to initialise FUTO Backups with cause: {error}");
            self.bootstrap_state.mark_failed(error);
        }
    }

    async fn bootstrap_steps(&self) -> FutoResult<()> {
        self.elect().await?;
        if self.module_config.has_lock() {
            discard_state_cache_directory(&self.config()).await;
        }
        self.initialise_state().await?;
        self.config_service_bootstrap().await?;
        self.schedule_bootstrap().await?;
        self.reconcile_jobs().await?;
        self.resume_interrupted_backups().await?;
        self.integrations_bootstrap().await?;
        self.report_schedules().await?;
        self.restic_endpoints_bootstrap().await?;
        let summary = self.get_state_summary().await?;
        tracing::info!(target: "Yucca/BootstrapService", "Successfully finished FUTO Backups bootstrap.");
        tracing::info!(
            target: "Yucca/BootstrapService",
            "Found {} {}, {} {}, and {} active {}.",
            summary.backends,
            plural(summary.backends, "backend", "backends"),
            summary.repositories,
            plural(summary.repositories, "repository", "repositories"),
            summary.active_schedules,
            plural(summary.active_schedules, "schedule", "schedules"),
        );
        if !self.restic_is_available().await {
            tracing::warn!(target: "Yucca/BootstrapService", "{RESTIC_NOT_FOUND_MESSAGE}");
        }
        self.bootstrap_state.mark_ready();
        self.keep_electing();
        Ok(())
    }

    async fn reconcile_jobs(&self) -> FutoResult<()> {
        if self.module_config.is_clustered() {
            return self.job_service_take_over().await;
        }
        self.job_service_bootstrap().await
    }

    async fn initialise_state(&self) -> FutoResult<()> {
        if self.config().require_lock {
            let orchestrator = self.clone();
            return db::with_session_lock(&self.db, BOOTSTRAP_LOCK, move || async move {
                orchestrator.migrate_and_seed_state().await
            })
            .await;
        }
        self.migrate_and_seed_state().await
    }

    async fn migrate_and_seed_state(&self) -> FutoResult<()> {
        db::run_migrations(&self.db).await?;
        let state_path: PathBuf = self.config().state_path;
        self.legacy_import_from(&state_path).await?;
        self.config_repo_bootstrap().await
    }

    async fn elect(&self) -> FutoResult<bool> {
        let _electing = self.electing.lock().await;
        self.try_acquire_leadership().await
    }

    async fn try_acquire_leadership(&self) -> FutoResult<bool> {
        if !self.config().require_lock || self.module_config.holds_lock_handle() {
            return Ok(false);
        }
        let Some(release) = self.hold_leader_lock().await? else {
            return Ok(false);
        };
        self.module_config.acquire_lock(release).await;
        tracing::info!(target: "Yucca/BootstrapService", "Acquired leadership, this instance now runs jobs and schedules");
        Ok(true)
    }

    async fn hold_leader_lock(&self) -> FutoResult<Option<HeldLock>> {
        let weak = self.downgrade();
        db::hold_lock(
            &self.db,
            LEADER_LOCK,
            LockOptions {
                on_lost: Some(Box::new(move || {
                    if let Some(orchestrator) = Orchestrator::upgrade(&weak) {
                        orchestrator.on_leadership_lost();
                    }
                })),
                paused: Some(self.pauses.clone()),
                heartbeat: None,
            },
        )
        .await
    }

    pub async fn with_leadership_paused<T>(&self, work: impl Future<Output = FutoResult<T>>) -> FutoResult<T> {
        let was_leader = self.pause_leadership();
        let result = work.await;
        self.resume_leadership(was_leader).await;
        result
    }

    pub fn pause_leadership(&self) -> bool {
        let was_leader = self.config().require_lock && self.module_config.holds_lock_handle();
        self.pauses.fetch_add(1, Ordering::SeqCst);
        was_leader
    }

    pub async fn resume_leadership(&self, was_leader: bool) {
        let remaining = self.pauses.fetch_sub(1, Ordering::SeqCst).saturating_sub(1);
        if was_leader && remaining == 0 {
            self.reclaim_leadership().await;
        }
    }

    async fn reclaim_leadership(&self) {
        self.module_config.release_held_lock().await;
        match self.hold_leader_lock().await {
            Ok(Some(release)) => self.module_config.acquire_lock(release).await,
            Ok(None) => tracing::warn!(
                target: "Yucca/BootstrapService",
                "Another instance took leadership while this one was restoring the database"
            ),
            Err(error) => tracing::warn!(
                target: "Yucca/BootstrapService",
                "Failed to reclaim leadership after restoring the database {error}"
            ),
        }
    }

    fn on_leadership_lost(&self) {
        self.module_config.lose_lock();
        tracing::warn!(
            target: "Yucca/BootstrapService",
            "Lost leadership: the database connection holding the leader lock dropped"
        );
        let orchestrator = self.clone();
        let handle = tokio::spawn(async move {
            orchestrator.jobs_step_down().await;
        });
        if let Ok(mut draining) = self.draining.lock() {
            *draining = Some(handle);
        }
    }

    fn keep_electing(&self) {
        if !self.config().require_lock {
            return;
        }
        let Ok(mut election) = self.election.lock() else {
            return;
        };
        if election.is_some() {
            return;
        }
        let weak = self.downgrade();
        *election = Some(tokio::spawn(async move {
            let mut ticker = tokio::time::interval(LEADER_ELECTION_INTERVAL);
            ticker.tick().await;
            loop {
                ticker.tick().await;
                let Some(orchestrator) = Orchestrator::upgrade(&weak) else {
                    return;
                };
                if orchestrator.shutdown.is_cancelled() {
                    return;
                }
                orchestrator.take_over_if_leaderless().await;
            }
        }));
    }

    async fn take_over_if_leaderless(&self) {
        if self.pauses() > 0 {
            return;
        }
        let draining = self.draining.lock().ok().and_then(|mut draining| draining.take());
        if let Some(draining) = draining {
            let _ = draining.await;
        }
        let result = async {
            if self.elect().await? {
                self.job_service_take_over().await?;
                self.resume_interrupted_backups().await?;
            }
            Ok::<(), FutoError>(())
        }
        .await;
        if let Err(error) = result {
            tracing::warn!(target: "Yucca/BootstrapService", "Leader election attempt failed {error}");
        }
    }

    pub async fn shutdown_orchestrator(&self) {
        if let Ok(mut election) = self.election.lock()
            && let Some(handle) = election.take()
        {
            handle.abort();
        }
        self.shutdown.cancel();
        self.jobs_shutdown().await;
        self.schedules_shutdown();
        self.cloud_shutdown().await;
        self.module_config.release_held_lock().await;
    }

    pub async fn yucca_restore_snapshot_inplace(
        &self,
        repository_id: &str,
        snapshot_id: &str,
    ) -> FutoResult<(String, Option<String>)> {
        let snapshot = self.get_snapshot(repository_id, snapshot_id).await?;
        let file_name = self.config().database_hooks.and_then(|hooks| {
            crate::restic::get_database_backup_file_name(
                snapshot.get("snapshot").and_then(|snapshot| snapshot.get("tags")),
                &hooks.tag_name,
            )
        });
        let response = self.restore_snapshot_in_place(repository_id, snapshot_id).await?;
        let job_id = crate::js::get_str(&response, "jobId").unwrap_or_default().to_owned();
        Ok((job_id, file_name))
    }
}
