use std::path::{Path, PathBuf};

use immich_core::env::Env;
use immich_core::events::ClientTarget;
use immich_db::Db;
use immich_db::repos::plugin::{self as plugin_repo, NewPlugin, NewPluginMethod};
use immich_openapi::{
    GetPluginParams, SearchPluginsParams, SearchWorkflowsParams, WorkflowCreateDto,
    WorkflowTrigger, WorkflowUpdateDto,
};
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::{Semaphore, SemaphorePermit};
use uuid::Uuid;

use super::*;
use crate::websocket::ClientEvent;

const TEST_DB_URL: &str = "IMMICH_RS_TEST_DB_URL";
const TEST_CORE_PLUGIN: &str = "IMMICH_RS_TEST_CORE_PLUGIN";
const DEFAULT_ADMIN_URL: &str = "postgres://postgres:postgres@127.0.0.1:5440/postgres";

static DB_SLOTS: Semaphore = Semaphore::const_new(2);

struct TestDb {
    admin_url: String,
    name: String,
    ctx: Ctx,
    _slot: SemaphorePermit<'static>,
}

impl TestDb {
    async fn create(suffix: &str) -> Option<Self> {
        let slot = match DB_SLOTS.acquire().await {
            Ok(slot) => slot,
            Err(error) => panic!("{error}"),
        };
        let admin_url = std::env::var(TEST_DB_URL).unwrap_or_else(|_| DEFAULT_ADMIN_URL.to_owned());
        let Ok(mut admin) = PgConnection::connect(&admin_url).await else {
            eprintln!("skipping: cannot connect to {admin_url}");
            return None;
        };
        let name = format!("immich_e7_test_{suffix}");
        for statement in [
            format!("DROP DATABASE IF EXISTS \"{name}\" WITH (FORCE)"),
            format!("CREATE DATABASE \"{name}\""),
        ] {
            let result = sqlx::raw_sql(AssertSqlSafe(statement.clone()))
                .execute(&mut admin)
                .await;
            assert!(result.is_ok(), "{statement}: {result:?}");
        }
        let _ = admin.close().await;
        let mut url = match url::Url::parse(&admin_url) {
            Ok(url) => url,
            Err(error) => panic!("{admin_url}: {error}"),
        };
        url.set_path(&format!("/{name}"));
        let env = match Env::from_vars([
            ("DB_URL", url.as_str()),
            ("IMMICH_RS_API_DB_POOL", "4"),
            ("IMMICH_RS_JOBS_DB_POOL", "4"),
        ]) {
            Ok(env) => env,
            Err(error) => panic!("env: {error}"),
        };
        let db = match Db::connect(&env).await {
            Ok(db) => db,
            Err(error) => panic!("connect: {error}"),
        };
        if let Err(error) = immich_db::ledger::apply_baseline(&db.api).await {
            panic!("baseline: {error}");
        }
        if let Err(error) = immich_db::rs_migrations::run_rs_migrations(&db.api).await {
            panic!("rs migrations: {error}");
        }
        Some(Self {
            admin_url,
            name,
            ctx: Ctx::from_db(db, env),
            _slot: slot,
        })
    }

    async fn with_core_plugin(suffix: &str) -> Option<Self> {
        let Some(folder) = core_plugin_folder() else {
            eprintln!(
                "skipping: core plugin not found, set {TEST_CORE_PLUGIN} or run `mise //:plugins`"
            );
            return None;
        };
        let db = Self::create(suffix).await?;
        sync::import_folder(&db.ctx, &folder.to_string_lossy(), false).await;
        let imported = db
            .scalar_i64("select count(*) from plugin where name = 'immich-plugin-core'")
            .await;
        assert_eq!(
            imported,
            1,
            "core plugin was not imported from {}",
            folder.display()
        );
        Some(db)
    }

    async fn exec(&self, sql: &str) {
        let result = sqlx::raw_sql(AssertSqlSafe(sql.to_owned()))
            .execute(&self.ctx.db.api)
            .await;
        assert!(result.is_ok(), "{sql}: {result:?}");
    }

    async fn scalar_i64(&self, sql: &str) -> i64 {
        match sqlx::query_scalar::<_, i64>(AssertSqlSafe(sql.to_owned()))
            .fetch_one(&self.ctx.db.api)
            .await
        {
            Ok(value) => value,
            Err(error) => panic!("{sql}: {error}"),
        }
    }

    async fn scalar_string(&self, sql: &str) -> String {
        match sqlx::query_scalar::<_, String>(AssertSqlSafe(sql.to_owned()))
            .fetch_one(&self.ctx.db.api)
            .await
        {
            Ok(value) => value,
            Err(error) => panic!("{sql}: {error}"),
        }
    }

    async fn new_user(&self) -> Uuid {
        let id = Uuid::new_v4();
        let cluster = Uuid::new_v4();
        self.exec(&format!(
            r#"insert into "cluster_group" ("id") values ('{cluster}');
insert into "user" ("id", "email", "name", "password", "clusterGroupId") values ('{id}', '{id}@immich.cloud', 'User', '', '{cluster}');"#
        ))
        .await;
        id
    }

    async fn new_asset(&self, owner_id: Uuid, asset: NewAsset<'_>) -> Uuid {
        let id = Uuid::new_v4();
        let file_name = asset.file_name.unwrap_or("asset.jpg");
        let path = asset
            .path
            .map_or_else(|| format!("/data/{id}/{file_name}"), str::to_owned);
        self.exec(&format!(
            r#"insert into "asset" ("id", "ownerId", "type", "originalPath", "fileCreatedAt", "fileModifiedAt", "checksum", "originalFileName", "localDateTime", "checksumAlgorithm", "visibility", "isFavorite")
values ('{id}', '{owner_id}', '{kind}', '{path}', now(), now(), decode(md5('{id}'), 'hex'), '{file_name}', {local}, 'sha1', '{visibility}', {favorite});"#,
            kind = asset.kind.unwrap_or("IMAGE"),
            local = asset.local_date_time.map_or_else(|| "now()".to_owned(), |value| format!("'{value}'")),
            visibility = asset.visibility.unwrap_or("timeline"),
            favorite = asset.favorite,
        ))
        .await;
        id
    }

