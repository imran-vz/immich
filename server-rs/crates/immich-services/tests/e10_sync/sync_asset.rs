use immich_openapi::{SyncEntityType, SyncRequestType};
use serde_json::json;

use crate::common::{ANY, SyncTest, b64_to_hex, id, now_iso, of_type};

const TYPES: &[SyncRequestType] = &[SyncRequestType::AssetsV2];

#[tokio::test]
async fn should_detect_and_sync_the_first_asset() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let checksum = "1115vHcVkZzNp3Q9G+FEA0nu6zUbGb4Tj4UOXkN0wRA=";
    let thumbhash = "2225vHcVkZzNp3Q9G+FEA0nu6zUbGb4Tj4UOXkN0wRA=";
    let date = now_iso();
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset = t
        .new_asset(json!({
            "originalFileName": "firstAsset",
            "ownerId": id(&user),
            "checksum": b64_to_hex(checksum),
            "thumbhash": b64_to_hex(thumbhash),
            "fileCreatedAt": date,
            "fileModifiedAt": date,
            "localDateTime": date,
            "createdAt": date,
            "duration": 600_000,
            "width": 1920,
            "height": 1080,
        }))
        .await;

    let response = t.sync_stream(&auth, TYPES).await;
    crate::common::assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": {
                    "id": id(&asset),
                    "originalFileName": "firstAsset",
                    "ownerId": id(&user),
                    "thumbhash": thumbhash,
                    "checksum": checksum,
                    "deletedAt": null,
                    "fileCreatedAt": date,
                    "fileModifiedAt": date,
                    "createdAt": date,
                    "isFavorite": false,
                    "localDateTime": date,
                    "type": "IMAGE",
                    "visibility": "timeline",
                    "duration": 600_000,
                    "stackId": null,
                    "livePhotoVideoId": null,
                    "libraryId": null,
                    "width": 1920,
                    "height": 1080,
                    "isEdited": false,
                },
                "type": "AssetV2",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    let keys: Vec<&String> = response[0]["data"]
        .as_object()
        .map(|map| map.keys().collect())
        .unwrap_or_default();
    assert_eq!(
        keys,
        [
            "id",
            "ownerId",
            "originalFileName",
            "fileCreatedAt",
            "fileModifiedAt",
            "createdAt",
            "localDateTime",
            "type",
            "deletedAt",
            "isFavorite",
            "visibility",
            "duration",
            "livePhotoVideoId",
            "stackId",
            "libraryId",
            "width",
            "height",
            "isEdited",
            "checksum",
            "thumbhash"
        ]
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_detect_and_sync_a_deleted_asset() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    t.exec(&format!(
        "delete from \"asset\" where \"id\" = '{}'",
        id(&asset)
    ))
    .await;

    let response = t.sync_stream(&auth, TYPES).await;
    crate::common::assert_matches(
        &response,
        &[
            json!({ "ack": ANY, "data": { "assetId": id(&asset) }, "type": "AssetDeleteV1" }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_not_sync_an_asset_or_asset_delete_for_an_unrelated_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let session = t.new_session(id(&user2)).await;
    let asset = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    let auth2 = SyncTest::auth_for(&user2, Some(&session));

    crate::common::assert_matches(
        &t.sync_stream(&auth2, TYPES).await,
        &[
            of_type(SyncEntityType::AssetV2),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.assert_sync_is_complete(&auth, TYPES).await;

    t.exec(&format!(
        "delete from \"asset\" where \"id\" = '{}'",
        id(&asset)
    ))
    .await;
    crate::common::assert_matches(
        &t.sync_stream(&auth2, TYPES).await,
        &[
            of_type(SyncEntityType::AssetDeleteV1),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}
