use chrono::{Duration, TimeZone, Utc};
use immich_db::repos::cleanup::{AssetDeletionFile, AssetDeletionRow};
use sqlx::types::Json;
use uuid::Uuid;

use super::asset::{StackAction, stack_action};
use super::{deletion_files, is_ready_for_deletion, user_folders};
use crate::storage::StorageCore;

fn file(file_type: &str, is_edited: bool, path: &str) -> AssetDeletionFile {
    AssetDeletionFile {
        path: path.to_owned(),
        file_type: file_type.to_owned(),
        is_edited,
    }
}

fn all_files() -> Vec<AssetDeletionFile> {
    vec![
        file("sidecar", false, "/s.xmp"),
        file("encoded_video", false, "/v.mp4"),
        file("thumbnail", true, "/t_e.webp"),
        file("preview", true, "/p_e.jpeg"),
        file("fullsize", true, "/f_e.jpeg"),
        file("fullsize", false, "/f.jpeg"),
        file("preview", false, "/p.jpeg"),
        file("thumbnail", false, "/t.webp"),
    ]
}

#[test]
fn deletion_files_keep_node_order_without_originals() {
    assert_eq!(
        deletion_files(&all_files(), "/o.jpg", false),
        [
            "/t.webp",
            "/p.jpeg",
            "/f.jpeg",
            "/f_e.jpeg",
            "/p_e.jpeg",
            "/t_e.webp",
            "/v.mp4"
        ]
    );
}

#[test]
fn deletion_files_append_sidecar_and_original_on_disk_delete() {
    let files = deletion_files(&all_files(), "/o.jpg", true);
    assert_eq!(&files[7..], ["/s.xmp", "/o.jpg"]);
}

#[test]
fn deletion_files_skip_missing_and_empty_paths() {
    let files = vec![
        file("thumbnail", false, ""),
        file("preview", false, "/p.jpeg"),
    ];
    assert_eq!(deletion_files(&files, "", true), ["/p.jpeg"]);
    assert!(deletion_files(&[], "/o.jpg", false).is_empty());
}

fn asset(id: u128, primary: Option<u128>, stack_assets: &[u128]) -> AssetDeletionRow {
    AssetDeletionRow {
        id: Uuid::from_u128(id),
        library_id: None,
        owner_id: Uuid::from_u128(99),
        live_photo_video_id: None,
        original_path: String::new(),
        is_offline: false,
        file_size_in_byte: None,
        files: Json(Vec::new()),
        stack_id: primary.map(|_| Uuid::from_u128(50)),
        stack_primary_asset_id: primary.map(Uuid::from_u128),
        stack_asset_ids: primary
            .map(|_| stack_assets.iter().copied().map(Uuid::from_u128).collect()),
    }
}

#[test]
fn stack_action_without_stack_keeps() {
    assert_eq!(stack_action(&asset(1, None, &[])), StackAction::Keep);
}

#[test]
fn stack_action_dissolves_two_asset_stack() {
    let stack = Uuid::from_u128(50);
    assert_eq!(
        stack_action(&asset(1, Some(1), &[2])),
        StackAction::Dissolve(stack)
    );
    assert_eq!(
        stack_action(&asset(2, Some(1), &[2])),
        StackAction::Dissolve(stack)
    );
}

#[test]
fn stack_action_promotes_first_remaining_when_primary_deleted() {
    assert_eq!(
        stack_action(&asset(1, Some(1), &[2, 3])),
        StackAction::Promote(Uuid::from_u128(50), Uuid::from_u128(2))
    );
}

#[test]
fn stack_action_keeps_when_non_primary_deleted_from_large_stack() {
    assert_eq!(stack_action(&asset(2, Some(1), &[2, 3])), StackAction::Keep);
}

#[test]
fn stack_action_counts_only_visible_remaining_assets() {
    assert_eq!(
        stack_action(&asset(1, Some(1), &[])),
        StackAction::Dissolve(Uuid::from_u128(50))
    );
}

#[test]
fn ready_for_deletion_requires_delay_to_pass() {
    let now = Utc.with_ymd_and_hms(2026, 1, 10, 0, 0, 0).single();
    let Some(now) = now else {
        panic!("invalid date");
    };
    assert!(!is_ready_for_deletion(None, 7, now));
    assert!(!is_ready_for_deletion(
        Some(now - Duration::days(7)),
        7,
        now
    ));
    assert!(is_ready_for_deletion(
        Some(now - Duration::days(7) - Duration::milliseconds(1)),
        7,
        now
    ));
}

#[test]
fn user_folders_match_storage_core_layout() {
    let storage = StorageCore::new("/data");
    let id = Uuid::from_u128(7);
    assert_eq!(
        user_folders(&storage, id, None),
        [
            format!("/data/library/{id}"),
            format!("/data/upload/{id}"),
            format!("/data/profile/{id}"),
            format!("/data/thumbs/{id}"),
            format!("/data/encoded-video/{id}"),
        ]
    );
    assert_eq!(
        user_folders(&storage, id, Some("label"))[0],
        "/data/library/label"
    );
    assert_eq!(
        user_folders(&storage, id, Some(""))[0],
        format!("/data/library/{id}")
    );
}
