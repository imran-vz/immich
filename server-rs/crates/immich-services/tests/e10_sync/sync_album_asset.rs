use std::time::Duration;

use immich_openapi::{SyncEntityType, SyncRequestType};
use serde_json::{Value, json};

use crate::common::{
    ANY, SyncTest, ack_of, assert_matches, b64_to_hex, id, matches, now_iso, of_type, partial,
};

const TYPES: &[SyncRequestType] = &[SyncRequestType::AlbumAssetsV2];

async fn wait() {
    tokio::time::sleep(Duration::from_millis(2)).await;
}

fn update_sync_ack() -> Value {
    ack_of(SyncEntityType::AlbumAssetUpdateV2)
}

fn backfill_sync_ack() -> Value {
    ack_of(SyncEntityType::AlbumAssetBackfillV2)
}

fn record(kind: SyncEntityType, data: Value) -> Value {
    json!({ "ack": ANY, "data": partial(data), "type": kind.as_str() })
}

fn complete() -> Value {
    of_type(SyncEntityType::SyncCompleteV1)
}

#[tokio::test]
async fn should_detect_and_sync_the_first_album_asset() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let original_file_name = "firstAsset";
    let checksum = "1115vHcVkZzNp3Q9G+FEA0nu6zUbGb4Tj4UOXkN0wRA=";
    let thumbhash = "2225vHcVkZzNp3Q9G+FEA0nu6zUbGb4Tj4UOXkN0wRA=";
    let date = now_iso();

    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let asset = t
        .new_asset(json!({
            "originalFileName": original_file_name,
            "ownerId": id(&user2),
            "checksum": b64_to_hex(checksum),
            "thumbhash": b64_to_hex(thumbhash),
            "fileCreatedAt": date,
            "fileModifiedAt": date,
            "localDateTime": date,
            "createdAt": date,
            "deletedAt": null,
            "duration": 600_000,
            "livePhotoVideoId": null,
            "stackId": null,
            "libraryId": null,
            "width": 1920,
            "height": 1080,
        }))
        .await;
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
                    "id": id(&asset),
                    "originalFileName": original_file_name,
                    "ownerId": id(&user2),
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
                    "livePhotoVideoId": null,
                    "stackId": null,
                    "libraryId": null,
                    "width": 1920,
                    "height": 1080,
                    "isEdited": false,
                },
                "type": "AlbumAssetCreateV2",
            }),
            complete(),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_sync_album_asset_for_own_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    let album = t.new_album(id(&user), json!({}), &[]).await;
    t.new_album_asset(id(&album), id(&asset)).await;

    assert_matches(
        &t.sync_stream(&auth, &[SyncRequestType::AssetsV2]).await,
        &[of_type(SyncEntityType::AssetV2), complete()],
    );
    assert_matches(
        &t.sync_stream(&auth, TYPES).await,
        &[
            of_type(SyncEntityType::SyncAckV1),
            of_type(SyncEntityType::AlbumAssetCreateV2),
            complete(),
        ],
    );
    t.finish().await;
}

