use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::process::ExitCode;
use std::time::Duration;

use anyhow::Context;
use immich_core::enums::{DatabaseLock, ImmichWorker};
use immich_core::env::Env;
use immich_core::events::{ClientBus, Event, EventBus, EventName, HandlerOptions};
use immich_core::logging::{self, DEFAULT_LOG_LEVEL, LogHandle, LogOptions};
use immich_db::Db;
use immich_db::boot::run_boot_checks;
use immich_services::jobs::{self, JobRuntime, RuntimeOptions, cron::CronTriggers};
use immich_services::maintenance::{
    MaintenanceWorker, is_health_check_worker, is_maintenance_mode,
};
use immich_services::system_config::SystemConfigProvider;
use immich_services::version::SERVER_VERSION;
use immich_services::websocket::AppRestartEvent;
use immich_services::{ClientEvent, Ctx, CtxParts};
use tokio::net::TcpListener;
use tokio::sync::{mpsc, watch};

const IMMICH_SERVER_START: &str = "Immich Server is listening";
const MAINTENANCE_SERVICE: &str = "MaintenanceService";
const LOCK_RETRY: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Running,
    Shutdown,
    Restart,
}

async fn shutdown_signal() {
    let interrupt = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::error!(target: "Bootstrap", "Unable to listen for SIGINT: {error}");
            std::future::pending::<()>().await;
        }
    };
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => {
                tracing::error!(target: "Bootstrap", "Unable to listen for SIGTERM: {error}");
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = interrupt => {}
        () = terminate => {}
    }
}

async fn wait_for_free_lock(db: &Db) -> anyhow::Result<()> {
    loop {
        if let Some(held) = db.try_lock(DatabaseLock::MaintenanceOperation).await? {
            held.release().await?;
            return Ok(());
        }
        tokio::time::sleep(LOCK_RETRY).await;
    }
}

async fn bind(env: &Env) -> anyhow::Result<TcpListener> {
    if let Some(host) = env.host.as_deref().filter(|host| !host.is_empty()) {
        return TcpListener::bind((host, env.port))
            .await
            .with_context(|| format!("Unable to listen on {host}:{}", env.port));
    }
    match TcpListener::bind((Ipv6Addr::UNSPECIFIED, env.port)).await {
        Ok(listener) => Ok(listener),
        Err(_) => TcpListener::bind((Ipv4Addr::UNSPECIFIED, env.port))
            .await
            .with_context(|| format!("Unable to listen on port {}", env.port)),
    }
}

fn display_url(address: SocketAddr) -> String {
    let ip = match address.ip() {
        IpAddr::V6(ip) if ip.is_unspecified() => IpAddr::V6(Ipv6Addr::LOCALHOST),
        IpAddr::V4(ip) if ip.is_unspecified() => IpAddr::V4(Ipv4Addr::LOCALHOST),
        ip => ip,
    };
    match ip {
        IpAddr::V6(ip) => format!("http://[{ip}]:{}", address.port()),
        IpAddr::V4(ip) => format!("http://{ip}:{}", address.port()),
    }
}

fn events(workers: &[ImmichWorker], restart: mpsc::Sender<()>, db: &Db) -> EventBus {
    let mut builder = EventBus::builder();
    immich_services::workflow_execution::register_events(&mut builder, db.clone())
        .on(
            EventName::AppRestart,
            HandlerOptions::new("ServeLoop.onAppRestart").server(true),
            move |event| {
                let restart = restart.clone();
                async move {
                    if let Event::AppRestart(state) = event.as_ref() {
                        log_restart(state.is_maintenance_mode);
                    }
                    if restart.try_send(()).is_err() {
                        tracing::debug!(target: "Bootstrap", "Restart already pending");
                    }
                    Ok(())
                }
            },
        )
        .build(workers)
}

fn log_restart(is_maintenance_mode: bool) {
    tracing::info!(
        target: MAINTENANCE_SERVICE,
        "Restarting due to event... {{\"isMaintenanceMode\":{is_maintenance_mode}}}"
    );
}

fn restart_state(payload: &str) -> AppRestartEvent {
    let is_maintenance_mode = serde_json::from_str::<serde_json::Value>(payload)
        .ok()
        .and_then(|state| {
            state
                .get("isMaintenanceMode")
                .and_then(serde_json::Value::as_bool)
        })
        .unwrap_or(false);
    AppRestartEvent {
        is_maintenance_mode,
    }
}

fn spawn_restart_listener(ctx: &Ctx, restart: mpsc::Sender<()>) {
    let pool = ctx.db.api.clone();
    let ws = ctx.ws.clone();
    tokio::spawn(async move {
        let mut listener = match sqlx::postgres::PgListener::connect_with(&pool).await {
            Ok(listener) => listener,
            Err(error) => {
                tracing::error!(target: "Bootstrap", "Unable to listen for restart notifications: {error}");
                return;
            }
        };
        if let Err(error) = listener.listen("immich_app_restart").await {
            tracing::error!(target: "Bootstrap", "Unable to listen for restart notifications: {error}");
            return;
        }
        while let Ok(notification) = listener.recv().await {
            let state = restart_state(notification.payload());
            ws.client_broadcast(ClientEvent::AppRestartV1(state.clone()));
            log_restart(state.is_maintenance_mode);
            if restart.try_send(()).is_err() {
                tracing::debug!(target: "Bootstrap", "Restart already pending");
            }
        }
    });
}

