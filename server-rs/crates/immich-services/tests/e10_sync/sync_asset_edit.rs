use immich_openapi::{SyncEntityType, SyncRequestType};
use serde_json::{Value, json};

use crate::common::{ANY, SyncTest, assert_sync_response, id, of_type};

const TYPES: &[SyncRequestType] = &[SyncRequestType::AssetEditsV1];

async fn replace_all(t: &SyncTest, asset_id: &str, edits: &[(&str, Value)]) -> Vec<Value> {
    t.exec(&format!(
        "delete from \"asset_edit\" where \"assetId\" = '{asset_id}'"
    ))
    .await;
    let mut rows = Vec::new();
    for (sequence, (action, parameters)) in (0_i64..).zip(edits) {
        rows.push(
            t.new_edit(asset_id, action, parameters.clone(), sequence)
                .await,
        );
    }
    rows
}

fn crop() -> (&'static str, Value) {
    (
        "crop",
        json!({ "x": 10, "y": 20, "width": 100, "height": 200 }),
    )
}

fn edit(asset_id: &str, action: &str, parameters: Value, sequence: i64) -> Value {
    json!({
        "ack": ANY,
        "data": {
            "id": ANY,
            "assetId": asset_id,
            "action": action,
            "parameters": parameters,
            "sequence": sequence,
        },
        "type": SyncEntityType::AssetEditV1.as_str(),
    })
}

#[tokio::test]
async fn should_detect_and_sync_the_first_asset_edit() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    replace_all(&t, id(&asset), &[crop()]).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_sync_response(
        &response,
        &[edit(
            id(&asset),
            "crop",
            json!({ "x": 10, "y": 20, "width": 100, "height": 200 }),
            0,
        )],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_detect_and_sync_multiple_asset_edits_for_the_same_asset() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    replace_all(
        &t,
        id(&asset),
        &[
            crop(),
            ("rotate", json!({ "angle": 90 })),
            ("mirror", json!({ "axis": "horizontal" })),
        ],
    )
    .await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_sync_response(
        &response,
        &[
            edit(
                id(&asset),
                "crop",
                json!({ "x": 10, "y": 20, "width": 100, "height": 200 }),
                0,
            ),
            edit(id(&asset), "rotate", json!({ "angle": 90 }), 1),
            edit(id(&asset), "mirror", json!({ "axis": "horizontal" }), 2),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_detect_and_sync_updated_edits() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    let edits = replace_all(&t, id(&asset), &[crop()]).await;

    let response1 = t.sync_stream(&auth, TYPES).await;
    t.sync_ack_all(&auth, &response1).await;
    t.assert_sync_is_complete(&auth, TYPES).await;

    t.exec(&format!(
        "update \"asset_edit\" set \"parameters\" = '{{\"x\":50,\"y\":60,\"width\":150,\"height\":250}}'::jsonb where \"id\" = '{}'",
        id(&edits[0])
    ))
    .await;

    let response2 = t.sync_stream(&auth, TYPES).await;
    assert_sync_response(
        &response2,
        &[edit(
            id(&asset),
            "crop",
            json!({ "x": 50, "y": 60, "width": 150, "height": 250 }),
            0,
        )],
    );

    t.sync_ack_all(&auth, &response2).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_detect_and_sync_deleted_asset_edits() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    let edits = replace_all(&t, id(&asset), &[crop()]).await;

    let response1 = t.sync_stream(&auth, TYPES).await;
    t.sync_ack_all(&auth, &response1).await;
    t.assert_sync_is_complete(&auth, TYPES).await;

    replace_all(&t, id(&asset), &[]).await;

    let response2 = t.sync_stream(&auth, TYPES).await;
    assert_sync_response(
        &response2,
        &[json!({
            "ack": ANY,
            "data": { "editId": id(&edits[0]) },
            "type": SyncEntityType::AssetEditDeleteV1.as_str(),
        })],
    );

    t.sync_ack_all(&auth, &response2).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_only_sync_asset_edits_for_own_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let asset = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    let session = t.new_session(id(&user2)).await;
    let auth2 = SyncTest::auth_for(&user2, Some(&session));
    replace_all(&t, id(&asset), &[crop()]).await;

    let response = t.sync_stream(&auth2, TYPES).await;
    assert_sync_response(&response, &[of_type(SyncEntityType::AssetEditV1)]);

    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_sync_edits_for_multiple_assets() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset1 = t.new_asset(json!({ "ownerId": id(&user) })).await;
    let asset2 = t.new_asset(json!({ "ownerId": id(&user) })).await;
    replace_all(&t, id(&asset1), &[crop()]).await;
    replace_all(&t, id(&asset2), &[("rotate", json!({ "angle": 270 }))]).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_sync_response(
        &response,
        &[
            edit(
                id(&asset1),
                "crop",
                json!({ "x": 10, "y": 20, "width": 100, "height": 200 }),
                0,
            ),
            edit(id(&asset2), "rotate", json!({ "angle": 270 }), 0),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_not_sync_edits_for_partner_assets() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let partner = t.new_user(json!({})).await;
    t.new_partner(id(&partner), id(&user)).await;
    let asset = t.new_asset(json!({ "ownerId": id(&partner) })).await;
    replace_all(&t, id(&asset), &[crop()]).await;

    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}
