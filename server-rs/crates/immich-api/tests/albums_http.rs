mod common;

use axum::body::Body;
use axum::response::Response;
use http::{Method, Request, StatusCode};
use immich_core::crypto::hash_sha256;
use immich_db::Db;
use immich_services::Ctx;
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use tower::ServiceExt;
use uuid::Uuid;

const DEFAULT_ADMIN_URL: &str = "postgres://postgres:postgres@127.0.0.1:5440/postgres";

struct Fixture {
    admin_url: String,
    name: String,
    ctx: Ctx,
    app: immich_api::App,
}

async fn admin_exec(admin_url: &str, statement: String) {
    let mut admin = match PgConnection::connect(admin_url).await {
        Ok(admin) => admin,
        Err(error) => panic!("connect {admin_url}: {error}"),
    };
    let result = sqlx::raw_sql(AssertSqlSafe(statement.clone()))
        .execute(&mut admin)
        .await;
    assert!(result.is_ok(), "{statement}: {result:?}");
    let _ = admin.close().await;
}

impl Fixture {
    async fn create(suffix: &str) -> Option<Self> {
        let admin_url =
            std::env::var(common::TEST_DB_URL).unwrap_or_else(|_| DEFAULT_ADMIN_URL.to_owned());
        if PgConnection::connect(&admin_url).await.is_err() {
            eprintln!("skipping: cannot connect to {admin_url}");
            return None;
        }
        let name = format!("immich_albums_test_{suffix}");
        admin_exec(
            &admin_url,
            format!("DROP DATABASE IF EXISTS \"{name}\" WITH (FORCE)"),
        )
        .await;
        admin_exec(&admin_url, format!("CREATE DATABASE \"{name}\"")).await;
        let mut url = match url::Url::parse(&admin_url) {
            Ok(url) => url,
            Err(error) => panic!("{admin_url}: {error}"),
        };
        url.set_path(&format!("/{name}"));
        let env = common::env(&[("DB_URL", url.as_str())]);
        let db = match Db::connect(&env).await {
            Ok(db) => db,
            Err(error) => panic!("connect: {error}"),
        };
        if let Err(error) = immich_db::ledger::apply_baseline(&db.api).await {
            panic!("baseline: {error}");
        }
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
        })
    }

    async fn exec(&self, sql: &str) {
        let result = sqlx::raw_sql(AssertSqlSafe(sql.to_owned()))
            .execute(&self.ctx.db.api)
            .await;
        assert!(result.is_ok(), "{sql}: {result:?}");
    }

    async fn new_user(&self, email: &str) -> (Uuid, String) {
        let id = Uuid::new_v4();
        let token = format!("token-{}", Uuid::new_v4().simple());
        self.exec(&format!(
            r#"with cg as (insert into cluster_group default values returning id)
insert into "user" (id, email, name, "clusterGroupId") select '{id}', '{email}', '{email}', id from cg;"#
        ))
        .await;
        let session = sqlx::query(r#"insert into session (token, "userId") values ($1, $2)"#)
            .bind(hash_sha256(&token).to_vec())
            .bind(id)
            .execute(&self.ctx.db.api)
            .await;
        assert!(session.is_ok(), "insert session: {session:?}");
        (id, token)
    }

    async fn new_asset(&self, owner: Uuid, trashed: bool) -> Uuid {
        let id = Uuid::new_v4();
        let deleted_at = if trashed { "now()" } else { "null" };
        self.exec(&format!(
            r#"insert into asset (id, "ownerId", type, "originalPath", "fileCreatedAt", "fileModifiedAt", checksum, "originalFileName", "localDateTime", "checksumAlgorithm", "deletedAt")
values ('{id}', '{owner}', 'IMAGE', '/{id}.jpg', now(), now(), uuid_send('{id}'), '{id}.jpg', now(), 'sha1', {deleted_at});"#
        ))
        .await;
        id
    }

    async fn new_album(&self, owner: Uuid, members: &[(Uuid, &str)], assets: &[Uuid]) -> Uuid {
        let id = Uuid::new_v4();
        let mut sql = format!(
            r#"insert into album (id, "albumName") values ('{id}', 'album');
insert into album_user ("albumId", "userId", role) values ('{id}', '{owner}', 'owner');"#
        );
        for (user, role) in members {
            sql.push_str(&format!(
                r#"insert into album_user ("albumId", "userId", role) values ('{id}', '{user}', '{role}');"#
            ));
        }
        for asset in assets {
            sql.push_str(&format!(
                r#"insert into album_asset ("albumId", "assetId") values ('{id}', '{asset}');"#
            ));
        }
        self.exec(&sql).await;
        id
    }

    async fn album_asset_ids(&self, album: Uuid) -> Vec<Uuid> {
        let rows: Result<Vec<Uuid>, _> = sqlx::query_scalar(
            r#"select "assetId" from album_asset where "albumId" = $1 order by "assetId""#,
        )
        .bind(album)
        .fetch_all(&self.ctx.db.api)
        .await;
        match rows {
            Ok(rows) => rows,
            Err(error) => panic!("album assets: {error}"),
        }
    }

    async fn send(&self, method: Method, uri: &str, token: &str, body: Option<Value>) -> Response {
        let builder = Request::builder()
            .method(method)
            .uri(uri)
            .header("authorization", format!("Bearer {token}"));
        let request = match body {
            Some(body) => {
                let body = body.to_string();
                builder
                    .header("content-type", "application/json")
                    .header("content-length", body.len())
                    .body(Body::from(body))
            }
            None => builder.body(Body::empty()),
        };
        let request = match request {
            Ok(request) => request,
            Err(error) => panic!("request: {error}"),
        };
        match self.app.router.clone().oneshot(request).await {
            Ok(response) => response,
            Err(error) => match error {},
        }
    }

    async fn finish(self) {
        drop(self.app);
        self.ctx.db.close().await;
        admin_exec(
            &self.admin_url,
            format!("DROP DATABASE IF EXISTS \"{}\" WITH (FORCE)", self.name),
        )
        .await;
    }
}

