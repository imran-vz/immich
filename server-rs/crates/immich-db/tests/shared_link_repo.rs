use immich_db::ledger;
use immich_db::repos::shared_link::{
    self, NewSharedLink, SHARED_LINK_SLUG_CONSTRAINT, SharedLinkSearchOptions, SharedLinkUpdate,
};
use sqlx::{AssertSqlSafe, Connection, PgConnection, PgPool};
use uuid::Uuid;

const TEST_DB_URL: &str = "IMMICH_RS_TEST_DB_URL";

async fn connect(url: &str) -> PgConnection {
    match PgConnection::connect(url).await {
        Ok(connection) => connection,
        Err(error) => panic!("connect {url}: {error}"),
    }
}

async fn scratch() -> Option<(String, String, PgPool)> {
    let Ok(admin_url) = std::env::var(TEST_DB_URL) else {
        eprintln!("skipping: {TEST_DB_URL} is not set");
        return None;
    };
    let name = format!("immich_rs_test_shared_link_{}", Uuid::new_v4().simple());
    let mut admin = connect(&admin_url).await;
    let created = sqlx::raw_sql(AssertSqlSafe(format!("CREATE DATABASE \"{name}\"")))
        .execute(&mut admin)
        .await;
    assert!(created.is_ok(), "{created:?}");
    let _ = admin.close().await;
    let mut parsed = match url::Url::parse(&admin_url) {
        Ok(parsed) => parsed,
        Err(error) => panic!("{TEST_DB_URL}: {error}"),
    };
    parsed.set_path(&format!("/{name}"));
    let pool = match PgPool::connect(parsed.as_str()).await {
        Ok(pool) => pool,
        Err(error) => panic!("connect: {error}"),
    };
    let applied = ledger::apply_baseline(&pool).await;
    assert!(applied.is_ok(), "{applied:?}");
    Some((admin_url, name, pool))
}

async fn drop_database(admin_url: &str, name: &str, pool: PgPool) {
    pool.close().await;
    let mut admin = connect(admin_url).await;
    let dropped = sqlx::raw_sql(AssertSqlSafe(format!(
        "DROP DATABASE IF EXISTS \"{name}\" WITH (FORCE)"
    )))
    .execute(&mut admin)
    .await;
    assert!(dropped.is_ok(), "{dropped:?}");
}

fn ok<T, E: std::fmt::Debug>(result: Result<T, E>) -> T {
    match result {
        Ok(value) => value,
        Err(error) => panic!("{error:?}"),
    }
}

