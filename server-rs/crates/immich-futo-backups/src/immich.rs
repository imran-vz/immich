use std::path::PathBuf;
use std::sync::Arc;

use axum::Router;
use futures::FutureExt;
use futures::future::BoxFuture;
use http::{HeaderMap, Method, Uri};
use immich_api::express;
use immich_openapi::{MaintenanceAction, SetMaintenanceModeDto};
use immich_services::Ctx;
use immich_services::maintenance::MaintenanceWorker;
use immich_services::maintenance::worker::{FutoBackupsHooks, FutoBackupsRollback};
use serde_json::Value;
use tokio_util::sync::CancellationToken;

use crate::Orchestrator;
use crate::consts::CLUSTER_RECONCILE_INTERVAL;
use crate::error::{FutoError, FutoResult};
use crate::events::PostgresEventBus;
use crate::http::GuardFn;
use crate::module_config::{
    DatabaseHooks, HostInfo, ImmichDatabaseDumpConfig, ImmichHooks, ImmichIntegration,
    ImmichLibrary, ModuleConfig, PartialDumpConfig, WsHandshake,
};

const TAG_NAME: &str = "yucca.v1.immichBackupFileName";
const ORCHESTRATOR_POOL_SIZE: u32 = 4;
const EVENT_BUS_POOL_SIZE: u32 = 2;
const DATA_FOLDERS: [&str; 6] = [
    "encoded-video",
    "library",
    "upload",
    "profile",
    "thumbs",
    "backups",
];
const ROLLBACK_USERNAME: &str = "futo-backups-rollback";
const SOCKET_URI: &str = "/api/futo-backups/socket.io";
const BOOTSTRAP_POLL: std::time::Duration = std::time::Duration::from_millis(100);

pub struct FutoBackups {
    pub orchestrator: Orchestrator,
    bus: Option<Arc<PostgresEventBus>>,
    stop: CancellationToken,
}

fn backups_state_path(ctx: &Ctx) -> PathBuf {
    let media = ctx
        .env
        .storage
        .media_location
        .clone()
        .filter(|location| !location.is_empty())
        .unwrap_or_else(|| ctx.env.detect_media_location());
    PathBuf::from(media).join("backups").join("yucca")
}

fn base_config(ctx: &Ctx) -> ModuleConfig {
    crate::client_headers::set_fetch_user_agent(Some(format!(
        "immich-server/{}",
        immich_services::version::SERVER_VERSION
    )));
    ModuleConfig {
        state_path: backups_state_path(ctx),
        cache_path: Some(PathBuf::from(ctx.env.detect_media_location()).join("restic-cache")),
        require_ws_auth: true,
        require_lock: true,
        development_mode: !ctx.env.is_production(),
        host: Some(HostInfo {
            app: "immich".to_owned(),
            version: immich_services::version::SERVER_VERSION.to_owned(),
        }),
        ..ModuleConfig::default()
    }
}

async fn orchestrator_pool(ctx: &Ctx, size: u32) -> anyhow::Result<sqlx::PgPool> {
    let options = immich_db::Db::connect_options(&ctx.env)?;
    Ok(immich_db::pool::connect_pool(&options, size).await?)
}

fn to_futo_error(error: impl std::fmt::Display) -> FutoError {
    FutoError::error(error.to_string())
}

fn database_hooks(ctx: &Ctx) -> DatabaseHooks {
    let dump_ctx = ctx.clone();
    let cleanup_ctx = ctx.clone();
    let restore_ctx = ctx.clone();
    DatabaseHooks {
        tag_name: TAG_NAME.to_owned(),
        dump: Arc::new(move |token: CancellationToken| {
            let ctx = dump_ctx.clone();
            async move {
                tokio::select! {
                    result = immich_services::database_backup::create_database_backup(&ctx, "") => {
                        result.map_err(to_futo_error)
                    }
                    () = token.cancelled() => Err(FutoError::Cancelled),
                }
            }
            .boxed()
        }),
        cleanup: Some(Arc::new(move || {
            let ctx = cleanup_ctx.clone();
            async move {
                immich_services::database_backup::cleanup_database_backups(&ctx)
                    .await
                    .map_err(to_futo_error)
            }
            .boxed()
        })),
        restore: Arc::new(move |file_name: String| {
            let ctx = restore_ctx.clone();
            async move {
                let base = std::path::Path::new(&file_name).file_name().map_or_else(
                    || file_name.clone(),
                    |name| name.to_string_lossy().into_owned(),
                );
                immich_services::database_backup::restore_database_backup(&ctx, &base, |_, _| {})
                    .await
                    .map_err(to_futo_error)
            }
            .boxed()
        }),
    }
}

