use immich_openapi::{SyncEntityType, SyncRequestType};
use serde_json::{Value, json};

use crate::common::{ANY, SyncTest, assert_matches, id, of_type};

const TYPES: &[SyncRequestType] = &[SyncRequestType::AssetMetadataV1];
const MOBILE_APP: &str = "mobile-app";

async fn upsert_metadata(t: &SyncTest, asset_id: &str, key: &str, value: Value) {
    let value = value.to_string().replace('\'', "''");
    t.exec(&format!(
        "insert into \"asset_metadata\" (\"assetId\", \"key\", \"value\") values ('{asset_id}', '{key}', '{value}'::jsonb) on conflict (\"assetId\", \"key\") do update set \"key\" = excluded.\"key\", \"value\" = excluded.\"value\""
    ))
    .await;
}

fn metadata(asset_id: &str, value: Value) -> Value {
    json!({
        "ack": ANY,
        "data": { "key": MOBILE_APP, "assetId": asset_id, "value": value },
        "type": "AssetMetadataV1",
    })
}

#[tokio::test]
async fn should_detect_and_sync_new_asset_metadata() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    upsert_metadata(&t, id(&asset), MOBILE_APP, json!({ "iCloudId": "abc123" })).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            metadata(id(&asset), json!({ "iCloudId": "abc123" })),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_update_asset_metadata() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    upsert_metadata(&t, id(&asset), MOBILE_APP, json!({ "iCloudId": "abc123" })).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            metadata(id(&asset), json!({ "iCloudId": "abc123" })),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;

    upsert_metadata(&t, id(&asset), MOBILE_APP, json!({ "iCloudId": "abc456" })).await;

    let updated_response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &updated_response,
        &[
            metadata(id(&asset), json!({ "iCloudId": "abc456" })),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &updated_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_delete_and_sync_asset_metadata() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    upsert_metadata(&t, id(&asset), MOBILE_APP, json!({ "iCloudId": "abc123" })).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            metadata(id(&asset), json!({ "iCloudId": "abc123" })),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;

    t.exec(&format!(
        "delete from \"asset_metadata\" where \"assetId\" = '{}' and \"key\" = '{MOBILE_APP}'",
        id(&asset)
    ))
    .await;

    assert_matches(
        &t.sync_stream(&auth, TYPES).await,
        &[
            json!({
                "ack": ANY,
                "data": { "assetId": id(&asset), "key": MOBILE_APP },
                "type": "AssetMetadataDeleteV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.finish().await;
}
