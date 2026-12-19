use immich_openapi::{SyncEntityType, SyncRequestType};
use serde_json::{Value, json};

use crate::common::{ANY, SyncTest, assert_matches, id, of_type, partial};

const V2: &[SyncRequestType] = &[SyncRequestType::AssetFacesV2];
const V3: &[SyncRequestType] = &[SyncRequestType::AssetFacesV3];

async fn delete_asset_face(t: &SyncTest, face_id: &str) {
    t.exec(&format!(
        "delete from \"asset_face\" where \"asset_face\".\"id\" = '{face_id}'"
    ))
    .await;
}

fn face_fields(face: &Value, asset: &Value, person: &Value) -> Value {
    json!({
        "id": id(face),
        "assetId": id(asset),
        "personId": person["personGroupId"],
        "imageWidth": face["imageWidth"],
        "imageHeight": face["imageHeight"],
        "boundingBoxX1": face["boundingBoxX1"],
        "boundingBoxY1": face["boundingBoxY1"],
        "boundingBoxX2": face["boundingBoxX2"],
        "boundingBoxY2": face["boundingBoxY2"],
        "sourceType": face["sourceType"],
    })
}

fn with_visibility_fields(mut fields: Value) -> Value {
    crate::common::merge(&mut fields, json!({ "deletedAt": null, "isVisible": true }));
    fields
}

async fn new_person(t: &SyncTest, owner_id: &str) -> Value {
    let group_id = crate::common::new_uuid();
    t.exec(&format!(
        "insert into \"person_group\" (\"id\", \"clusterGroupId\") select '{group_id}', \"clusterGroupId\" from \"user\" where \"id\" = '{owner_id}'"
    ))
    .await;
    t.new_person(owner_id, json!({ "personGroupId": group_id }))
        .await
}

async fn new_face_with_person(t: &SyncTest, owner_id: &str) -> (Value, Value, Value) {
    let asset = t.new_asset(json!({ "ownerId": owner_id })).await;
    let person = new_person(t, owner_id).await;
    let face = t
        .new_asset_face(json!({ "assetId": id(&asset), "personGroupId": person["personGroupId"] }))
        .await;
    (asset, person, face)
}

async fn detect_and_sync_the_first_asset_face_v2() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let (asset, person, face) = new_face_with_person(&t, id(&user)).await;

    let response = t.sync_stream(&auth, V2).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": partial(face_fields(&face, &asset, &person)),
                "type": "AssetFaceV2",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, V2).await;
    t.finish().await;
}

async fn detect_and_sync_a_deleted_asset_face_v2() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    let face = t.new_asset_face(json!({ "assetId": id(&asset) })).await;
    delete_asset_face(&t, id(&face)).await;

    let response = t.sync_stream(&auth, V2).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": { "assetFaceId": id(&face) },
                "type": "AssetFaceDeleteV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, V2).await;
    t.finish().await;
}

async fn not_sync_for_an_unrelated_user_v2() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let session = t.new_session(id(&user2)).await;
    let asset = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    let face = t.new_asset_face(json!({ "assetId": id(&asset) })).await;
    let auth2 = SyncTest::auth_for(&user2, Some(&session));

    assert_matches(
        &t.sync_stream(&auth2, V2).await,
        &[
            of_type(SyncEntityType::AssetFaceV2),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.assert_sync_is_complete(&auth, V2).await;

    delete_asset_face(&t, id(&face)).await;

    assert_matches(
        &t.sync_stream(&auth2, V2).await,
        &[
            of_type(SyncEntityType::AssetFaceDeleteV1),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.assert_sync_is_complete(&auth, V2).await;
    t.finish().await;
}

#[tokio::test]
async fn v2_should_detect_and_sync_the_first_asset_face() {
    detect_and_sync_the_first_asset_face_v2().await;
}

#[tokio::test]
async fn v2_should_detect_and_sync_a_deleted_asset_face() {
    detect_and_sync_a_deleted_asset_face_v2().await;
}

#[tokio::test]
async fn v2_should_not_sync_an_asset_face_or_asset_face_delete_for_an_unrelated_user() {
    not_sync_for_an_unrelated_user_v2().await;
}

#[tokio::test]
async fn v2_repeat_should_detect_and_sync_the_first_asset_face() {
    detect_and_sync_the_first_asset_face_v2().await;
}

#[tokio::test]
async fn v2_repeat_should_detect_and_sync_a_deleted_asset_face() {
    detect_and_sync_a_deleted_asset_face_v2().await;
}

#[tokio::test]
async fn v2_repeat_should_not_sync_an_asset_face_or_asset_face_delete_for_an_unrelated_user() {
    not_sync_for_an_unrelated_user_v2().await;
}

#[tokio::test]
async fn v2_should_contain_the_deleted_at_and_is_visible_fields_in_asset_face_v2() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let (asset, person, face) = new_face_with_person(&t, id(&user)).await;

    let response = t.sync_stream(&auth, V2).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": partial(with_visibility_fields(face_fields(&face, &asset, &person))),
                "type": "AssetFaceV2",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, V2).await;

    delete_asset_face(&t, id(&face)).await;

    let response = t.sync_stream(&auth, V2).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": { "assetFaceId": id(&face) },
                "type": "AssetFaceDeleteV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, V2).await;
    t.finish().await;
}

#[tokio::test]
async fn v3_should_detect_and_sync_the_first_asset_face() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let (asset, person, face) = new_face_with_person(&t, id(&user)).await;

    let response = t.sync_stream(&auth, V3).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": with_visibility_fields(face_fields(&face, &asset, &person)),
                "type": "AssetFaceV3",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, V3).await;
    t.finish().await;
}

