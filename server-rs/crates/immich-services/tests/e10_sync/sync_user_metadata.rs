use immich_openapi::{SyncEntityType, SyncRequestType};
use serde_json::{Value, json};

use crate::common::{ANY, SyncTest, assert_matches, id, of_type};

const TYPES: &[SyncRequestType] = &[SyncRequestType::UserMetadataV1];
const ONBOARDING: &str = "onboarding";

async fn upsert_metadata(t: &SyncTest, user_id: &str, key: &str, value: Value) {
    let value = value.to_string().replace('\'', "''");
    t.exec(&format!(
        "insert into \"user_metadata\" (\"userId\", \"key\", \"value\") values ('{user_id}', '{key}', '{value}'::jsonb) on conflict (\"userId\", \"key\") do update set \"key\" = '{key}', \"value\" = '{value}'::jsonb"
    ))
    .await;
}

fn metadata(user_id: &str, value: Value) -> Value {
    json!({
        "ack": ANY,
        "data": { "key": ONBOARDING, "userId": user_id, "value": value },
        "type": "UserMetadataV1",
    })
}

#[tokio::test]
async fn should_detect_and_sync_new_user_metadata() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    upsert_metadata(&t, id(&user), ONBOARDING, json!({ "isOnboarded": true })).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            metadata(id(&user), json!({ "isOnboarded": true })),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_update_user_metadata() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    upsert_metadata(&t, id(&user), ONBOARDING, json!({ "isOnboarded": true })).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            metadata(id(&user), json!({ "isOnboarded": true })),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;

    upsert_metadata(&t, id(&user), ONBOARDING, json!({ "isOnboarded": false })).await;

    let updated_response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &updated_response,
        &[
            metadata(id(&user), json!({ "isOnboarded": false })),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &updated_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_delete_and_sync_user_metadata() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    upsert_metadata(&t, id(&user), ONBOARDING, json!({ "isOnboarded": true })).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            metadata(id(&user), json!({ "isOnboarded": true })),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;

    t.exec(&format!(
        "delete from \"user_metadata\" where \"userId\" = '{}' and \"key\" = '{ONBOARDING}'",
        id(&user)
    ))
    .await;

    assert_matches(
        &t.sync_stream(&auth, TYPES).await,
        &[
            json!({
                "ack": ANY,
                "data": { "userId": id(&user), "key": ONBOARDING },
                "type": "UserMetadataDeleteV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.finish().await;
}
