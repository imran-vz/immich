use immich_db::ledger;
use immich_db::repos::activity::{self, ActivitySearch, AssetFilter, NewActivity};
use immich_db::repos::album::{
    self, AlbumAssetValue, AlbumListOptions, AlbumUpdate, NewAlbum, NewAlbumUser,
};
use immich_db::repos::album_user::{self, AlbumPermissionId};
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
    let name = format!("immich_rs_test_album_{}", Uuid::new_v4().simple());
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

async fn user(pool: &PgPool, name: &str) -> Uuid {
    let group = ok(immich_db::repos::user::create_cluster_group(pool).await);
    ok(sqlx::query_scalar(
        r#"insert into "user" ("email", "name", "clusterGroupId") values ($1, $2, $3) returning "id""#,
    )
    .bind(format!("{name}@immich.cloud"))
    .bind(name)
    .bind(group)
    .fetch_one(pool)
    .await)
}

async fn asset(pool: &PgPool, owner: Uuid, created: &str, local: &str) -> Uuid {
    ok(sqlx::query_scalar(
        r#"insert into "asset" ("ownerId", "type", "originalPath", "fileCreatedAt", "fileModifiedAt", "checksum", "originalFileName", "localDateTime", "checksumAlgorithm")
values ($1, 'IMAGE', '/a.jpg', $2::timestamptz, now(), decode(md5(random()::text), 'hex'), 'a.jpg', $3::timestamp, 'sha1') returning "id""#,
    )
    .bind(owner)
    .bind(created)
    .bind(local)
    .fetch_one(pool)
    .await)
}

#[tokio::test]
async fn album_repositories_round_trip() {
    let Some((admin_url, name, pool)) = scratch().await else {
        return;
    };
    let owner = user(&pool, "Owner").await;
    let viewer = user(&pool, "Viewer").await;
    let old = asset(&pool, owner, "2020-01-01T00:00:00Z", "2020-01-01T10:00:00").await;
    let new = asset(&pool, owner, "2022-01-01T00:00:00Z", "2022-06-01T23:00:00").await;

    let created = ok(album::create(
        &pool,
        &NewAlbum {
            album_name: "Trip",
            description: None,
            album_thumbnail_asset_id: None,
            order: "desc",
        },
        &[old],
        &[
            NewAlbumUser {
                user_id: owner,
                role: "owner",
            },
            NewAlbumUser {
                user_id: viewer,
                role: "viewer",
            },
        ],
        viewer,
    )
    .await);
    assert_eq!(created.user_ids(), vec![owner, viewer]);
    assert!(created.shared_links.is_none());
    let id = created.id;

    assert_eq!(ok(album::update_thumbnails(&pool).await), 1);
    ok(album::add_asset_ids(&pool, id, &[new, new]).await);
    let found = ok(album::get_by_id(&pool, id, Some(viewer)).await);
    let Some(found) = found else {
        panic!("album missing");
    };
    assert_eq!(found.album_thumbnail_asset_id, Some(old));
    assert_eq!(found.users()[0].role, "owner");
    assert!(found.links().is_empty());

    let metadata = ok(album::get_metadata_for_ids(&pool, &[id]).await);
    assert_eq!(metadata[0].asset_count, 2);
    assert_eq!(
        metadata[0].start_date.map(|date| date.to_string()),
        Some("2020-01-01".to_owned())
    );
    assert_eq!(
        metadata[0].end_date.map(|date| date.to_string()),
        Some("2022-06-01".to_owned())
    );

    let all = ok(album::get_all(
        &pool,
        owner,
        AlbumListOptions {
            is_owned: Some(true),
            is_shared: Some(true),
            ..AlbumListOptions::default()
        },
    )
    .await);
    assert_eq!(all.len(), 1);
    assert!(
        ok(album::get_all(
            &pool,
            viewer,
            AlbumListOptions {
                is_owned: Some(true),
                ..AlbumListOptions::default()
            }
        )
        .await)
        .is_empty()
    );
    assert_eq!(
        ok(album::get_all_ids(&pool, viewer, Some(false), None).await),
        vec![id]
    );
    assert_eq!(
        ok(album::get_by_asset_id(&pool, viewer, new).await).len(),
        1
    );
    assert_eq!(
        ok(album::get_by_asset_ids(&pool, owner, &[old, new]).await).len(),
        2
    );
    assert_eq!(
        ok(album::get_asset_ids(&pool, id, &[old, new, viewer]).await).len(),
        2
    );
    assert_eq!(ok(album::get_user_ids(&pool, id).await).len(), 2);
    assert_eq!(
        ok(album::sort_asset_ids_owner_first(&pool, viewer, &[old, new]).await).len(),
        2
    );

    let updated = ok(album::update(
        &pool,
        id,
        &AlbumUpdate {
            album_name: Some("Renamed"),
            description: Some(None),
            album_thumbnail_asset_id: Some(new),
            is_activity_enabled: Some(false),
            is_pinned: Some(true),
            order: Some("asc"),
            updated_at: None,
        },
        owner,
    )
    .await);
    assert_eq!(updated.album_name, "Renamed");
    assert_eq!(updated.order, "asc");
    assert!(updated.is_pinned && !updated.is_activity_enabled);
    assert_eq!(updated.album_thumbnail_asset_id, Some(new));

    let counts = ok(album::get_contributor_counts(&pool, id).await);
    assert_eq!(counts[0].user_id, owner);
    assert_eq!(counts[0].asset_count, 2);

    let member = AlbumPermissionId {
        album_id: id,
        user_id: viewer,
    };
    ok(album_user::update(&pool, member, "editor").await);
    ok(album_user::delete(&pool, member).await);
    let added = ok(album_user::create(&pool, member, None).await);
    assert_eq!(added.role, "editor");

    let comment = ok(activity::create(
        &pool,
        &NewActivity {
            album_id: id,
            user_id: viewer,
            asset_id: Some(new),
            comment: Some("hi"),
            is_liked: false,
        },
    )
    .await);
    assert_eq!(comment.user.0.id, viewer);
    ok(activity::create(
        &pool,
        &NewActivity {
            album_id: id,
            user_id: owner,
            asset_id: None,
            comment: None,
            is_liked: true,
        },
    )
    .await);
    let album_level = ok(activity::search(
        &pool,
        ActivitySearch {
            album_id: Some(id),
            asset_id: AssetFilter::Null,
            ..ActivitySearch::default()
        },
    )
    .await);
    assert_eq!(album_level.len(), 1);
    assert!(album_level[0].is_liked);
    let stats = ok(activity::get_statistics(&pool, id, None).await);
    assert_eq!((stats.comments, stats.likes), (1, 1));
    assert_eq!(ok(activity::delete(&pool, comment.id).await), Some(id));
    assert_eq!(ok(activity::delete(&pool, comment.id).await), None);

    ok(album::remove_asset_ids(&pool, id, &[new]).await);
    ok(album::add_asset_ids_to_albums(
        &pool,
        &[AlbumAssetValue {
            album_id: id,
            asset_id: new,
        }],
    )
    .await);
    ok(album::copy_albums(&pool, new, old).await);
    ok(album::remove_assets_from_all(&pool, &[new]).await);
    ok(album::soft_delete_all(&pool, owner).await);
    assert!(ok(album::get_by_id(&pool, id, None).await).is_none());
    ok(album::restore_all(&pool, owner).await);
    ok(album::delete(&pool, id).await);
    ok(album::delete_all(&pool, owner).await);
    assert!(ok(album::get_by_id(&pool, id, None).await).is_none());

    drop_database(&admin_url, &name, pool).await;
}
