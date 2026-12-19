use immich_openapi::SyncRequestType;
use serde_json::json;

use crate::common::{ANY, SyncTest, assert_sync_response, id};

const TYPES: &[SyncRequestType] = &[SyncRequestType::PartnersV1];

async fn remove_partner(t: &SyncTest, shared_by_id: &str, shared_with_id: &str) {
    t.exec(&format!(
        "delete from \"partner\" where \"sharedWithId\" = '{shared_with_id}' and \"sharedById\" = '{shared_by_id}'"
    ))
    .await;
}

#[tokio::test]
async fn should_detect_and_sync_the_first_partner() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user1, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let partner = t.new_partner(id(&user2), id(&user1)).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_sync_response(
        &response,
        &[json!({
            "ack": ANY,
            "data": {
                "inTimeline": partner["inTimeline"],
                "sharedById": partner["sharedById"],
                "sharedWithId": partner["sharedWithId"],
            },
            "type": "PartnerV1",
        })],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_detect_and_sync_a_deleted_partner() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user1, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let partner = t.new_partner(id(&user2), id(&user1)).await;
    remove_partner(&t, id(&user2), id(&user1)).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_sync_response(
        &response,
        &[json!({
            "ack": ANY,
            "data": {
                "sharedById": partner["sharedById"],
                "sharedWithId": partner["sharedWithId"],
            },
            "type": "PartnerDeleteV1",
        })],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_detect_and_sync_a_partner_share_both_to_and_from_another_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user1, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let partner1 = t.new_partner(id(&user2), id(&user1)).await;
    let partner2 = t.new_partner(id(&user1), id(&user2)).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_sync_response(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": {
                    "inTimeline": partner1["inTimeline"],
                    "sharedById": partner1["sharedById"],
                    "sharedWithId": partner1["sharedWithId"],
                },
                "type": "PartnerV1",
            }),
            json!({
                "ack": ANY,
                "data": {
                    "inTimeline": partner2["inTimeline"],
                    "sharedById": partner2["sharedById"],
                    "sharedWithId": partner2["sharedWithId"],
                },
                "type": "PartnerV1",
            }),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_sync_a_partner_and_then_an_update_to_that_same_partner() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user1, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let partner = t.new_partner(id(&user2), id(&user1)).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_sync_response(
        &response,
        &[json!({
            "ack": ANY,
            "data": {
                "inTimeline": partner["inTimeline"],
                "sharedById": partner["sharedById"],
                "sharedWithId": partner["sharedWithId"],
            },
            "type": "PartnerV1",
        })],
    );

    t.sync_ack_all(&auth, &response).await;

    let filter = format!(
        "\"sharedWithId\" = '{}' and \"sharedById\" = '{}'",
        id(&user1),
        id(&user2)
    );
    t.exec(&format!(
        "update \"partner\" set \"inTimeline\" = true where {filter}"
    ))
    .await;
    let updated = t
        .query_one(&format!("select * from \"partner\" where {filter}"))
        .await;

    let new_response = t.sync_stream(&auth, TYPES).await;
    assert_sync_response(
        &new_response,
        &[json!({
            "ack": ANY,
            "data": {
                "inTimeline": updated["inTimeline"],
                "sharedById": updated["sharedById"],
                "sharedWithId": updated["sharedWithId"],
            },
            "type": "PartnerV1",
        })],
    );

    t.sync_ack_all(&auth, &new_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_not_sync_a_partner_or_partner_delete_for_an_unrelated_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let user3 = t.new_user(json!({})).await;
    t.new_partner(id(&user2), id(&user3)).await;

    t.assert_sync_is_complete(&auth, TYPES).await;
    remove_partner(&t, id(&user2), id(&user3)).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_not_sync_a_partner_delete_after_a_user_is_deleted() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user1, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    t.new_partner(id(&user2), id(&user1)).await;
    t.exec(&format!(
        "delete from \"user\" where \"id\" = '{}'",
        id(&user2)
    ))
    .await;

    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}
