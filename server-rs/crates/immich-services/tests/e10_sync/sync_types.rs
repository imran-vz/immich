use immich_openapi::SyncRequestType;
use immich_services::sync::SYNC_TYPES_ORDER;

#[test]
fn should_have_all_the_types_in_the_ordering_variable() {
    for kind in SyncRequestType::ALL {
        assert!(SYNC_TYPES_ORDER.contains(kind), "{kind:?} missing");
    }
    assert_eq!(SYNC_TYPES_ORDER.len(), SyncRequestType::ALL.len());
}

#[test]
fn should_ensure_album_follows_albums_assets() {
    let album_index = SYNC_TYPES_ORDER
        .iter()
        .position(|kind| *kind == SyncRequestType::AlbumsV2);
    let album_assets_index = SYNC_TYPES_ORDER
        .iter()
        .position(|kind| *kind == SyncRequestType::AlbumAssetsV2);
    assert!(album_index > album_assets_index);
}