async fn body_bytes(response: Response) -> Vec<u8> {
    match axum::body::to_bytes(response.into_body(), usize::MAX).await {
        Ok(bytes) => bytes.to_vec(),
        Err(error) => panic!("body: {error}"),
    }
}

async fn body_json(response: Response) -> Value {
    let bytes = body_bytes(response).await;
    match serde_json::from_slice(&bytes) {
        Ok(value) => value,
        Err(error) => panic!("json {}: {error}", String::from_utf8_lossy(&bytes)),
    }
}

#[tokio::test]
async fn album_contributions() {
    let Some(fixture) = Fixture::create("contributions").await else {
        return;
    };
    let (owner, owner_token) = fixture.new_user("owner@test").await;
    let (editor, editor_token) = fixture.new_user("editor@test").await;
    let (_, stranger_token) = fixture.new_user("stranger@test").await;

    let owner_assets = [
        fixture.new_asset(owner, false).await,
        fixture.new_asset(owner, false).await,
        fixture.new_asset(owner, true).await,
    ];
    let editor_asset = fixture.new_asset(editor, false).await;
    let mut assets = owner_assets.to_vec();
    assets.push(editor_asset);
    let album = fixture
        .new_album(owner, &[(editor, "editor")], &assets)
        .await;
    let empty_album = fixture.new_album(owner, &[], &[]).await;

    let response = fixture
        .send(
            Method::GET,
            "/api/albums/invalid/contributions",
            &owner_token,
            None,
        )
        .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        body_json(response).await,
        json!({"message": "Validation failed", "errors": [{"code": "invalid_format", "path": ["id"], "message": "Invalid UUID", "format": "uuid"}]})
    );

    let uri = format!("/api/albums/{album}/contributions");
    let response = fixture.send(Method::GET, &uri, &stranger_token, None).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        body_json(response).await["message"],
        json!("Not found or no album.read access")
    );

    let expected = format!(
        r#"[{{"userId":"{owner}","assetCount":2}},{{"userId":"{editor}","assetCount":1}}]"#
    );
    for token in [&owner_token, &editor_token] {
        let response = fixture.send(Method::GET, &uri, token, None).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            String::from_utf8_lossy(&body_bytes(response).await),
            expected
        );
    }

    let response = fixture
        .send(
            Method::GET,
            &format!("/api/albums/{empty_album}/contributions"),
            &owner_token,
            None,
        )
        .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_bytes(response).await, b"[]");

    fixture.finish().await;
}

#[tokio::test]
async fn album_editor_asset_removal() {
    let Some(fixture) = Fixture::create("removal").await else {
        return;
    };
    let (owner, _) = fixture.new_user("owner@test").await;
    let (editor, editor_token) = fixture.new_user("editor@test").await;
    let (viewer, viewer_token) = fixture.new_user("viewer@test").await;

    let owner_asset = fixture.new_asset(owner, false).await;
    let trashed_owner_asset = fixture.new_asset(owner, true).await;
    let viewer_asset = fixture.new_asset(viewer, false).await;
    let album = fixture
        .new_album(
            owner,
            &[(editor, "editor"), (viewer, "viewer")],
            &[owner_asset, trashed_owner_asset, viewer_asset],
        )
        .await;
    let uri = format!("/api/albums/{album}/assets");

    let response = fixture
        .send(
            Method::DELETE,
            &uri,
            &viewer_token,
            Some(json!({"ids": [viewer_asset]})),
        )
        .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        body_json(response).await["message"],
        json!("Not found or no albumAsset.delete access")
    );
    assert!(fixture.album_asset_ids(album).await.contains(&viewer_asset));

    let response = fixture
        .send(
            Method::DELETE,
            &uri,
            &editor_token,
            Some(json!({"ids": [trashed_owner_asset]})),
        )
        .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        body_json(response).await,
        json!([{"id": trashed_owner_asset, "success": true}])
    );
    assert!(
        !fixture
            .album_asset_ids(album)
            .await
            .contains(&trashed_owner_asset)
    );

    let missing = Uuid::new_v4();
    let response = fixture
        .send(
            Method::DELETE,
            &uri,
            &editor_token,
            Some(json!({"ids": [owner_asset, missing]})),
        )
        .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        body_json(response).await,
        json!([
            {"id": owner_asset, "success": true},
            {"id": missing, "success": false, "error": "not_found"}
        ])
    );
    assert_eq!(fixture.album_asset_ids(album).await, vec![viewer_asset]);

    fixture.finish().await;
}
