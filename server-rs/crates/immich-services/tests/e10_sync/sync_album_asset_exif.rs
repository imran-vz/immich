use std::time::Duration;

use immich_openapi::{SyncEntityType, SyncRequestType};
use serde_json::{Value, json};

use crate::common::{ANY, SyncTest, ack_of, assert_matches, id, of_type, partial};

const TYPES: &[SyncRequestType] = &[SyncRequestType::AlbumAssetExifsV1];

async fn wait() {
    tokio::time::sleep(Duration::from_millis(2)).await;
}

fn update_sync_ack() -> Value {
    ack_of(SyncEntityType::AlbumAssetExifUpdateV1)
}

fn backfill_sync_ack() -> Value {
    ack_of(SyncEntityType::AlbumAssetExifBackfillV1)
}

fn record(kind: SyncEntityType, data: Value) -> Value {
    json!({ "ack": ANY, "data": partial(data), "type": kind.as_str() })
}

fn complete() -> Value {
    of_type(SyncEntityType::SyncCompleteV1)
}

async fn new_exif(t: &SyncTest, asset_id: &str, make: &str) {
    t.new_exif(json!({ "assetId": asset_id, "make": make }))
        .await;
}

async fn upsert_city_append_locked(t: &SyncTest, asset_id: &str, city: &str) {
    t.exec(&format!(
        "insert into \"asset_exif\" (\"assetId\", \"city\", \"lockedProperties\") values ('{asset_id}', '{city}', '{{city}}') \
         on conflict (\"assetId\") do update set \"city\" = \"excluded\".\"city\", \
         \"lockedProperties\" = nullif(array(select distinct unnest(\"asset_exif\".\"lockedProperties\" || '{{city}}'::varchar[])), '{{}}')"
    ))
    .await;
}

#[tokio::test]
async fn should_detect_and_sync_the_first_album_asset_exif() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let asset = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    new_exif(&t, id(&asset), "Canon").await;
    let album = t.new_album(id(&user2), json!({}), &[]).await;
    t.new_album_asset(id(&album), id(&asset)).await;
    t.new_album_user(id(&album), id(&user), "editor").await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            update_sync_ack(),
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
                "type": "AlbumAssetExifCreateV1",
            }),
            complete(),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_sync_album_asset_exif_for_own_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    new_exif(&t, id(&asset), "Canon").await;
    let album = t.new_album(id(&user), json!({}), &[]).await;
    t.new_album_asset(id(&album), id(&asset)).await;

    assert_matches(
        &t.sync_stream(&auth, &[SyncRequestType::AssetExifsV1]).await,
        &[of_type(SyncEntityType::AssetExifV1), complete()],
    );
    assert_matches(
        &t.sync_stream(&auth, TYPES).await,
        &[
            of_type(SyncEntityType::SyncAckV1),
            of_type(SyncEntityType::AlbumAssetExifCreateV1),
            complete(),
        ],
    );
    t.finish().await;
}

