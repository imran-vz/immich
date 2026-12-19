use immich_openapi::SyncRequestType;
use serde_json::json;

use crate::common::{ANY, SyncTest, assert_sync_response, id, iso, now_iso, partial};

const TYPES: &[SyncRequestType] = &[SyncRequestType::UsersV1];

#[tokio::test]
async fn should_detect_and_sync_the_first_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, auth_user, _) = t.new_sync_auth_user().await;

    let user = t
        .query_one(&format!(
            "select * from \"user\" where \"id\" = '{}' and \"deletedAt\" is null",
            id(&auth_user)
        ))
        .await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_sync_response(
        &response,
        &[json!({
            "ack": ANY,
            "data": {
                "deletedAt": user["deletedAt"],
                "email": user["email"],
                "hasProfileImage": user["profileImagePath"] != json!(""),
                "id": id(&user),
                "name": user["name"],
                "avatarColor": user["avatarColor"],
                "profileChangedAt": iso(&user["profileChangedAt"]),
            },
            "type": "UserV1",
        })],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_detect_and_sync_a_soft_deleted_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, auth_user, _) = t.new_sync_auth_user().await;
    let deleted = t.new_user(json!({ "deletedAt": now_iso() })).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_sync_response(
        &response,
        &[
            json!({ "ack": ANY, "data": partial(json!({ "id": id(&auth_user) })), "type": "UserV1" }),
            json!({ "ack": ANY, "data": partial(json!({ "id": id(&deleted) })), "type": "UserV1" }),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_detect_and_sync_a_deleted_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, auth_user, _) = t.new_sync_auth_user().await;
    let user = t.new_user(json!({})).await;
    t.exec(&format!(
        "delete from \"user\" where \"id\" = '{}'",
        id(&user)
    ))
    .await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_sync_response(
        &response,
        &[
            json!({ "ack": ANY, "data": { "userId": id(&user) }, "type": "UserDeleteV1" }),
            json!({ "ack": ANY, "data": partial(json!({ "id": id(&auth_user) })), "type": "UserV1" }),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_sync_a_user_and_then_an_update_to_that_same_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_sync_response(
        &response,
        &[json!({ "ack": ANY, "data": partial(json!({ "id": id(&user) })), "type": "UserV1" })],
    );

    t.sync_ack_all(&auth, &response).await;

    t.exec(&format!(
        "update \"user\" set \"name\" = 'new name' where \"user\".\"id\" = '{}' and \"user\".\"deletedAt\" is null",
        id(&user)
    ))
    .await;
    let updated = t
        .query_one(&format!(
            "select \"name\" from \"user\" where \"id\" = '{}'",
            id(&user)
        ))
        .await;

    let new_response = t.sync_stream(&auth, TYPES).await;
    assert_sync_response(
        &new_response,
        &[json!({
            "ack": ANY,
            "data": partial(json!({ "id": id(&user), "name": updated["name"] })),
            "type": "UserV1",
        })],
    );
    t.finish().await;
}
