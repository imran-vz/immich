use immich_openapi::{SyncEntityType, SyncRequestType};
use serde_json::json;

use crate::common::{ANY, SyncTest, assert_matches, id, of_type, partial};

const TYPES: &[SyncRequestType] = &[SyncRequestType::MemoriesV1];

async fn delete_memory(t: &SyncTest, memory_id: &str) {
    t.exec(&format!(
        "delete from \"memory\" where \"id\" = '{memory_id}'"
    ))
    .await;
}

#[tokio::test]
async fn should_detect_and_sync_the_first_memory_with_the_right_properties() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user1, _) = t.new_sync_auth_user().await;
    let memory = t.new_memory(json!({ "ownerId": id(&user1) })).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": {
                    "id": id(&memory),
                    "createdAt": ANY,
                    "updatedAt": ANY,
                    "deletedAt": memory["deletedAt"],
                    "type": memory["type"],
                    "data": memory["data"],
                    "hideAt": memory["hideAt"],
                    "showAt": memory["showAt"],
                    "seenAt": memory["seenAt"],
                    "memoryAt": ANY,
                    "isSaved": memory["isSaved"],
                    "ownerId": memory["ownerId"],
                },
                "type": "MemoryV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_detect_and_sync_a_deleted_memory() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let memory = t.new_memory(json!({ "ownerId": id(&user) })).await;
    delete_memory(&t, id(&memory)).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            json!({ "ack": ANY, "data": { "memoryId": id(&memory) }, "type": "MemoryDeleteV1" }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_sync_a_memory_and_then_an_update_to_that_same_memory() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let memory = t.new_memory(json!({ "ownerId": id(&user) })).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            json!({ "ack": ANY, "data": partial(json!({ "id": id(&memory) })), "type": "MemoryV1" }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.exec(&format!(
        "update \"memory\" set \"seenAt\" = now() where \"id\" = '{}'",
        id(&memory)
    ))
    .await;
    let new_response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &new_response,
        &[
            json!({ "ack": ANY, "data": partial(json!({ "id": id(&memory) })), "type": "MemoryV1" }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &new_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_not_sync_a_memory_or_a_memory_delete_for_an_unrelated_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let memory = t.new_memory(json!({ "ownerId": id(&user2) })).await;

    t.assert_sync_is_complete(&auth, TYPES).await;
    delete_memory(&t, id(&memory)).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}
