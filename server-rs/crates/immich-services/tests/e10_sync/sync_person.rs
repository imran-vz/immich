use immich_db::repos::person as person_repo;
use immich_openapi::{SyncEntityType, SyncRequestType};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::common::{ANY, SyncTest, assert_matches, id, of_type, partial};

const TYPES: &[SyncRequestType] = &[SyncRequestType::PeopleV1];

fn group_id(person: &Value) -> &str {
    person["personGroupId"].as_str().unwrap_or_default()
}

async fn delete_people(t: &SyncTest, person_group_ids: &[&str], owner_id: &str) {
    let ids: Vec<String> = person_group_ids
        .iter()
        .map(|group| format!("'{group}'"))
        .collect();
    t.exec(&format!(
        "delete from \"person\" where \"ownerId\" = '{owner_id}' and \"person\".\"personGroupId\" in ({})",
        ids.join(", ")
    ))
    .await;
}

#[tokio::test]
async fn should_detect_and_sync_the_first_person() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let person = t.new_person(id(&user), json!({})).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": partial(json!({
                    "id": group_id(&person),
                    "name": person["name"],
                    "isHidden": person["isHidden"],
                    "birthDate": person["birthDate"],
                    "faceAssetId": person["faceAssetId"],
                    "isFavorite": person["isFavorite"],
                    "ownerId": id(&user),
                    "color": person["color"],
                })),
                "type": "PersonV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_detect_and_sync_a_deleted_person() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let person = t.new_person(id(&user), json!({})).await;
    delete_people(
        &t,
        &[group_id(&person)],
        person["ownerId"].as_str().unwrap_or_default(),
    )
    .await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": { "personId": group_id(&person) },
                "type": "PersonDeleteV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_not_sync_a_person_or_person_delete_for_an_unrelated_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let session = t.new_session(id(&user2)).await;
    let person = t.new_person(id(&user2), json!({})).await;
    let auth2 = SyncTest::auth_for(&user2, Some(&session));

    assert_matches(
        &t.sync_stream(&auth2, TYPES).await,
        &[
            of_type(SyncEntityType::PersonV1),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.assert_sync_is_complete(&auth, TYPES).await;

    delete_people(
        &t,
        &[group_id(&person)],
        person["ownerId"].as_str().unwrap_or_default(),
    )
    .await;

    assert_matches(
        &t.sync_stream(&auth2, TYPES).await,
        &[
            of_type(SyncEntityType::PersonDeleteV1),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

fn uuid(value: &str) -> Uuid {
    Uuid::parse_str(value).expect("uuid")
}

async fn update_group_id(t: &SyncTest, owner_id: &str, old_group_id: &str, new_group_id: &str) {
    person_repo::update_group_id(
        &t.ctx.db.api,
        uuid(owner_id),
        uuid(old_group_id),
        uuid(new_group_id),
    )
    .await
    .expect("update group id");
}

fn person_line(group_id: &str) -> Value {
    partial(json!({ "data": partial(json!({ "id": group_id })), "type": "PersonV1" }))
}

fn person_delete_line(group_id: &str) -> Value {
    json!({ "ack": ANY, "data": { "personId": group_id }, "type": "PersonDeleteV1" })
}

#[tokio::test]
async fn should_sync_a_delete_for_the_old_id_when_a_person_moves_to_another_group() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t
        .new_user(json!({ "clusterGroupId": user["clusterGroupId"] }))
        .await;
    let session = t.new_session(id(&user2)).await;
    let auth2 = SyncTest::auth_for(&user2, Some(&session));
    let person = t.new_person(id(&user), json!({})).await;
    t.new_person(id(&user2), json!({ "personGroupId": group_id(&person) }))
        .await;
    let new_group_id = t.new_person_group(id(&user)).await;

    let response = t.sync_stream(&auth, TYPES).await;
    t.sync_ack_all(&auth, &response).await;
    let response = t.sync_stream(&auth2, TYPES).await;
    t.sync_ack_all(&auth2, &response).await;

    update_group_id(&t, id(&user), group_id(&person), &new_group_id).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            person_delete_line(group_id(&person)),
            person_line(&new_group_id),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.assert_sync_is_complete(&auth2, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_sync_a_person_that_moved_back_to_its_old_group_after_the_deletes() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let person = t.new_person(id(&user), json!({})).await;
    let other_group_id = t.new_person_group(id(&user)).await;

    let response = t.sync_stream(&auth, TYPES).await;
    t.sync_ack_all(&auth, &response).await;

    update_group_id(&t, id(&user), group_id(&person), &other_group_id).await;
    update_group_id(&t, id(&user), &other_group_id, group_id(&person)).await;

    assert_matches(
        &t.sync_stream(&auth, TYPES).await,
        &[
            of_type(SyncEntityType::PersonDeleteV1),
            of_type(SyncEntityType::PersonDeleteV1),
            person_line(group_id(&person)),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.finish().await;
}

#[tokio::test]
async fn should_only_sync_a_delete_for_a_shared_person_to_the_user_who_changes_cluster_group() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t
        .new_user(json!({ "clusterGroupId": user["clusterGroupId"] }))
        .await;
    let session = t.new_session(id(&user2)).await;
    let auth2 = SyncTest::auth_for(&user2, Some(&session));
    let person = t.new_person(id(&user), json!({})).await;
    t.new_person(id(&user2), json!({ "personGroupId": group_id(&person) }))
        .await;
    let unshared = t.new_person(id(&user), json!({})).await;

    let response = t.sync_stream(&auth, TYPES).await;
    t.sync_ack_all(&auth, &response).await;
    let response = t.sync_stream(&auth2, TYPES).await;
    t.sync_ack_all(&auth2, &response).await;

    let new_cluster_id = t.new_cluster_group().await;
    person_repo::reassign_cluster(&t.ctx.db.api, uuid(id(&user)), uuid(&new_cluster_id))
        .await
        .expect("reassign cluster");

    let people = t
        .query(&format!(
            "select \"personGroupId\" from \"person\" where \"ownerId\" = '{}'",
            id(&user)
        ))
        .await;
    let moved = people
        .iter()
        .map(group_id)
        .find(|group| *group != group_id(&unshared))
        .expect("moved person")
        .to_owned();
    assert_ne!(moved, group_id(&person));

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            person_delete_line(group_id(&person)),
            person_line(&moved),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.assert_sync_is_complete(&auth2, TYPES).await;
    t.finish().await;
}
