use axum::body::Body;
use http::{Method, Request, StatusCode};
use immich_core::crypto::hash_sha256;
use immich_core::env::Env;
use immich_db::Db;
use immich_db::boot::run_boot_checks;
use immich_services::{Ctx, server_info, system_config};
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use tower::ServiceExt;
use uuid::Uuid;

const TEST_DB_URL: &str = "IMMICH_RS_TEST_DB_URL";
const LICENSE_KEY: &str = "IMSV-6ECZ-91TE-WZRM-Q7AQ-MBN4-UW48-2CPT-71X9";
const ACTIVATION_KEY: &str = "4kJUNUWMq13J14zqPFm1NodRcI6MV6DeOGvQNIgrM8Sc9nv669wyEVvFw1Nz4Kb1W7zLWblOtXEQzpRRqC4r4fKjewJxfbpeo9sEsqAVIfl4Ero-Vp1Dg21-sVdDGZEAy2oeTCXAyCT5d1JqrqR6N1qTAm4xOx9ujXQRFYhjRG8uwudw7_Q49pF18Tj5OEv9qCqElxztoNck4i6O_azsmsoOQrLIENIWPh3EynBN3ESpYERdCgXO8MlWeuG14_V1HbNjnJPZDuvYg__YfMzoOEtfm1sCqEaJ2Ww-BaX7yGfuCL4XsuZlCQQNHjfscy_WywVfIZPKCiW8QR74i0cSzQ";

struct Harness {
    admin_url: String,
    name: String,
    ctx: Ctx,
    app: immich_api::App,
    token: String,
    user_id: Uuid,
    _media: tempfile::TempDir,
}

async fn connect(url: &str) -> PgConnection {
    match PgConnection::connect(url).await {
        Ok(connection) => connection,
        Err(error) => panic!("connect {url}: {error}"),
    }
}

fn make_env(vars: &[(&str, &str)]) -> Env {
    match Env::from_vars(vars.iter().copied()) {
        Ok(env) => env,
        Err(error) => panic!("env: {error}"),
    }
}

