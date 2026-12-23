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

async fn insert_checkpoint(
    t: &SyncTest,
    session_id: &str,
    kind: &str,
    update_id: &str,
    created_days_ago: i64,
) {
    t.exec(&format!(
        "insert into \"session_sync_checkpoint\" (\"type\", \"sessionId\", \"ack\", \"createdAt\") values ('{kind}', '{session_id}', '{kind}|{update_id}', now() - interval '{created_days_ago} days') on conflict (\"sessionId\", \"type\") do update set \"ack\" = excluded.\"ack\""
    ))
    .await;
}

async fn v7(t: &SyncTest, days_ago: i64) -> String {
    let row = t
        .query_one(&format!(
            "select immich_uuid_v7(now() - interval '{days_ago} days')::text as \"id\""
        ))
        .await;
    row["id"].as_str().unwrap_or_default().to_owned()
}

fn reset_response() -> Vec<serde_json::Value> {
    vec![json!({ "type": "SyncResetV1", "data": {}, "ack": "SyncResetV1|reset" })]
}

#[tokio::test]
async fn should_send_back_a_reset_if_an_unfinished_sync_has_an_old_checkpoint() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _, session) = t.new_sync_auth_user().await;
    let update_id = v7(&t, 0).await;
    insert_checkpoint(&t, id(&session), "UserV1", &update_id, 60).await;
    insert_checkpoint(&t, id(&session), "AssetV2", &update_id, 0).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(&response, &reset_response());
    t.finish().await;
}

#[tokio::test]
async fn should_send_back_a_reset_if_the_old_checkpoint_of_an_unfinished_sync_was_acked_again() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _, session) = t.new_sync_auth_user().await;
    let update_id = v7(&t, 0).await;
    insert_checkpoint(&t, id(&session), "AssetV2", &update_id, 60).await;
    t.set_acks(&auth, vec![format!("AssetV2|{update_id}")])
        .await
        .expect("set acks");

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(&response, &reset_response());
    t.finish().await;
}

#[tokio::test]
async fn should_not_send_back_a_reset_if_an_unfinished_sync_is_recent() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _, session) = t.new_sync_auth_user().await;
    let update_id = v7(&t, 0).await;
    insert_checkpoint(&t, id(&session), "AssetV2", &update_id, 7).await;

    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_not_send_back_a_reset_for_old_checkpoints_if_the_last_complete_sync_is_recent() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _, session) = t.new_sync_auth_user().await;
    let update_id = v7(&t, 7).await;
    insert_checkpoint(&t, id(&session), "AssetV2", &update_id, 60).await;
    insert_checkpoint(&t, id(&session), "SyncCompleteV1", &update_id, 60).await;

    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}
