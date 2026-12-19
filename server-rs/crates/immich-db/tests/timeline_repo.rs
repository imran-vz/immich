use chrono::{DateTime, TimeZone, Utc};
use immich_db::ledger;
use immich_db::repos::timeline::{self, BoundingBox, BucketOrder, TimeBucketOptions};
use immich_db::repos::user::{self, UserCreate};
use immich_db::repos::view;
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
    let name = format!("immich_rs_test_timeline_{}", Uuid::new_v4().simple());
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

fn date(text: &str) -> DateTime<Utc> {
    match DateTime::parse_from_rfc3339(text) {
        Ok(value) => value.with_timezone(&Utc),
        Err(error) => panic!("{text}: {error}"),
    }
}

async fn new_user(pool: &PgPool) -> Uuid {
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
    created.id
}

#[derive(Default)]
struct NewAsset<'a> {
    owner_id: Uuid,
    local_date_time: &'a str,
    file_created_at: Option<&'a str>,
    created_at: Option<&'a str>,
    deleted: bool,
    favorite: bool,
    visibility: Option<&'a str>,
    original_path: Option<&'a str>,
    width: Option<i32>,
    height: Option<i32>,
}

async fn new_asset(pool: &PgPool, asset: NewAsset<'_>) -> Uuid {
    let id = Uuid::new_v4();
    let local = date(asset.local_date_time);
    let file_created = asset.file_created_at.map(date).unwrap_or(local);
    let created = asset.created_at.map(date).unwrap_or_else(Utc::now);
    let path = asset
        .original_path
        .map(str::to_owned)
        .unwrap_or_else(|| format!("/data/library/{id}.jpg"));
    ok(sqlx::query(
        r#"insert into "asset" ("id", "ownerId", "type", "originalPath", "fileCreatedAt", "fileModifiedAt", "localDateTime", "createdAt", "checksum", "originalFileName", "checksumAlgorithm", "deletedAt", "isFavorite", "visibility", "width", "height") values ($1, $2, 'IMAGE', $3, $4, $4, $5, $6, $7, $8, 'sha1', $9, $10, coalesce($11, 'timeline')::asset_visibility_enum, $12, $13)"#,
    )
    .bind(id)
    .bind(asset.owner_id)
    .bind(&path)
    .bind(file_created)
    .bind(local)
    .bind(created)
    .bind(id.as_bytes().to_vec())
    .bind(format!("{id}.jpg"))
    .bind(asset.deleted.then(Utc::now))
    .bind(asset.favorite)
    .bind(asset.visibility)
    .bind(asset.width)
    .bind(asset.height)
    .execute(pool)
    .await);
    id
}

async fn new_exif(
    pool: &PgPool,
    asset_id: Uuid,
    latitude: Option<f64>,
    longitude: Option<f64>,
    city: Option<&str>,
) {
    ok(sqlx::query(
        r#"insert into "asset_exif" ("assetId", "make", "latitude", "longitude", "city", "country") values ($1, 'Canon', $2, $3, $4, $5)"#,
    )
    .bind(asset_id)
    .bind(latitude)
    .bind(longitude)
    .bind(city)
    .bind(city.map(|_| "USA"))
    .execute(pool)
    .await);
}

async fn new_partner(pool: &PgPool, shared_by: Uuid, shared_with: Uuid, in_timeline: bool) {
    ok(sqlx::query(
        r#"insert into "partner" ("sharedById", "sharedWithId", "inTimeline") values ($1, $2, $3)"#,
    )
    .bind(shared_by)
    .bind(shared_with)
    .bind(in_timeline)
    .execute(pool)
    .await);
}

fn options_for(user_ids: &[Uuid]) -> TimeBucketOptions {
    TimeBucketOptions {
        user_ids: Some(user_ids.to_vec()),
        ..TimeBucketOptions::default()
    }
}

