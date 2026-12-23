use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, Connection, PgConnection, PgPool};

use crate::{ModuleConfig, Orchestrator};

const ADMIN_URL: &str = "postgres://postgres:postgres@localhost:5440/postgres";
const BACKEND: &str = "44444444-4444-4444-8444-444444444444";
const REPOSITORY: &str = "55555555-5555-4555-8555-555555555555";

async fn admin() -> PgConnection {
    PgConnection::connect(ADMIN_URL)
        .await
        .expect("admin connection")
}

async fn drop_database(database: &str) {
    let mut connection = admin().await;
    sqlx::query(AssertSqlSafe(format!(
        "DROP DATABASE IF EXISTS {database} WITH (FORCE)"
    )))
    .execute(&mut connection)
    .await
    .expect("drop");
}

async fn recreate_database(database: &str) -> PgPool {
    drop_database(database).await;
    let mut connection = admin().await;
    sqlx::query(AssertSqlSafe(format!("CREATE DATABASE {database}")))
        .execute(&mut connection)
        .await
        .expect("create");
    let pool = PgPool::connect(&format!(
        "postgres://postgres:postgres@localhost:5440/{database}"
    ))
    .await
    .expect("pool");
    crate::db::run_migrations(&pool).await.expect("migrations");
    pool
}

async fn seed(orchestrator: &Orchestrator, pool: &PgPool) -> (String, String) {
    for statement in [
        format!(
            r#"INSERT INTO futo_backups_backends ("id", "configuration") VALUES ('{BACKEND}', '{{"type":"local","path":"/nowhere"}}')"#
        ),
        format!(
            r#"INSERT INTO futo_backups_repositories ("id", "remoteId", "backendId") VALUES ('{REPOSITORY}', 'remote', '{BACKEND}')"#
        ),
    ] {
        sqlx::query(AssertSqlSafe(statement))
            .execute(pool)
            .await
            .expect("seed");
    }
    let schedule_id = |created: Value| {
        created["schedule"]["id"]
            .as_str()
            .expect("schedule id")
            .to_owned()
    };
    let immich = schedule_id(
        orchestrator
            .create_schedule(
                &json!({ "name": "Immich Backup", "cron": "0 3 * * *", "repositories": [REPOSITORY] }),
            )
            .await
            .expect("immich schedule"),
    );
    let other = schedule_id(
        orchestrator
            .create_schedule(
                &json!({ "name": "Other", "cron": "0 4 * * *", "repositories": [REPOSITORY] }),
            )
            .await
            .expect("other schedule"),
    );
    orchestrator
        .integration_immich_upsert(REPOSITORY, &immich, &json!({ "dataFolders": [] }))
        .await
        .expect("integration");
    (immich, other)
}

#[tokio::test]
async fn deleting_a_backend_detaches_the_immich_integration() {
    let pool = recreate_database("immich_futo_backend_test").await;
    let orchestrator = Orchestrator::new(pool.clone(), ModuleConfig::default());
    let (immich, other) = seed(&orchestrator, &pool).await;

    let references = orchestrator
        .get_backend_references(BACKEND)
        .await
        .expect("references");
    assert_eq!(references["immichIntegration"], json!(true));
    assert_eq!(
        references["schedules"],
        json!([{ "id": other, "name": "Other" }])
    );

    let error = orchestrator
        .delete_backend(BACKEND, &json!({ "detachSchedules": true }), None)
        .await
        .expect_err("integration conflict");
    assert_eq!(error.status(), Some(409));
    assert_eq!(
        error.message(),
        "The Immich integration backs up to this backend; move it to another backend first"
    );

    let error = orchestrator
        .delete_backend(BACKEND, &json!({ "detachImmichIntegration": true }), None)
        .await
        .expect_err("schedule conflict");
    assert_eq!(
        error.message(),
        "Backend is used by backup schedules \"Other\"; detach them first"
    );
    assert!(
        orchestrator
            .integration_immich_get()
            .await
            .expect("integration")
            .is_some()
    );

    orchestrator
        .delete_backend(
            BACKEND,
            &json!({ "detachImmichIntegration": true, "detachSchedules": true }),
            None,
        )
        .await
        .expect("delete");
    assert!(
        orchestrator
            .integration_immich_get()
            .await
            .expect("integration")
            .is_none()
    );
    assert!(
        orchestrator
            .schedule_repo_get(&immich)
            .await
            .expect("immich schedule")
            .is_none()
    );
    assert!(
        orchestrator
            .schedule_repo_get(&other)
            .await
            .expect("other schedule")
            .is_some()
    );
    assert!(
        orchestrator
            .schedule_repo_get_repository_ids(&other)
            .await
            .expect("other repositories")
            .is_empty()
    );
    assert!(
        orchestrator
            .backend_repo_get(BACKEND)
            .await
            .expect("backend")
            .is_none()
    );

    orchestrator.schedules_shutdown();
    drop(orchestrator);
    pool.close().await;
    drop_database("immich_futo_backend_test").await;
}

