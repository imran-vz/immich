use std::sync::atomic::{AtomicUsize, Ordering};

use base64::Engine;
use immich_core::env::Env;
use immich_db::Db;
use immich_openapi::{SyncAckSetDto, SyncEntityType, SyncRequestType, SyncStreamDto};
use immich_services::sync::{Disconnected, SyncSink};
use immich_services::{Auth, AuthSession, AuthUser, Ctx};
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use tokio::sync::OnceCell;
use uuid::Uuid;

const TEST_DB_URL: &str = "IMMICH_RS_TEST_DB_URL";
const DEFAULT_ADMIN_URL: &str = "postgres://postgres:postgres@127.0.0.1:5440/postgres";
const TEMPLATE_PREFIX: &str = "immich_e10_test_tpl";
const DB_PREFIX: &str = "immich_e10_t_";

pub const ANY: &str = "<<any>>";
const PARTIAL: &str = "<<partial>>";
const CONTAINS: &str = "<<contains>>";

static TEMPLATE: OnceCell<Option<String>> = OnceCell::const_new();
static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn admin_url() -> String {
    std::env::var(TEST_DB_URL).unwrap_or_else(|_| DEFAULT_ADMIN_URL.to_owned())
}

fn db_url(name: &str) -> String {
    let admin = admin_url();
    let mut url = url::Url::parse(&admin).expect("admin url");
    url.set_path(&format!("/{name}"));
    url.to_string()
}

async fn admin_exec(admin: &mut PgConnection, statement: String) {
    let result = sqlx::raw_sql(AssertSqlSafe(statement.clone()))
        .execute(admin)
        .await;
    assert!(result.is_ok(), "{statement}: {result:?}");
}