    async fn new_album(&self, owner_id: Uuid, name: &str) -> Uuid {
        let id = Uuid::new_v4();
        self.exec(&format!(
            r#"insert into "album" ("id", "albumName") values ('{id}', '{name}');
insert into "album_user" ("albumId", "userId", "role") values ('{id}', '{owner_id}', 'owner');"#
        ))
        .await;
        id
    }

    async fn new_tag(&self, user_id: Uuid, value: &str) -> Uuid {
        let id = Uuid::new_v4();
        self.exec(&format!(
            r#"insert into "tag" ("id", "userId", "value") values ('{id}', '{user_id}', '{value}');"#
        ))
        .await;
        id
    }

    async fn tag_asset(&self, tag_id: Uuid, asset_id: Uuid) {
        self.exec(&format!(
            r#"insert into "tag_asset" ("tagId", "assetId") values ('{tag_id}', '{asset_id}');"#
        ))
        .await;
    }

    async fn new_ocr(&self, asset_id: Uuid, text: &str, score: f32) {
        self.exec(&format!(
            r#"insert into "asset_ocr" ("assetId", "x1", "y1", "x2", "y2", "x3", "y3", "x4", "y4", "boxScore", "textScore", "text")
values ('{asset_id}', 0, 0, 1, 0, 1, 1, 0, 1, 0.9, {score}, '{text}');"#
        ))
        .await;
    }

    async fn new_exif(&self, asset_id: Uuid, columns: &str, values: &str) {
        self.exec(&format!(
            r#"insert into "asset_exif" ("assetId", {columns}) values ('{asset_id}', {values});"#
        ))
        .await;
    }

    async fn is_favorite(&self, asset_id: Uuid) -> bool {
        self.scalar_i64(&format!(
            r#"select "isFavorite"::int::int8 from "asset" where "id" = '{asset_id}'"#
        ))
        .await
            == 1
    }

    async fn visibility(&self, asset_id: Uuid) -> String {
        self.scalar_string(&format!(
            r#"select "visibility"::text from "asset" where "id" = '{asset_id}'"#
        ))
        .await
    }

    async fn in_album(&self, album_id: Uuid, asset_id: Uuid) -> bool {
        self.scalar_i64(&format!(
            r#"select count(*) from "album_asset" where "albumId" = '{album_id}' and "assetId" = '{asset_id}'"#
        ))
        .await
            == 1
    }

    async fn create_workflow(
        &self,
        owner_id: Uuid,
        trigger: WorkflowTrigger,
        steps: Value,
    ) -> Uuid {
        let dto: WorkflowCreateDto = match serde_json::from_value(json!({
            "trigger": trigger,
            "name": "Test workflow",
            "description": "A workflow to test the core plugin",
            "enabled": true,
            "steps": steps,
        })) {
            Ok(dto) => dto,
            Err(error) => panic!("{error}"),
        };
        match crate::workflow::create(&self.ctx, &write_auth(owner_id), dto).await {
            Ok(workflow) => workflow.id,
            Err(error) => panic!("create workflow: {error:?}"),
        }
    }

    async fn trigger(
        &self,
        workflow_id: Uuid,
        asset_id: Uuid,
        trigger: WorkflowTrigger,
    ) -> JobStatus {
        let job = WorkflowAssetTriggerJob {
            workflow_id,
            asset_id,
            trigger,
        };
        match execute_asset_trigger(&self.ctx, &job).await {
            Ok(status) => status,
            Err(error) => panic!("execute: {error:?}"),
        }
    }

    async fn drop(self) {
        self.ctx.db.close().await;
        if let Ok(mut admin) = PgConnection::connect(&self.admin_url).await {
            let _ = sqlx::raw_sql(AssertSqlSafe(format!(
                "DROP DATABASE IF EXISTS \"{}\" WITH (FORCE)",
                self.name
            )))
            .execute(&mut admin)
            .await;
        }
    }
}

#[derive(Default, Clone, Copy)]
struct NewAsset<'a> {
    file_name: Option<&'a str>,
    path: Option<&'a str>,
    kind: Option<&'a str>,
    visibility: Option<&'a str>,
    favorite: bool,
    local_date_time: Option<&'a str>,
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn core_plugin_folder() -> Option<PathBuf> {
    let candidates = [
        std::env::var(TEST_CORE_PLUGIN).ok().map(PathBuf::from),
        Some(repo_root().join("packages/plugin-core")),
        Some(repo_root().join("server-rs/.data/e7/build/plugins/immich-plugin-core")),
    ];
    candidates.into_iter().flatten().find(|folder| {
        folder.join("manifest.json").is_file() && folder.join("dist/plugin.wasm").is_file()
    })
}

fn step(method: &str, config: Value) -> Value {
    json!({ "method": format!("immich-plugin-core#{method}"), "config": config })
}

fn favorite() -> Value {
    json!({ "method": "immich-plugin-core#assetFavorite" })
}

fn resource_events(
    receiver: &mut tokio::sync::broadcast::Receiver<
        immich_core::events::ClientMessage<ClientEvent>,
    >,
) -> Vec<(ClientTarget, Value)> {
    let mut events = Vec::new();
    while let Ok(message) = receiver.try_recv() {
        if let ClientEvent::ResourceEventV1(_) = &message.payload {
            let args = message
                .payload
                .args()
                .ok()
                .and_then(|args| args.into_iter().next())
                .unwrap_or(Value::Null);
            events.push((message.target.clone(), args));
        }
    }
    events
}

