use immich_db::ledger;
use immich_db::repos::user::{
    self, AssetStatsOptions, STATUS_DELETED, UserCreate, UserFindOptions, UserListFilter,
    UserUpdate,
};
use immich_db::repos::user_metadata::{self, KEY_LICENSE, KEY_PREFERENCES};
use serde_json::json;
use sqlx::{AssertSqlSafe, Connection, PgConnection, PgPool};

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
    let name = format!("immich_rs_test_user_{}", uuid::Uuid::new_v4().simple());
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

#[tokio::test]
async fn user_repository_smoke() {
    let Some((admin_url, name, pool)) = scratch().await else {
        return;
    };

    assert!(!ok(user::has_admin(&pool).await));
    assert!(ok(user::get_admin(&pool).await).is_none());

    let group = ok(user::create_cluster_group(&pool).await);
    let admin = ok(user::create(
        &pool,
        &UserCreate {
            email: "admin@immich.cloud".to_owned(),
            name: "Admin".to_owned(),
            password: Some("hash".to_owned()),
            avatar_color: Some(Some("orange".to_owned())),
            storage_label: Some(Some("admin".to_owned())),
            is_admin: Some(true),
            cluster_group_id: group,
            ..UserCreate::default()
        },
    )
    .await);
    assert!(admin.is_admin);
    assert!(admin.should_change_password);
    assert_eq!(admin.metadata.0.len(), 0);

    let group = ok(user::create_cluster_group(&pool).await);
    let member = ok(user::create(
        &pool,
        &UserCreate {
            email: "user@immich.cloud".to_owned(),
            name: String::new(),
            quota_size_in_bytes: Some(None),
            cluster_group_id: group,
            ..UserCreate::default()
        },
    )
    .await);

    assert!(ok(user::has_admin(&pool).await));
    assert_eq!(ok(user::get_admin_ids(&pool).await), vec![admin.id]);
    assert_eq!(
        ok(user::get_by_email(&pool, "user@immich.cloud").await).map(|row| row.id),
        Some(member.id)
    );
    assert_eq!(
        ok(user::get_by_storage_label(&pool, "admin").await),
        Some(admin.id)
    );

    ok(user_metadata::upsert_metadata(&pool, member.id, KEY_PREFERENCES, &json!({ "a": 1 })).await);
    ok(user_metadata::upsert_metadata(&pool, member.id, KEY_PREFERENCES, &json!({ "a": 2 })).await);
    ok(user_metadata::upsert_metadata(&pool, member.id, KEY_LICENSE, &json!({ "b": 1 })).await);
    let metadata = ok(user_metadata::get_metadata(&pool, member.id).await);
    assert_eq!(metadata.len(), 2);
    assert_eq!(
        user_metadata::find(&metadata, KEY_PREFERENCES),
        Some(&json!({ "a": 2 }))
    );
    ok(user_metadata::delete_metadata(&pool, member.id, KEY_LICENSE).await);
    let fetched = ok(user::get(&pool, member.id, UserFindOptions::default()).await);
    assert_eq!(fetched.map(|row| row.metadata.0.len()), Some(1));

    let updated = ok(user::update(
        &pool,
        member.id,
        &UserUpdate {
            name: Some("Member".to_owned()),
            avatar_color: Some(None),
            quota_size_in_bytes: Some(Some(1024)),
            pin_code: Some(Some("pin".to_owned())),
            ..UserUpdate::default()
        },
    )
    .await);
    assert_eq!(updated.name, "Member");
    assert_eq!(updated.quota_size_in_bytes, Some(1024));
    assert!(updated.updated_at >= member.updated_at);
    assert!(
        user::update(&pool, member.id, &UserUpdate::default())
            .await
            .is_err()
    );

    ok(user::sync_usage(&pool, Some(member.id)).await);
    ok(user::sync_usage(&pool, None).await);
    let stats =
        ok(user::get_asset_statistics(&pool, member.id, &AssetStatsOptions::default()).await);
    assert_eq!(stats.image + stats.video + stats.audio + stats.other, 0);
    let stats = ok(user::get_asset_statistics(
        &pool,
        member.id,
        &AssetStatsOptions {
            visibility: Some("archive".to_owned()),
            is_favorite: Some(true),
            is_trashed: Some(true),
        },
    )
    .await);
    assert_eq!(stats.image, 0);

    assert!(ok(user::get_owned_album_user_ids(&pool, member.id).await).is_empty());
    ok(user::soft_delete_owned_albums(&pool, member.id).await);
    ok(user::restore_owned_albums(&pool, member.id).await);

    let deleted = ok(user::update(
        &pool,
        member.id,
        &UserUpdate {
            status: Some(STATUS_DELETED.to_owned()),
            deleted_at: Some(Some(chrono::Utc::now())),
            ..UserUpdate::default()
        },
    )
    .await);
    assert!(deleted.deleted_at.is_some());
    assert!(ok(user::get(&pool, member.id, UserFindOptions::default()).await).is_none());
    assert!(
        ok(user::get(&pool, member.id, UserFindOptions { with_deleted: true }).await).is_some()
    );
    assert_eq!(
        ok(user::get_list(&pool, &UserListFilter::default()).await).len(),
        1
    );
    let all = ok(user::get_list(
        &pool,
        &UserListFilter {
            id: None,
            with_deleted: true,
        },
    )
    .await);
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].id, member.id);

    let restored = ok(user::restore(&pool, member.id).await);
    assert_eq!(restored.status, "active");
    assert!(restored.deleted_at.is_none());

    ok(user::set_setup_complete(&pool).await);
    ok(user::set_setup_complete(&pool).await);

    drop_database(&admin_url, &name, pool).await;
}