#[tokio::test]
async fn should_not_sync_album_asset_for_unrelated_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let user3 = t.new_user(json!({})).await;
    let asset = t.new_asset(json!({ "ownerId": id(&user3) })).await;
    let album = t.new_album(id(&user2), json!({}), &[]).await;
    t.new_album_asset(id(&album), id(&asset)).await;
    t.new_album_user(id(&album), id(&user3), "editor").await;
    let session = t.new_session(id(&user3)).await;
    let auth_user3 = SyncTest::auth_for(&user3, Some(&session));

    assert_matches(
        &t.sync_stream(&auth_user3, &[SyncRequestType::AssetsV2])
            .await,
        &[of_type(SyncEntityType::AssetV2), complete()],
    );
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_backfill_album_assets_when_a_user_shares_an_album_with_you() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let album1 = t.new_album(id(&user2), json!({}), &[]).await;
    let album2 = t.new_album(id(&user2), json!({}), &[]).await;
    let asset1_user2 = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    t.new_album_asset(id(&album2), id(&asset1_user2)).await;
    wait().await;
    let asset2_user2 = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    t.new_album_asset(id(&album2), id(&asset2_user2)).await;
    wait().await;
    t.new_album_asset(id(&album1), id(&asset2_user2)).await;
    wait().await;
    let asset3_user2 = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    t.new_album_asset(id(&album2), id(&asset3_user2)).await;
    wait().await;
    t.new_album_user(id(&album1), id(&user), "editor").await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            update_sync_ack(),
            record(
                SyncEntityType::AlbumAssetCreateV2,
                json!({ "id": id(&asset2_user2) }),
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
                SyncEntityType::AlbumAssetBackfillV2,
                json!({ "id": id(&asset1_user2) }),
            ),
            record(
                SyncEntityType::AlbumAssetBackfillV2,
                json!({ "id": id(&asset2_user2) }),
            ),
            backfill_sync_ack(),
            update_sync_ack(),
            record(
                SyncEntityType::AlbumAssetCreateV2,
                json!({ "id": id(&asset3_user2) }),
            ),
            complete(),
        ],
    );

    t.sync_ack_all(&auth, &new_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_sync_old_assets_when_a_user_adds_them_to_an_album_they_share_you() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let first_asset = t
        .new_asset(json!({ "ownerId": id(&user2), "originalFileName": "firstAsset" }))
        .await;
    let second_asset = t
        .new_asset(json!({ "ownerId": id(&user2), "originalFileName": "secondAsset" }))
        .await;
    let album1_asset = t
        .new_asset(json!({ "ownerId": id(&user2), "originalFileName": "album1Asset" }))
        .await;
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
                SyncEntityType::AlbumAssetCreateV2,
                json!({ "id": id(&album1_asset) }),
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
                SyncEntityType::AlbumAssetBackfillV2,
                json!({ "id": id(&first_asset) }),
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
                SyncEntityType::AlbumAssetCreateV2,
                json!({ "id": id(&second_asset) }),
            ),
            complete(),
        ],
    );

    t.sync_ack_all(&auth, &new_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_sync_asset_updates_for_an_album_shared_with_you() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let asset = t
        .new_asset(json!({ "ownerId": id(&user2), "originalFileName": "before" }))
        .await;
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
                SyncEntityType::AlbumAssetCreateV2,
                json!({ "id": id(&asset), "originalFileName": "before" }),
            ),
            complete(),
        ],
    );

    t.sync_ack_all(&auth, &response).await;

    t.exec(&format!(
        "update \"asset\" set \"originalFileName\" = 'after' where \"id\" = '{}'",
        id(&asset)
    ))
    .await;

    let update_response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &update_response,
        &[
            record(
                SyncEntityType::AlbumAssetUpdateV2,
                json!({ "id": id(&asset), "originalFileName": "after" }),
            ),
            complete(),
        ],
    );
    t.finish().await;
}

#[tokio::test]
async fn should_hide_is_favorite_for_album_assets_owned_by_another_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let asset = t
        .new_asset(json!({ "ownerId": id(&user2), "isFavorite": true }))
        .await;
    let album = t.new_album(id(&user2), json!({}), &[]).await;
    t.new_album_asset(id(&album), id(&asset)).await;
    t.new_album_user(id(&album), id(&user), "viewer").await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            update_sync_ack(),
            record(
                SyncEntityType::AlbumAssetCreateV2,
                json!({ "id": id(&asset), "isFavorite": false }),
            ),
            complete(),
        ],
    );
    t.finish().await;
}

#[tokio::test]
async fn should_sync_is_favorite_for_album_assets_owned_by_the_requesting_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let asset = t
        .new_asset(json!({ "ownerId": id(&user), "isFavorite": true }))
        .await;
    let album = t.new_album(id(&user2), json!({}), &[]).await;
    t.new_album_asset(id(&album), id(&asset)).await;
    t.new_album_user(id(&album), id(&user), "viewer").await;

    let response = t.sync_stream(&auth, TYPES).await;
    let expected = partial(json!({
        "data": partial(json!({ "id": id(&asset), "isFavorite": true })),
        "type": "AlbumAssetCreateV2",
    }));
    assert!(
        response.iter().any(|item| matches(&expected, item)),
        "{}",
        serde_json::to_string_pretty(&response).unwrap_or_default()
    );
    t.finish().await;
}