#[test]
fn core_manifest_is_valid() {
    let path = repo_root().join("packages/plugin-core/manifest.json");
    let Ok(contents) = std::fs::read_to_string(&path) else {
        eprintln!("skipping: {} not found", path.display());
        return;
    };
    let value: Value = match serde_json::from_str(&contents) {
        Ok(value) => value,
        Err(error) => panic!("{error}"),
    };
    if let Err(issues) = crate::plugin::manifest::parse(&value) {
        panic!(
            "Invalid packages/plugin-core/manifest.json:\n{}",
            crate::plugin::manifest::Issue::render(&issues)
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn asset_visibility_and_favorite_actions() {
    let Some(db) = TestDb::with_core_plugin("visibility").await else {
        return;
    };
    let user = db.new_user().await;
    let trigger = WorkflowTrigger::AssetCreate;

    let asset = db.new_asset(user, NewAsset::default()).await;
    let workflow = db
        .create_workflow(user, trigger, json!([step("assetArchive", json!({}))]))
        .await;
    assert_eq!(
        db.trigger(workflow, asset, trigger).await,
        JobStatus::Success
    );
    assert_eq!(db.visibility(asset).await, "archive");

    let asset = db
        .new_asset(
            user,
            NewAsset {
                visibility: Some("archive"),
                ..NewAsset::default()
            },
        )
        .await;
    let workflow = db
        .create_workflow(
            user,
            trigger,
            json!([step("assetArchive", json!({ "inverse": true }))]),
        )
        .await;
    assert_eq!(
        db.trigger(workflow, asset, trigger).await,
        JobStatus::Success
    );
    assert_eq!(db.visibility(asset).await, "timeline");

    let asset = db.new_asset(user, NewAsset::default()).await;
    let workflow = db
        .create_workflow(user, trigger, json!([step("assetLock", json!({}))]))
        .await;
    assert_eq!(
        db.trigger(workflow, asset, trigger).await,
        JobStatus::Success
    );
    assert_eq!(db.visibility(asset).await, "locked");

    let asset = db
        .new_asset(
            user,
            NewAsset {
                visibility: Some("locked"),
                ..NewAsset::default()
            },
        )
        .await;
    let workflow = db
        .create_workflow(
            user,
            trigger,
            json!([step("assetLock", json!({ "inverse": true }))]),
        )
        .await;
    assert_eq!(
        db.trigger(workflow, asset, trigger).await,
        JobStatus::Success
    );
    assert_eq!(db.visibility(asset).await, "timeline");

    let asset = db.new_asset(user, NewAsset::default()).await;
    let workflow = db.create_workflow(user, trigger, json!([favorite()])).await;
    assert_eq!(
        db.trigger(workflow, asset, trigger).await,
        JobStatus::Success
    );
    assert!(db.is_favorite(asset).await);

    let asset = db
        .new_asset(
            user,
            NewAsset {
                favorite: true,
                ..NewAsset::default()
            },
        )
        .await;
    let workflow = db
        .create_workflow(
            user,
            trigger,
            json!([step("assetFavorite", json!({ "inverse": true }))]),
        )
        .await;
    assert_eq!(
        db.trigger(workflow, asset, trigger).await,
        JobStatus::Success
    );
    assert!(!db.is_favorite(asset).await);

    db.drop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn asset_add_to_albums() {
    let Some(db) = TestDb::with_core_plugin("albums").await else {
        return;
    };
    let trigger = WorkflowTrigger::AssetCreate;

    let user = db.new_user().await;
    let asset = db
        .new_asset(
            user,
            NewAsset {
                favorite: true,
                ..NewAsset::default()
            },
        )
        .await;
    let workflow = db
        .create_workflow(
            user,
            trigger,
            json!([step(
                "assetAddToAlbums",
                json!({ "albumIds": [], "albumName": "Screenshots" })
            )]),
        )
        .await;
    assert_eq!(
        db.trigger(workflow, asset, trigger).await,
        JobStatus::Success
    );
    let albums = db
        .scalar_i64(&format!(
            r#"select count(*) from "album_user" where "userId" = '{user}' and "role" = 'owner'"#
        ))
        .await;
    assert_eq!(albums, 1);
    let album = match Uuid::parse_str(
        &db.scalar_string(&format!(
            r#"select "album"."id"::text from "album" join "album_user" on "album_user"."albumId" = "album"."id" where "album_user"."userId" = '{user}' and "album"."albumName" = 'Screenshots'"#
        ))
        .await,
    ) {
        Ok(id) => id,
        Err(error) => panic!("{error}"),
    };
    let config = db
        .scalar_string(&format!(
            r#"select "config"::text from "workflow_step" where "workflowId" = '{workflow}'"#
        ))
        .await;
    let config: Value = serde_json::from_str(&config).unwrap_or(Value::Null);
    assert_eq!(
        config,
        json!({ "albumIds": [album], "albumName": "Screenshots" })
    );
    assert!(db.in_album(album, asset).await);

    let user = db.new_user().await;
    let asset = db
        .new_asset(
            user,
            NewAsset {
                favorite: true,
                ..NewAsset::default()
            },
        )
        .await;
    let album = db.new_album(user, "Existing").await;
    let workflow = db
        .create_workflow(
            user,
            trigger,
            json!([step(
                "assetAddToAlbums",
                json!({ "albumIds": [album], "albumName": "Screenshots" })
            )]),
        )
        .await;
    assert_eq!(
        db.trigger(workflow, asset, trigger).await,
        JobStatus::Success
    );
    assert_eq!(
        db.scalar_i64(&format!(
            r#"select count(*) from "album_user" where "userId" = '{user}'"#
        ))
        .await,
        1
    );
    assert!(db.in_album(album, asset).await);

    let user = db.new_user().await;
    let asset = db
        .new_asset(
            user,
            NewAsset {
                favorite: true,
                ..NewAsset::default()
            },
        )
        .await;
    let album = db.new_album(user, "Single").await;
    let workflow = db
        .create_workflow(
            user,
            trigger,
            json!([step("assetAddToAlbums", json!({ "albumIds": [album] }))]),
        )
        .await;
    assert_eq!(
        db.trigger(workflow, asset, trigger).await,
        JobStatus::Success
    );
    assert!(db.in_album(album, asset).await);

    let user = db.new_user().await;
    let asset = db
        .new_asset(
            user,
            NewAsset {
                favorite: true,
                ..NewAsset::default()
            },
        )
        .await;
    let album1 = db.new_album(user, "First").await;
    let album2 = db.new_album(user, "Second").await;
    let workflow = db
        .create_workflow(
            user,
            trigger,
            json!([step(
                "assetAddToAlbums",
                json!({ "albumIds": [album1, album2] })
            )]),
        )
        .await;
    assert_eq!(
        db.trigger(workflow, asset, trigger).await,
        JobStatus::Success
    );
    assert!(db.in_album(album1, asset).await);
    assert!(db.in_album(album2, asset).await);

    let user1 = db.new_user().await;
    let user2 = db.new_user().await;
    let asset = db
        .new_asset(
            user1,
            NewAsset {
                favorite: true,
                ..NewAsset::default()
            },
        )
        .await;
    let album = db.new_album(user2, "Other").await;
    let workflow = db
        .create_workflow(
            user1,
            trigger,
            json!([step("assetAddToAlbums", json!({ "albumIds": [album] }))]),
        )
        .await;
    assert_eq!(
        db.trigger(workflow, asset, trigger).await,
        JobStatus::Failed
    );
    assert!(!db.in_album(album, asset).await);

    db.drop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn location_type_and_exif_filters() {
    let Some(db) = TestDb::with_core_plugin("location").await else {
        return;
    };
    let user = db.new_user().await;
    let metadata = WorkflowTrigger::AssetMetadataExtraction;
    let create = WorkflowTrigger::AssetCreate;

    let asset = db.new_asset(user, NewAsset::default()).await;
    db.new_exif(
        asset,
        r#""latitude", "longitude""#,
        "49.27335322114536, -123.10387144078764",
    )
    .await;
    let workflow = db
        .create_workflow(
            user,
            metadata,
            json!([
                step(
                    "assetLocationFilter",
                    json!({ "coordinate": { "latitude": 49.28882167994929, "longitude": -123.1111530988137, "radius": 2 } })
                ),
                favorite(),
            ]),
        )
        .await;
    assert_eq!(
        db.trigger(workflow, asset, create).await,
        JobStatus::Success
    );
    assert!(db.is_favorite(asset).await);

    let asset = db.new_asset(user, NewAsset::default()).await;
    db.new_exif(
        asset,
        r#""latitude", "longitude""#,
        "49.26126605257035, -123.24895939078196",
    )
    .await;
    let workflow = db
        .create_workflow(
            user,
            metadata,
            json!([
                step(
                    "assetLocationFilter",
                    json!({ "coordinate": { "latitude": 49.28882167994929, "longitude": -123.1111530988137, "radius": 10 } })
                ),
                favorite(),
            ]),
        )
        .await;
    assert_eq!(
        db.trigger(workflow, asset, metadata).await,
        JobStatus::Success
    );
    assert!(!db.is_favorite(asset).await);

    let asset = db.new_asset(user, NewAsset::default()).await;
    db.new_exif(asset, r#""city""#, "'Vancouver'").await;
    let workflow = db
        .create_workflow(
            user,
            metadata,
            json!([
                step(
                    "assetLocationFilter",
                    json!({ "region": { "city": "Vancouver" } })
                ),
                favorite()
            ]),
        )
        .await;
    assert_eq!(
        db.trigger(workflow, asset, metadata).await,
        JobStatus::Success
    );
    assert!(db.is_favorite(asset).await);

    let asset = db
        .new_asset(
            user,
            NewAsset {
                kind: Some("VIDEO"),
                ..NewAsset::default()
            },
        )
        .await;
    let workflow = db
        .create_workflow(
            user,
            create,
            json!([
                step("assetTypeFilter", json!({ "allowedTypes": ["VIDEO"] })),
                favorite()
            ]),
        )
        .await;
    assert_eq!(
        db.trigger(workflow, asset, create).await,
        JobStatus::Success
    );
    assert!(db.is_favorite(asset).await);

    for (match_type, orientation, expected) in [
        ("missing", None, true),
        ("missing", Some("2"), false),
        ("present", Some("2"), true),
        ("present", None, false),
    ] {
        let asset = db
            .new_asset(
                user,
                NewAsset {
                    kind: Some("VIDEO"),
                    ..NewAsset::default()
                },
            )
            .await;
        let value = orientation.map_or_else(|| "null".to_owned(), |value| format!("'{value}'"));
        db.new_exif(asset, r#""orientation""#, &value).await;
        let workflow = db
            .create_workflow(
                user,
                metadata,
                json!([
                    step(
                        "assetExifFilter",
                        json!({ "property": "orientation", "matchType": match_type })
                    ),
                    favorite(),
                ]),
            )
            .await;
        assert_eq!(
            db.trigger(workflow, asset, create).await,
            JobStatus::Success
        );
        assert_eq!(
            db.is_favorite(asset).await,
            expected,
            "{match_type} {orientation:?}"
        );
    }

    db.drop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn file_and_date_filters() {
    let Some(db) = TestDb::with_core_plugin("file").await else {
        return;
    };
    let user = db.new_user().await;
    let trigger = WorkflowTrigger::AssetCreate;

    for (config, expected) in [
        (
            json!({ "matchType": "contains", "pattern": "File" }),
            [true, true],
        ),
        (
            json!({ "matchType": "regex", "pattern": ".+png" }),
            [true, false],
        ),
    ] {
        let asset1 = db
            .new_asset(
                user,
                NewAsset {
                    file_name: Some("exampleFile.png"),
                    ..NewAsset::default()
                },
            )
            .await;
        let asset2 = db
            .new_asset(
                user,
                NewAsset {
                    file_name: Some("anotherfile.jpg"),
                    ..NewAsset::default()
                },
            )
            .await;
        let workflow = db
            .create_workflow(
                user,
                trigger,
                json!([step("assetFileFilter", config.clone()), favorite()]),
            )
            .await;
        assert_eq!(
            db.trigger(workflow, asset1, trigger).await,
            JobStatus::Success
        );
        assert_eq!(
            db.trigger(workflow, asset2, trigger).await,
            JobStatus::Success
        );
        assert_eq!(
            [db.is_favorite(asset1).await, db.is_favorite(asset2).await],
            expected,
            "{config}"
        );
    }

    let asset1 = db
        .new_asset(
            user,
            NewAsset {
                path: Some("/library/folder/file1.png"),
                ..NewAsset::default()
            },
        )
        .await;
    let asset2 = db
        .new_asset(
            user,
            NewAsset {
                path: Some("/library/file2.png"),
                ..NewAsset::default()
            },
        )
        .await;
    let workflow = db
        .create_workflow(
            user,
            trigger,
            json!([
                step(
                    "assetFileFilter",
                    json!({ "matchType": "contains", "pattern": "folder", "usePath": true })
                ),
                favorite(),
            ]),
        )
        .await;
    assert_eq!(
        db.trigger(workflow, asset1, trigger).await,
        JobStatus::Success
    );
    assert_eq!(
        db.trigger(workflow, asset2, trigger).await,
        JobStatus::Success
    );
    assert!(db.is_favorite(asset1).await);
    assert!(!db.is_favorite(asset2).await);

    for (config, dates) in [
        (
            json!({
                "startDate": { "day": 1, "month": 4, "year": 2000 },
                "endDate": { "day": 7, "month": 4, "year": 2000 },
                "recurring": false,
            }),
            [
                ("2000-04-01T00:00:00Z", true),
                ("2000-04-07T23:59:59Z", true),
                ("2000-04-08T00:00:00Z", false),
            ],
        ),
        (
            json!({
                "startDate": { "day": 12, "month": 12, "year": 2000 },
                "endDate": { "day": 30, "month": 3, "year": 2001 },
                "recurring": true,
            }),
            [
                ("2026-03-01T00:00:00Z", true),
                ("1998-12-21T00:00:00Z", true),
                ("2000-04-08T00:00:00Z", false),
            ],
        ),
    ] {
        let workflow = db
            .create_workflow(
                user,
                trigger,
                json!([step("assetDateFilter", config.clone()), favorite()]),
            )
            .await;
        db.new_asset(
            user,
            NewAsset {
                local_date_time: Some("2010-06-15T00:00:00Z"),
                ..NewAsset::default()
            },
        )
        .await;
        for (date, expected) in dates {
            let asset = db
                .new_asset(
                    user,
                    NewAsset {
                        local_date_time: Some(date),
                        ..NewAsset::default()
                    },
                )
                .await;
            assert_eq!(
                db.trigger(workflow, asset, trigger).await,
                JobStatus::Success
            );
            assert_eq!(db.is_favorite(asset).await, expected, "{date} {config}");
        }
    }

    db.drop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ocr_and_tag_filters() {
    let Some(db) = TestDb::with_core_plugin("ocr").await else {
        return;
    };
    let user = db.new_user().await;
    let ocr = WorkflowTrigger::AssetOcrExtraction;
    let create = WorkflowTrigger::AssetCreate;

    let cases = [
        (
            ocr,
            json!({ "matchType": "contains", "matchScope": "box", "pattern": "Test", "minScore": 0 }),
            vec![("test", 0.9)],
            vec![("bogus", 0.9)],
        ),
        (
            create,
            json!({ "matchType": "regex", "matchScope": "full", "pattern": "Test.+Match", "minScore": 0 }),
            vec![("Test", 0.9), ("Match", 0.5)],
            vec![("Test", 0.9)],
        ),
        (
            ocr,
            json!({ "matchType": "contains", "matchScope": "box", "pattern": "test", "minScore": 0.8 }),
            vec![("test", 0.9)],
            vec![("test", 0.5)],
        ),
    ];
    for (workflow_trigger, config, matching, other) in cases {
        let asset1 = db.new_asset(user, NewAsset::default()).await;
        let asset2 = db.new_asset(user, NewAsset::default()).await;
        for (text, score) in matching {
            db.new_ocr(asset1, text, score).await;
        }
        for (text, score) in other {
            db.new_ocr(asset2, text, score).await;
        }
        let workflow = db
            .create_workflow(
                user,
                workflow_trigger,
                json!([step("assetOcrFilter", config.clone()), favorite()]),
            )
            .await;
        assert_eq!(db.trigger(workflow, asset1, ocr).await, JobStatus::Success);
        assert_eq!(db.trigger(workflow, asset2, ocr).await, JobStatus::Success);
        assert!(db.is_favorite(asset1).await, "{config}");
        assert!(!db.is_favorite(asset2).await, "{config}");
    }

    let unknown = Uuid::new_v4();
    let tag_cases = [
        (
            "foo",
            true,
            json!({ "matching": "any", "tags": ["{tag}", unknown] }),
            true,
        ),
        (
            "parent/child",
            true,
            json!({ "matching": "all", "tagValues": ["parent"] }),
            true,
        ),
        (
            "foo",
            false,
            json!({ "matching": "any", "tags": ["{tag}", unknown] }),
            false,
        ),
        (
            "foo",
            true,
            json!({ "matching": "all", "tags": ["{tag}"] }),
            true,
        ),
        (
            "foo",
            false,
            json!({ "matching": "all", "tags": ["{tag}", unknown] }),
            false,
        ),
        (
            "foo",
            true,
            json!({ "matching": "none", "tags": [unknown] }),
            true,
        ),
    ];
    for (value, tagged, config, expected) in tag_cases {
        let user = db.new_user().await;
        let asset = db.new_asset(user, NewAsset::default()).await;
        let tag = db.new_tag(user, value).await;
        if tagged {
            db.tag_asset(tag, asset).await;
        }
        let config: Value =
            match serde_json::from_str(&config.to_string().replace("{tag}", &tag.to_string())) {
                Ok(config) => config,
                Err(error) => panic!("{error}"),
            };
        let workflow = db
            .create_workflow(
                user,
                create,
                json!([step("assetTagFilter", config.clone()), favorite()]),
            )
            .await;
        assert_eq!(
            db.trigger(workflow, asset, create).await,
            JobStatus::Success
        );
        assert_eq!(
            db.is_favorite(asset).await,
            expected,
            "{value} {tagged} {config}"
        );
    }

    db.drop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn webhook_and_step_order() {
    let Some(db) = TestDb::with_core_plugin("webhook").await else {
        return;
    };
    let user = db.new_user().await;
    let trigger = WorkflowTrigger::AssetCreate;

    let listener = match tokio::net::TcpListener::bind("127.0.0.1:0").await {
        Ok(listener) => listener,
        Err(error) => panic!("{error}"),
    };
    let port = listener
        .local_addr()
        .map(|address| address.port())
        .unwrap_or_default();
    let server = tokio::spawn(async move {
        let Ok((mut socket, _)) = listener.accept().await else {
            return String::new();
        };
        let mut request = Vec::new();
        let mut buffer = [0_u8; 8192];
        while let Ok(read) = socket.read(&mut buffer).await {
            if read == 0 {
                break;
            }
            request.extend_from_slice(&buffer[..read]);
            let text = String::from_utf8_lossy(&request);
            if let Some((head, body)) = text.split_once("\r\n\r\n") {
                let length = head
                    .lines()
                    .find_map(|line| {
                        let (name, value) = line.split_once(':')?;
                        name.eq_ignore_ascii_case("content-length")
                            .then(|| value.trim().parse::<usize>().ok())?
                    })
                    .unwrap_or(0);
                if body.len() >= length {
                    break;
                }
            }
        }
        let _ = socket
            .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 0\r\nconnection: close\r\n\r\n")
            .await;
        String::from_utf8_lossy(&request).into_owned()
    });

    let asset = db.new_asset(user, NewAsset::default()).await;
    let workflow = db
        .create_workflow(
            user,
            trigger,
            json!([step(
                "webhook",
                json!({ "url": format!("http://localhost:{port}"), "method": "POST" })
            )]),
        )
        .await;
    assert_eq!(
        db.trigger(workflow, asset, trigger).await,
        JobStatus::Success
    );
    let request = match tokio::time::timeout(std::time::Duration::from_secs(10), server).await {
        Ok(Ok(request)) => request,
        other => panic!("webhook was not called: {other:?}"),
    };
    assert!(request.starts_with("POST / HTTP/1.1"), "{request}");
    assert!(request.contains(&asset.to_string()), "{request}");

    let asset = db
        .new_asset(
            user,
            NewAsset {
                file_name: Some("nomatch.jpg"),
                ..NewAsset::default()
            },
        )
        .await;
    let workflow = db
        .create_workflow(
            user,
            trigger,
            json!([
                favorite(),
                step(
                    "assetFileFilter",
                    json!({ "matchType": "contains", "pattern": "screenshot" })
                )
            ]),
        )
        .await;
    db.exec(&format!(
        r#"update "workflow_step" set "order" = case when "pluginMethodId" in (select "id" from "plugin_method" where "name" = 'assetFileFilter') then 0 else 1 end where "workflowId" = '{workflow}'"#
    ))
    .await;
    assert_eq!(
        db.trigger(workflow, asset, trigger).await,
        JobStatus::Success
    );
    assert!(!db.is_favorite(asset).await);

    db.drop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn workflow_logs_record_results() {
    let Some(db) = TestDb::with_core_plugin("logs").await else {
        return;
    };
    let user = db.new_user().await;
    let trigger = WorkflowTrigger::AssetCreate;
    let asset = db
        .new_asset(
            user,
            NewAsset {
                file_name: Some("other.jpg"),
                ..NewAsset::default()
            },
        )
        .await;
    let dto: WorkflowCreateDto = match serde_json::from_value(json!({
        "trigger": trigger,
        "name": "logged",
        "logging": true,
        "steps": [step("assetFileFilter", json!({ "matchType": "contains", "pattern": "screenshot" })), favorite()],
    })) {
        Ok(dto) => dto,
        Err(error) => panic!("{error}"),
    };
    let workflow = match crate::workflow::create(&db.ctx, &write_auth(user), dto).await {
        Ok(workflow) => workflow.id,
        Err(error) => panic!("{error:?}"),
    };
    assert_eq!(
        db.trigger(workflow, asset, trigger).await,
        JobStatus::Success
    );
    let album = Uuid::new_v4();
    let failing = db
        .create_workflow(
            user,
            trigger,
            json!([step("assetAddToAlbums", json!({ "albumIds": [album] }))]),
        )
        .await;
    db.exec(&format!(
        r#"update "workflow" set "logging" = true where "id" = '{failing}'"#
    ))
    .await;
    assert_eq!(db.trigger(failing, asset, trigger).await, JobStatus::Failed);

    let logs = match crate::workflow::get_logs(
        &db.ctx,
        &write_auth(user),
        match serde_json::from_value(json!({ "id": workflow, "limit": 50, "offset": 0 })) {
            Ok(params) => params,
            Err(error) => panic!("{error}"),
        },
    )
    .await
    {
        Ok(logs) => serde_json::to_value(logs).unwrap_or(Value::Null),
        Err(error) => panic!("{error:?}"),
    };
    assert_eq!(logs[0]["result"], json!("halted"));
    assert_eq!(logs[0]["triggerDataId"], json!(asset));
    assert_eq!(logs[0]["lastStep"]["index"], json!(0));
    assert_eq!(
        db.scalar_string(&format!(
            r#"select "result"::text from "workflow_log" where "workflowId" = '{failing}'"#
        ))
        .await,
        "error"
    );

    db.drop().await;
}

fn test_plugin(version: &str) -> NewPlugin {
    NewPlugin {
        enabled: true,
        name: "test-plugin".to_owned(),
        title: "Test Plugin".to_owned(),
        description: "A test plugin".to_owned(),
        author: "Test Author".to_owned(),
        version: version.to_owned(),
        templates: json!([]),
        wasm_bytes: format!("wasm-{version}").into_bytes(),
        sha256hash: format!("hash-{version}").into_bytes(),
    }
}

fn test_method(name: &str, schema: Option<Value>) -> NewPluginMethod {
    NewPluginMethod {
        name: name.to_owned(),
        title: name.to_owned(),
        description: name.to_owned(),
        types: vec!["AssetV1".to_owned()],
        host_functions: false,
        allowed_hosts: Vec::new(),
        schema,
        ui_hints: None,
    }
}

#[tokio::test]
async fn plugin_repository_upgrades_in_place() {
    let Some(db) = TestDb::create("plugin_repo").await else {
        return;
    };
    let schema = Some(json!({ "type": "object", "properties": {} }));
    let original = match plugin_repo::upsert(
        &db.ctx.db.api,
        &test_plugin("1.0.0"),
        &[
            test_method("kept", schema.clone()),
            test_method("removed", schema.clone()),
        ],
    )
    .await
    {
        Ok(plugin) => plugin,
        Err(error) => panic!("{error}"),
    };
    let upgraded = match plugin_repo::upsert(
        &db.ctx.db.api,
        &test_plugin("1.0.1"),
        &[
            test_method("kept", schema.clone()),
            test_method("added", schema),
        ],
    )
    .await
    {
        Ok(plugin) => plugin,
        Err(error) => panic!("{error}"),
    };
    assert_eq!(upgraded.id, original.id);
    let found = match plugin_repo::get_by_name(&db.ctx.db.api, "test-plugin").await {
        Ok(Some(found)) => found,
        other => panic!("{other:?}"),
    };
    assert_eq!(found.id, original.id);
    assert_eq!(found.version, "1.0.1");
    let mut names: Vec<_> = upgraded
        .methods
        .iter()
        .map(|method| method.name.clone())
        .collect();
    names.sort();
    assert_eq!(names, ["added", "kept"]);
    let kept = |methods: &[plugin_repo::PluginMethodRow]| {
        methods
            .iter()
            .find(|method| method.name == "kept")
            .map(|method| method.id)
    };
    assert_eq!(kept(&upgraded.methods), kept(&original.methods));
    db.drop().await;
}

#[tokio::test]
async fn plugin_service_search_and_get() {
    let Some(db) = TestDb::create("plugin_service").await else {
        return;
    };
    let search = || async {
        match crate::plugin::search(&db.ctx, SearchPluginsParams::default()).await {
            Ok(plugins) => serde_json::to_value(plugins).unwrap_or(Value::Null),
            Err(error) => panic!("{error:?}"),
        }
    };
    assert_eq!(search().await, json!([]));

    let empty = match plugin_repo::upsert(&db.ctx.db.api, &test_plugin("1.0.0"), &[]).await {
        Ok(plugin) => plugin,
        Err(error) => panic!("{error}"),
    };
    let plugins = search().await;
    assert_eq!(plugins.as_array().map(Vec::len), Some(1));
    assert_eq!(plugins[0]["id"], json!(empty.id));
    assert_eq!(plugins[0]["name"], json!("test-plugin"));
    assert_eq!(plugins[0]["description"], json!("A test plugin"));
    assert_eq!(plugins[0]["author"], json!("Test Author"));
    assert_eq!(plugins[0]["version"], json!("1.0.0"));
    assert_eq!(plugins[0]["methods"], json!([]));

    let schema = json!({ "type": "object", "properties": {} });
    let full = NewPlugin {
        name: "full-plugin".to_owned(),
        title: "Full Plugin".to_owned(),
        description: "A plugin with multiple methods".to_owned(),
        sha256hash: b"full-hash".to_vec(),
        ..test_plugin("1.0.0")
    };
    let mut filter = test_method("test-filter", Some(schema.clone()));
    filter.title = "Test Filter".to_owned();
    filter.description = "A test filter".to_owned();
    let mut action = test_method("test-action", Some(schema.clone()));
    action.title = "Test Action".to_owned();
    action.description = "A test action".to_owned();
    let created = match plugin_repo::upsert(&db.ctx.db.api, &full, &[filter, action]).await {
        Ok(plugin) => plugin,
        Err(error) => panic!("{error}"),
    };
    let plugins = search().await;
    assert_eq!(plugins.as_array().map(Vec::len), Some(2));
    let found = plugins
        .as_array()
        .and_then(|plugins| {
            plugins
                .iter()
                .find(|plugin| plugin["name"] == json!("full-plugin"))
        })
        .cloned()
        .unwrap_or(Value::Null);
    let methods: Vec<_> = found["methods"]
        .as_array()
        .map(|methods| {
            methods
                .iter()
                .map(|method| {
                    json!({
                        "name": method["name"],
                        "title": method["title"],
                        "description": method["description"],
                        "types": method["types"],
                        "schema": method["schema"],
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(
        methods,
        [
            json!({ "name": "test-filter", "title": "Test Filter", "description": "A test filter", "types": ["AssetV1"], "schema": schema }),
            json!({ "name": "test-action", "title": "Test Action", "description": "A test action", "types": ["AssetV1"], "schema": schema }),
        ]
    );

    let missing = crate::plugin::get(&db.ctx, GetPluginParams { id: Uuid::new_v4() }).await;
    match missing {
        Err(ApiError::Http { message, .. }) => assert_eq!(message, "Plugin not found"),
        Err(error) => panic!("{error:?}"),
        Ok(_) => panic!("expected an error"),
    }
    let single = match crate::plugin::get(&db.ctx, GetPluginParams { id: created.id }).await {
        Ok(plugin) => serde_json::to_value(plugin).unwrap_or(Value::Null),
        Err(error) => panic!("{error:?}"),
    };
    assert_eq!(single["id"], json!(created.id));
    assert_eq!(single["methods"].as_array().map(Vec::len), Some(2));
    db.drop().await;
}

#[tokio::test]
async fn workflow_service_crud_and_resource_events() {
    let Some(db) = TestDb::create("workflow_service").await else {
        return;
    };
    if let Err(error) = plugin_repo::upsert(
        &db.ctx.db.api,
        &NewPlugin {
            name: "test-core-plugin".to_owned(),
            ..test_plugin("1.0.0")
        },
        &[
            test_method("test-filter", None),
            test_method("test-action", None),
        ],
    )
    .await
    {
        panic!("{error}");
    }
    let create_dto = |name: &str, enabled: bool| -> WorkflowCreateDto {
        match serde_json::from_value(json!({
            "trigger": "AssetCreate",
            "name": name,
            "description": "A test workflow",
            "enabled": enabled,
        })) {
            Ok(dto) => dto,
            Err(error) => panic!("{error}"),
        }
    };
    let rooms = |user: Uuid| ClientTarget::Rooms(vec![user.to_string()]);

    let owner = db.new_user().await;
    let stranger = db.new_user().await;
    let owner_auth = write_auth(owner);
    let stranger_auth = write_auth(stranger);

    let mut receiver = db.ctx.ws.subscribe();
    let created = match crate::workflow::create(
        &db.ctx,
        &owner_auth,
        create_dto("test-workflow", true),
    )
    .await
    {
        Ok(workflow) => serde_json::to_value(workflow).unwrap_or(Value::Null),
        Err(error) => panic!("{error:?}"),
    };
    assert_eq!(created["trigger"], json!("AssetCreate"));
    assert_eq!(created["name"], json!("test-workflow"));
    assert_eq!(created["description"], json!("A test workflow"));
    assert_eq!(created["enabled"], json!(true));
    let workflow_id = match created["id"].as_str().map(Uuid::parse_str) {
        Some(Ok(id)) => id,
        other => panic!("{other:?}"),
    };
    let events = resource_events(&mut receiver);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].0, rooms(owner));
    assert_eq!(events[0].1["changed"], json!(["/workflows"]));
    assert_eq!(events[0].1["deleted"], json!([]));

    let rename: WorkflowUpdateDto = match serde_json::from_value(json!({ "name": "renamed" })) {
        Ok(dto) => dto,
        Err(error) => panic!("{error}"),
    };
    assert!(
        crate::workflow::update(&db.ctx, &stranger_auth, workflow_id, rename.clone())
            .await
            .is_err()
    );
    assert!(resource_events(&mut receiver).is_empty());
    assert!(
        crate::workflow::update(&db.ctx, &owner_auth, workflow_id, rename)
            .await
            .is_ok()
    );
    let events = resource_events(&mut receiver);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].0, rooms(owner));
    assert_eq!(
        events[0].1["changed"],
        json!([format!("/workflows/{workflow_id}")])
    );

    let second =
        crate::workflow::create(&db.ctx, &owner_auth, create_dto("workflow-2", false)).await;
    assert!(second.is_ok());
    let listed =
        match crate::workflow::search(&db.ctx, &owner_auth, SearchWorkflowsParams::default()).await
        {
            Ok(workflows) => serde_json::to_value(workflows).unwrap_or(Value::Null),
            Err(error) => panic!("{error:?}"),
        };
    let mut names: Vec<_> = listed
        .as_array()
        .map(|workflows| {
            workflows
                .iter()
                .filter_map(|workflow| workflow["name"].as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    assert_eq!(names, ["renamed", "workflow-2"]);
    let others =
        crate::workflow::search(&db.ctx, &stranger_auth, SearchWorkflowsParams::default()).await;
    assert!(matches!(others, Ok(workflows) if workflows.is_empty()));
    let _ = resource_events(&mut receiver);

    assert!(
        crate::workflow::delete(&db.ctx, &stranger_auth, workflow_id)
            .await
            .is_err()
    );
    assert!(resource_events(&mut receiver).is_empty());
    assert!(
        crate::workflow::delete(&db.ctx, &owner_auth, workflow_id)
            .await
            .is_ok()
    );
    let events = resource_events(&mut receiver);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].0, rooms(owner));
    assert_eq!(events[0].1["changed"], json!([]));
    assert_eq!(
        events[0].1["deleted"],
        json!([format!("/workflows/{workflow_id}")])
    );

    db.drop().await;
}