#[tokio::test]
async fn should_not_sync_album_asset_exif_for_unrelated_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let user3 = t.new_user(json!({})).await;
    let asset = t.new_asset(json!({ "ownerId": id(&user3) })).await;
    new_exif(&t, id(&asset), "Canon").await;
    let album = t.new_album(id(&user2), json!({}), &[]).await;
    t.new_album_asset(id(&album), id(&asset)).await;
    t.new_album_user(id(&album), id(&user3), "editor").await;
    let session = t.new_session(id(&user3)).await;
    let auth_user3 = SyncTest::auth_for(&user3, Some(&session));

    assert_matches(
        &t.sync_stream(&auth_user3, &[SyncRequestType::AssetExifsV1])
            .await,
        &[of_type(SyncEntityType::AssetExifV1), complete()],
    );
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_backfill_album_assets_exif_when_a_user_shares_an_album_with_you() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let album1 = t.new_album(id(&user2), json!({}), &[]).await;
    let album2 = t.new_album(id(&user2), json!({}), &[]).await;
    let asset1_user2 = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    new_exif(&t, id(&asset1_user2), "asset1User2").await;
    t.new_album_asset(id(&album2), id(&asset1_user2)).await;
    wait().await;
    let asset2_user2 = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    new_exif(&t, id(&asset2_user2), "asset2User2").await;
    t.new_album_asset(id(&album2), id(&asset2_user2)).await;
    wait().await;
    t.new_album_asset(id(&album1), id(&asset2_user2)).await;
    wait().await;
    let asset3_user2 = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    t.new_album_asset(id(&album2), id(&asset3_user2)).await;
    new_exif(&t, id(&asset3_user2), "asset3User2").await;
    wait().await;
    t.new_album_user(id(&album1), id(&user), "editor").await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            update_sync_ack(),
            record(
                SyncEntityType::AlbumAssetExifCreateV1,
                json!({ "assetId": id(&asset2_user2) }),
            ),
            complete(),
        ],
    );

    t.sync_ack_all(&auth, &response).await;

    t.new_album_user(id(&album2), id(&user), "editor").await;

    let new_response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &new_response,
        &[
            record(
                SyncEntityType::AlbumAssetExifBackfillV1,
                json!({ "assetId": id(&asset1_user2) }),
            ),
            record(
                SyncEntityType::AlbumAssetExifBackfillV1,
                json!({ "assetId": id(&asset2_user2) }),
            ),
            backfill_sync_ack(),
            update_sync_ack(),
            record(
                SyncEntityType::AlbumAssetExifCreateV1,
                json!({ "assetId": id(&asset3_user2) }),
            ),
            complete(),
        ],
    );

    t.sync_ack_all(&auth, &new_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_sync_old_asset_exif_when_a_user_adds_them_to_an_album_they_share_you() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let first_asset = t
        .new_asset(json!({ "ownerId": id(&user2), "originalFileName": "firstAsset" }))
        .await;
    new_exif(&t, id(&first_asset), "firstAsset").await;
    let second_asset = t
        .new_asset(json!({ "ownerId": id(&user2), "originalFileName": "secondAsset" }))
        .await;
    new_exif(&t, id(&second_asset), "secondAsset").await;
    let album1_asset = t
        .new_asset(json!({ "ownerId": id(&user2), "originalFileName": "album1Asset" }))
        .await;
    new_exif(&t, id(&album1_asset), "album1Asset").await;
    let album1 = t.new_album(id(&user2), json!({}), &[]).await;
    let album2 = t.new_album(id(&user2), json!({}), &[]).await;
    t.new_album_asset(id(&album2), id(&first_asset)).await;
    wait().await;
    t.new_album_asset(id(&album1), id(&album1_asset)).await;
    t.new_album_user(id(&album1), id(&user), "editor").await;

    let first_album_response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &first_album_response,
        &[
            update_sync_ack(),
            record(
                SyncEntityType::AlbumAssetExifCreateV1,
                json!({ "assetId": id(&album1_asset) }),
            ),
            complete(),
        ],
    );

    t.sync_ack_all(&auth, &first_album_response).await;

    t.new_album_user(id(&album2), id(&user), "editor").await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            record(
                SyncEntityType::AlbumAssetExifBackfillV1,
                json!({ "assetId": id(&first_asset) }),
            ),
            backfill_sync_ack(),
            complete(),
        ],
    );

    t.sync_ack_all(&auth, &response).await;

    t.new_album_asset(id(&album2), id(&second_asset)).await;
    wait().await;

    let new_response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &new_response,
        &[
            update_sync_ack(),
            record(
                SyncEntityType::AlbumAssetExifCreateV1,
                json!({ "assetId": id(&second_asset) }),
            ),
            complete(),
        ],
    );

    t.sync_ack_all(&auth, &new_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_sync_asset_exif_updates_for_an_album_shared_with_you() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let asset = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    new_exif(&t, id(&asset), "asset").await;
    let album = t.new_album(id(&user2), json!({}), &[]).await;
    wait().await;
    t.new_album_asset(id(&album), id(&asset)).await;
    t.new_album_user(id(&album), id(&user), "editor").await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            update_sync_ack(),
            record(
                SyncEntityType::AlbumAssetExifCreateV1,
                json!({ "assetId": id(&asset) }),
            ),
            complete(),
        ],
    );

    t.sync_ack_all(&auth, &response).await;

    upsert_city_append_locked(&t, id(&asset), "New City").await;

    assert_matches(
        &t.sync_stream(&auth, TYPES).await,
        &[
            record(
                SyncEntityType::AlbumAssetExifUpdateV1,
                json!({ "assetId": id(&asset), "city": "New City" }),
            ),
            complete(),
        ],
    );
    t.finish().await;
}

#[tokio::test]
async fn should_sync_delayed_asset_exif_creates_for_an_album_shared_with_you() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let asset_with_exif = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    new_exif(&t, id(&asset_with_exif), "assetWithExif").await;
    let asset_delayed_exif = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    let album = t.new_album(id(&user2), json!({}), &[]).await;
    let newer_asset = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    new_exif(&t, id(&newer_asset), "newerAsset").await;
    t.new_album_asset(id(&album), id(&asset_with_exif)).await;
    wait().await;
    t.new_album_asset(id(&album), id(&asset_delayed_exif)).await;
    wait().await;
    t.new_album_asset(id(&album), id(&newer_asset)).await;
    t.new_album_user(id(&album), id(&user), "editor").await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            update_sync_ack(),
            record(
                SyncEntityType::AlbumAssetExifCreateV1,
                json!({ "assetId": id(&asset_with_exif) }),
            ),
            record(
                SyncEntityType::AlbumAssetExifCreateV1,
                json!({ "assetId": id(&newer_asset) }),
            ),
            complete(),
        ],
    );

    t.sync_ack_all(&auth, &response).await;

    upsert_city_append_locked(&t, id(&asset_delayed_exif), "Delayed Exif").await;

    assert_matches(
        &t.sync_stream(&auth, TYPES).await,
        &[
            record(
                SyncEntityType::AlbumAssetExifUpdateV1,
                json!({ "assetId": id(&asset_delayed_exif), "city": "Delayed Exif" }),
            ),
            complete(),
        ],
    );
    t.finish().await;
}