#[tokio::test]
async fn v3_should_sync_an_asset_face_without_a_person() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    let face = t.new_asset_face(json!({ "assetId": id(&asset) })).await;

    let response = t.sync_stream(&auth, V3).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": partial(json!({ "id": id(&face), "assetId": id(&asset), "personId": null })),
                "type": "AssetFaceV3",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.finish().await;
}

#[tokio::test]
async fn v3_should_sync_an_asset_face_belonging_to_another_user_in_the_same_cluster_group() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t
        .new_user(json!({ "clusterGroupId": user["clusterGroupId"] }))
        .await;
    let (asset, person, face) = new_face_with_person(&t, id(&user2)).await;

    let response = t.sync_stream(&auth, V3).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": partial(json!({
                    "id": id(&face),
                    "assetId": id(&asset),
                    "personId": person["personGroupId"],
                })),
                "type": "AssetFaceV3",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, V3).await;
    t.finish().await;
}

#[tokio::test]
async fn v3_should_detect_and_sync_an_updated_asset_face_for_another_user_in_the_same_cluster_group()
 {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t
        .new_user(json!({ "clusterGroupId": user["clusterGroupId"] }))
        .await;
    let (_, _, face) = new_face_with_person(&t, id(&user2)).await;

    let response = t.sync_stream(&auth, V3).await;
    assert_matches(
        &response,
        &[
            of_type(SyncEntityType::AssetFaceV3),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, V3).await;

    t.exec(&format!(
        "update \"asset_face\" set \"deletedAt\" = now() where \"asset_face\".\"id\" = '{}'",
        id(&face)
    ))
    .await;

    let response = t.sync_stream(&auth, V3).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": partial(json!({ "id": id(&face), "deletedAt": ANY })),
                "type": "AssetFaceV3",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    assert!(
        response[0]["data"]["deletedAt"].is_string(),
        "deletedAt must be a string: {}",
        response[0]
    );
    t.finish().await;
}

#[tokio::test]
async fn v3_should_detect_and_sync_a_deleted_asset_face() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let (_, _, face) = new_face_with_person(&t, id(&user)).await;
    delete_asset_face(&t, id(&face)).await;

    let response = t.sync_stream(&auth, V3).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": { "assetFaceId": id(&face) },
                "type": "AssetFaceDeleteV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, V3).await;
    t.finish().await;
}

#[tokio::test]
async fn v3_should_detect_and_sync_a_deleted_asset_face_belonging_to_another_user_in_the_same_cluster_group()
 {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t
        .new_user(json!({ "clusterGroupId": user["clusterGroupId"] }))
        .await;
    let (_, _, face) = new_face_with_person(&t, id(&user2)).await;
    delete_asset_face(&t, id(&face)).await;

    let response = t.sync_stream(&auth, V3).await;
    assert_matches(
        &response,
        &[
            json!({
                "ack": ANY,
                "data": { "assetFaceId": id(&face) },
                "type": "AssetFaceDeleteV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.finish().await;
}

#[tokio::test]
async fn v3_should_not_sync_an_asset_face_or_asset_face_delete_for_a_user_in_a_different_cluster_group()
 {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let session = t.new_session(id(&user2)).await;
    let (_, _, face) = new_face_with_person(&t, id(&user2)).await;
    let auth2 = SyncTest::auth_for(&user2, Some(&session));

    assert_matches(
        &t.sync_stream(&auth2, V3).await,
        &[
            of_type(SyncEntityType::AssetFaceV3),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.assert_sync_is_complete(&auth, V3).await;

    delete_asset_face(&t, id(&face)).await;

    assert_matches(
        &t.sync_stream(&auth2, V3).await,
        &[
            of_type(SyncEntityType::AssetFaceDeleteV1),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.assert_sync_is_complete(&auth, V3).await;
    t.finish().await;
}

async fn not_sync_again_when_asset_changes(set: &str) {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    t.new_asset_face(json!({ "assetId": id(&asset) })).await;
    let response = t.sync_stream(&auth, V3).await;
    t.sync_ack_all(&auth, &response).await;

    t.exec(&format!(
        "update \"asset\" set {set} where \"id\" = '{}'",
        id(&asset)
    ))
    .await;

    t.assert_sync_is_complete(&auth, V3).await;
    t.finish().await;
}

#[tokio::test]
async fn v3_should_not_sync_an_asset_face_again_when_its_asset_is_archived() {
    not_sync_again_when_asset_changes("\"visibility\" = 'archive'").await;
}

#[tokio::test]
async fn v3_should_not_sync_an_asset_face_again_when_its_asset_is_trashed() {
    not_sync_again_when_asset_changes("\"deletedAt\" = now()").await;
}

#[tokio::test]
async fn v3_should_not_sync_an_asset_face_again_when_its_asset_is_favorited() {
    not_sync_again_when_asset_changes("\"isFavorite\" = true").await;
}

#[tokio::test]
async fn v3_should_detect_and_sync_a_deleted_asset_face_without_a_person() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    let face = t.new_asset_face(json!({ "assetId": id(&asset) })).await;
    delete_asset_face(&t, id(&face)).await;

    assert_matches(
        &t.sync_stream(&auth, V3).await,
        &[
            json!({ "ack": ANY, "data": { "assetFaceId": id(&face) }, "type": "AssetFaceDeleteV1" }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.finish().await;
}
