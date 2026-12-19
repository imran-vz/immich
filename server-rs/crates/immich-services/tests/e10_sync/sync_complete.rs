use immich_openapi::SyncRequestType;
use serde_json::json;

use crate::common::{SyncTest, assert_matches, id};

const TYPES: &[SyncRequestType] = &[SyncRequestType::AssetsV2];

async fn upsert_complete_checkpoint(t: &SyncTest, session_id: &str, days_ago: i64) {
    t.exec(&format!(
        "insert into \"session_sync_checkpoint\" (\"type\", \"sessionId\", \"ack\") values ('SyncCompleteV1', '{session_id}', 'SyncCompleteV1|' || immich_uuid_v7(now() - interval '{days_ago} days')) on conflict (\"sessionId\", \"type\") do update set \"ack\" = excluded.\"ack\""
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
async fn should_detect_an_old_checkpoint_and_send_back_a_reset() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _, session) = t.new_sync_auth_user().await;
    upsert_complete_checkpoint(&t, id(&session), 60).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[json!({ "type": "SyncResetV1", "data": {}, "ack": "SyncResetV1|reset" })],
    );
    t.finish().await;
}

#[tokio::test]
async fn should_not_send_back_a_reset_if_the_checkpoint_is_recent() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _, session) = t.new_sync_auth_user().await;
    upsert_complete_checkpoint(&t, id(&session), 7).await;

    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}
