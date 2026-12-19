use immich_db::ledger;
use immich_db::repos::asset_media;
use immich_db::repos::user::{self, UserCreate};
use sqlx::{AssertSqlSafe, Connection, PgConnection, PgPool};
use uuid::Uuid;

const TEST_DB_URL: &str = "IMMICH_RS_TEST_DB_URL";

async fn connect(url: &str) -> PgConnection {
    match PgConnection::connect(url).await {
        Ok(connection) => connection,
        Err(error) => panic!("connect {url}: {error}"),
    }
}

fn ok<T, E: std::fmt::Debug>(result: Result<T, E>) -> T {
    match result {
        Ok(value) => value,
        Err(error) => panic!("{error:?}"),
    }
}

async fn scratch() -> Option<(String, String, PgPool)> {
    let Ok(admin_url) = std::env::var(TEST_DB_URL) else {
        eprintln!("skipping: {TEST_DB_URL} is not set");
        return None;
    };
    let name = format!("immich_rs_test_asset_media_{}", Uuid::new_v4().simple());
    let mut admin = connect(&admin_url).await;
    ok(
        sqlx::raw_sql(AssertSqlSafe(format!("CREATE DATABASE \"{name}\"")))
            .execute(&mut admin)
            .await,
    );
    let _ = admin.close().await;
    let mut parsed = ok(url::Url::parse(&admin_url));
    parsed.set_path(&format!("/{name}"));
    let pool = ok(PgPool::connect(parsed.as_str()).await);
    ok(ledger::apply_baseline(&pool).await);
    Some((admin_url, name, pool))
}

async fn drop_database(admin_url: &str, name: &str, pool: PgPool) {
    pool.close().await;
    let mut admin = connect(admin_url).await;
    ok(sqlx::raw_sql(AssertSqlSafe(format!(
        "DROP DATABASE IF EXISTS \"{name}\" WITH (FORCE)"
    )))
    .execute(&mut admin)
    .await);
}

async fn new_user(pool: &PgPool) -> (Uuid, Uuid) {
    let group = ok(user::create_cluster_group(pool).await);
    let created = ok(user::create(
        pool,
        &UserCreate {
            email: format!("{}@immich.cloud", Uuid::new_v4().simple()),
            name: "User".to_owned(),
            cluster_group_id: group,
            ..UserCreate::default()
        },
    )
    .await);
    (created.id, group)
}

async fn new_asset(pool: &PgPool, owner_id: Uuid, kind: &str, path: &str, name: &str) -> Uuid {
    let id = Uuid::new_v4();
    ok(sqlx::query(
        r#"insert into "asset" ("id", "ownerId", "type", "originalPath", "fileCreatedAt", "fileModifiedAt", "localDateTime", "checksum", "originalFileName", "checksumAlgorithm")
values ($1, $2, $3, $4, now(), now(), now(), $5, $6, 'sha1')"#,
    )
    .bind(id)
    .bind(owner_id)
    .bind(kind)
    .bind(path)
    .bind(id.as_bytes().to_vec())
    .bind(name)
    .execute(pool)
    .await);
    id
}

async fn new_file(pool: &PgPool, asset_id: Uuid, kind: &str, path: &str, edited: bool) {
    ok(sqlx::query(
        r#"insert into "asset_file" ("assetId", "type", "path", "isEdited") values ($1, $2, $3, $4)"#,
    )
    .bind(asset_id)
    .bind(kind)
    .bind(path)
    .bind(edited)
    .execute(pool)
    .await);
}

#[tokio::test]
async fn asset_media_lookups() {
    let Some((admin_url, name, pool)) = scratch().await else {
        return;
    };
    let (owner, cluster_group) = new_user(&pool).await;
    let (other, _) = new_user(&pool).await;

    let image = new_asset(&pool, owner, "IMAGE", "/o/a.jpg", "a.jpg").await;
    new_file(&pool, image, "thumbnail", "/t/a_thumbnail.webp", false).await;
    new_file(
        &pool,
        image,
        "thumbnail",
        "/t/a_thumbnail_edited.webp",
        true,
    )
    .await;
    new_file(&pool, image, "fullsize", "/t/a_fullsize_edited.jpeg", true).await;

    let original = ok(asset_media::get_for_original(&pool, image, false).await);
    let original = original.map(|row| {
        (
            row.id,
            row.original_file_name,
            row.edited_path,
            row.original_path,
        )
    });
    assert_eq!(
        original,
        Some((image, "a.jpg".to_owned(), None, "/o/a.jpg".to_owned()))
    );
    let edited = ok(asset_media::get_for_original(&pool, image, true).await);
    assert_eq!(
        edited.and_then(|row| row.edited_path),
        Some("/t/a_fullsize_edited.jpeg".to_owned())
    );
    assert!(ok(asset_media::get_for_original(&pool, Uuid::new_v4(), true).await).is_none());

    let thumb = ok(asset_media::get_for_thumbnail(&pool, image, "thumbnail", false).await);
    assert_eq!(
        thumb.and_then(|row| row.path),
        Some("/t/a_thumbnail.webp".to_owned())
    );
    let thumb = ok(asset_media::get_for_thumbnail(&pool, image, "thumbnail", true).await);
    assert_eq!(
        thumb.and_then(|row| row.path),
        Some("/t/a_thumbnail_edited.webp".to_owned())
    );
    let preview = ok(asset_media::get_for_thumbnail(&pool, image, "preview", false).await);
    assert_eq!(
        preview.map(|row| (row.original_path, row.path)),
        Some(("/o/a.jpg".to_owned(), None))
    );

    assert!(ok(asset_media::get_for_video(&pool, image).await).is_none());
    let video = new_asset(&pool, owner, "VIDEO", "/o/v.mov", "v.mov").await;
    let row = ok(asset_media::get_for_video(&pool, video).await);
    assert_eq!(
        row.map(|row| (row.original_path, row.encoded_video_path)),
        Some(("/o/v.mov".to_owned(), None))
    );
    new_file(&pool, video, "encoded_video", "/e/v.mp4", false).await;
    let row = ok(asset_media::get_for_video(&pool, video).await);
    assert_eq!(
        row.and_then(|row| row.encoded_video_path),
        Some("/e/v.mp4".to_owned())
    );

    let group: Uuid = ok(sqlx::query_scalar(
        r#"insert into "person_group" ("clusterGroupId") values ($1) returning "id""#,
    )
    .bind(cluster_group)
    .fetch_one(&pool)
    .await);
    ok(sqlx::query(
        r#"insert into "person" ("ownerId", "personGroupId", "thumbnailPath") values ($1, $2, '/p/own.jpeg')"#,
    )
    .bind(owner)
    .bind(group)
    .execute(&pool)
    .await);
    let person = ok(asset_media::get_person_for_thumbnail(&pool, owner, group).await);
    assert_eq!(
        person.map(|row| (row.thumbnail_path, row.shared_thumbnail_path)),
        Some((Some("/p/own.jpeg".to_owned()), None))
    );
    let person = ok(asset_media::get_person_for_thumbnail(&pool, other, group).await);
    assert_eq!(
        person.map(|row| (row.thumbnail_path, row.shared_thumbnail_path)),
        Some((None, None))
    );
    assert!(
        ok(asset_media::get_person_for_thumbnail(&pool, owner, Uuid::new_v4()).await).is_none()
    );

    drop_database(&admin_url, &name, pool).await;
}
