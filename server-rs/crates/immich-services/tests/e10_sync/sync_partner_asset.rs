use immich_openapi::{SyncEntityType, SyncRequestType};
use serde_json::json;

use crate::common::{
    ANY, SyncTest, assert_matches, b64_to_hex, contains, id, now_iso, of_type, partial,
};

const TYPES: &[SyncRequestType] = &[SyncRequestType::PartnerAssetsV2];

async fn sleep_ms(ms: u64) {
    tokio::time::sleep(std::time::Duration::from_millis(ms)).await;
}

async fn remove_asset(t: &SyncTest, asset_id: &str) {
    t.exec(&format!(
        "delete from \"asset\" where \"id\" = '{asset_id}'"
    ))
    .await;
}

#[tokio::test]
async fn should_detect_and_sync_the_first_partner_asset() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let original_file_name = "firstPartnerAsset";
    let checksum = "1115vHcVkZzNp3Q9G+FEA0nu6zUbGb4Tj4UOXkN0wRA=";
    let thumbhash = "2225vHcVkZzNp3Q9G+FEA0nu6zUbGb4Tj4UOXkN0wRA=";
    let date = now_iso();

    let user2 = t.new_user(json!({})).await;
    let asset = t
        .new_asset(json!({
            "ownerId": id(&user2),
            "originalFileName": original_file_name,
            "checksum": b64_to_hex(checksum),
            "thumbhash": b64_to_hex(thumbhash),
            "fileCreatedAt": date,
            "fileModifiedAt": date,
            "localDateTime": date,
            "createdAt": date,
            "deletedAt": null,
            "duration": 600_000,
            "libraryId": null,
        }))
        .await;

    t.new_partner(id(&user2), id(&user)).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": {
                    "id": id(&asset),
                    "ownerId": asset["ownerId"],
                    "originalFileName": original_file_name,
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
                    "isEdited": false,
                    "stackId": null,
                    "livePhotoVideoId": null,
                    "libraryId": null,
                    "width": null,
                    "height": null,
                },
                "type": "PartnerAssetV2",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_detect_and_sync_a_deleted_partner_asset() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let asset = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    t.new_partner(id(&user2), id(&user)).await;
    remove_asset(&t, id(&asset)).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": { "assetId": id(&asset) },
                "type": "PartnerAssetDeleteV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_not_sync_a_deleted_partner_asset_due_to_a_user_delete() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    t.new_partner(id(&user2), id(&user)).await;
    t.new_asset(json!({ "ownerId": id(&user2) })).await;
    t.exec(&format!(
        "delete from \"user\" where \"id\" = '{}'",
        id(&user2)
    ))
    .await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_not_sync_a_deleted_partner_asset_due_to_a_partner_delete_unshare() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    t.new_asset(json!({ "ownerId": id(&user2) })).await;
    t.new_partner(id(&user2), id(&user)).await;
    assert_matches(
        &t.sync_stream(&auth, TYPES).await,
        &[
            of_type(SyncEntityType::PartnerAssetV2),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.exec(&format!(
        "delete from \"partner\" where \"sharedWithId\" = '{}' and \"sharedById\" = '{}'",
        id(&user),
        id(&user2)
    ))
    .await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_not_sync_an_asset_or_asset_delete_for_own_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    t.new_partner(id(&user2), id(&user)).await;

    assert_matches(
        &t.sync_stream(&auth, &[SyncRequestType::AssetsV2]).await,
        &[
            of_type(SyncEntityType::AssetV2),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.assert_sync_is_complete(&auth, TYPES).await;

    remove_asset(&t, id(&asset)).await;

    assert_matches(
        &t.sync_stream(&auth, &[SyncRequestType::AssetsV2]).await,
        &[
            of_type(SyncEntityType::AssetDeleteV1),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_not_sync_an_asset_or_asset_delete_for_unrelated_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let session = t.new_session(id(&user2)).await;
    let asset = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    let auth2 = SyncTest::auth_for(&user2, Some(&session));

    assert_matches(
        &t.sync_stream(&auth2, &[SyncRequestType::AssetsV2]).await,
        &[
            of_type(SyncEntityType::AssetV2),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.assert_sync_is_complete(&auth, TYPES).await;

    remove_asset(&t, id(&asset)).await;

    assert_matches(
        &t.sync_stream(&auth2, &[SyncRequestType::AssetsV2]).await,
        &[
            of_type(SyncEntityType::AssetDeleteV1),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_backfill_partner_assets_when_a_partner_shared_their_library_with_you() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let user3 = t.new_user(json!({})).await;
    let asset_user3 = t.new_asset(json!({ "ownerId": id(&user3) })).await;
    sleep_ms(2).await;
    let asset_user2 = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    t.new_partner(id(&user2), id(&user)).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": partial(json!({ "id": id(&asset_user2) })),
                "type": "PartnerAssetV2",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.new_partner(id(&user3), id(&user)).await;

    let new_response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &new_response,
        &[
            json!({
                "ack": ANY,
                "data": partial(json!({ "id": id(&asset_user3) })),
                "type": "PartnerAssetBackfillV2",
            }),
            json!({
                "ack": contains(SyncEntityType::PartnerAssetBackfillV2.as_str()),
                "data": {},
                "type": "SyncAckV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &new_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_only_backfill_partner_assets_created_prior_to_the_current_partner_asset_checkpoint()
{
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let user3 = t.new_user(json!({})).await;
    let asset_user3 = t.new_asset(json!({ "ownerId": id(&user3) })).await;
    sleep_ms(2).await;
    let asset_user2 = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    sleep_ms(2).await;
    let asset2_user3 = t.new_asset(json!({ "ownerId": id(&user3) })).await;
    t.new_partner(id(&user2), id(&user)).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": partial(json!({ "id": id(&asset_user2) })),
                "type": "PartnerAssetV2",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.sync_ack_all(&auth, &response).await;

    t.new_partner(id(&user3), id(&user)).await;
    let new_response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &new_response,
        &[
            json!({
                "ack": ANY,
                "data": partial(json!({ "id": id(&asset_user3) })),
                "type": "PartnerAssetBackfillV2",
            }),
            json!({
                "ack": contains(SyncEntityType::PartnerAssetBackfillV2.as_str()),
                "data": {},
                "type": "SyncAckV1",
            }),
            json!({
                "ack": ANY,
                "data": partial(json!({ "id": id(&asset2_user3) })),
                "type": "PartnerAssetV2",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &new_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_not_resend_an_already_acked_item_when_backfill_resumes() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let user3 = t.new_user(json!({})).await;

    let partner_asset1 = t.new_asset(json!({ "ownerId": id(&user3) })).await;
    sleep_ms(2).await;
    let partner_asset2 = t.new_asset(json!({ "ownerId": id(&user3) })).await;

    sleep_ms(2).await;

    let initial_asset = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    t.new_partner(id(&user2), id(&user)).await;

    let setup_response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &setup_response,
        &[
            partial(json!({
                "data": partial(json!({ "id": id(&initial_asset) })),
                "type": "PartnerAssetV2",
            })),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.sync_ack_all(&auth, &setup_response).await;

    t.new_partner(id(&user3), id(&user)).await;

    let response1 = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response1,
        &[
            partial(json!({
                "data": partial(json!({ "id": id(&partner_asset1) })),
                "type": "PartnerAssetBackfillV2",
            })),
            partial(json!({
                "data": partial(json!({ "id": id(&partner_asset2) })),
                "type": "PartnerAssetBackfillV2",
            })),
            of_type(SyncEntityType::SyncAckV1),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    let first_ack = response1[0]["ack"].as_str().unwrap_or_default().to_owned();
    t.set_acks(&auth, vec![first_ack]).await.expect("set acks");

    let response2 = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response2,
        &[
            partial(json!({
                "data": partial(json!({ "id": id(&partner_asset2) })),
                "type": "PartnerAssetBackfillV2",
            })),
            of_type(SyncEntityType::SyncAckV1),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response2).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_hide_is_favorite_for_partner_assets() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let asset = t
        .new_asset(json!({ "ownerId": id(&user2), "isFavorite": true }))
        .await;
    t.new_partner(id(&user2), id(&user)).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": partial(json!({ "id": id(&asset), "isFavorite": false })),
                "type": "PartnerAssetV2",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.finish().await;
}