fn spawn_lifecycle(mut restart: mpsc::Receiver<()>) -> watch::Receiver<Outcome> {
    let (sender, receiver) = watch::channel(Outcome::Running);
    tokio::spawn(async move {
        let outcome = tokio::select! {
            () = shutdown_signal() => Outcome::Shutdown,
            Some(()) = restart.recv() => Outcome::Restart,
        };
        if sender.send(outcome).is_err() {
            tracing::debug!(target: "Bootstrap", "Lifecycle receiver dropped");
        }
    });
    receiver
}

async fn wait_for_outcome(mut receiver: watch::Receiver<Outcome>) -> Outcome {
    loop {
        let current = *receiver.borrow();
        if current != Outcome::Running {
            return current;
        }
        if receiver.changed().await.is_err() {
            return Outcome::Shutdown;
        }
    }
}

async fn boot_maintenance(env: &Env, log: &LogHandle, db: Db) -> anyhow::Result<Outcome> {
    tracing::info!(target: "Bootstrap", "Starting maintenance worker");
    let (restart_sender, restart_receiver) = mpsc::channel(1);
    let ctx = Ctx::new(CtxParts {
        db: db.clone(),
        env: env.clone(),
        events: EventBus::builder().build(&[ImmichWorker::Maintenance]),
        ws: ClientBus::default(),
        config: SystemConfigProvider::new(),
        log: Some(log.clone()),
    });
    ctx.config.bind(db.clone(), env);
    let lifecycle = spawn_lifecycle(restart_receiver);
    let worker = MaintenanceWorker::init(&ctx, restart_sender)
        .await
        .map_err(|error| anyhow::anyhow!("{error}"))?;
    worker.listen_for_restart();
    let app = immich_api::maintenance::build(&ctx, &worker)?;
    let listener = bind(env).await?;
    let url = display_url(listener.local_addr()?);
    tracing::info!(
        target: "Bootstrap",
        "{IMMICH_SERVER_START} on {url} [v{SERVER_VERSION}] [{}] ",
        env.environment
    );
    let shutdown_receiver = lifecycle.clone();
    let closer = app.closer();
    immich_api::maintenance::serve(listener, &app, async move {
        wait_for_outcome(shutdown_receiver).await;
        closer.close().await;
    })
    .await?;
    let outcome = wait_for_outcome(lifecycle).await;
    if outcome == Outcome::Restart {
        tracing::info!(target: "Bootstrap", "maintenance worker shutdown for restart");
    }
    worker.shutdown().await;
    drop(app);
    drop(worker);
    drop(ctx);
    db.close().await;
    Ok(outcome)
}

