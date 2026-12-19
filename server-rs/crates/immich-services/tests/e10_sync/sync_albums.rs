use immich_openapi::{SyncEntityType, SyncRequestType};
use serde_json::{Value, json};

use crate::common::{SyncTest, id, matches, of_type};

async fn setup() -> Option<(SyncTest, immich_services::Auth)> {
    let t = SyncTest::new().await?;
    let (auth, user, _) = t.new_sync_auth_user().await;
    t.new_album(id(&user), json!({ "isPinned": true }), &[])
        .await;
    t.new_album(id(&user), json!({ "isPinned": false }), &[])
        .await;
    Some((t, auth))
}

fn of_kind(response: &[Value], kind: SyncEntityType) -> Vec<&Value> {
    response
        .iter()
        .filter(|item| item["type"] == kind.as_str())
        .collect()
}

#[tokio::test]
async fn should_send_the_pinned_state_in_albums_v3() {
    let Some((t, auth)) = setup().await else {
        return;
    };

    let response = t.sync_stream(&auth, &[SyncRequestType::AlbumsV3]).await;

    let albums = of_kind(&response, SyncEntityType::AlbumV3);
    assert_eq!(albums.len(), 2);
    let mut pinned: Vec<bool> = albums
        .iter()
        .map(|album| album["data"]["isPinned"].as_bool().expect("isPinned"))
        .collect();
    pinned.sort();
    assert_eq!(pinned, [false, true]);
    let last = response.last().expect("last");
    assert!(matches(&of_type(SyncEntityType::SyncCompleteV1), last));
    t.finish().await;
}

#[tokio::test]
async fn should_not_send_the_pinned_state_in_albums_v2() {
    let Some((t, auth)) = setup().await else {
        return;
    };

    let response = t.sync_stream(&auth, &[SyncRequestType::AlbumsV2]).await;

    let albums = of_kind(&response, SyncEntityType::AlbumV2);
    assert_eq!(albums.len(), 2);
    for album in albums {
        assert!(album["data"].get("isPinned").is_none(), "{album}");
    }
    let last = response.last().expect("last");
    assert!(matches(&of_type(SyncEntityType::SyncCompleteV1), last));
    t.finish().await;
}
