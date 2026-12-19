use immich_openapi::{SyncEntityType, SyncRequestType};
use serde_json::json;

use crate::common::{ANY, SyncTest, assert_matches, contains, id, iso, of_type, partial};

const TYPES: &[SyncRequestType] = &[SyncRequestType::PartnerStacksV1];

async fn sleep_ms(ms: u64) {
    tokio::time::sleep(std::time::Duration::from_millis(ms)).await;
}

async fn delete_stack(t: &SyncTest, stack_id: &str) {
    t.exec(&format!(
        "delete from \"stack\" where \"id\" = '{stack_id}'"
    ))
    .await;
}

#[tokio::test]
async fn should_detect_and_sync_the_first_partner_stack() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    t.new_partner(id(&user2), id(&user)).await;
    let asset = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    let stack = t.new_stack(id(&user2), &[id(&asset)]).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": {
                    "id": id(&stack),
                    "ownerId": stack["ownerId"],
                    "createdAt": iso(&stack["createdAt"]),
                    "updatedAt": iso(&stack["updatedAt"]),
                    "primaryAssetId": id(&asset),
                },
                "type": "PartnerStackV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_detect_and_sync_a_deleted_partner_stack() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    t.new_partner(id(&user2), id(&user)).await;
    let asset = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    let stack = t.new_stack(id(&user2), &[id(&asset)]).await;
    delete_stack(&t, id(&stack)).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": contains("PartnerStackDeleteV1"),
                "data": { "stackId": id(&stack) },
                "type": "PartnerStackDeleteV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_not_sync_a_deleted_partner_stack_due_to_a_user_delete() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    t.new_partner(id(&user2), id(&user)).await;
    let asset = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    t.new_stack(id(&user2), &[id(&asset)]).await;
    t.exec(&format!(
        "delete from \"user\" where \"id\" = '{}'",
        id(&user2)
    ))
    .await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_not_sync_a_deleted_partner_stack_due_to_a_partner_delete_unshare() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let asset = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    t.new_stack(id(&user2), &[id(&asset)]).await;
    t.new_partner(id(&user2), id(&user)).await;
    assert_matches(
        &t.sync_stream(&auth, TYPES).await,
        &[
            of_type(SyncEntityType::PartnerStackV1),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.exec(&format!(
        "delete from \"partner\" where \"sharedWithId\" = '{}' and \"sharedById\" = '{}'",
        id(&user),
        id(&user2)
    ))
    .await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_not_sync_a_stack_or_stack_delete_for_own_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    let stack = t.new_stack(id(&user), &[id(&asset)]).await;
    t.new_partner(id(&user2), id(&user)).await;
    assert_matches(
        &t.sync_stream(&auth, &[SyncRequestType::StacksV1]).await,
        &[
            of_type(SyncEntityType::StackV1),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.assert_sync_is_complete(&auth, TYPES).await;
    delete_stack(&t, id(&stack)).await;
    assert_matches(
        &t.sync_stream(&auth, &[SyncRequestType::StacksV1]).await,
        &[
            of_type(SyncEntityType::StackDeleteV1),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_not_sync_a_stack_or_stack_delete_for_unrelated_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let session = t.new_session(id(&user2)).await;
    let asset = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    let stack = t.new_stack(id(&user2), &[id(&asset)]).await;
    let auth2 = SyncTest::auth_for(&user2, Some(&session));

    assert_matches(
        &t.sync_stream(&auth2, &[SyncRequestType::StacksV1]).await,
        &[
            of_type(SyncEntityType::StackV1),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.assert_sync_is_complete(&auth, TYPES).await;

    delete_stack(&t, id(&stack)).await;

    assert_matches(
        &t.sync_stream(&auth2, &[SyncRequestType::StacksV1]).await,
        &[
            of_type(SyncEntityType::StackDeleteV1),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_backfill_partner_stacks_when_a_partner_shared_their_library_with_you() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let user3 = t.new_user(json!({})).await;
    let asset3 = t.new_asset(json!({ "ownerId": id(&user3) })).await;
    let stack3 = t.new_stack(id(&user3), &[id(&asset3)]).await;
    sleep_ms(2).await;
    let asset2 = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    let stack2 = t.new_stack(id(&user2), &[id(&asset2)]).await;
    t.new_partner(id(&user2), id(&user)).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": contains("PartnerStackV1"),
                "data": partial(json!({ "id": id(&stack2) })),
                "type": "PartnerStackV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.sync_ack_all(&auth, &response).await;
    t.new_partner(id(&user3), id(&user)).await;

    let new_response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &new_response,
        &[
            json!({
                "ack": contains(SyncEntityType::PartnerStackBackfillV1.as_str()),
                "data": partial(json!({ "id": id(&stack3) })),
                "type": "PartnerStackBackfillV1",
            }),
            json!({
                "ack": contains(SyncEntityType::PartnerStackBackfillV1.as_str()),
                "data": {},
                "type": "SyncAckV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &new_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_only_backfill_partner_stacks_created_prior_to_the_current_partner_stack_checkpoint()
{
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let user3 = t.new_user(json!({})).await;
    let asset3 = t.new_asset(json!({ "ownerId": id(&user3) })).await;
    let stack3 = t.new_stack(id(&user3), &[id(&asset3)]).await;
    sleep_ms(2).await;
    let asset2 = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    let stack2 = t.new_stack(id(&user2), &[id(&asset2)]).await;
    sleep_ms(2).await;
    let asset4 = t.new_asset(json!({ "ownerId": id(&user3) })).await;
    let stack4 = t.new_stack(id(&user3), &[id(&asset4)]).await;
    t.new_partner(id(&user2), id(&user)).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": contains(SyncEntityType::PartnerStackV1.as_str()),
                "data": partial(json!({ "id": id(&stack2) })),
                "type": "PartnerStackV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.sync_ack_all(&auth, &response).await;

    t.new_partner(id(&user3), id(&user)).await;
    let new_response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &new_response,
        &[
            json!({
                "ack": ANY,
                "data": partial(json!({ "id": id(&stack3) })),
                "type": "PartnerStackBackfillV1",
            }),
            json!({
                "ack": contains(SyncEntityType::PartnerStackBackfillV1.as_str()),
                "data": {},
                "type": "SyncAckV1",
            }),
            json!({
                "ack": ANY,
                "data": partial(json!({ "id": id(&stack4) })),
                "type": "PartnerStackV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &new_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}
