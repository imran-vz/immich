use immich_openapi::{SyncEntityType, SyncRequestType};
use serde_json::json;

use crate::common::{ANY, SyncTest, assert_matches, id, of_type};

const TYPES: &[SyncRequestType] = &[SyncRequestType::MemoryToAssetsV1];

async fn remove_asset_ids(t: &SyncTest, memory_id: &str, asset_ids: &[&str]) {
    let ids: Vec<String> = asset_ids
        .iter()
        .map(|asset_id| format!("'{asset_id}'"))
        .collect();
    t.exec(&format!(
        "delete from \"memory_asset\" where \"memoriesId\" = '{memory_id}' and \"assetId\" in ({})",
        ids.join(", ")
    ))
    .await;
}

#[tokio::test]
async fn should_detect_and_sync_a_memory_to_asset_relation() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    let memory = t.new_memory(json!({ "ownerId": id(&user) })).await;
    t.new_memory_asset(id(&memory), id(&asset)).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": { "memoryId": id(&memory), "assetId": id(&asset) },
                "type": "MemoryToAssetV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_detect_and_sync_a_deleted_memory_to_asset_relation() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    let memory = t.new_memory(json!({ "ownerId": id(&user) })).await;
    t.new_memory_asset(id(&memory), id(&asset)).await;
    remove_asset_ids(&t, id(&memory), &[id(&asset)]).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": { "assetId": id(&asset), "memoryId": id(&memory) },
                "type": "MemoryToAssetDeleteV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_not_sync_a_memory_to_asset_relation_or_delete_for_an_unrelated_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _, _) = t.new_sync_auth_user().await;
    let (auth2, user2, _) = t.new_sync_auth_user().await;
    let asset = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    let memory = t.new_memory(json!({ "ownerId": id(&user2) })).await;
    t.new_memory_asset(id(&memory), id(&asset)).await;

    assert_matches(
        &t.sync_stream(&auth2, TYPES).await,
        &[
            of_type(SyncEntityType::MemoryToAssetV1),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.assert_sync_is_complete(&auth, TYPES).await;

    remove_asset_ids(&t, id(&memory), &[id(&asset)]).await;

    assert_matches(
        &t.sync_stream(&auth2, TYPES).await,
        &[
            of_type(SyncEntityType::MemoryToAssetDeleteV1),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}
