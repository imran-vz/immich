use immich_openapi::{SyncEntityType, SyncRequestType};
use serde_json::json;

use crate::common::{SyncTest, assert_matches, contains, id, iso, of_type, partial};

const TYPES: &[SyncRequestType] = &[SyncRequestType::StacksV1];

async fn delete_stack(t: &SyncTest, stack_id: &str) {
    t.exec(&format!(
        "delete from \"stack\" where \"id\" = '{stack_id}'"
    ))
    .await;
}

#[tokio::test]
async fn should_detect_and_sync_the_first_stack() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset1 = t.new_asset(json!({ "ownerId": id(&user) })).await;
    let asset2 = t.new_asset(json!({ "ownerId": id(&user) })).await;
    let stack = t.new_stack(id(&user), &[id(&asset1), id(&asset2)]).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": contains("StackV1"),
                "data": {
                    "id": id(&stack),
                    "createdAt": iso(&stack["createdAt"]),
                    "updatedAt": iso(&stack["updatedAt"]),
                    "primaryAssetId": id(&asset1),
                    "ownerId": stack["ownerId"],
                },
                "type": "StackV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_detect_and_sync_a_deleted_stack() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset1 = t.new_asset(json!({ "ownerId": id(&user) })).await;
    let asset2 = t.new_asset(json!({ "ownerId": id(&user) })).await;
    let stack = t.new_stack(id(&user), &[id(&asset1), id(&asset2)]).await;
    delete_stack(&t, id(&stack)).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": contains("StackDeleteV1"),
                "data": { "stackId": id(&stack) },
                "type": "StackDeleteV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_sync_a_stack_and_then_an_update_to_that_same_stack() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset1 = t.new_asset(json!({ "ownerId": id(&user) })).await;
    let asset2 = t.new_asset(json!({ "ownerId": id(&user) })).await;
    let stack = t.new_stack(id(&user), &[id(&asset1), id(&asset2)]).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            of_type(SyncEntityType::StackV1),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.sync_ack_all(&auth, &response).await;

    t.exec(&format!(
        "update \"stack\" set \"primaryAssetId\" = '{}' where \"id\" = '{}'",
        id(&asset2),
        id(&stack)
    ))
    .await;
    let new_response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &new_response,
        &[
            of_type(SyncEntityType::StackV1),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    assert_matches(
        &new_response,
        &[
            json!({
                "ack": contains("StackV1"),
                "data": partial(json!({ "id": id(&stack), "primaryAssetId": id(&asset2) })),
                "type": "StackV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &new_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_not_sync_a_stack_or_stack_delete_for_an_unrelated_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let asset1 = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    let asset2 = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    let stack = t.new_stack(id(&user2), &[id(&asset1), id(&asset2)]).await;

    t.assert_sync_is_complete(&auth, TYPES).await;
    delete_stack(&t, id(&stack)).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}