async fn seed(pool: &PgPool) -> (Uuid, Uuid, Uuid) {
    let group = ok(immich_db::repos::user::create_cluster_group(pool).await);
    let user_id: Uuid = ok(sqlx::query_scalar(
        r#"insert into "user" ("email", "name", "clusterGroupId") values ('a@b.c', 'A', $1) returning "id""#,
    )
    .bind(group)
    .fetch_one(pool)
    .await);
    let asset_id: Uuid = ok(sqlx::query_scalar(
        r#"insert into "asset" ("ownerId", "type", "originalPath", "fileCreatedAt", "fileModifiedAt", "checksum", "originalFileName", "localDateTime", "checksumAlgorithm") values ($1, 'IMAGE', '/a.jpg', '2024-01-02T03:04:05.678901Z', now(), '\x0102', 'a.jpg', '2024-01-02T03:04:05Z', 'sha1') returning "id""#,
    )
    .bind(user_id)
    .fetch_one(pool)
    .await);
    ok(
        sqlx::query(r#"insert into "asset_exif" ("assetId", "make") values ($1, 'Canon')"#)
            .bind(asset_id)
            .execute(pool)
            .await,
    );
    let album_id: Uuid = ok(sqlx::query_scalar(
        r#"insert into "album" ("albumName") values ('album') returning "id""#,
    )
    .fetch_one(pool)
    .await);
    ok(sqlx::query(
        r#"insert into "album_user" ("albumId", "userId", "role") values ($1, $2, 'owner')"#,
    )
    .bind(album_id)
    .bind(user_id)
    .execute(pool)
    .await);
    ok(
        sqlx::query(r#"insert into "album_asset" ("albumId", "assetId") values ($1, $2)"#)
            .bind(album_id)
            .bind(asset_id)
            .execute(pool)
            .await,
    );
    (user_id, asset_id, album_id)
}

#[tokio::test]
async fn shared_link_repository_smoke() {
    let Some((admin_url, name, pool)) = scratch().await else {
        return;
    };
    let (user_id, asset_id, album_id) = seed(&pool).await;

    let individual = ok(shared_link::create(
        &pool,
        &NewSharedLink {
            key: &[1, 2, 3],
            user_id,
            link_type: "INDIVIDUAL",
            album_id: None,
            asset_ids: &[asset_id],
            description: None,
            password: None,
            expires_at: None,
            allow_upload: false,
            allow_download: true,
            show_exif: true,
            slug: Some("slug"),
        },
    )
    .await);
    assert_eq!(individual.assets().len(), 1);
    assert!(individual.assets()[0].exif_info.is_none());
    assert_eq!(
        individual.assets()[0].file_created_at,
        "2024-01-02T03:04:05.678901+00:00"
    );
    assert_eq!(individual.assets()[0].checksum, "\\x0102");

    let duplicate = shared_link::create(
        &pool,
        &NewSharedLink {
            key: &[4],
            user_id,
            link_type: "ALBUM",
            album_id: Some(album_id),
            asset_ids: &[],
            description: None,
            password: None,
            expires_at: None,
            allow_upload: false,
            allow_download: true,
            show_exif: true,
            slug: Some("slug"),
        },
    )
    .await;
    match duplicate {
        Err(sqlx::Error::Database(error)) => {
            assert_eq!(error.constraint(), Some(SHARED_LINK_SLUG_CONSTRAINT));
        }
        other => panic!("expected unique violation, got {other:?}"),
    }

    let album = ok(shared_link::create(
        &pool,
        &NewSharedLink {
            key: &[5],
            user_id,
            link_type: "ALBUM",
            album_id: Some(album_id),
            asset_ids: &[],
            description: Some("d"),
            password: Some("p"),
            expires_at: None,
            allow_upload: true,
            allow_download: false,
            show_exif: false,
            slug: None,
        },
    )
    .await);
    assert!(album.assets().is_empty());
    assert!(album.album().is_none());

    let fetched = ok(shared_link::get(&pool, user_id, individual.id).await);
    let fetched = fetched.unwrap_or_else(|| panic!("link not found"));
    assert_eq!(fetched.assets().len(), 1);
    assert_eq!(
        fetched.assets()[0]
            .exif_info
            .as_ref()
            .and_then(|exif| exif.make.as_deref()),
        Some("Canon")
    );

    let fetched_album = ok(shared_link::get(&pool, user_id, album.id).await);
    let fetched_album = fetched_album.unwrap_or_else(|| panic!("link not found"));
    let album_json = fetched_album
        .album()
        .unwrap_or_else(|| panic!("album missing"));
    assert_eq!(album_json.album_name, "album");
    assert_eq!(album_json.album_users.len(), 1);
    assert_eq!(album_json.album_users[0].role, "owner");
    assert!(ok(shared_link::get(&pool, Uuid::new_v4(), album.id).await).is_none());

    let all = ok(shared_link::get_all(
        &pool,
        SharedLinkSearchOptions {
            user_id,
            ..SharedLinkSearchOptions::default()
        },
    )
    .await);
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].id, album.id);
    assert_eq!(all[1].assets().len(), 1);

    let by_album = ok(shared_link::get_all(
        &pool,
        SharedLinkSearchOptions {
            user_id,
            album_id: Some(album_id),
            id: None,
        },
    )
    .await);
    assert_eq!(by_album.len(), 1);
    assert!(by_album[0].assets.is_none());

    let by_id = ok(shared_link::get_all(
        &pool,
        SharedLinkSearchOptions {
            user_id,
            album_id: None,
            id: Some(individual.id),
        },
    )
    .await);
    assert_eq!(by_id.len(), 1);

    let updated = ok(shared_link::update(
        &pool,
        album.id,
        &SharedLinkUpdate {
            user_id: Some(user_id),
            description: Some(None),
            password: None,
            slug: Some(Some("new".to_owned())),
            allow_upload: Some(false),
            ..SharedLinkUpdate::default()
        },
    )
    .await);
    assert_eq!(updated.description, None);
    assert_eq!(updated.password.as_deref(), Some("p"));
    assert_eq!(updated.slug.as_deref(), Some("new"));
    assert!(!updated.allow_upload);

    let removed = ok(shared_link::remove_assets(&pool, individual.id, &[asset_id, album_id]).await);
    assert_eq!(removed, vec![asset_id]);
    ok(shared_link::insert_assets(&pool, individual.id, &[asset_id]).await);

    let metadata = ok(immich_db::repos::album::get_metadata_for_ids(&pool, &[album_id]).await);
    assert_eq!(metadata.len(), 1);
    assert_eq!(metadata[0].asset_count, 1);
    assert_eq!(
        metadata[0]
            .start_date
            .map(|date| date.to_string())
            .as_deref(),
        Some("2024-01-02")
    );
    assert!(ok(immich_db::repos::album::get_metadata_for_ids(&pool, &[]).await).is_empty());
    assert_eq!(
        ok(immich_db::repos::album::get_user_ids(&pool, album_id).await),
        vec![user_id]
    );

    ok(shared_link::remove(&pool, album.id).await);
    assert!(ok(shared_link::get(&pool, user_id, album.id).await).is_none());

    drop_database(&admin_url, &name, pool).await;
}