impl Harness {
    async fn create(vars: &[(&str, &str)]) -> Option<Self> {
        let Ok(admin_url) = std::env::var(TEST_DB_URL) else {
            eprintln!("skipping: {TEST_DB_URL} is not set");
            return None;
        };
        let name = format!("immich_a1_test_{}", Uuid::new_v4().simple());
        let mut admin = connect(&admin_url).await;
        let created = sqlx::raw_sql(AssertSqlSafe(format!("CREATE DATABASE \"{name}\"")))
            .execute(&mut admin)
            .await;
        assert!(created.is_ok(), "create database: {created:?}");
        let _ = admin.close().await;

        let mut parsed = match url::Url::parse(&admin_url) {
            Ok(parsed) => parsed,
            Err(error) => panic!("{TEST_DB_URL}: {error}"),
        };
        parsed.set_path(&format!("/{name}"));
        let url = parsed.to_string();
        let media = match tempfile::tempdir() {
            Ok(dir) => dir,
            Err(error) => panic!("tempdir: {error}"),
        };
        assert!(std::fs::create_dir_all(media.path().join("library")).is_ok());
        let media_path = media.path().to_string_lossy().into_owned();
        let mut all = vec![
            ("DB_URL", url.as_str()),
            ("IMMICH_RS_API_DB_POOL", "4"),
            ("IMMICH_RS_JOBS_DB_POOL", "2"),
            ("IMMICH_MEDIA_LOCATION", media_path.as_str()),
            ("IMMICH_RS_VALIDATE_RESPONSES", "true"),
        ];
        all.extend_from_slice(vars);
        let env = make_env(&all);
        let db = match Db::connect(&env).await {
            Ok(db) => db,
            Err(error) => panic!("connect: {error}"),
        };
        if let Err(error) = run_boot_checks(&db, &env).await {
            panic!("boot: {error}");
        }
        let token = format!("token-{}", Uuid::new_v4().simple());
        let user: Result<(Uuid,), _> = sqlx::query_as(
            r#"with cg as (insert into cluster_group default values returning id)
               insert into "user" (email, name, "isAdmin", "clusterGroupId")
               select 'admin@example.com', 'Immich Admin', true, id from cg returning id"#,
        )
        .fetch_one(&db.api)
        .await;
        let user_id = match user {
            Ok((id,)) => id,
            Err(error) => panic!("insert user: {error}"),
        };
        let session = sqlx::query(r#"insert into session (token, "userId") values ($1, $2)"#)
            .bind(hash_sha256(&token).to_vec())
            .bind(user_id)
            .execute(&db.api)
            .await;
        assert!(session.is_ok(), "insert session: {session:?}");
        let ctx = Ctx::from_db(db, env);
        let app = match immich_api::build(&ctx) {
            Ok(app) => app,
            Err(error) => panic!("build: {error}"),
        };
        Some(Self {
            admin_url,
            name,
            ctx,
            app,
            token,
            user_id,
            _media: media,
        })
    }

    async fn call(&self, method: Method, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
        let mut builder = Request::builder()
            .method(method)
            .uri(uri)
            .header("authorization", format!("Bearer {}", self.token));
        let body = match body {
            Some(body) => {
                let text = body.to_string();
                builder = builder
                    .header("content-type", "application/json")
                    .header("content-length", text.len());
                Body::from(text)
            }
            None => Body::empty(),
        };
        let request = match builder.body(body) {
            Ok(request) => request,
            Err(error) => panic!("request: {error}"),
        };
        let response = match self.app.router.clone().oneshot(request).await {
            Ok(response) => response,
            Err(error) => match error {},
        };
        let status = response.status();
        assert!(
            response
                .headers()
                .get("x-immich-rs-response-invalid")
                .is_none(),
            "{uri} response failed schema validation"
        );
        let bytes = match axum::body::to_bytes(response.into_body(), usize::MAX).await {
            Ok(bytes) => bytes,
            Err(error) => panic!("body: {error}"),
        };
        let value = if bytes.is_empty() {
            Value::Null
        } else {
            match serde_json::from_slice(&bytes) {
                Ok(value) => value,
                Err(error) => panic!("json {}: {error}", String::from_utf8_lossy(&bytes)),
            }
        };
        (status, value)
    }

    async fn get(&self, uri: &str) -> Value {
        let (status, body) = self.call(Method::GET, uri, None).await;
        assert_eq!(status, StatusCode::OK, "{uri}: {body}");
        body
    }

    async fn drop_database(self) {
        self.ctx.db.close().await;
        let mut admin = connect(&self.admin_url).await;
        let dropped = sqlx::raw_sql(AssertSqlSafe(format!(
            "DROP DATABASE IF EXISTS \"{}\" WITH (FORCE)",
            self.name
        )))
        .execute(&mut admin)
        .await;
        assert!(dropped.is_ok(), "drop database: {dropped:?}");
    }
}

fn with(mut config: Value, pointer: &str, value: Value) -> Value {
    if let Some(slot) = config.pointer_mut(pointer) {
        *slot = value;
    }
    config
}

#[tokio::test]
async fn system_config_round_trip_and_features() {
    let Some(harness) = Harness::create(&[]).await else {
        return;
    };

    let defaults = harness.get("/api/system-config/defaults").await;
    assert_eq!(defaults, *system_config::defaults());
    assert_eq!(harness.get("/api/admin/config/defaults").await, defaults);

    let config = harness.get("/api/system-config").await;
    let keys: Vec<&String> = config
        .as_object()
        .map(|map| map.keys().collect())
        .unwrap_or_default();
    assert_eq!(keys.first().map(|key| key.as_str()), Some("backup"));
    assert_eq!(keys.get(1).map(|key| key.as_str()), Some("upload"));
    assert_eq!(keys.last().map(|key| key.as_str()), Some("user"));

    let disabled = with(
        config.clone(),
        "/newVersionCheck",
        json!({ "enabled": false, "channel": "stable" }),
    );
    let (status, body) = harness
        .call(Method::PUT, "/api/system-config", Some(disabled.clone()))
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body, disabled);

