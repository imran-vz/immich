use std::time::Duration;

use immich_openapi::{SyncEntityType, SyncRequestType};
use serde_json::{Value, json};

use crate::common::{
    ANY, SyncTest, ack_of, assert_matches, assert_sync_response, id, of_type, partial,
};

const TYPES: &[SyncRequestType] = &[SyncRequestType::AlbumUsersV1];

async fn wait() {
    tokio::time::sleep(Duration::from_millis(2)).await;
}

fn record(kind: SyncEntityType, data: Value) -> Value {
    json!({ "ack": ANY, "data": partial(data), "type": kind.as_str() })
}

fn album_user(data: Value) -> Value {
    record(SyncEntityType::AlbumUserV1, data)
}

async fn update_role(t: &SyncTest, album_id: &str, user_id: &str, role: &str) {
    t.exec(&format!(
        "update \"album_user\" set \"role\" = '{role}' where \"userId\" = '{user_id}' and \"albumId\" = '{album_id}'"
    ))
    .await;
}

async fn delete_album_user(t: &SyncTest, album_id: &str, user_id: &str) {
    t.exec(&format!(
        "delete from \"album_user\" where \"userId\" = '{user_id}' and \"albumId\" = '{album_id}'"
    ))
    .await;
}

#[tokio::test]
async fn should_sync_an_album_user_with_the_correct_properties() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, auth_user, _) = t.new_sync_auth_user().await;
    let album = t.new_album(id(&auth_user), json!({}), &[]).await;
    let user = t.new_user(json!({})).await;
    t.new_album_user(id(&album), id(&user), "editor").await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_sync_response(
        &response,
        &[
            album_user(json!({ "albumId": id(&album), "role": "owner" })),
            album_user(json!({ "albumId": id(&album), "role": "editor", "userId": id(&user) })),
        ],
    );
    t.finish().await;
}