async fn boot(env: &Env, log: &LogHandle) -> anyhow::Result<Outcome> {
    let db = Db::connect(env)
        .await
        .context("Unable to connect to the database")?;
    let is_health_check = is_health_check_worker();
    if !is_health_check && is_maintenance_mode(&db).await? {
        return boot_maintenance(env, log, db).await;
    }
    if !is_health_check {
        wait_for_free_lock(&db).await?;
    }
    let report = run_boot_checks(&db, env).await?;
    if report.baseline_applied {
        tracing::info!(target: "DatabaseRepository", "Applied baseline schema ({} migrations recorded)", report.ledger_count);
    } else {
        tracing::info!(target: "DatabaseRepository", "Database schema is current ({} migrations recorded)", report.ledger_count);
    }
    for name in &report.rs_migrations_applied {
        tracing::info!(target: "DatabaseRepository", "Applied Rust migration {name}");
    }

    let (restart_sender, restart_receiver) = mpsc::channel(1);
    let restart_sender_for_listener = restart_sender.clone();
    let ctx = Ctx::new(CtxParts {
        db: db.clone(),
        env: env.clone(),
        events: events(&env.workers, restart_sender, &db),
        ws: ClientBus::default(),
        config: SystemConfigProvider::new(),
        log: Some(log.clone()),
    });
    ctx.config.bind(db.clone(), env);
    immich_services::notification::config_validate::register_config_validator(&ctx);
    spawn_restart_listener(&ctx, restart_sender_for_listener);
    let lifecycle = spawn_lifecycle(restart_receiver);
    if let Err(error) = immich_services::server_info::on_bootstrap(&ctx).await {
        tracing::error!(target: "Bootstrap", "{error}");
    }
    if let Err(error) = immich_services::system_config::on_bootstrap(&ctx).await {
        tracing::error!(target: "Bootstrap", "{error}");
    }
    immich_services::storage::on_bootstrap(&ctx)
        .await
        .context("Storage bootstrap failed")?;
    if let Err(error) = immich_services::smart_info::on_bootstrap(&ctx).await {
        tracing::error!(target: "Bootstrap", "{error}");
    }

    let jobs = if env.workers.contains(&ImmichWorker::Microservices) {
        tracing::info!(target: "Bootstrap", "Starting microservices worker");
        let registry = jobs::handlers::registry()?;
        Some(
            JobRuntime::start_dedicated(ctx.clone(), registry, RuntimeOptions::default())
                .context("Unable to start the job runtime")?,
        )
    } else {
        None
    };
    if env.workers.contains(&ImmichWorker::Microservices) {
        let metadata_ctx = ctx.clone();
        tokio::spawn(async move {
            if let Err(error) = immich_services::metadata::on_bootstrap(&metadata_ctx).await {
                tracing::error!(target: "Bootstrap", "{error}");
            }
        });
        let plugin_ctx = ctx.clone();
        tokio::spawn(async move {
            if let Err(error) = immich_services::workflow_execution::on_bootstrap(&plugin_ctx).await
            {
                tracing::error!(target: "Bootstrap", "{error}");
            }
        });
        let hls_ctx = ctx.clone();
        tokio::spawn(async move {
            if let Err(error) = immich_services::cleanup::handle_hls_session_cleanup(&hls_ctx).await
            {
                tracing::error!(target: "TranscodingService", "{error}");
            }
        });
    }
    let crons = CronTriggers::start(&ctx).await;
    let library_watch = if crons.holds_lock(DatabaseLock::Library) {
        Some(immich_services::library::start_watching(&ctx).await)
    } else {
        None
    };

    let outcome = if env.workers.contains(&ImmichWorker::Api) {
        tracing::info!(target: "Bootstrap", "Starting api worker");
        let app = immich_api::build(&ctx)?;
        let listener = bind(env).await?;
        let url = display_url(listener.local_addr()?);
        if let Err(error) = ctx.events.emit(Event::AppBootstrap).await {
            tracing::error!(target: "Bootstrap", "{error}");
        }
        if let Err(error) = immich_services::telemetry::on_bootstrap(&ctx).await {
            tracing::error!(target: "Bootstrap", "{error}");
        }
        tracing::info!(
            target: "Bootstrap",
            "{IMMICH_SERVER_START} on {url} [v{SERVER_VERSION}] [{}] ",
            env.environment
        );
        let shutdown_receiver = lifecycle.clone();
        let closer = app.closer();
        immich_api::serve(listener, &app, async move {
            wait_for_outcome(shutdown_receiver).await;
            closer.close().await;
        })
        .await?;
        wait_for_outcome(lifecycle).await
    } else {
        tracing::info!(target: "Bootstrap", "API worker excluded");
        wait_for_outcome(lifecycle).await
    };

    if let Some(library_watch) = library_watch {
        library_watch.shutdown().await;
    }
    crons.shutdown().await;
    if let Some(jobs) = jobs {
        jobs.shutdown().await;
    }
    if env.workers.contains(&ImmichWorker::Microservices) {
        immich_services::hls::shutdown(&ctx).await;
    }
    if let Err(error) = ctx.events.emit(Event::AppShutdown).await {
        tracing::error!(target: "Bootstrap", "{error}");
    }
    drop(ctx);
    db.close().await;
    if outcome == Outcome::Restart {
        for worker in env.workers.iter().rev() {
            tracing::info!(target: "Bootstrap", "{} worker shutdown for restart", worker.as_str());
        }
    }
    Ok(outcome)
}

fn start_telemetry(env: &Env) {
    if !immich_core::telemetry::init(&env.telemetry, SERVER_VERSION) {
        return;
    }
    if env.workers.contains(&ImmichWorker::Api) {
        immich_core::telemetry::start_server(
            immich_core::telemetry::Process::Api,
            env.host.clone(),
            env.telemetry.api_port,
        );
    }
    if env.workers.contains(&ImmichWorker::Microservices) {
        immich_core::telemetry::start_server(
            immich_core::telemetry::Process::Microservices,
            env.host.clone(),
            env.telemetry.microservices_port,
        );
    }
}

pub async fn run() -> anyhow::Result<ExitCode> {
    let env = Env::from_process().context("Invalid environment")?;
    let log = logging::init(&LogOptions {
        level: env.log_level.or(Some(DEFAULT_LOG_LEVEL)),
        ..LogOptions::from_env(&env)
    })?;
    start_telemetry(&env);
    loop {
        match boot(&env, &log).await? {
            Outcome::Restart => {}
            Outcome::Shutdown | Outcome::Running => return Ok(ExitCode::SUCCESS),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls_match_nest_get_url() {
        assert_eq!(
            display_url(SocketAddr::from((Ipv6Addr::UNSPECIFIED, 2283))),
            "http://[::1]:2283"
        );
        assert_eq!(
            display_url(SocketAddr::from((Ipv4Addr::UNSPECIFIED, 2283))),
            "http://127.0.0.1:2283"
        );
        assert_eq!(
            display_url(SocketAddr::from((Ipv4Addr::new(10, 0, 0, 2), 2283))),
            "http://10.0.0.2:2283"
        );
    }
}
