use immich_openapi::{SyncEntityType, SyncRequestType};
use immich_services::sync::SyncAckItem;
use serde_json::json;

use crate::common::{SyncTest, id, of_type};

const ASSET_COUNT: usize = 100;
const TYPES: &[SyncRequestType] = &[SyncRequestType::AssetsV2];

async fn setup() -> Option<(SyncTest, immich_services::Auth, serde_json::Value)> {
    let t = SyncTest::new().await?;
    let (auth, user, _) = t.new_sync_auth_user().await;
    for _ in 0..ASSET_COUNT {
        t.new_asset(json!({ "ownerId": id(&user) })).await;
    }
    Some((t, auth, user))
}

#[tokio::test]
async fn should_stop_streaming_when_the_client_disconnects_mid_stream() {
    let Some((t, auth, _)) = setup().await else {
        return;
    };

    let lines = t.sync_stream_limited(&auth, TYPES, 5).await;

    assert_eq!(lines.len(), 5);
    assert!(lines.len() < ASSET_COUNT);
    t.finish().await;
}

#[tokio::test]
async fn should_release_the_database_connection_when_the_client_disconnects() {
    let Some((t, auth, _)) = setup().await else {
        return;
    };

    for _ in 0..12 {
        t.sync_stream_limited(&auth, TYPES, 5).await;
    }

    let response = t.sync_stream(&auth, &[SyncRequestType::UsersV1]).await;
    assert!(
        response
            .iter()
            .any(|item| crate::common::matches(&of_type(SyncEntityType::SyncCompleteV1), item)),
        "missing SyncCompleteV1: {response:?}"
    );
    t.finish().await;
}

#[tokio::test]
async fn should_keep_the_backfill_checkpoint_when_the_client_disconnects() {
    let Some((t, auth, user)) = setup().await else {
        return;
    };
    let partner_user = t.new_user(json!({})).await;
    for _ in 0..5 {
        t.new_asset(json!({ "ownerId": id(&partner_user) })).await;
    }
    let partner = t.new_partner(id(&partner_user), id(&user)).await;

    let lines = t
        .sync_stream_limited(&auth, &[SyncRequestType::PartnerAssetsV2], 2)
        .await;

    assert_eq!(lines.len(), 2);
    let acks = immich_services::sync::get_acks(&t.ctx, &auth)
        .await
        .expect("get acks");
    let backfill = SyncEntityType::PartnerAssetBackfillV2.as_str();
    assert_eq!(
        acks,
        vec![SyncAckItem {
            r#type: backfill.to_owned(),
            ack: format!(
                "{backfill}|{}|complete",
                partner["createId"].as_str().expect("createId")
            ),
        }]
    );
    t.finish().await;
}
