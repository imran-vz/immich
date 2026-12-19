use immich_openapi::{SyncEntityType, SyncRequestType};
use serde_json::json;

use crate::common::{ANY, SyncTest, assert_matches, id, iso, of_type, partial};

const TYPES: &[SyncRequestType] = &[SyncRequestType::AuthUsersV2];

#[tokio::test]
async fn should_detect_and_sync_the_first_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": {
                    "id": id(&user),
                    "isAdmin": user["isAdmin"],
                    "deletedAt": user["deletedAt"],
                    "name": user["name"],
                    "avatarColor": user["avatarColor"],
                    "email": user["email"],
                    "pinCode": user["pinCode"],
                    "hasProfileImage": false,
                    "profileChangedAt": iso(&user["profileChangedAt"]),
                    "oauthId": user["oauthId"],
                    "quotaSizeInBytes": user["quotaSizeInBytes"],
                    "quotaUsageInBytes": user["quotaUsageInBytes"],
                    "storageLabel": user["storageLabel"],
                },
                "type": "AuthUserV2",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_sync_a_change_and_then_another_change_to_that_same_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": partial(json!({ "id": id(&user), "isAdmin": false })),
                "type": "AuthUserV2",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;

    t.exec(&format!(
        "update \"user\" set \"isAdmin\" = true where \"user\".\"id\" = '{}' and \"user\".\"deletedAt\" is null",
        id(&user)
    ))
    .await;

    let new_response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &new_response,
        &[
            json!({
                "ack": ANY,
                "data": partial(json!({ "id": id(&user), "isAdmin": true })),
                "type": "AuthUserV2",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.finish().await;
}

#[tokio::test]
async fn should_only_sync_the_auth_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    t.new_user(json!({})).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": partial(json!({ "id": id(&user), "isAdmin": false })),
                "type": "AuthUserV2",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.finish().await;
}
