use chrono::{DateTime, Utc};
use immich_core::env::Env;
use immich_db::Db;
use immich_services::Ctx;
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use uuid::Uuid;

const TEST_DB_URL: &str = "IMMICH_RS_TEST_DB_URL";
const DEFAULT_ADMIN_URL: &str = "postgres://postgres:postgres@127.0.0.1:5440/postgres";

fn env_for(url: &str) -> Env {
    match Env::from_vars([
        ("DB_URL", url),
        ("IMMICH_RS_API_DB_POOL", "4"),
        ("IMMICH_RS_JOBS_DB_POOL", "4"),
    ]) {
        Ok(env) => env,
        Err(error) => panic!("env: {error}"),
    }
}

async fn connect(url: &str) -> Ctx {
    let env = env_for(url);
    let db = match Db::connect(&env).await {
        Ok(db) => db,
        Err(error) => panic!("connect: {error}"),
    };
    Ctx::from_db(db, env)
}

fn parse_now(value: &str) -> DateTime<Utc> {
    match DateTime::parse_from_rfc3339(value) {
        Ok(date) => date.with_timezone(&Utc),
        Err(error) => panic!("B6B_NOW: {error}"),
    }
}

#[tokio::test]
#[ignore]
async fn memory_generate_on_existing_db() {
    let Ok(url) = std::env::var("B6B_MEMORY_DB_URL") else {
        eprintln!("skipping: B6B_MEMORY_DB_URL not set");
        return;
    };
    let now = std::env::var("B6B_NOW").map_or_else(|_| Utc::now(), |value| parse_now(&value));
    let ctx = connect(&url).await;
    if let Err(error) = immich_services::memory::memory_generate_at(&ctx, now).await {
        panic!("memory_generate: {error:?}");
    }
    if let Err(error) = immich_services::memory::memory_cleanup(&ctx).await {
        panic!("memory_cleanup: {error:?}");
    }
}

struct TestDb {
    admin_url: String,
    name: String,
    ctx: Ctx,
}

impl TestDb {
    async fn create(suffix: &str) -> Option<Self> {
        let admin_url = std::env::var(TEST_DB_URL).unwrap_or_else(|_| DEFAULT_ADMIN_URL.to_owned());
        let Ok(mut admin) = PgConnection::connect(&admin_url).await else {
            eprintln!("skipping: cannot connect to {admin_url}");
            return None;
        };
        let name = format!("immich_b6b_test_{suffix}");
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
        let ctx = connect(url.as_str()).await;
        if let Err(error) = immich_db::ledger::apply_baseline(&ctx.db.api).await {
            panic!("baseline: {error}");
        }
        Some(Self {
            admin_url,
            name,
            ctx,
        })
    }

    async fn exec(&self, sql: &str) {
        let result = sqlx::raw_sql(AssertSqlSafe(sql.to_owned()))
            .execute(&self.ctx.db.api)
            .await;
        assert!(result.is_ok(), "{sql}: {result:?}");
    }