    let enabled = with(
        config.clone(),
        "/newVersionCheck",
        json!({ "enabled": true, "channel": "stable" }),
    );
    let (status, body) = harness
        .call(Method::PUT, "/api/admin/config", Some(enabled.clone()))
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body, enabled);

    let features = harness.get("/api/server/features").await;
    assert_eq!(features["map"], json!(true));
    assert_eq!(features["trash"], json!(true));
    assert_eq!(features["smartSearch"], json!(true));
    assert_eq!(features["configFile"], json!(false));

    let toggled = with(config.clone(), "/map/enabled", json!(false));
    let toggled = with(toggled, "/trash/enabled", json!(false));
    let toggled = with(toggled, "/machineLearning/clip/enabled", json!(false));
    let toggled = with(toggled, "/oauth/autoLaunch", json!(true));
    let (status, _) = harness
        .call(Method::PUT, "/api/system-config", Some(toggled))
        .await;
    assert_eq!(status, StatusCode::OK);
    let features = harness.get("/api/server/features").await;
    assert_eq!(features["map"], json!(false));
    assert_eq!(features["trash"], json!(false));
    assert_eq!(features["smartSearch"], json!(false));
    assert_eq!(features["duplicateDetection"], json!(false));
    assert_eq!(features["oauthAutoLaunch"], json!(true));

    let stored: Result<(Value,), _> =
        sqlx::query_as(r#"select "value" from "system_metadata" where "key" = 'system-config'"#)
            .fetch_one(&harness.ctx.db.api)
            .await;
    assert_eq!(
        stored.ok().map(|(value,)| value),
        Some(json!({
            "machineLearning": { "clip": { "enabled": false } },
            "map": { "enabled": false },
            "oauth": { "autoLaunch": true },
            "trash": { "enabled": false }
        }))
    );

    let public = harness.get("/api/public/config").await;
    assert_eq!(public["map"]["enabled"], json!(false));
    assert!(public.get("trash").is_none());
    let user = harness.get("/api/config").await;
    assert_eq!(user["trash"], json!({ "enabled": false, "days": 30 }));
    assert_eq!(
        harness.get("/api/public/config/defaults").await,
        system_config::get_public_config_defaults()
    );
    assert_eq!(
        harness.get("/api/config/defaults").await,
        system_config::get_user_config_defaults()
    );

    let server_config = harness.get("/api/server/config").await;
    assert_eq!(server_config["isInitialized"], json!(false));
    assert_eq!(server_config["isOnboarded"], json!(false));
    assert_eq!(server_config["trashDays"], json!(30));
    assert_eq!(server_config["minFaces"], json!(3));

    harness.drop_database().await;
}

#[tokio::test]
async fn system_config_validation_gaps() {
    let Some(harness) = Harness::create(&[]).await else {
        return;
    };
    let config = harness.get("/api/system-config").await;

    let invalid = with(config.clone(), "/library/scan/cronExpression", json!("foo"));
    let (status, body) = harness
        .call(Method::PUT, "/api/system-config", Some(invalid))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        body,
        json!({
            "message": "Validation failed",
            "errors": [{
                "code": "custom",
                "path": ["library", "scan", "cronExpression"],
                "message": "Invalid cron expression. Unknown alias: foo"
            }]
        })
    );

    let passkey = with(
        config.clone(),
        "/passkey",
        json!({
            "enabled": true,
            "domain": "https://immich.example",
            "additionalDomains": ["https://immich.example", "https://other.example/path"]
        }),
    );
    let (status, body) = harness
        .call(Method::PUT, "/api/system-config", Some(passkey))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let messages: Vec<String> = body["errors"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .map(|item| item["message"].as_str().unwrap_or_default().to_owned())
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(
        messages,
        vec![
            "Additional domain must not include a path, query, or fragment".to_owned(),
            "The passkey domain is always allowed and must not be listed as an additional domain"
                .to_owned(),
        ]
    );

    let invalid = with(config.clone(), "/oauth/timeout", json!(0));
    let invalid = with(invalid, "/oauth/issuerUrl", json!("e2e-secret-value"));
    let (status, body) = harness
        .call(Method::PUT, "/api/system-config", Some(invalid))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(!body.to_string().contains("e2e-secret-value"));

    harness.drop_database().await;
}