#[tokio::test]
async fn timeline_repository() {
    let Some((admin_url, name, pool)) = scratch().await else {
        return;
    };

    let user_id = new_user(&pool).await;
    for local in [
        "1970-01-01T00:00:00Z",
        "1970-02-10T00:00:00Z",
        "1970-02-11T00:00:00Z",
        "1970-02-11T00:00:00Z",
    ] {
        let id = new_asset(
            &pool,
            NewAsset {
                owner_id: user_id,
                local_date_time: local,
                ..NewAsset::default()
            },
        )
        .await;
        new_exif(&pool, id, None, None, None).await;
    }
    let buckets = ok(timeline::get_time_buckets(&pool, &options_for(&[user_id]), user_id).await);
    let summary: Vec<(String, i64)> = buckets
        .into_iter()
        .map(|item| (item.time_bucket, item.count))
        .collect();
    assert_eq!(
        summary,
        vec![("1970-02-01".to_owned(), 3), ("1970-01-01".to_owned(), 1)]
    );
    let ascending = ok(timeline::get_time_buckets(
        &pool,
        &TimeBucketOptions {
            order: BucketOrder::Asc,
            ..options_for(&[user_id])
        },
        user_id,
    )
    .await);
    assert_eq!(
        ascending.first().map(|item| item.time_bucket.as_str()),
        Some("1970-01-01")
    );

    let coordinates_user = new_user(&pool).await;
    let mut coordinate_ids = Vec::new();
    for (latitude, longitude) in [(Some(10.0), Some(20.0)), (Some(10.0), None), (None, None)] {
        let id = new_asset(
            &pool,
            NewAsset {
                owner_id: coordinates_user,
                local_date_time: "1970-01-01T00:00:00Z",
                ..NewAsset::default()
            },
        )
        .await;
        new_exif(&pool, id, latitude, longitude, None).await;
        coordinate_ids.push(id);
    }
    for (has_coordinates, count) in [(true, 1), (false, 2)] {
        let buckets = ok(timeline::get_time_buckets(
            &pool,
            &TimeBucketOptions {
                has_coordinates: Some(has_coordinates),
                ..options_for(&[coordinates_user])
            },
            coordinates_user,
        )
        .await);
        assert_eq!(buckets.len(), 1);
        assert_eq!(buckets[0].count, count);

        let bucket = ok(timeline::get_time_bucket(
            &pool,
            "1970-01-01",
            &TimeBucketOptions {
                has_coordinates: Some(has_coordinates),
                with_coordinates: true,
                ..options_for(&[coordinates_user])
            },
            coordinates_user,
            false,
        )
        .await);
        let mut ids = bucket.id.clone();
        ids.sort();
        let mut expected = if has_coordinates {
            vec![coordinate_ids[0]]
        } else {
            vec![coordinate_ids[1], coordinate_ids[2]]
        };
        expected.sort();
        assert_eq!(ids, expected);
        assert!(bucket.latitude.is_some());
    }

    let bbox = ok(timeline::get_time_bucket(
        &pool,
        "1970-01-01T00:00:00.000Z",
        &TimeBucketOptions {
            bbox: Some(BoundingBox {
                west: 19.0,
                south: 9.0,
                east: 21.0,
                north: 11.0,
            }),
            with_coordinates: true,
            ..options_for(&[coordinates_user])
        },
        coordinates_user,
        false,
    )
    .await);
    assert_eq!(bbox.id, vec![coordinate_ids[0]]);
    assert_eq!(bbox.latitude, Some(vec![Some("10".to_owned())]));
    let bbox_buckets = ok(timeline::get_time_buckets(
        &pool,
        &TimeBucketOptions {
            bbox: Some(BoundingBox {
                west: 170.0,
                south: 9.0,
                east: 21.0,
                north: 11.0,
            }),
            ..options_for(&[coordinates_user])
        },
        coordinates_user,
    )
    .await);
    assert_eq!(bbox_buckets.len(), 1);

    let empty = ok(timeline::get_time_bucket(
        &pool,
        "1970-02-01",
        &options_for(&[Uuid::new_v4()]),
        Uuid::new_v4(),
        false,
    )
    .await);
    assert!(empty.id.is_empty());
    assert_eq!(empty.file_created_at, "[]");
    assert_eq!(empty.city, Some(Vec::new()));
    assert_eq!(empty.latitude, None);
    assert_eq!(empty.stack, None);

    let five_digit = ok(timeline::get_time_bucket(
        &pool,
        "012345-01-01",
        &TimeBucketOptions::default(),
        Uuid::new_v4(),
        false,
    )
    .await);
    assert!(five_digit.id.is_empty());
    let five_digit_created = ok(timeline::get_time_bucket(
        &pool,
        "+012345-01-01",
        &TimeBucketOptions {
            order_by_created_at: true,
            ..TimeBucketOptions::default()
        },
        Uuid::new_v4(),
        false,
    )
    .await);
    assert!(five_digit_created.id.is_empty());

    let upload_user = new_user(&pool).await;
    let mut upload_ids = Vec::new();
    for created_at in [
        "1970-01-31T23:59:59.999Z",
        "1970-02-01T00:00:00.000Z",
        "1970-02-28T23:59:59.999Z",
        "1970-03-01T00:00:00.000Z",
    ] {
        let id = new_asset(
            &pool,
            NewAsset {
                owner_id: upload_user,
                local_date_time: "2000-01-01T00:00:00Z",
                created_at: Some(created_at),
                ..NewAsset::default()
            },
        )
        .await;
        new_exif(&pool, id, None, None, None).await;
        upload_ids.push(id);
    }
    let by_upload = ok(timeline::get_time_bucket(
        &pool,
        "1970-02-01",
        &TimeBucketOptions {
            order_by_created_at: true,
            ..options_for(&[upload_user])
        },
        upload_user,
        false,
    )
    .await);
    assert_eq!(by_upload.id, vec![upload_ids[2], upload_ids[1]]);
    assert_eq!(
        by_upload.created_at,
        r#"["1970-02-28T23:59:59.999","1970-02-01T00:00:00"]"#
    );
    let upload_buckets = ok(timeline::get_time_buckets(
        &pool,
        &TimeBucketOptions {
            order_by_created_at: true,
            ..options_for(&[upload_user])
        },
        upload_user,
    )
    .await);
    assert_eq!(upload_buckets.len(), 3);

    let trash_user = new_user(&pool).await;
    let trashed = new_asset(
        &pool,
        NewAsset {
            owner_id: trash_user,
            local_date_time: "1970-02-12T00:00:00Z",
            deleted: true,
            ..NewAsset::default()
        },
    )
    .await;
    new_exif(&pool, trashed, None, None, Some("Austin")).await;
    let trash = ok(timeline::get_time_bucket(
        &pool,
        "1970-02-01",
        &TimeBucketOptions {
            is_trashed: true,
            ..options_for(&[trash_user])
        },
        trash_user,
        false,
    )
    .await);
    assert_eq!(trash.is_trashed, vec![true]);
    assert_eq!(trash.status, vec!["active".to_owned()]);
    assert_eq!(trash.city, Some(vec![Some("Austin".to_owned())]));
    let hidden = ok(timeline::get_time_bucket(
        &pool,
        "1970-02-01",
        &TimeBucketOptions {
            is_trashed: true,
            ..options_for(&[trash_user])
        },
        trash_user,
        true,
    )
    .await);
    assert_eq!(hidden.city, None);
    assert_eq!(hidden.country, None);

    let first = new_user(&pool).await;
    let second = new_user(&pool).await;
    let first_asset = new_asset(
        &pool,
        NewAsset {
            owner_id: first,
            local_date_time: "1970-02-12T00:00:00Z",
            favorite: true,
            width: Some(3),
            height: Some(2),
            ..NewAsset::default()
        },
    )
    .await;
    new_exif(&pool, first_asset, None, None, None).await;
    let second_asset = new_asset(
        &pool,
        NewAsset {
            owner_id: second,
            local_date_time: "1970-02-13T05:30:00Z",
            file_created_at: Some("1970-02-13T00:00:00Z"),
            favorite: true,
            width: Some(4),
            height: Some(3),
            ..NewAsset::default()
        },
    )
    .await;
    new_exif(&pool, second_asset, None, None, None).await;
    new_partner(&pool, first, second, false).await;
    new_partner(&pool, second, first, true).await;

    assert_eq!(
        ok(timeline::get_partner_ids(&pool, first, true).await),
        vec![second]
    );
    assert!(ok(timeline::get_partner_ids(&pool, second, true).await).is_empty());
    assert_eq!(
        ok(timeline::get_partner_ids(&pool, second, false).await),
        vec![first]
    );

    let shared = ok(timeline::get_time_bucket(
        &pool,
        "1970-02-01",
        &TimeBucketOptions {
            visibility: Some(timeline::VISIBILITY_TIMELINE),
            ..options_for(&[first, second])
        },
        first,
        false,
    )
    .await);
    assert_eq!(shared.id, vec![second_asset, first_asset]);
    assert_eq!(shared.is_favorite, vec![false, true]);
    assert_eq!(shared.ratio, vec!["1.333".to_owned(), "1.500".to_owned()]);
    assert_eq!(
        shared.local_offset_hours,
        vec!["5.5".to_owned(), "0".to_owned()]
    );
    assert_eq!(
        shared.visibility,
        vec!["timeline".to_owned(), "timeline".to_owned()]
    );
    assert_eq!(
        shared.file_created_at,
        r#"["1970-02-13T00:00:00","1970-02-12T00:00:00"]"#
    );

    let stack_id = Uuid::new_v4();
    ok(sqlx::query(
        r#"insert into "stack" ("id", "primaryAssetId", "ownerId") values ($1, $2, $3)"#,
    )
    .bind(stack_id)
    .bind(first_asset)
    .bind(first)
    .execute(&pool)
    .await);
    let child = new_asset(
        &pool,
        NewAsset {
            owner_id: first,
            local_date_time: "1970-02-12T01:00:00Z",
            ..NewAsset::default()
        },
    )
    .await;
    new_exif(&pool, child, None, None, None).await;
    ok(
        sqlx::query(r#"update "asset" set "stackId" = $1 where "id" = any($2::uuid[])"#)
            .bind(stack_id)
            .bind(vec![first_asset, child])
            .execute(&pool)
            .await,
    );
    let stacked = ok(timeline::get_time_bucket(
        &pool,
        "1970-02-01",
        &TimeBucketOptions {
            with_stacked: true,
            ..options_for(&[first])
        },
        first,
        false,
    )
    .await);
    assert_eq!(stacked.id, vec![first_asset]);
    let expected_stack = format!(r#"[["{stack_id}","2"]]"#);
    assert_eq!(
        stacked.stack.map(|text| text.replace(' ', "")),
        Some(expected_stack)
    );
    let stacked_buckets = ok(timeline::get_time_buckets(
        &pool,
        &TimeBucketOptions {
            with_stacked: true,
            ..options_for(&[first])
        },
        first,
    )
    .await);
    assert_eq!(stacked_buckets[0].count, 1);
    let unstacked = ok(timeline::get_time_buckets(&pool, &options_for(&[first]), first).await);
    assert_eq!(unstacked[0].count, 2);

    let heatmap = ok(timeline::get_calendar_heatmap(
        &pool,
        first,
        Utc.with_ymd_and_hms(1970, 2, 1, 0, 0, 0)
            .single()
            .unwrap_or_default(),
        Utc.with_ymd_and_hms(1970, 3, 1, 0, 0, 0)
            .single()
            .unwrap_or_default(),
        true,
    )
    .await);
    let days: Vec<(String, i64)> = heatmap
        .iter()
        .map(|item| (item.date.format("%Y-%m-%d").to_string(), item.count))
        .collect();
    assert_eq!(days, vec![("1970-02-12".to_owned(), 2)]);

    let folder_user = new_user(&pool).await;
    for path in [
        "/data/library/a/one.jpg",
        "/data/library/a/two.jpg",
        "/data/library/a/b/three.jpg",
        "/data/library/c_d/four.jpg",
    ] {
        new_asset(
            &pool,
            NewAsset {
                owner_id: folder_user,
                local_date_time: "2020-01-01T00:00:00Z",
                original_path: Some(path),
                ..NewAsset::default()
            },
        )
        .await;
    }
    new_asset(
        &pool,
        NewAsset {
            owner_id: folder_user,
            local_date_time: "2020-01-01T00:00:00Z",
            original_path: Some("/data/library/archived/five.jpg"),
            visibility: Some("archive"),
            ..NewAsset::default()
        },
    )
    .await;
    assert_eq!(
        ok(view::get_unique_original_paths(&pool, folder_user).await),
        vec![
            "/data/library/a".to_owned(),
            "/data/library/a/b".to_owned(),
            "/data/library/c_d".to_owned(),
        ]
    );
    let in_folder =
        ok(view::get_assets_by_original_path(&pool, folder_user, "/data/library/a/").await);
    let names: Vec<&str> = in_folder
        .iter()
        .map(|asset| asset.asset.original_path.as_str())
        .collect();
    assert_eq!(
        names,
        vec!["/data/library/a/one.jpg", "/data/library/a/two.jpg"]
    );
    assert!(
        ok(view::get_assets_by_original_path(&pool, folder_user, "data/library/c%d").await)
            .is_empty()
    );
    assert_eq!(
        ok(view::get_assets_by_original_path(&pool, folder_user, "data/library/c_d").await).len(),
        1
    );

    drop_database(&admin_url, &name, pool).await;
}

#[test]
fn like_patterns() {
    assert_eq!(view::original_path_prefix("/"), "/");
    assert_eq!(view::original_path_prefix(""), "/");
    assert_eq!(view::original_path_prefix("//a/b//"), "/a/b/");
    assert_eq!(view::original_path_prefix("a_b%c"), r"/a\_b\%c/");
    assert_eq!(view::escape_like_pattern(r"a\b"), r"a\\b");
}
