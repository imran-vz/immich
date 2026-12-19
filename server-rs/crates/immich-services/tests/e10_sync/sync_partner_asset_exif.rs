use immich_openapi::{SyncEntityType, SyncRequestType};
use serde_json::{Value, json};

use crate::common::{ANY, SyncTest, assert_matches, contains, id, of_type, partial};

const TYPES: &[SyncRequestType] = &[SyncRequestType::PartnerAssetExifsV1];

fn assert_backfill_ack(item: &Value, kind: SyncEntityType) {
    let ack = item["ack"].as_str().unwrap_or_default();
    let prefix = format!("{}|", kind.as_str());
    let rest = ack
        .find(&prefix)
        .map(|index| &ack[index + prefix.len()..])
        .unwrap_or_else(|| panic!("ack {ack} does not contain {prefix}"));
    let separator = rest
        .char_indices()
        .skip(1)
        .find(|(_, char)| *char == '|')
        .map(|(index, _)| index)
        .unwrap_or_else(|| panic!("ack {ack} does not match {prefix}.+?|.+"));
    assert!(
        rest.len() > separator + 1,
        "ack {ack} does not match {prefix}.+?|.+"
    );
}

async fn sleep_ms(ms: u64) {
    tokio::time::sleep(std::time::Duration::from_millis(ms)).await;
}

#[tokio::test]
async fn should_detect_and_sync_the_first_partner_asset_exif() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    t.new_partner(id(&user2), id(&user)).await;
    let asset = t.new_asset(json!({ "ownerId": id(&user2) })).await;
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
                "type": "PartnerAssetExifV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_not_sync_partner_asset_exif_for_own_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    t.new_partner(id(&user2), id(&user)).await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    t.new_exif(json!({ "assetId": id(&asset), "make": "Canon" }))
        .await;

    assert_matches(
        &t.sync_stream(&auth, &[SyncRequestType::AssetExifsV1]).await,
        &[
            of_type(SyncEntityType::AssetExifV1),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_not_sync_partner_asset_exif_for_unrelated_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let user3 = t.new_user(json!({})).await;
    t.new_partner(id(&user2), id(&user)).await;
    let asset = t.new_asset(json!({ "ownerId": id(&user3) })).await;
    t.new_exif(json!({ "assetId": id(&asset), "make": "Canon" }))
        .await;
    let session = t.new_session(id(&user3)).await;
    let auth_user3 = SyncTest::auth_for(&user3, Some(&session));

    assert_matches(
        &t.sync_stream(&auth_user3, &[SyncRequestType::AssetExifsV1])
            .await,
        &[
            of_type(SyncEntityType::AssetExifV1),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_backfill_partner_asset_exif_when_a_partner_shared_their_library_with_you() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let user3 = t.new_user(json!({})).await;
    let asset_user3 = t.new_asset(json!({ "ownerId": id(&user3) })).await;
    t.new_exif(json!({ "assetId": id(&asset_user3), "make": "Canon" }))
        .await;
    sleep_ms(2).await;
    let asset_user2 = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    t.new_exif(json!({ "assetId": id(&asset_user2), "make": "Canon" }))
        .await;
    t.new_partner(id(&user2), id(&user)).await;

    let response = t.sync_stream(&auth, TYPES).await;
    let expected = [
        json!({
            "ack": ANY,
            "data": partial(json!({ "assetId": id(&asset_user2) })),
            "type": "PartnerAssetExifV1",
        }),
        of_type(SyncEntityType::SyncCompleteV1),
    ];
    for pattern in &expected {
        assert!(
            response
                .iter()
                .any(|item| crate::common::matches(pattern, item)),
            "missing {pattern} in {response:?}"
        );
    }

    t.sync_ack_all(&auth, &response).await;
    t.new_partner(id(&user3), id(&user)).await;

    let new_response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &new_response,
        &[
            json!({
                "ack": ANY,
                "data": partial(json!({ "assetId": id(&asset_user3) })),
                "type": "PartnerAssetExifBackfillV1",
            }),
            json!({ "ack": ANY, "data": {}, "type": "SyncAckV1" }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &new_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_handle_partners_with_users_ids_lower_than_a_uuidv7() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t
        .new_user(json!({ "id": "00d4c0af-7695-4cf2-85e6-415eeaf449cb" }))
        .await;
    let user3 = t
        .new_user(json!({ "id": "00e4c0af-7695-4cf2-85e6-415eeaf449cb" }))
        .await;
    let asset_user3 = t.new_asset(json!({ "ownerId": id(&user3) })).await;
    t.new_exif(json!({ "assetId": id(&asset_user3), "make": "assetUser3" }))
        .await;
    sleep_ms(2).await;
    let asset_user2 = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    t.new_exif(json!({ "assetId": id(&asset_user2), "make": "assetUser2" }))
        .await;
    t.new_partner(id(&user2), id(&user)).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": partial(json!({ "assetId": id(&asset_user2) })),
                "type": "PartnerAssetExifV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.new_partner(id(&user3), id(&user)).await;

    let new_response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &new_response,
        &[
            json!({
                "ack": ANY,
                "data": partial(json!({ "assetId": id(&asset_user3) })),
                "type": "PartnerAssetExifBackfillV1",
            }),
            json!({
                "ack": contains(SyncEntityType::PartnerAssetExifBackfillV1.as_str()),
                "data": {},
                "type": "SyncAckV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    assert_backfill_ack(&new_response[0], SyncEntityType::PartnerAssetExifBackfillV1);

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
    t.new_exif(json!({ "assetId": id(&asset_user3), "make": "assetUser3" }))
        .await;
    sleep_ms(2).await;
    let asset_user2 = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    t.new_exif(json!({ "assetId": id(&asset_user2), "make": "assetUser2" }))
        .await;
    sleep_ms(2).await;
    let asset2_user3 = t.new_asset(json!({ "ownerId": id(&user3) })).await;
    t.new_exif(json!({ "assetId": id(&asset2_user3), "make": "asset2User3" }))
        .await;
    t.new_partner(id(&user2), id(&user)).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": partial(json!({ "assetId": id(&asset_user2) })),
                "type": "PartnerAssetExifV1",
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
                "data": partial(json!({ "assetId": id(&asset_user3) })),
                "type": "PartnerAssetExifBackfillV1",
            }),
            json!({
                "ack": contains(SyncEntityType::PartnerAssetExifBackfillV1.as_str()),
                "data": {},
                "type": "SyncAckV1",
            }),
            json!({
                "ack": ANY,
                "data": partial(json!({ "assetId": id(&asset2_user3) })),
                "type": "PartnerAssetExifV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    assert_backfill_ack(&new_response[0], SyncEntityType::PartnerAssetExifBackfillV1);

    t.sync_ack_all(&auth, &new_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}