#[tokio::test]
async fn owner_should_detect_and_sync_a_new_shared_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, auth_user, _) = t.new_sync_auth_user().await;
    let user1 = t.new_user(json!({})).await;
    let album = t.new_album(id(&auth_user), json!({}), &[]).await;
    t.new_album_user(id(&album), id(&user1), "editor").await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_sync_response(
        &response,
        &[
            album_user(json!({ "albumId": id(&album), "role": "owner" })),
            album_user(json!({ "albumId": id(&album), "role": "editor", "userId": id(&user1) })),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn owner_should_detect_and_sync_an_updated_shared_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, auth_user, _) = t.new_sync_auth_user().await;
    let user1 = t.new_user(json!({})).await;
    let album = t.new_album(id(&auth_user), json!({}), &[]).await;
    t.new_album_user(id(&album), id(&user1), "editor").await;

    let response = t.sync_stream(&auth, TYPES).await;
    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;

    update_role(&t, id(&album), id(&user1), "viewer").await;
    let new_response = t.sync_stream(&auth, TYPES).await;
    assert_sync_response(
        &new_response,
        &[album_user(
            json!({ "albumId": id(&album), "role": "viewer", "userId": id(&user1) }),
        )],
    );

    t.sync_ack_all(&auth, &new_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn owner_should_detect_and_sync_a_deleted_shared_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, auth_user, _) = t.new_sync_auth_user().await;
    let user1 = t.new_user(json!({})).await;
    let album = t.new_album(id(&auth_user), json!({}), &[]).await;
    t.new_album_user(id(&album), id(&user1), "editor").await;

    let response = t.sync_stream(&auth, TYPES).await;
    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;

    delete_album_user(&t, id(&album), id(&user1)).await;
    let new_response = t.sync_stream(&auth, TYPES).await;
    assert_sync_response(
        &new_response,
        &[record(
            SyncEntityType::AlbumUserDeleteV1,
            json!({ "albumId": id(&album), "userId": id(&user1) }),
        )],
    );

    t.sync_ack_all(&auth, &new_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn shared_user_should_detect_and_sync_a_new_shared_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, auth_user, _) = t.new_sync_auth_user().await;
    let user1 = t.new_user(json!({})).await;
    let album = t.new_album(id(&user1), json!({}), &[]).await;
    t.new_album_user(id(&album), id(&auth_user), "editor").await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_sync_response(
        &response,
        &[
            album_user(json!({ "albumId": id(&album), "role": "owner" })),
            album_user(
                json!({ "albumId": id(&album), "role": "editor", "userId": id(&auth_user) }),
            ),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn shared_user_should_detect_and_sync_an_updated_shared_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, auth_user, _) = t.new_sync_auth_user().await;
    let owner = t.new_user(json!({})).await;
    let user = t.new_user(json!({})).await;
    let album = t.new_album(id(&owner), json!({}), &[]).await;
    t.new_album_user(id(&album), id(&auth_user), "editor").await;
    t.new_album_user(id(&album), id(&user), "editor").await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_sync_response(
        &response,
        &[
            of_type(SyncEntityType::AlbumUserV1),
            of_type(SyncEntityType::AlbumUserV1),
            of_type(SyncEntityType::AlbumUserV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;

    update_role(&t, id(&album), id(&user), "viewer").await;
    let new_response = t.sync_stream(&auth, TYPES).await;
    assert_sync_response(
        &new_response,
        &[album_user(
            json!({ "albumId": id(&album), "role": "viewer", "userId": id(&user) }),
        )],
    );

    t.sync_ack_all(&auth, &new_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn shared_user_should_detect_and_sync_a_deleted_shared_user() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, auth_user, _) = t.new_sync_auth_user().await;
    let owner = t.new_user(json!({})).await;
    let user = t.new_user(json!({})).await;
    let album = t.new_album(id(&owner), json!({}), &[]).await;
    t.new_album_user(id(&album), id(&auth_user), "editor").await;
    t.new_album_user(id(&album), id(&user), "editor").await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_sync_response(
        &response,
        &[
            of_type(SyncEntityType::AlbumUserV1),
            of_type(SyncEntityType::AlbumUserV1),
            of_type(SyncEntityType::AlbumUserV1),
        ],
    );
    t.sync_ack_all(&auth, &response).await;

    t.assert_sync_is_complete(&auth, TYPES).await;
    delete_album_user(&t, id(&album), id(&user)).await;

    let new_response = t.sync_stream(&auth, TYPES).await;
    assert_sync_response(
        &new_response,
        &[record(
            SyncEntityType::AlbumUserDeleteV1,
            json!({ "albumId": id(&album), "userId": id(&user) }),
        )],
    );

    t.sync_ack_all(&auth, &new_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn shared_user_should_backfill_album_users_when_a_user_shares_an_album_with_you() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, auth_user, _) = t.new_sync_auth_user().await;
    let user = t.new_user(json!({})).await;
    let user1 = t.new_user(json!({})).await;
    let user2 = t.new_user(json!({})).await;
    let album1 = t.new_album(id(&user), json!({}), &[]).await;
    let album2 = t.new_album(id(&user), json!({}), &[]).await;
    wait().await;
    t.new_album_user(id(&album1), id(&user1), "editor").await;
    wait().await;
    t.new_album_user(id(&album2), id(&auth_user), "editor")
        .await;
    wait().await;
    t.new_album_user(id(&album1), id(&user2), "editor").await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_sync_response(
        &response,
        &[
            album_user(json!({ "albumId": id(&album2), "role": "owner", "userId": id(&user) })),
            album_user(
                json!({ "albumId": id(&album2), "role": "editor", "userId": id(&auth_user) }),
            ),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.new_album_user(id(&album1), id(&auth_user), "editor")
        .await;

    let new_response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &new_response,
        &[
            record(
                SyncEntityType::AlbumUserBackfillV1,
                json!({ "albumId": id(&album1), "role": "owner", "userId": id(&user) }),
            ),
            record(
                SyncEntityType::AlbumUserBackfillV1,
                json!({ "albumId": id(&album1), "role": "editor", "userId": id(&user1) }),
            ),
            ack_of(SyncEntityType::AlbumUserBackfillV1),
            album_user(json!({ "albumId": id(&album1), "role": "editor", "userId": id(&user2) })),
            album_user(
                json!({ "albumId": id(&album1), "role": "editor", "userId": id(&auth_user) }),
            ),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &new_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}
