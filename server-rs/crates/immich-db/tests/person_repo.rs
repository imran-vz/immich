use immich_db::ledger;
use immich_db::repos::cluster_group;
use immich_db::repos::face::{self, FaceInsert, ReassignFaces};
use immich_db::repos::person::users::{
    self, PeopleUsersSearch, PersonUserInsert, PersonUserKey, SharingDirection,
};
use immich_db::repos::person::{self, PersonCreate, PersonSearchOptions, PersonUpdate};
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

async fn scratch() -> Option<(String, String, PgPool)> {
    let Ok(admin_url) = std::env::var(TEST_DB_URL) else {
        eprintln!("skipping: {TEST_DB_URL} is not set");
        return None;
    };
    let name = format!("immich_rs_test_person_{}", Uuid::new_v4().simple());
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

async fn new_user(pool: &PgPool, email: &str, cluster_group_id: Uuid) -> Uuid {
    ok(user::create(
        pool,
        &UserCreate {
            email: email.to_owned(),
            name: email.to_owned(),
            cluster_group_id,
            ..UserCreate::default()
        },
    )
    .await)
    .id
}

async fn new_asset(pool: &PgPool, owner_id: Uuid) -> Uuid {
    ok(sqlx::query_scalar(
        r#"insert into "asset" ("ownerId", "type", "originalPath", "fileCreatedAt", "fileModifiedAt", "checksum", "originalFileName", "localDateTime", "checksumAlgorithm")
values ($1, 'IMAGE', gen_random_uuid()::text, now(), now(), decode(md5(random()::text), 'hex'), 'a.jpg', now(), 'sha1-path')
returning "id""#,
    )
    .bind(owner_id)
    .fetch_one(pool)
    .await)
}

#[tokio::test]
async fn person_face_and_cluster_group_repositories_smoke() {
    let Some((admin_url, name, pool)) = scratch().await else {
        return;
    };

    let group = ok(user::create_cluster_group(&pool).await);
    let owner = new_user(&pool, "owner@immich.cloud", group).await;
    let other = new_user(&pool, "other@immich.cloud", group).await;
    let asset = new_asset(&pool, owner).await;

    let person_group = ok(person::create_group(&pool, owner).await);
    assert_eq!(person_group.cluster_group_id, group);
    let created = ok(person::create(
        &pool,
        &PersonCreate {
            owner_id: owner,
            person_group_id: person_group.id,
            name: Some("Alice".to_owned()),
            birth_date: Some(Some("1990-01-02".to_owned())),
            color: Some(Some("#fff".to_owned())),
            ..PersonCreate::default()
        },
    )
    .await);
    assert_eq!(created.person.name, "Alice");
    assert_eq!(
        created.person.birth_date.map(|date| date.to_string()),
        Some("1990-01-02".to_owned())
    );

    for x in [10, 20, 30] {
        ok(face::create_asset_face(
            &pool,
            &FaceInsert {
                asset_id: asset,
                person_group_id: Some(person_group.id),
                image_width: 100,
                image_height: 100,
                bounding_box_x1: x,
                bounding_box_x2: x + 5,
                source_type: "manual",
                ..FaceInsert::default()
            },
        )
        .await);
    }
    let faces = ok(face::get_faces(&pool, asset, owner, Some(true)).await);
    assert_eq!(faces.len(), 3);
    assert_eq!(faces[0].face.bounding_box_x1, 10);
    assert_eq!(faces[0].person().map(|p| p.name.as_str()), Some("Alice"));
    assert_eq!(faces[0].face.source_type.as_str(), "manual");
    let face_id = faces[0].face.id;

    let page = ok(person::get_all_for_user(
        &pool,
        &PersonSearchOptions {
            user_id: owner,
            take: 10,
            name: Some("alice".to_owned()),
            closest_person_id: Some(person_group.id),
            shared_by_id: Some(owner),
            ..PersonSearchOptions::default()
        },
    )
    .await);
    assert_eq!((page.total, page.hidden), (0, 0));
    let page = ok(person::get_all_for_user(
        &pool,
        &PersonSearchOptions {
            user_id: owner,
            take: 10,
            closest_face_asset_id: Some(face_id),
            ..PersonSearchOptions::default()
        },
    )
    .await);
    assert_eq!(page.total, 1);
    assert_eq!(page.people.0[0].face_count, Some(3));
    assert_eq!(
        ok(person::get_statistics(&pool, person_group.id, owner, &[other]).await),
        1
    );

    let updated = ok(person::update(
        &pool,
        &PersonUpdate {
            face_asset_id: Some(face_id),
            is_hidden: Some(true),
            birth_date: Some(None),
            ..PersonUpdate::new(owner, person_group.id)
        },
    )
    .await);
    assert!(updated.person.is_hidden);
    assert_eq!(updated.person.birth_date, None);
    assert!(ok(face::get_for_feature_face_update(&pool, person_group.id, asset).await).is_some());
    assert!(ok(face::get_random_face(&pool, person_group.id).await).is_some());
    assert!(ok(face::get_face_by_id(&pool, face_id, owner).await).is_some());
    assert_eq!(
        ok(face::get_faces_by_ids(&pool, &[(asset, person_group.id)], owner).await).len(),
        3
    );
    let recognition = ok(face::get_face_for_facial_recognition_job(&pool, face_id).await);
    assert_eq!(
        recognition
            .and_then(|row| row.asset)
            .map(|asset| asset.0.owner_id),
        Some(owner)
    );

    let shared = ok(users::create_all(
        &pool,
        &[PersonUserInsert {
            person_group_id: person_group.id,
            shared_by_id: owner,
            shared_with_id: other,
            role: "write".to_owned(),
        }],
    )
    .await);
    assert_eq!(shared.len(), 1);
    assert_eq!(
        ok(users::create_all_for_owner(&pool, owner, &[other], "admin").await).len(),
        1
    );
    let search = ok(users::search_people_users(
        &pool,
        other,
        &PeopleUsersSearch {
            direction: Some(SharingDirection::SharedWith),
            role: Some("admin".to_owned()),
            ..PeopleUsersSearch::default()
        },
    )
    .await);
    assert_eq!(search.len(), 1);
    assert_eq!(search[0].shared_by.0.id, owner);
    ok(
        person::update_for_writable_owners(&pool, other, person_group.id, Some("Alicia"), None)
            .await,
    );
    let fetched = ok(person::get_by_group_id(&pool, owner, person_group.id).await);
    let fetched = fetched.map(|row| (row.person.name, row.sharing.shared_with.0.len()));
    assert_eq!(fetched, Some(("Alicia".to_owned(), 1)));
    ok(users::delete_all(
        &pool,
        owner,
        &[PersonUserKey {
            person_id: person_group.id,
            shared_with_id: other,
        }],
    )
    .await);

    let target = ok(person::create_group(&pool, owner).await);
    ok(person::create(
        &pool,
        &PersonCreate {
            owner_id: owner,
            person_group_id: target.id,
            ..PersonCreate::default()
        },
    )
    .await);
    assert_eq!(ok(face::reassign_face(&pool, face_id, target.id).await), 1);
    let moved = ok(face::reassign_faces(
        &pool,
        &ReassignFaces {
            old_person_group_id: Some(person_group.id),
            owner_id: Some(owner),
            new_person_group_id: target.id,
            ..ReassignFaces::default()
        },
    )
    .await);
    assert_eq!(moved, 2);
    assert_eq!(
        ok(person::get_for_merge_person(&pool, &[target.id]).await).len(),
        1
    );
    let deleted = ok(person::delete(&pool, &[person_group.id], Some(owner)).await);
    assert_eq!(deleted.len(), 1);
    let deleted = ok(person::delete(&pool, &[person_group.id], None).await);
    assert_eq!(deleted.len(), 1);
    assert_eq!(ok(person::delete_empty_groups(&pool).await), 1);
    assert!(ok(person::get_all_without_faces(&pool).await).is_empty());

    let third = ok(person::create_group(&pool, other).await);
    ok(person::create(
        &pool,
        &PersonCreate {
            owner_id: other,
            person_group_id: third.id,
            ..PersonCreate::default()
        },
    )
    .await);
    let regrouped = ok(person::update_group_id(&pool, other, third.id, target.id).await);
    assert_eq!(regrouped.person_group_id, target.id);

    ok(face::soft_delete_asset_faces(&pool, face_id).await);
    assert!(ok(face::get_face_by_id(&pool, face_id, owner).await).is_none());
    ok(face::delete_asset_face(&pool, face_id).await);

    let new_cluster = ok(cluster_group::create(&pool).await);
    assert!(ok(
        cluster_group::has_other_members(&pool, group, owner).await
    ));
    let request = ok(cluster_group::create_request(&pool, new_cluster, owner).await);
    let request = request.map(|row| (row.is_inserted, row.request.id));
    let Some((true, request_id)) = request else {
        panic!("request not inserted: {request:?}");
    };
    let duplicate = ok(cluster_group::create_request(&pool, new_cluster, owner).await);
    assert_eq!(duplicate.map(|row| row.is_inserted), Some(false));
    assert_eq!(
        ok(cluster_group::search_requests(&pool, Some(owner), Some(new_cluster)).await).len(),
        1
    );
    assert!(ok(cluster_group::get_request(&pool, request_id).await).is_some());
    ok(person::reassign_cluster(&pool, other, new_cluster).await);
    ok(cluster_group::set_user_cluster_group_id(&pool, other, new_cluster).await);
    assert_eq!(
        ok(cluster_group::get_user_cluster_group_id(&pool, other).await),
        Some(new_cluster)
    );
    let members = ok(cluster_group::get_users(&pool, group, owner).await);
    assert_eq!(members.len(), 1);
    let other_groups: Vec<Uuid> = ok(sqlx::query_scalar(
        r#"select "personGroupId" from "person" where "ownerId" = $1"#,
    )
    .bind(other)
    .fetch_all(&pool)
    .await);
    assert_eq!(other_groups.len(), 1);
    assert_ne!(other_groups[0], target.id);
    ok(cluster_group::delete_request(&pool, request_id).await);
    let notification = ok(cluster_group::create_notification(
        &pool,
        &cluster_group::NotificationInsert {
            user_id: owner,
            notification_type: "ClusterGroupRequest".to_owned(),
            level: "info".to_owned(),
            title: "Cluster Group Request".to_owned(),
            description: "x".to_owned(),
            data: "{}".to_owned(),
        },
    )
    .await);
    assert_eq!(
        notification.data,
        Some(serde_json::Value::String("{}".to_owned()))
    );
    assert_eq!(ok(person::delete_orphaned_cluster_groups(&pool).await), 0);
    ok(person::delete_groups(&pool, &[third.id]).await);

    drop_database(&admin_url, &name, pool).await;
}