#[tokio::test]
async fn env_overrides_lock_fields() {
    let Some(harness) = Harness::create(&[
        ("IMMICH_CONFIG_FFMPEG_CRF", "35"),
        ("IMMICH_CONFIG_TRASH_ENABLED", "false"),
    ])
    .await
    else {
        return;
    };
    let config = harness.get("/api/system-config").await;
    assert_eq!(config["ffmpeg"]["crf"], json!(35));
    assert_eq!(config["trash"]["enabled"], json!(false));

    let fields = harness.get("/api/admin/config/fields").await;
    let crf = fields
        .as_array()
        .and_then(|items| items.iter().find(|item| item["key"] == json!("ffmpeg.crf")))
        .cloned();
    assert_eq!(
        crf,
        Some(json!({
            "envName": "IMMICH_CONFIG_FFMPEG_CRF",
            "isEditable": false,
            "key": "ffmpeg.crf",
            "sources": [
                { "source": "default", "value": 23 },
                { "source": "env", "value": 35 }
            ],
            "value": 35
        }))
    );

    let changed = with(config.clone(), "/ffmpeg/crf", json!(30));
    let changed = with(changed, "/trash/enabled", json!(true));
    let (status, body) = harness
        .call(Method::PUT, "/api/admin/config", Some(changed))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        body,
        json!({ "message": "Cannot update properties set by the config file or an environment variable: ffmpeg.crf, trash.enabled" })
    );

    let other = with(config.clone(), "/trash/days", json!(10));
    let (status, body) = harness
        .call(Method::PUT, "/api/admin/config", Some(other))
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["trash"], json!({ "enabled": false, "days": 10 }));

    harness.drop_database().await;
}

#[tokio::test]
async fn yaml_config_file() {
    let dir = match tempfile::tempdir() {
        Ok(dir) => dir,
        Err(error) => panic!("tempdir: {error}"),
    };
    let path = dir.path().join("immich-config.yaml");
    let written = std::fs::write(
        &path,
        "ffmpeg:\n  crf: 30\n  twoPass: 'true'\noauth:\n  autoLaunch: true\ntrash:\n  days: 10\nserver:\n  externalDomain: https://demo.immich.app/\n",
    );
    assert!(written.is_ok());
    let path = path.to_string_lossy().into_owned();
    let Some(harness) = Harness::create(&[("IMMICH_CONFIG_FILE", path.as_str())]).await else {
        return;
    };

    assert!(server_info::on_bootstrap(&harness.ctx).await.is_ok());
    assert!(system_config::on_bootstrap(&harness.ctx).await.is_ok());

    let config = harness.get("/api/system-config").await;
    assert_eq!(config["ffmpeg"]["crf"], json!(30));
    assert_eq!(config["ffmpeg"]["twoPass"], json!(true));
    assert_eq!(config["oauth"]["autoLaunch"], json!(true));
    assert_eq!(config["trash"]["days"], json!(10));
    assert_eq!(
        config["server"]["externalDomain"],
        json!("https://demo.immich.app")
    );
    let features = harness.get("/api/server/features").await;
    assert_eq!(features["configFile"], json!(true));
    let onboarding = harness.get("/api/system-metadata/admin-onboarding").await;
    assert_eq!(onboarding, json!({ "isOnboarded": true }));

    let changed = with(config.clone(), "/ffmpeg/crf", json!(25));
    let (status, body) = harness
        .call(Method::PUT, "/api/system-config", Some(changed))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        body["message"],
        json!(
            "Cannot update properties set by the config file or an environment variable: ffmpeg.crf"
        )
    );

    harness.drop_database().await;
}