#[tokio::test]
async fn the_immich_integration_lock_rejects_overlapping_work() {
    let pool = PgPool::connect_lazy(ADMIN_URL).expect("lazy pool");
    let orchestrator = Orchestrator::new(pool, ModuleConfig::default());
    let (entered_tx, entered_rx) = tokio::sync::oneshot::channel::<()>();
    let (release_tx, release_rx) = tokio::sync::oneshot::channel::<()>();
    let holder = orchestrator.clone();
    let held = tokio::spawn(async move {
        holder
            .with_immich_integration_lock(async move {
                let _ = entered_tx.send(());
                let _ = release_rx.await;
                Ok(())
            })
            .await
    });
    entered_rx.await.expect("entered");
    let error = orchestrator
        .delete_backend(BACKEND, &json!({}), None)
        .await
        .expect_err("lock held");
    assert_eq!(error.status(), Some(500));
    assert_eq!(
        error.message(),
        "Lock Symbol(ImmichIntegrationConfig) is already held"
    );
    let _ = release_tx.send(());
    held.await.expect("join").expect("held work");
    let error = orchestrator
        .with_immich_integration_lock(async { Err::<(), _>(crate::FutoError::not_found("x")) })
        .await
        .expect_err("released");
    assert_eq!(error.status(), Some(404));
}

#[tokio::test]
async fn pricing_is_read_anonymously_from_the_connected_account_and_carries_its_web_url() {
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let recorded = seen.clone();
    let app = axum::Router::new().route(
        "/api/billing/pricing",
        axum::routing::get(move |headers: http::HeaderMap| {
            let recorded = recorded.clone();
            async move {
                recorded.lock().expect("record").push(headers);
                axum::Json(json!({
                    "pricePerTerabyteMonth": "600",
                    "webUrl": "https://elsewhere.invalid",
                    "currency": "usd",
                    "minimumMegabyteMonths": 100_000,
                    "minimumMegabyteMonthsCharge": null,
                    "startsAt": null,
                }))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let base_url = format!("http://{}", listener.local_addr().expect("address"));
    let server = tokio::spawn(async move { axum::serve(listener, app).await });

    let pool = recreate_database("immich_futo_pricing_test").await;
    let orchestrator = Orchestrator::new(pool.clone(), ModuleConfig::default());
    orchestrator
        .backend_repo_update(
            crate::consts::REPOSITORY_DEFAULT_CLOUD_UUID,
            &json!({ "type": "yucca", "url": base_url, "accessToken": "secret" }),
        )
        .await
        .expect("cloud backend");

    let pricing = orchestrator.billing_pricing().await.expect("pricing");
    assert_eq!(
        crate::js::stringify(&pricing),
        format!(
            r#"{{"pricePerTerabyteMonth":"600","webUrl":"{base_url}","currency":"usd","minimumMegabyteMonths":100000,"minimumMegabyteMonthsCharge":null,"startsAt":null}}"#
        )
    );
    let requests = seen.lock().expect("requests").clone();
    assert_eq!(requests.len(), 1);
    assert!(requests[0].get(http::header::AUTHORIZATION).is_none());
    assert_eq!(
        requests[0]
            .get(crate::client_headers::SDK_VERSION_HEADER)
            .and_then(|value| value.to_str().ok()),
        Some("1.47.0")
    );

    server.abort();
    drop(orchestrator);
    pool.close().await;
    drop_database("immich_futo_pricing_test").await;
}

#[test]
fn billing_pricing_route_is_registered() {
    let routes = crate::http::routes();
    let pricing = routes
        .iter()
        .find(|route| route.path == "/futo-backups/backend/billing/pricing")
        .expect("pricing route");
    assert_eq!(pricing.method, http::Method::GET);
    assert_eq!(pricing.handler_name, "getBillingPricing");
    assert_eq!(pricing.status, 200);
}
