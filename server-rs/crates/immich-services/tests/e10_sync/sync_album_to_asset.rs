use std::time::Duration;

use immich_openapi::{SyncEntityType, SyncRequestType};
use serde_json::{Value, json};

use crate::common::{ANY, SyncTest, ack_of, assert_matches, id, of_type, partial};

const TYPES: &[SyncRequestType] = &[SyncRequestType::AlbumToAssetsV1];

async fn wait() {
    tokio::time::sleep(Duration::from_millis(2)).await;
}

fn relation(kind: SyncEntityType, album_id: &str, asset_id: &str) -> Value {
    json!({
        "ack": ANY,
        "data": { "albumId": album_id, "assetId": asset_id },
        "type": kind.as_str(),
    })
}

fn relation_data(album_id: &str, asset_id: &str) -> Value {
    partial(json!({ "data": { "albumId": album_id, "assetId": asset_id } }))
}

fn complete() -> Value {
    of_type(SyncEntityType::SyncCompleteV1)
}

#[tokio::test]
async fn should_detect_and_sync_the_first_album_to_asset_relation() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let asset = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    let album = t.new_album(id(&user2), json!({}), &[]).await;
    t.new_album_asset(id(&album), id(&asset)).await;
    t.new_album_user(id(&album), id(&user), "editor").await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            relation(SyncEntityType::AlbumToAssetV1, id(&album), id(&asset)),
            complete(),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_sync_album_to_asset_for_owned_albums() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    let album = t.new_album(id(&user), json!({}), &[]).await;
    t.new_album_asset(id(&album), id(&asset)).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            relation(SyncEntityType::AlbumToAssetV1, id(&album), id(&asset)),
            complete(),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_detect_and_sync_the_album_to_asset_for_shared_albums() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    let album = t.new_album(id(&user2), json!({}), &[]).await;
    t.new_album_asset(id(&album), id(&asset)).await;
    t.new_album_user(id(&album), id(&user), "editor").await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            relation(SyncEntityType::AlbumToAssetV1, id(&album), id(&asset)),
            complete(),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_not_sync_album_to_asset_for_an_album_owned_by_another_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let asset = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    let album = t.new_album(id(&user2), json!({}), &[]).await;
    t.new_album_asset(id(&album), id(&asset)).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_backfill_album_to_assets_when_a_user_shares_an_album_with_you() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let album1_asset = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    let album2_asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    let album2 = t.new_album(id(&user2), json!({}), &[]).await;
    t.new_album_asset(id(&album2), id(&album2_asset)).await;
    wait().await;
    let album1 = t.new_album(id(&user), json!({}), &[]).await;
    t.new_album_asset(id(&album1), id(&album1_asset)).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            relation(
                SyncEntityType::AlbumToAssetV1,
                id(&album1),
                id(&album1_asset),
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
            json!({
                "ack": ANY,
                "data": partial(json!({ "albumId": id(&album2), "assetId": id(&album2_asset) })),
                "type": "AlbumToAssetBackfillV1",
            }),
            ack_of(SyncEntityType::AlbumToAssetBackfillV1),
            complete(),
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

    let shared_asset1 = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    wait().await;
    let shared_asset2 = t.new_asset(json!({ "ownerId": id(&user2) })).await;

    wait().await;

    let shared_album = t.new_album(id(&user2), json!({}), &[]).await;
    t.new_album_asset(id(&shared_album), id(&shared_asset1))
        .await;
    wait().await;
    t.new_album_asset(id(&shared_album), id(&shared_asset2))
        .await;

    wait().await;

    let owned_asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    let owned_album = t.new_album(id(&user), json!({}), &[]).await;
    t.new_album_asset(id(&owned_album), id(&owned_asset)).await;

    let setup_response = t.sync_stream(&auth, TYPES).await;
    t.sync_ack_all(&auth, &setup_response).await;

    t.new_album_user(id(&shared_album), id(&user), "editor")
        .await;

    let response1 = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response1,
        &[
            relation_data(id(&shared_album), id(&shared_asset1)),
            relation_data(id(&shared_album), id(&shared_asset2)),
            of_type(SyncEntityType::SyncAckV1),
            complete(),
        ],
    );

    let first_ack = response1[0]["ack"].as_str().expect("ack").to_owned();
    t.set_acks(&auth, vec![first_ack]).await.expect("set acks");

    let response2 = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response2,
        &[
            relation_data(id(&shared_album), id(&shared_asset2)),
            of_type(SyncEntityType::SyncAckV1),
            complete(),
        ],
    );

    t.sync_ack_all(&auth, &response2).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_detect_and_sync_a_deleted_album_to_asset_relation() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    let album = t.new_album(id(&user), json!({}), &[]).await;
    t.new_album_asset(id(&album), id(&asset)).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            relation(SyncEntityType::AlbumToAssetV1, id(&album), id(&asset)),
            complete(),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.exec(&format!(
        "delete from \"album_asset\" where \"albumId\" = '{}' and \"assetId\" in ('{}')",
        id(&album),
        id(&asset)
    ))
    .await;
    wait().await;

    let new_response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &new_response,
        &[
            relation(SyncEntityType::AlbumToAssetDeleteV1, id(&album), id(&asset)),
            complete(),
        ],
    );

    t.sync_ack_all(&auth, &new_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_detect_and_sync_a_deleted_album_to_asset_relation_when_an_asset_is_deleted() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    let album = t.new_album(id(&user), json!({}), &[]).await;
    t.new_album_asset(id(&album), id(&asset)).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            relation(SyncEntityType::AlbumToAssetV1, id(&album), id(&asset)),
            complete(),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.exec(&format!(
        "delete from \"asset\" where \"id\" = '{}'",
        id(&asset)
    ))
    .await;
    wait().await;

    let new_response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &new_response,
        &[
            relation(SyncEntityType::AlbumToAssetDeleteV1, id(&album), id(&asset)),
            complete(),
        ],
    );

    t.sync_ack_all(&auth, &new_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_not_sync_a_deleted_album_to_asset_relation_when_the_album_is_deleted() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    let album = t.new_album(id(&user), json!({}), &[]).await;
    t.new_album_asset(id(&album), id(&asset)).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            relation(SyncEntityType::AlbumToAssetV1, id(&album), id(&asset)),
            complete(),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.exec(&format!(
        "delete from \"album\" where \"id\" = '{}'",
        id(&album)
    ))
    .await;
    wait().await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}
