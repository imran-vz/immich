use immich_openapi::{SyncEntityType, SyncRequestType};
use serde_json::{Value, json};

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
