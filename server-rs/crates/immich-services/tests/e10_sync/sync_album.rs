use immich_openapi::{SyncEntityType, SyncRequestType};
use serde_json::{Value, json};

use crate::common::{ANY, SyncTest, assert_matches, id, of_type, partial};

const TYPES: &[SyncRequestType] = &[SyncRequestType::AlbumsV2];

fn album_v2(data: Value) -> Value {
    json!({ "ack": ANY, "data": partial(data), "type": "AlbumV2" })
}

fn album_delete(album_id: &str) -> Value {
    json!({ "ack": ANY, "data": { "albumId": album_id }, "type": "AlbumDeleteV1" })
}

fn complete() -> Value {
    of_type(SyncEntityType::SyncCompleteV1)
}

#[tokio::test]
async fn should_sync_an_album_with_the_correct_properties() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let album = t.new_album(id(&user), json!({}), &[]).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            album_v2(json!({ "id": id(&album), "name": album["albumName"] })),
            complete(),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_detect_and_sync_a_new_album() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let album = t.new_album(id(&user), json!({}), &[]).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[album_v2(json!({ "id": id(&album) })), complete()],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_detect_and_sync_an_album_delete() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let album = t.new_album(id(&user), json!({}), &[]).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[album_v2(json!({ "id": id(&album) })), complete()],
    );

    t.exec(&format!(
        "delete from \"album\" where \"id\" = '{}'",
        id(&album)
    ))
    .await;

    let new_response = t.sync_stream(&auth, TYPES).await;
    assert_matches(&new_response, &[album_delete(id(&album)), complete()]);

    t.sync_ack_all(&auth, &new_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn shared_albums_should_detect_and_sync_an_album_create() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let album = t.new_album(id(&user2), json!({}), &[]).await;
    t.new_album_user(id(&album), id(&user), "editor").await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[album_v2(json!({ "id": id(&album) })), complete()],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn shared_albums_should_detect_and_sync_an_album_share_share_before_sync() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let album = t.new_album(id(&user2), json!({}), &[]).await;
    t.new_album_user(id(&album), id(&user), "editor").await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[album_v2(json!({ "id": id(&album) })), complete()],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn shared_albums_should_detect_and_sync_an_album_share_share_after_sync() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let user_album = t.new_album(id(&user), json!({}), &[]).await;
    let user2_album = t.new_album(id(&user2), json!({}), &[]).await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[album_v2(json!({ "id": id(&user_album) })), complete()],
    );

    t.sync_ack_all(&auth, &response).await;
    t.new_album_user(id(&user2_album), id(&user), "editor")
        .await;

    let new_response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &new_response,
        &[album_v2(json!({ "id": id(&user2_album) })), complete()],
    );

    t.sync_ack_all(&auth, &new_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn shared_albums_should_detect_and_sync_an_album_delete() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let album = t.new_album(id(&user2), json!({}), &[]).await;
    t.new_album_user(id(&album), id(&user), "editor").await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(&response, &[of_type(SyncEntityType::AlbumV2), complete()]);

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;

    t.exec(&format!(
        "delete from \"album\" where \"id\" = '{}'",
        id(&album)
    ))
    .await;
    let new_response = t.sync_stream(&auth, TYPES).await;
    assert_matches(&new_response, &[album_delete(id(&album)), complete()]);

    t.sync_ack_all(&auth, &new_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn shared_albums_should_detect_and_sync_an_album_unshare_as_an_album_delete() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let album = t.new_album(id(&user2), json!({}), &[]).await;
    t.new_album_user(id(&album), id(&user), "editor").await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(&response, &[of_type(SyncEntityType::AlbumV2), complete()]);

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;

    t.exec(&format!(
        "delete from \"album_user\" where \"userId\" = '{}' and \"albumId\" = '{}'",
        id(&user),
        id(&album)
    ))
    .await;
    let new_response = t.sync_stream(&auth, TYPES).await;
    assert_matches(&new_response, &[album_delete(id(&album)), complete()]);

    t.sync_ack_all(&auth, &new_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}