    async fn drop_database(self) {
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

const USER: Uuid = Uuid::from_u128(0x1000);
const PERSON: Uuid = Uuid::from_u128(0x2000);

async fn insert_asset(db: &TestDb, id: u128, local: &str, with_face: bool) {
    let id = Uuid::from_u128(id);
    db.exec(&format!(
        r#"insert into "asset" ("id", "ownerId", "type", "originalPath", "fileCreatedAt", "fileModifiedAt", "checksum", "originalFileName", "localDateTime", "checksumAlgorithm")
values ('{id}', '{USER}', 'IMAGE', '/data/{id}.jpg', '{local}', '{local}', decode(md5('{id}'), 'hex'), '{id}.jpg', '{local}', 'sha1');
insert into "asset_job_status" ("assetId") values ('{id}');
insert into "asset_file" ("assetId", "type", "path") values ('{id}', 'preview', '/data/{id}-preview.jpg');"#
    ))
    .await;
    if with_face {
        db.exec(&format!(
            r#"insert into "asset_face" ("assetId", "personGroupId", "imageWidth", "imageHeight", "boundingBoxX1", "boundingBoxY1", "boundingBoxX2", "boundingBoxY2", "sourceType")
values ('{id}', '{PERSON}', 100, 100, 0, 0, 10, 10, 'manual');"#
        ))
        .await;
    }
}

#[derive(Debug, PartialEq, Eq, sqlx::FromRow)]
struct GeneratedMemory {
    #[sqlx(rename = "type")]
    memory_type: String,
    data: sqlx::types::Json<serde_json::Value>,
    #[sqlx(rename = "memoryAt")]
    memory_at: String,
    #[sqlx(rename = "showAt")]
    show_at: String,
    #[sqlx(rename = "hideAt")]
    hide_at: String,
    assets: i64,
}

#[tokio::test]
async fn memory_generate_creates_on_this_day_and_birthday_memories() {
    let Some(db) = TestDb::create("memory_generate").await else {
        return;
    };
    let cluster = Uuid::from_u128(0x3000);
    let person_group = PERSON;
    db.exec(&format!(
        r#"insert into "cluster_group" ("id") values ('{cluster}');
insert into "user" ("id", "email", "name", "password", "clusterGroupId") values ('{USER}', 'user@immich.cloud', 'User', '', '{cluster}');
insert into "person_group" ("id", "clusterGroupId") values ('{person_group}', '{cluster}');
insert into "person" ("ownerId", "personGroupId", "name", "birthDate") values ('{USER}', '{person_group}', 'Bday', '1990-12-20');"#
    ))
    .await;

    insert_asset(&db, 1, "2020-12-18T10:00:00Z", false).await;
    insert_asset(&db, 2, "2020-12-18T15:00:00Z", false).await;
    insert_asset(&db, 3, "2021-12-19T09:00:00Z", false).await;
    insert_asset(&db, 4, "2019-12-15T12:00:00Z", false).await;
    insert_asset(&db, 5, "2022-12-20T12:00:00Z", true).await;
    insert_asset(&db, 6, "2023-12-20T08:00:00Z", true).await;

    let now = parse_now("2026-12-18T21:50:41Z");
    let result = immich_services::memory::memory_generate_at(&db.ctx, now).await;
    assert!(result.is_ok(), "{result:?}");

    let rows: Vec<GeneratedMemory> = match sqlx::query_as(
        r#"select "type", "data",
  to_char("memoryAt" at time zone 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.MS') as "memoryAt",
  to_char("showAt" at time zone 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.MS') as "showAt",
  to_char("hideAt" at time zone 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.MS') as "hideAt",
  (select count(*) from "memory_asset" where "memoriesId" = "memory"."id") as "assets"
from "memory" order by "memoryAt", "type""#,
    )
    .fetch_all(&db.ctx.db.api)
    .await
    {
        Ok(rows) => rows,
        Err(error) => panic!("{error}"),
    };
    let summary: Vec<(String, String, String, String, i64)> = rows
        .iter()
        .map(|row| {
            (
                row.memory_type.clone(),
                row.memory_at.clone(),
                row.show_at.clone(),
                row.hide_at.clone(),
                row.assets,
            )
        })
        .collect();
    assert_eq!(
        summary,
        vec![
            (
                "on_this_day".to_owned(),
                "2020-12-18T00:00:00.000".to_owned(),
                "2026-12-18T00:00:00.000".to_owned(),
                "2026-12-18T23:59:59.999".to_owned(),
                2
            ),
            (
                "on_this_day".to_owned(),
                "2021-12-19T00:00:00.000".to_owned(),
                "2026-12-19T00:00:00.000".to_owned(),
                "2026-12-19T23:59:59.999".to_owned(),
                1
            ),
            (
                "on_this_day".to_owned(),
                "2022-12-20T00:00:00.000".to_owned(),
                "2026-12-20T00:00:00.000".to_owned(),
                "2026-12-20T23:59:59.999".to_owned(),
                1
            ),
            (
                "on_this_day".to_owned(),
                "2023-12-20T00:00:00.000".to_owned(),
                "2026-12-20T00:00:00.000".to_owned(),
                "2026-12-20T23:59:59.999".to_owned(),
                1
            ),
            (
                "birthday".to_owned(),
                "2026-12-20T00:00:00.000".to_owned(),
                "2026-12-17T00:00:00.000".to_owned(),
                "2026-12-20T23:59:59.999".to_owned(),
                2
            ),
        ]
    );
    let birthday = rows.iter().find(|row| row.memory_type == "birthday");
    assert_eq!(
        birthday.map(|row| row.data.0.clone()),
        Some(serde_json::json!({ "year": 1990, "personId": person_group, "personName": "Bday" }))
    );

    let state: Option<(serde_json::Value,)> =
        sqlx::query_as(r#"select "value" from "system_metadata" where "key" = 'memories-state'"#)
            .fetch_optional(&db.ctx.db.api)
            .await
            .unwrap_or_default();
    assert_eq!(
        state.map(|(value,)| value),
        Some(serde_json::json!({ "lastOnThisDayDate": "2026-12-21T00:00:00.000Z" }))
    );

    let again = immich_services::memory::memory_generate_at(&db.ctx, now).await;
    assert!(again.is_ok(), "{again:?}");
    let count: (i64,) = sqlx::query_as(r#"select count(*) from "memory""#)
        .fetch_one(&db.ctx.db.api)
        .await
        .unwrap_or((0,));
    assert_eq!(count.0, 5);

    db.exec(
        r#"update "memory" set "createdAt" = now() - interval '31 days' where "type" = 'birthday'"#,
    )
    .await;
    db.exec(r#"update "asset" set "visibility" = 'archive' where "id" = '00000000-0000-0000-0000-000000000003'"#)
        .await;
    let cleanup = immich_services::memory::memory_cleanup(&db.ctx).await;
    assert!(cleanup.is_ok(), "{cleanup:?}");
    let counts: (i64, i64) = sqlx::query_as(
        r#"select (select count(*) from "memory"), (select count(*) from "memory_asset")"#,
    )
    .fetch_one(&db.ctx.db.api)
    .await
    .unwrap_or((0, 0));
    assert_eq!(counts, (4, 4));

    db.drop_database().await;
}

async fn insert_stack_asset(db: &TestDb, id: Uuid, created: &str) {
    db.exec(&format!(
        r#"insert into "asset" ("id", "ownerId", "type", "originalPath", "fileCreatedAt", "fileModifiedAt", "checksum", "originalFileName", "localDateTime", "checksumAlgorithm")
values ('{id}', '{USER}', 'IMAGE', '/data/{id}.jpg', '{created}', '{created}', decode(md5('{id}'), 'hex'), '{id}.jpg', '{created}', 'sha1');
insert into "asset_exif" ("assetId", "make") values ('{id}', 'Canon');"#
    ))
    .await;
}

fn asset_ids(row: &immich_db::repos::stack::StackRow) -> Vec<Uuid> {
    row.assets.0.iter().map(|asset| asset.id).collect()
}

#[tokio::test]
async fn stack_merge_and_trash_round_trip() {
    use immich_db::repos::{stack, trash};

    let Some(db) = TestDb::create("stack_trash").await else {
        return;
    };
    let cluster = Uuid::from_u128(0x3000);
    db.exec(&format!(
        r#"insert into "cluster_group" ("id") values ('{cluster}');
insert into "user" ("id", "email", "name", "password", "clusterGroupId") values ('{USER}', 'user@immich.cloud', 'User', '', '{cluster}');"#
    ))
    .await;
    let a = [
        Uuid::from_u128(11),
        Uuid::from_u128(12),
        Uuid::from_u128(13),
        Uuid::from_u128(14),
    ];
    insert_stack_asset(&db, a[0], "2020-01-01T00:00:00Z").await;
    insert_stack_asset(&db, a[1], "2020-01-02T00:00:00Z").await;
    insert_stack_asset(&db, a[2], "2019-01-01T00:00:00Z").await;
    insert_stack_asset(&db, a[3], "2021-01-01T00:00:00Z").await;

    let Ok(mut conn) = db.ctx.db.api.acquire().await else {
        panic!("acquire");
    };
    let first = match stack::create(&mut conn, USER, &[a[0], a[1]]).await {
        Ok(row) => row,
        Err(error) => panic!("{error}"),
    };
    assert_eq!(first.primary_asset_id, a[0]);
    assert_eq!(asset_ids(&first), vec![a[0], a[1]]);
    assert!(first.assets.0.iter().all(|asset| asset.exif_info.is_some()));
    assert!(first.assets.0.iter().all(|asset| asset.tags.is_none()));

    let merged = match stack::create(&mut conn, USER, &[a[2], a[0]]).await {
        Ok(row) => row,
        Err(error) => panic!("{error}"),
    };
    drop(conn);
    assert_eq!(merged.primary_asset_id, a[2]);
    assert_eq!(asset_ids(&merged), vec![a[2], a[0], a[1]]);
    let stacks = stack::search(&db.ctx.db.api, USER, None)
        .await
        .unwrap_or_default();
    assert_eq!(stacks.len(), 1);
    let by_primary = stack::search(&db.ctx.db.api, USER, Some(a[0]))
        .await
        .unwrap_or_default();
    assert!(by_primary.is_empty());

    let removal = stack::get_for_asset_removal(&db.ctx.db.api, a[1]).await;
    assert_eq!(
        removal.ok().flatten().and_then(|row| row.id),
        Some(merged.id)
    );
    let removal = stack::get_for_asset_removal(&db.ctx.db.api, a[3]).await;
    assert_eq!(removal.ok().flatten().map(|row| row.id), Some(None));

    let updated = match stack::update(&db.ctx.db.api, merged.id, Some(a[1])).await {
        Ok(row) => row,
        Err(error) => panic!("{error}"),
    };
    assert_eq!(updated.primary_asset_id, a[1]);
    assert!(updated.assets.0.iter().all(|asset| asset.tags.is_some()));
    let unchanged = match stack::update(&db.ctx.db.api, merged.id, None).await {
        Ok(row) => row,
        Err(error) => panic!("{error}"),
    };
    assert_eq!(unchanged.primary_asset_id, a[1]);

    let fetched = stack::get_by_id(&db.ctx.db.api, merged.id).await;
    assert_eq!(fetched.ok().flatten().map(|row| row.id), Some(merged.id));
    assert!(
        stack::delete_all(&db.ctx.db.api, &[merged.id])
            .await
            .is_ok()
    );
    let gone = stack::get_by_id(&db.ctx.db.api, merged.id).await;
    assert_eq!(gone.ok().flatten(), None);

    db.exec(&format!(
        r#"update "asset" set "status" = 'trashed', "deletedAt" = now() where "id" in ('{}', '{}')"#,
        a[2], a[3]
    ))
    .await;
    assert_eq!(
        trash::restore_all(&db.ctx.db.api, &[a[3], a[0]]).await.ok(),
        Some(1)
    );
    assert_eq!(trash::empty(&db.ctx.db.api, USER).await.ok(), Some(1));
    assert_eq!(trash::restore(&db.ctx.db.api, USER).await.ok(), Some(0));

    let migrated = immich_db::rs_migrations::run_rs_migrations(&db.ctx.db.api).await;
    assert!(migrated.is_ok(), "{migrated:?}");
    {
        let result = immich_services::trash::handle_empty_trash(&db.ctx).await;
        assert!(result.is_ok(), "{result:?}");
        let jobs: Vec<(String, serde_json::Value)> = sqlx::query_as(
            r#"select "name", "data" from "immich_rs"."job" where "name" = 'AssetDelete'"#,
        )
        .fetch_all(&db.ctx.db.api)
        .await
        .unwrap_or_default();
        assert_eq!(
            jobs,
            vec![(
                "AssetDelete".to_owned(),
                serde_json::json!({ "id": a[2], "deleteOnDisk": true })
            )]
        );
    }

    db.drop_database().await;
}