#[tokio::test]
async fn server_and_metadata_endpoints() {
    let Some(harness) = Harness::create(&[("IMMICH_ENV", "testing")]).await else {
        return;
    };

    assert!(
        server_info::version_on_bootstrap(&harness.ctx)
            .await
            .is_ok()
    );
    assert!(
        server_info::version_on_bootstrap(&harness.ctx)
            .await
            .is_ok()
    );
    let history = harness.get("/api/server/version-history").await;
    assert_eq!(history.as_array().map(Vec::len), Some(1));
    assert_eq!(
        history[0]["version"],
        json!(immich_services::version::SERVER_VERSION)
    );

    let stats = harness.get("/api/server/statistics").await;
    assert_eq!(
        stats,
        json!({
            "photos": 0,
            "usage": 0,
            "usageByUser": [{
                "photos": 0,
                "quotaSizeInBytes": null,
                "usage": 0,
                "usagePhotos": 0,
                "usageVideos": 0,
                "userId": harness.user_id,
                "userName": "Immich Admin",
                "videos": 0
            }],
            "usagePhotos": 0,
            "usageVideos": 0,
            "videos": 0
        })
    );

    let storage = harness.get("/api/server/storage").await;
    assert!(storage["diskSizeRaw"].as_i64().is_some_and(|size| size > 0));

    let media = harness.get("/api/server/media-types").await;
    assert_eq!(media["sidecar"], json!([".xmp"]));

    let about = harness.get("/api/server/about").await;
    assert_eq!(about["licensed"], json!(false));
    assert!(about["nodejs"].is_string());

    let (status, _) = harness.call(Method::GET, "/api/server/license", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let license = json!({ "licenseKey": LICENSE_KEY, "activationKey": ACTIVATION_KEY });
    let (status, body) = harness
        .call(Method::PUT, "/api/server/license", Some(license.clone()))
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body["activatedAt"].is_string());
    let fetched = harness.get("/api/server/license").await;
    assert_eq!(fetched, body);
    assert_eq!(
        harness.get("/api/server/about").await["licensed"],
        json!(true)
    );
    let invalid =
        json!({ "licenseKey": LICENSE_KEY, "activationKey": format!("invalid{ACTIVATION_KEY}") });
    let (status, body) = harness
        .call(Method::PUT, "/api/server/license", Some(invalid))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body, json!({ "message": "Invalid license key" }));
    let (status, _) = harness
        .call(Method::DELETE, "/api/server/license", None)
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, body) = harness.call(Method::GET, "/api/server/license", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, json!({ "message": "Not Found" }));

    assert_eq!(
        harness.get("/api/system-metadata/admin-onboarding").await,
        json!({ "isOnboarded": false })
    );
    let (status, _) = harness
        .call(
            Method::POST,
            "/api/system-metadata/admin-onboarding",
            Some(json!({ "isOnboarded": true })),
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(
        harness.get("/api/server/config").await["isOnboarded"],
        json!(true)
    );
    assert_eq!(
        harness
            .get("/api/system-metadata/reverse-geocoding-state")
            .await,
        json!({ "lastImportFileName": null, "lastUpdate": null })
    );
    assert_eq!(
        harness
            .get("/api/system-metadata/version-check-state")
            .await,
        json!({ "checkedAt": null, "releaseVersion": null })
    );
    assert_eq!(
        harness.get("/api/server/version-check").await,
        json!({ "checkedAt": null, "releaseVersion": null })
    );
    let options = harness
        .get("/api/system-config/storage-template-options")
        .await;
    assert_eq!(options["presetOptions"].as_array().map(Vec::len), Some(21));
    assert!(
        harness.get("/api/server/apk-links").await["universal"]
            .as_str()
            .is_some_and(|link| link.ends_with("/app-release.apk"))
    );

    harness.drop_database().await;
}
