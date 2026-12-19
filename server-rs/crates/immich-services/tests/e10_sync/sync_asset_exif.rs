use immich_openapi::{SyncEntityType, SyncRequestType};
use serde_json::json;

use crate::common::{ANY, SyncTest, assert_matches, id, of_type};

const TYPES: &[SyncRequestType] = &[SyncRequestType::AssetExifsV1];

#[tokio::test]
async fn should_detect_and_sync_the_first_asset_exif() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    t.new_exif(json!({ "assetId": id(&asset), "make": "Canon" }))
        .await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": {
                    "assetId": id(&asset),
                    "city": null,
                    "country": null,
                    "dateTimeOriginal": null,
                    "description": "",
                    "exifImageHeight": null,
                    "exifImageWidth": null,
                    "exposureTime": null,
                    "fNumber": null,
                    "fileSizeInByte": null,
                    "focalLength": null,
                    "fps": null,
                    "iso": null,
                    "latitude": null,
                    "lensModel": null,
                    "longitude": null,
                    "make": "Canon",
                    "model": null,
                    "modifyDate": null,
                    "orientation": null,
                    "profileDescription": null,
                    "projectionType": null,
                    "rating": null,
                    "state": null,
                    "timeZone": null,
                },
                "type": "AssetExifV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_only_sync_asset_exif_for_own_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    t.new_partner(id(&user2), id(&user)).await;
    let asset = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    t.new_exif(json!({ "assetId": id(&asset), "make": "Canon" }))
        .await;
    let session = t.new_session(id(&user2)).await;
    let auth2 = SyncTest::auth_for(&user2, Some(&session));

    assert_matches(
        &t.sync_stream(&auth2, TYPES).await,
        &[
            of_type(SyncEntityType::AssetExifV1),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}
