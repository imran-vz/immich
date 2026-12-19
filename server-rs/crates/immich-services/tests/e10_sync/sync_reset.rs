use immich_openapi::{SyncEntityType, SyncRequestType};
use serde_json::{Value, json};

use crate::common::{SyncTest, assert_matches, id, of_type};

const TYPES: &[SyncRequestType] = &[SyncRequestType::AssetsV2];

fn reset() -> Value {
    json!({ "type": "SyncResetV1", "data": {}, "ack": "SyncResetV1|reset" })
}

async fn set_pending_sync_reset(t: &SyncTest, session: &Value) {
    t.exec(&format!(
        "update \"session\" set \"isPendingSyncReset\" = true where \"session\".\"id\" = '{}'",
        id(session)
    ))
    .await;
}

#[tokio::test]
async fn should_work() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _, _) = t.new_sync_auth_user().await;

    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_detect_a_pending_sync_reset() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _, session) = t.new_sync_auth_user().await;
    set_pending_sync_reset(&t, &session).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(&response, &[reset()]);
    t.finish().await;
}

#[tokio::test]
async fn should_not_send_other_dtos_when_a_reset_is_pending() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, session) = t.new_sync_auth_user().await;
    t.new_asset(json!({ "ownerId": id(&user) })).await;

    assert_matches(
        &t.sync_stream(&auth, TYPES).await,
        &[
            of_type(SyncEntityType::AssetV2),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    set_pending_sync_reset(&t, &session).await;

    assert_matches(&t.sync_stream(&auth, TYPES).await, &[reset()]);
    t.finish().await;
}

#[tokio::test]
async fn should_allow_resetting_a_pending_reset_when_requesting_changes() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, session) = t.new_sync_auth_user().await;
    t.new_asset(json!({ "ownerId": id(&user) })).await;
    set_pending_sync_reset(&t, &session).await;

    assert_matches(
        &t.sync_stream_with(&auth, TYPES, Some(true)).await,
        &[
            of_type(SyncEntityType::AssetV2),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.finish().await;
}

#[tokio::test]
async fn should_reset_the_sync_progress() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, session) = t.new_sync_auth_user().await;
    t.new_asset(json!({ "ownerId": id(&user) })).await;

    let response = t.sync_stream(&auth, TYPES).await;
    t.sync_ack_all(&auth, &response).await;

    set_pending_sync_reset(&t, &session).await;

    let reset_response = t.sync_stream(&auth, TYPES).await;
    t.sync_ack_all(&auth, &reset_response).await;

    let post_reset_response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &post_reset_response,
        &[
            of_type(SyncEntityType::AssetV2),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.finish().await;
}