async fn immich_libraries(ctx: &Ctx) -> FutoResult<Vec<ImmichLibrary>> {
    let rows = immich_db::repos::library::get_all(&ctx.db.api, false)
        .await
        .map_err(to_futo_error)?;
    Ok(rows
        .into_iter()
        .map(|row| ImmichLibrary {
            id: row.id.to_string(),
            name: row.name,
            import_paths: row.import_paths,
            exclusion_patterns: row.exclusion_patterns,
        })
        .collect())
}

fn immich_hooks(ctx: &Ctx) -> ImmichHooks {
    let config_ctx = ctx.clone();
    let configure_ctx = ctx.clone();
    let rollback_ctx = ctx.clone();
    ImmichHooks {
        get_immich_database_dump_config: Arc::new(move || {
            let ctx = config_ctx.clone();
            async move {
                let config = immich_services::system_config::get_config(&ctx, false)
                    .await
                    .map_err(to_futo_error)?;
                Ok(ImmichDatabaseDumpConfig {
                    enabled: config.dto.backup.database.enabled,
                    keep_last_amount: config.dto.backup.database.keep_last_amount,
                })
            }
            .boxed()
        }),
        configure_immich_database_dump: Arc::new(move |partial: PartialDumpConfig| {
            let ctx = configure_ctx.clone();
            async move { configure_database_dump(&ctx, partial).await }.boxed()
        }),
        enter_maintenance_rollback: Arc::new(
            move |repository_id: String, snapshot_id: String, _| {
                let ctx = rollback_ctx.clone();
                async move {
                    let action = SetMaintenanceModeDto {
                        action: MaintenanceAction::Rollback,
                        rollback_repository_id: Some(repository_id),
                        rollback_snapshot_id: Some(snapshot_id),
                        restore_backup_filename: None,
                    };
                    immich_services::maintenance::start_maintenance(
                        &ctx,
                        &action,
                        ROLLBACK_USERNAME,
                    )
                    .await
                    .map_err(to_futo_error)
                }
                .boxed()
            },
        ),
    }
}

async fn configure_database_dump(ctx: &Ctx, partial: PartialDumpConfig) -> FutoResult<()> {
    let mut config = immich_services::system_config::get_admin_config(ctx)
        .await
        .map_err(to_futo_error)?;
    if let Some(database) = config
        .get_mut("backup")
        .and_then(|backup| backup.get_mut("database"))
        .and_then(Value::as_object_mut)
    {
        if let Some(enabled) = partial.enabled {
            database.insert("enabled".to_owned(), enabled);
        }
        if let Some(keep_last_amount) = partial.keep_last_amount {
            database.insert("keepLastAmount".to_owned(), keep_last_amount);
        }
    }
    let dto = serde_json::from_value(config).map_err(to_futo_error)?;
    immich_services::system_config::update_admin_config(ctx, dto)
        .await
        .map_err(to_futo_error)?;
    Ok(())
}

async fn external_domain(ctx: &Ctx) -> Option<String> {
    let config = immich_services::system_config::get_config(ctx, true)
        .await
        .ok()?;
    Some(immich_services::notification::get_external_domain(
        &config.dto.server,
    ))
}

async fn refresh_immich_integration(orchestrator: &Orchestrator, ctx: &Ctx, hooks: &ImmichHooks) {
    let libraries = match immich_libraries(ctx).await {
        Ok(libraries) => libraries,
        Err(error) => {
            tracing::warn!(target: "FutoBackupsService", "Unable to load libraries {error}");
            return;
        }
    };
    let integration = ImmichIntegration {
        data_path: immich_services::storage::media_location(ctx),
        data_folders: DATA_FOLDERS
            .iter()
            .map(|folder| (*folder).to_owned())
            .collect(),
        libraries,
        hooks: hooks.clone(),
    };
    if orchestrator.config().immich_integration.as_ref() != Some(&integration) {
        orchestrator.set_immich_integration(integration);
    }
}