fn process_alive(pid: u32) -> bool {
    std::process::Command::new("kill")
        .args(["-0", &pid.to_string()])
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

async fn create_template() -> Option<String> {
    let Ok(mut admin) = PgConnection::connect(&admin_url()).await else {
        eprintln!("skipping: cannot connect to {}", admin_url());
        return None;
    };
    let pid = std::process::id();
    let stale: Vec<String> =
        sqlx::query_scalar("select datname from pg_database where datname like 'immich_e10_t%'")
            .fetch_all(&mut admin)
            .await
            .unwrap_or_default();
    for name in stale {
        let owner = name
            .rsplit('_')
            .next()
            .and_then(|value| value.parse::<u32>().ok());
        if owner.is_some_and(|owner| owner != pid && !process_alive(owner)) {
            admin_exec(
                &mut admin,
                format!("DROP DATABASE IF EXISTS \"{name}\" WITH (FORCE)"),
            )
            .await;
        }
    }
    let name = format!("{TEMPLATE_PREFIX}_{pid}");
    admin_exec(
        &mut admin,
        format!("DROP DATABASE IF EXISTS \"{name}\" WITH (FORCE)"),
    )
    .await;
    admin_exec(&mut admin, format!("CREATE DATABASE \"{name}\"")).await;
    let _ = admin.close().await;
    let ctx = connect(&name).await;
    if let Err(error) = immich_db::ledger::apply_baseline(&ctx.db.api).await {
        panic!("baseline: {error}");
    }
    ctx.db.close().await;
    Some(name)
}

async fn connect(name: &str) -> Ctx {
    let url = db_url(name);
    let env = Env::from_vars([
        ("DB_URL", url.as_str()),
        ("IMMICH_RS_API_DB_POOL", "2"),
        ("IMMICH_RS_JOBS_DB_POOL", "1"),
    ])
    .expect("env");
    let db = Db::connect(&env).await.expect("connect");
    Ctx::from_db(db, env)
}

pub struct SyncTest {
    pub ctx: Ctx,
    name: String,
}

#[derive(Default)]
struct VecSink {
    lines: Vec<Vec<u8>>,
}

impl SyncSink for VecSink {
    async fn send(&mut self, line: Vec<u8>) -> Result<(), Disconnected> {
        self.lines.push(line);
        Ok(())
    }
}

pub struct LimitSink {
    pub lines: Vec<Vec<u8>>,
    pub limit: usize,
}

impl SyncSink for LimitSink {
    async fn send(&mut self, line: Vec<u8>) -> Result<(), Disconnected> {
        if self.lines.len() >= self.limit {
            return Err(Disconnected);
        }
        self.lines.push(line);
        Ok(())
    }
}

pub fn parse_lines(lines: &[Vec<u8>]) -> Vec<Value> {
    lines
        .iter()
        .map(|line| {
            assert!(line.ends_with(b"\n"), "line must end with a newline");
            serde_json::from_slice(line).expect("json line")
        })
        .collect()
}

pub fn b64_to_hex(value: &str) -> String {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(value)
        .expect("base64");
    format!("\\x{}", hex::encode(bytes))
}

pub fn random_hex(len: usize) -> String {
    let bytes: Vec<u8> = (0..len).map(|_| rand_byte()).collect();
    format!("\\x{}", hex::encode(bytes))
}

fn rand_byte() -> u8 {
    Uuid::new_v4().as_bytes()[0]
}

pub fn new_uuid() -> String {
    Uuid::new_v4().to_string()
}

pub fn now_iso() -> String {
    immich_openapi::js::JsDate::now().to_iso_string()
}

pub fn iso(value: &Value) -> Value {
    match value {
        Value::String(text) => {
            let parsed = chrono::DateTime::parse_from_rfc3339(text)
                .map(|date| date.with_timezone(&chrono::Utc))
                .expect("timestamp");
            Value::String(immich_openapi::js::JsDate::from_utc(parsed).to_iso_string())
        }
        other => other.clone(),
    }
}

pub fn partial(value: Value) -> Value {
    let Value::Object(mut map) = value else {
        panic!("partial expects an object");
    };
    map.insert(PARTIAL.to_owned(), Value::Bool(true));
    Value::Object(map)
}

pub fn contains(text: &str) -> Value {
    Value::String(format!("{CONTAINS}{text}"))
}

pub fn of_type(kind: SyncEntityType) -> Value {
    partial(json!({ "type": kind.as_str() }))
}

pub fn ack_of(kind: SyncEntityType) -> Value {
    json!({ "ack": contains(kind.as_str()), "data": {}, "type": "SyncAckV1" })
}

pub fn matches(pattern: &Value, actual: &Value) -> bool {
    match pattern {
        Value::String(text) if text == ANY => true,
        Value::String(text) if text.starts_with(CONTAINS) => {
            let needle = &text[CONTAINS.len()..];
            actual.as_str().is_some_and(|value| value.contains(needle))
        }
        Value::Object(expected) => {
            let Value::Object(actual) = actual else {
                return false;
            };
            let is_partial = expected.contains_key(PARTIAL);
            let keys: Vec<&String> = expected.keys().filter(|key| *key != PARTIAL).collect();
            if !is_partial && keys.len() != actual.len() {
                return false;
            }
            keys.iter().all(|key| {
                actual
                    .get(key.as_str())
                    .is_some_and(|value| matches(&expected[key.as_str()], value))
            })
        }
        Value::Array(expected) => {
            let Value::Array(actual) = actual else {
                return false;
            };
            expected.len() == actual.len()
                && expected
                    .iter()
                    .zip(actual)
                    .all(|(pattern, value)| matches(pattern, value))
        }
        other => other == actual,
    }
}

pub fn assert_matches(actual: &[Value], patterns: &[Value]) {
    let ok = actual.len() == patterns.len()
        && actual
            .iter()
            .zip(patterns)
            .all(|(value, pattern)| matches(pattern, value));
    assert!(
        ok,
        "response mismatch\nexpected: {}\nactual: {}",
        serde_json::to_string_pretty(patterns).unwrap_or_default(),
        serde_json::to_string_pretty(actual).unwrap_or_default()
    );
}

pub fn assert_sync_response(response: &[Value], records: &[Value]) {
    let Some((complete, items)) = response.split_last() else {
        panic!("empty response");
    };
    assert!(
        matches(&of_type(SyncEntityType::SyncCompleteV1), complete),
        "last item must be SyncCompleteV1: {complete}"
    );
    let mut used = vec![false; items.len()];
    for record in records {
        let found = items
            .iter()
            .enumerate()
            .find(|(index, item)| !used[*index] && matches(record, item));
        match found {
            Some((index, _)) => used[index] = true,
            None => panic!(
                "missing record {}\nin response: {}",
                serde_json::to_string_pretty(record).unwrap_or_default(),
                serde_json::to_string_pretty(items).unwrap_or_default()
            ),
        }
    }
    assert_eq!(
        items.len(),
        records.len(),
        "unexpected item count: {}",
        serde_json::to_string_pretty(items).unwrap_or_default()
    );
}

fn sql_literal(value: &Value) -> String {
    let text = value.to_string().replace('\'', "''");
    format!("'{text}'")
}

impl SyncTest {
    pub async fn new() -> Option<Self> {
        let template = TEMPLATE.get_or_init(create_template).await.clone()?;
        let index = COUNTER.fetch_add(1, Ordering::SeqCst);
        let name = format!("{DB_PREFIX}{index}_{}", std::process::id());
        let mut admin = PgConnection::connect(&admin_url()).await.expect("admin");
        admin_exec(
            &mut admin,
            format!("DROP DATABASE IF EXISTS \"{name}\" WITH (FORCE)"),
        )
        .await;
        admin_exec(
            &mut admin,
            format!("CREATE DATABASE \"{name}\" TEMPLATE \"{template}\""),
        )
        .await;
        let _ = admin.close().await;
        let ctx = connect(&name).await;
        Some(Self { ctx, name })
    }

    pub async fn finish(self) {
        self.ctx.db.close().await;
        if let Ok(mut admin) = PgConnection::connect(&admin_url()).await {
            let _ = sqlx::raw_sql(AssertSqlSafe(format!(
                "DROP DATABASE IF EXISTS \"{}\" WITH (FORCE)",
                self.name
            )))
            .execute(&mut admin)
            .await;
        }
    }

    pub async fn exec(&self, sql: &str) {
        let result = sqlx::raw_sql(AssertSqlSafe(sql.to_owned()))
            .execute(&self.ctx.db.api)
            .await;
        assert!(result.is_ok(), "{sql}: {result:?}");
    }

    pub async fn query(&self, sql: &str) -> Vec<Value> {
        let wrapped = format!("select to_jsonb(t.*) from ({sql}) as t");
        sqlx::query_scalar::<_, Value>(AssertSqlSafe(wrapped.clone()))
            .fetch_all(&self.ctx.db.api)
            .await
            .unwrap_or_else(|error| panic!("{wrapped}: {error}"))
    }

    pub async fn query_one(&self, sql: &str) -> Value {
        self.query(sql)
            .await
            .into_iter()
            .next()
            .unwrap_or_else(|| panic!("no rows: {sql}"))
    }

    pub async fn insert(&self, table: &str, values: Value) -> Value {
        insert_with(&self.ctx.db.api, table, values).await
    }

    pub async fn connection(&self) -> PgConnection {
        PgConnection::connect(&db_url(&self.name))
            .await
            .expect("connection")
    }

    pub async fn new_cluster_group(&self) -> String {
        let row = self
            .insert("cluster_group", json!({ "id": new_uuid() }))
            .await;
        row["id"].as_str().unwrap_or_default().to_owned()
    }

    pub async fn new_user(&self, overrides: Value) -> Value {
        let id = overrides
            .get("id")
            .and_then(Value::as_str)
            .map_or_else(new_uuid, str::to_owned);
        let cluster = match overrides.get("clusterGroupId").and_then(Value::as_str) {
            Some(cluster) => cluster.to_owned(),
            None => self.new_cluster_group().await,
        };
        let mut values = json!({
            "id": id,
            "email": format!("{id}@immich.cloud"),
            "name": format!("User {id}"),
            "isAdmin": false,
            "profileImagePath": "",
            "profileChangedAt": now_iso(),
            "shouldChangePassword": true,
            "quotaUsageInBytes": 0,
            "clusterGroupId": cluster,
        });
        merge(&mut values, overrides);
        self.insert("user", values).await
    }

    pub async fn new_session(&self, user_id: &str) -> Value {
        let id = new_uuid();
        self.insert(
            "session",
            json!({
                "id": id,
                "userId": user_id,
                "isPendingSyncReset": false,
                "token": random_hex(32),
            }),
        )
        .await
    }

    pub fn auth_for(user: &Value, session: Option<&Value>) -> Auth {
        let parse =
            |value: &Value| Uuid::parse_str(value.as_str().unwrap_or_default()).expect("uuid");
        Auth {
            user: AuthUser {
                id: parse(&user["id"]),
                is_admin: user["isAdmin"].as_bool().unwrap_or(false),
                name: user["name"].as_str().unwrap_or_default().to_owned(),
                email: user["email"].as_str().unwrap_or_default().to_owned(),
                quota_usage_in_bytes: 0,
                quota_size_in_bytes: None,
            },
            api_key: None,
            shared_link: None,
            session: session.map(|session| AuthSession {
                id: parse(&session["id"]),
                has_elevated_permission: false,
                explicit: false,
            }),
        }
    }

    pub async fn new_sync_auth_user(&self) -> (Auth, Value, Value) {
        let user = self.new_user(json!({})).await;
        let session = self
            .new_session(user["id"].as_str().unwrap_or_default())
            .await;
        let auth = Self::auth_for(&user, Some(&session));
        (auth, user, session)
    }

    pub async fn new_asset(&self, overrides: Value) -> Value {
        self.insert("asset", asset_values(overrides)).await
    }

    pub async fn new_exif(&self, values: Value) -> Value {
        self.insert("asset_exif", values).await
    }

    pub async fn new_album(&self, owner_id: &str, overrides: Value, asset_ids: &[&str]) -> Value {
        let mut values = json!({ "id": new_uuid(), "albumName": "Album" });
        merge(&mut values, overrides);
        let album = self.insert("album", values).await;
        let album_id = album["id"].as_str().unwrap_or_default().to_owned();
        self.new_album_user(&album_id, owner_id, "owner").await;
        for asset_id in asset_ids {
            self.new_album_asset(&album_id, asset_id).await;
        }
        album
    }

    pub async fn new_album_asset(&self, album_id: &str, asset_id: &str) -> Value {
        self.insert(
            "album_asset",
            json!({ "albumId": album_id, "assetId": asset_id }),
        )
        .await
    }

    pub async fn new_album_user(&self, album_id: &str, user_id: &str, role: &str) -> Value {
        self.insert(
            "album_user",
            json!({ "albumId": album_id, "userId": user_id, "role": role }),
        )
        .await
    }

    pub async fn new_partner(&self, shared_by_id: &str, shared_with_id: &str) -> Value {
        self.insert(
            "partner",
            json!({ "sharedById": shared_by_id, "sharedWithId": shared_with_id, "inTimeline": true }),
        )
        .await
    }

    pub async fn new_stack(&self, owner_id: &str, asset_ids: &[&str]) -> Value {
        let now = now_iso();
        let stack = self
            .insert(
                "stack",
                json!({
                    "id": new_uuid(),
                    "ownerId": owner_id,
                    "primaryAssetId": asset_ids.first().copied().unwrap_or_default(),
                    "createdAt": now,
                    "updatedAt": now,
                }),
            )
            .await;
        let stack_id = stack["id"].as_str().unwrap_or_default().to_owned();
        for asset_id in asset_ids {
            self.exec(&format!(
                "update \"asset\" set \"stackId\" = '{stack_id}' where \"id\" = '{asset_id}'"
            ))
            .await;
        }
        stack
    }

    pub async fn new_memory(&self, overrides: Value) -> Value {
        let now = now_iso();
        let mut values = json!({
            "id": new_uuid(),
            "createdAt": now,
            "updatedAt": now,
            "type": "on_this_day",
            "data": { "year": 2025 },
            "isSaved": false,
            "memoryAt": now,
        });
        merge(&mut values, overrides);
        self.insert("memory", values).await
    }

    pub async fn new_memory_asset(&self, memory_id: &str, asset_id: &str) -> Value {
        self.insert(
            "memory_asset",
            json!({ "memoriesId": memory_id, "assetId": asset_id }),
        )
        .await
    }

    pub async fn new_person_group(&self, owner_id: &str) -> String {
        let sql = format!(
            "insert into \"person_group\" (\"clusterGroupId\") select \"clusterGroupId\" from \"user\" where \"id\" = '{owner_id}' returning \"id\""
        );
        let id: Uuid = sqlx::query_scalar(AssertSqlSafe(sql.clone()))
            .fetch_one(&self.ctx.db.api)
            .await
            .unwrap_or_else(|error| panic!("{sql}: {error}"));
        id.to_string()
    }

    pub async fn new_person(&self, owner_id: &str, overrides: Value) -> Value {
        let group = match overrides.get("personGroupId").and_then(Value::as_str) {
            Some(group) => group.to_owned(),
            None => self.new_person_group(owner_id).await,
        };
        let mut values = json!({
            "ownerId": owner_id,
            "personGroupId": group,
            "name": "Test Name",
            "thumbnailPath": "/path/to/thumbnail.jpg",
            "isFavorite": false,
            "isHidden": false,
            "createdAt": now_iso(),
        });
        merge(&mut values, overrides);
        self.insert("person", values).await
    }

    pub async fn new_asset_face(&self, overrides: Value) -> Value {
        let asset_id = overrides["assetId"].as_str().unwrap_or_default().to_owned();
        let owner = self
            .query_one(&format!(
                "select \"ownerId\", \"visibility\", \"deletedAt\" from \"asset\" where \"id\" = '{asset_id}'"
            ))
            .await;
        let mut values = json!({
            "id": new_uuid(),
            "boundingBoxX1": 0,
            "boundingBoxX2": 1,
            "boundingBoxY1": 0,
            "boundingBoxY2": 1,
            "imageHeight": 10,
            "imageWidth": 10,
            "sourceType": "machine-learning",
            "isVisible": true,
            "ownerId": owner["ownerId"],
            "assetVisibility": owner["visibility"],
            "assetDeletedAt": owner["deletedAt"],
        });
        merge(&mut values, overrides);
        self.insert("asset_face", values).await
    }

    pub async fn new_edit(
        &self,
        asset_id: &str,
        action: &str,
        parameters: Value,
        sequence: i64,
    ) -> Value {
        self.insert(
            "asset_edit",
            json!({
                "id": new_uuid(),
                "assetId": asset_id,
                "action": action,
                "parameters": parameters,
                "sequence": sequence,
            }),
        )
        .await
    }

    pub async fn sync_stream(&self, auth: &Auth, types: &[SyncRequestType]) -> Vec<Value> {
        self.sync_stream_with(auth, types, None).await
    }

    pub async fn sync_stream_with(
        &self,
        auth: &Auth,
        types: &[SyncRequestType],
        reset: Option<bool>,
    ) -> Vec<Value> {
        tokio::time::sleep(std::time::Duration::from_millis(2)).await;
        let mut sink = VecSink::default();
        let dto = SyncStreamDto {
            types: types.to_vec(),
            reset,
        };
        immich_services::sync::stream(&self.ctx, auth, &dto, &mut sink)
            .await
            .expect("sync stream");
        parse_lines(&sink.lines)
    }

    pub async fn sync_stream_limited(
        &self,
        auth: &Auth,
        types: &[SyncRequestType],
        limit: usize,
    ) -> Vec<Value> {
        tokio::time::sleep(std::time::Duration::from_millis(2)).await;
        let mut sink = LimitSink {
            lines: Vec::new(),
            limit,
        };
        let dto = SyncStreamDto {
            types: types.to_vec(),
            reset: None,
        };
        immich_services::sync::stream(&self.ctx, auth, &dto, &mut sink)
            .await
            .expect("sync stream");
        parse_lines(&sink.lines)
    }

    pub async fn set_acks(&self, auth: &Auth, acks: Vec<String>) -> immich_core::ApiResult<()> {
        immich_services::sync::set_acks(&self.ctx, auth, SyncAckSetDto { acks }).await
    }

    pub async fn sync_ack_all(&self, auth: &Auth, response: &[Value]) {
        let mut acks: Vec<(String, String)> = Vec::new();
        let mut sync_acks: Vec<String> = Vec::new();
        for item in response {
            let kind = item["type"].as_str().unwrap_or_default().to_owned();
            let ack = item["ack"].as_str().unwrap_or_default().to_owned();
            if kind == SyncEntityType::SyncAckV1.as_str() {
                sync_acks.push(ack);
                continue;
            }
            match acks.iter_mut().find(|(existing, _)| *existing == kind) {
                Some(entry) => entry.1 = ack,
                None => acks.push((kind, ack)),
            }
        }
        let mut all: Vec<String> = acks.into_iter().map(|(_, ack)| ack).collect();
        all.extend(sync_acks);
        self.set_acks(auth, all).await.expect("set acks");
    }

    pub async fn assert_sync_is_complete(&self, auth: &Auth, types: &[SyncRequestType]) {
        let response = self.sync_stream(auth, types).await;
        assert_sync_response(&response, &[]);
    }
}

pub async fn insert_with(executor: impl sqlx::PgExecutor<'_>, table: &str, values: Value) -> Value {
    let Value::Object(map) = values else {
        panic!("insert expects an object");
    };
    let columns: Vec<String> = map.keys().map(|key| format!("\"{key}\"")).collect();
    let columns = columns.join(", ");
    let record = sql_literal(&Value::Object(map));
    let sql = format!(
        "insert into \"{table}\" ({columns}) select {columns} from json_populate_record(null::\"{table}\", {record}::json) returning to_jsonb(\"{table}\".*)"
    );
    sqlx::query_scalar::<_, Value>(AssertSqlSafe(sql.clone()))
        .fetch_one(executor)
        .await
        .unwrap_or_else(|error| panic!("{sql}: {error}"))
}

pub fn asset_values(overrides: Value) -> Value {
    let now = now_iso();
    let mut values = json!({
        "id": new_uuid(),
        "originalFileName": "",
        "checksum": random_hex(32),
        "checksumAlgorithm": "sha1",
        "type": "IMAGE",
        "originalPath": "/path/to/something.jpg",
        "isFavorite": false,
        "fileCreatedAt": now,
        "fileModifiedAt": now,
        "localDateTime": now,
        "visibility": "timeline",
        "isEdited": false,
    });
    merge(&mut values, overrides);
    values
}

pub fn merge(target: &mut Value, overrides: Value) {
    if let (Value::Object(target), Value::Object(overrides)) = (target, overrides) {
        for (key, value) in overrides {
            target.insert(key, value);
        }
    }
}

pub fn id(value: &Value) -> &str {
    value["id"].as_str().unwrap_or_default()
}