async fn refresh_external_base_url(orchestrator: &Orchestrator, ctx: &Ctx) {
    let domain = external_domain(ctx).await;
    if domain.is_some() && orchestrator.config().external_base_url != domain {
        orchestrator.set_external_base_url(domain);
    }
}

fn spawn_immich_watchers(orchestrator: &Orchestrator, ctx: &Ctx, stop: &CancellationToken) {
    let hooks = immich_hooks(ctx);
    let weak = orchestrator.downgrade();
    let ctx = ctx.clone();
    let stop = stop.clone();
    tokio::spawn(async move {
        let mut config_events = ctx.config.subscribe();
        let mut library_events = immich_services::library::events::subscribe();
        if let Some(orchestrator) = Orchestrator::upgrade(&weak) {
            refresh_external_base_url(&orchestrator, &ctx).await;
            refresh_immich_integration(&orchestrator, &ctx, &hooks).await;
        }
        loop {
            let library = tokio::select! {
                () = stop.cancelled() => return,
                event = config_events.recv() => {
                    if matches!(event, Err(tokio::sync::broadcast::error::RecvError::Closed)) {
                        return;
                    }
                    false
                }
                event = library_events.recv() => {
                    if matches!(event, Err(tokio::sync::broadcast::error::RecvError::Closed)) {
                        return;
                    }
                    true
                }
            };
            let Some(orchestrator) = Orchestrator::upgrade(&weak) else {
                return;
            };
            if library {
                refresh_immich_integration(&orchestrator, &ctx, &hooks).await;
            } else {
                refresh_external_base_url(&orchestrator, &ctx).await;
            }
        }
    });
}

fn api_authenticate(ctx: &Ctx) -> crate::module_config::AuthenticateFn {
    let ctx = ctx.clone();
    Arc::new(move |handshake: WsHandshake| {
        let ctx = ctx.clone();
        async move {
            use immich_services::auth::{AuthRequest, AuthRoute, authenticate};
            let query = Vec::new();
            let request = AuthRequest {
                headers: &handshake.headers,
                query: &query,
                method: &handshake.method,
                uri: SOCKET_URI,
            };
            let route = AuthRoute {
                admin: true,
                shared_link: false,
                permission: None,
            };
            Ok(authenticate(&ctx, &request, &route).await.is_ok())
        }
        .boxed()
    })
}

impl FutoBackups {
    pub async fn start_api(ctx: &Ctx) -> anyhow::Result<Self> {
        let pool = orchestrator_pool(ctx, ORCHESTRATOR_POOL_SIZE).await?;
        let bus_pool = orchestrator_pool(ctx, EVENT_BUS_POOL_SIZE).await?;
        let config = ModuleConfig {
            clustered_events: true,
            authenticate: Some(api_authenticate(ctx)),
            database_hooks: Some(database_hooks(ctx)),
            ..base_config(ctx)
        };
        let orchestrator = Orchestrator::new(pool, config);
        let bus = PostgresEventBus::new(bus_pool);
        let sink_bus = bus.clone();
        orchestrator
            .set_internal_event_sink(Some(Arc::new(move |event: Value| sink_bus.publish(event))));
        let stop = CancellationToken::new();
        spawn_immich_watchers(&orchestrator, ctx, &stop);
        bus.listen(&orchestrator, CLUSTER_RECONCILE_INTERVAL).await;
        orchestrator.start_progress_ticker();
        let bootstrap = orchestrator.clone();
        tokio::spawn(async move { bootstrap.bootstrap_application().await });
        Ok(Self {
            orchestrator,
            bus: Some(bus),
            stop,
        })
    }

    pub async fn start_maintenance(
        ctx: &Ctx,
        worker: &Arc<MaintenanceWorker>,
    ) -> anyhow::Result<Self> {
        let pool = orchestrator_pool(ctx, ORCHESTRATOR_POOL_SIZE).await?;
        let auth_worker = worker.clone();
        let authenticate: crate::module_config::AuthenticateFn =
            Arc::new(move |handshake: WsHandshake| {
                let worker = auth_worker.clone();
                async move {
                    Ok(worker
                        .authenticate(&handshake.headers, handshake.method.as_str())
                        .is_ok())
                }
                .boxed()
            });
        let config = ModuleConfig {
            external_base_url: Some("https://my.immich.app".to_owned()),
            authenticate: Some(authenticate),
            database_hooks: Some(database_hooks(ctx)),
            ..base_config(ctx)
        };
        let orchestrator = Orchestrator::new(pool, config);
        worker.set_futo_backups(Arc::new(MaintenanceBridge {
            orchestrator: orchestrator.downgrade(),
        }));
        orchestrator.start_progress_ticker();
        let bootstrap = orchestrator.clone();
        tokio::spawn(async move { bootstrap.bootstrap_application().await });
        Ok(Self {
            orchestrator,
            bus: None,
            stop: CancellationToken::new(),
        })
    }

    pub fn wrap_api(&self, ctx: &Ctx, base: Router) -> anyhow::Result<Router> {
        let stack =
            crate::http::build_stack(&self.orchestrator, ctx, crate::http::api_guard(ctx.clone()))?;
        Ok(crate::http::wrap(base, stack))
    }

    pub fn wrap_maintenance(
        &self,
        ctx: &Ctx,
        worker: &Arc<MaintenanceWorker>,
        base: Router,
    ) -> anyhow::Result<Router> {
        let guard_worker = worker.clone();
        let guard: GuardFn = Arc::new(move |headers: HeaderMap, method: Method, _uri: Uri| {
            let worker = guard_worker.clone();
            async move {
                use axum::response::IntoResponse;
                worker
                    .authenticate(&headers, method.as_str())
                    .map(|_| ())
                    .map_err(|error| express::mark(error.into_response()))
            }
            .boxed()
        });
        let stack = crate::http::build_stack(&self.orchestrator, ctx, guard)?;
        Ok(crate::http::wrap(base, stack))
    }

    pub async fn shutdown(&self) {
        self.stop.cancel();
        if let Some(bus) = &self.bus {
            bus.stop();
        }
        self.orchestrator.shutdown_orchestrator().await;
        self.orchestrator.db.close().await;
    }
}

struct MaintenanceBridge {
    orchestrator: std::sync::Weak<crate::Inner>,
}

impl FutoBackupsHooks for MaintenanceBridge {
    fn restore_snapshot_inplace(
        &self,
        repository_id: String,
        snapshot_id: String,
    ) -> BoxFuture<'static, Result<FutoBackupsRollback, String>> {
        let orchestrator = Orchestrator::upgrade(&self.orchestrator);
        async move {
            let orchestrator =
                orchestrator.ok_or_else(|| "FUTO Backups is not running".to_owned())?;
            while orchestrator.bootstrap_state.status() == crate::enums::BootstrapStatus::NotReady {
                tokio::time::sleep(BOOTSTRAP_POLL).await;
            }
            let (job_id, immich_backup_file_name) = orchestrator
                .yucca_restore_snapshot_inplace(&repository_id, &snapshot_id)
                .await
                .map_err(|error| error.to_string())?;
            let waiter = orchestrator.clone();
            let id = job_id.clone();
            let task = async move {
                waiter
                    .jobs_wait(&id)
                    .await
                    .map(|_| ())
                    .map_err(|error| error.to_string())
            }
            .boxed();
            Ok(FutoBackupsRollback {
                job_id,
                task,
                immich_backup_file_name,
            })
        }
        .boxed()
    }

    fn pause_leadership(&self) -> bool {
        Orchestrator::upgrade(&self.orchestrator)
            .is_some_and(|orchestrator| orchestrator.pause_leadership())
    }

    fn resume_leadership(&self, was_leader: bool) -> BoxFuture<'static, ()> {
        let orchestrator = Orchestrator::upgrade(&self.orchestrator);
        async move {
            if let Some(orchestrator) = orchestrator {
                orchestrator.resume_leadership(was_leader).await;
            }
        }
        .boxed()
    }
}
