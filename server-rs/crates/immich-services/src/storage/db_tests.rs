use std::path::Path;

use immich_core::enums::SystemMetadataKey;
use immich_db::repos::{move_history, system_metadata};
use serde_json::json;
use uuid::Uuid;

use super::bootstrap::bootstrap_with;
use super::moves::{AssetInfo, MoveRequest, move_file};
use super::{PathType, StorageCore, StorageFolder};
use crate::jobs::runtime::tests::TestDb;

fn scratch() -> String {
    std::env::temp_dir()
        .join(format!("immich-c6-{}", Uuid::new_v4()))
        .to_string_lossy()
        .into_owned()
}

#[tokio::test]
async fn bootstrap_writes_and_verifies_mount_files() {
    let Some(db) = TestDb::create("c6_bootstrap", true).await else {
        return;
    };
    let root = scratch();
    let core = StorageCore::new(&root);
    assert!(bootstrap_with(&db.ctx, &core).await.is_ok());
    for folder in StorageFolder::ALL {
        assert!(Path::new(&format!("{root}/{}/.immich", folder.as_str())).exists());
    }
    let flags = system_metadata::get(&db.ctx.db.api, SystemMetadataKey::SystemFlags.as_str()).await;
    assert_eq!(
        flags.ok().flatten(),
        Some(json!({ "mountChecks": {
            "encoded-video": true, "library": true, "upload": true,
            "profile": true, "thumbs": true, "backups": true
        }}))
    );
    let location =
        system_metadata::get(&db.ctx.db.api, SystemMetadataKey::MediaLocation.as_str()).await;
    assert_eq!(location.ok().flatten(), Some(json!({ "location": root })));

    assert!(bootstrap_with(&db.ctx, &core).await.is_ok());
    assert!(std::fs::remove_file(format!("{root}/thumbs/.immich")).is_ok());
    let error = bootstrap_with(&db.ctx, &core)
        .await
        .err()
        .map(|error| error.to_string());
    assert!(
        error.as_deref().is_some_and(
            |message| message.contains("Failed to read: \"<UPLOAD_LOCATION>/thumbs/.immich")
        ),
        "{error:?}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[tokio::test]
async fn move_file_renames_and_recovers_incomplete_moves() {
    let Some(db) = TestDb::create("c6_move", true).await else {
        return;
    };
    let ctx = &db.ctx;
    let root = scratch();
    let core = StorageCore::new(&root);
    assert!(core.mkdir_sync(&root).is_ok());
    let entity = Uuid::new_v4();
    let old_path = format!("{root}/old/a.jpg");
    let new_path = format!("{root}/new/nested/a.jpg");
    assert!(core.ensure_folders(&old_path).is_ok());
    assert!(std::fs::write(&old_path, b"hello").is_ok());

    let request = |old: Option<String>, new: String| OwnedRequest {
        entity_id: entity,
        path_type: PathType::Profile,
        old_path: old,
        new_path: new,
    };
    let first = request(Some(old_path.clone()), new_path.clone());
    assert!(move_file(ctx, &core, first.as_request()).await.is_ok());
    assert!(!Path::new(&old_path).exists());
    assert_eq!(
        std::fs::read(&new_path).ok().as_deref(),
        Some(&b"hello"[..])
    );
    let pending = move_history::get_by_entity(&ctx.db.api, entity, "profile").await;
    assert!(pending.is_ok_and(|row| row.is_none()));

    let final_path = format!("{root}/final/a.jpg");
    let created = move_history::create(&ctx.db.api, entity, "profile", &old_path, &new_path).await;
    assert!(created.is_ok());
    let second = request(Some(new_path.clone()), final_path.clone());
    assert!(move_file(ctx, &core, second.as_request()).await.is_err());

    assert!(std::fs::write(&old_path, b"hello").is_ok());
    let third = request(Some(new_path.clone()), final_path.clone());
    assert!(move_file(ctx, &core, third.as_request()).await.is_ok());
    assert!(Path::new(&final_path).exists());
    assert!(!Path::new(&old_path).exists());
    let pending = move_history::get_by_entity(&ctx.db.api, entity, "profile").await;
    assert!(pending.is_ok_and(|row| row.is_none()));

    let missing = request(
        Some(format!("{root}/missing.jpg")),
        format!("{root}/x/y.jpg"),
    );
    assert!(move_file(ctx, &core, missing.as_request()).await.is_ok());
    let leftover = move_history::get_by_entity(&ctx.db.api, entity, "profile").await;
    assert!(leftover.is_ok_and(|row| row.is_some()));
    let _ = std::fs::remove_dir_all(&root);
}

#[tokio::test]
async fn move_file_finishes_when_only_the_new_file_is_left() {
    let Some(db) = TestDb::create("c6_move_recover", true).await else {
        return;
    };
    let ctx = &db.ctx;
    let root = scratch();
    let core = StorageCore::new(&root);
    let entity = Uuid::new_v4();
    let old_path = format!("{root}/old/a.jpg");
    let new_path = format!("{root}/new/a.jpg");
    assert!(core.ensure_folders(&new_path).is_ok());
    assert!(std::fs::write(&new_path, b"hello").is_ok());
    let created = move_history::create(&ctx.db.api, entity, "original", &old_path, &new_path).await;
    assert!(created.is_ok());

    let moved = move_file(
        ctx,
        &core,
        MoveRequest {
            entity_id: entity,
            owner_id: None,
            path_type: PathType::Original,
            old_path: Some(&old_path),
            new_path: &new_path,
            asset_info: Some(AssetInfo {
                size_in_bytes: 5,
                checksum: immich_core::crypto::hash_sha1("hello").to_vec(),
            }),
        },
    )
    .await;
    assert!(moved.is_ok(), "{:?}", moved.err());
    assert!(Path::new(&new_path).exists());
    let pending = move_history::get_by_entity(&ctx.db.api, entity, "original").await;
    assert!(pending.is_ok_and(|row| row.is_none()));
    let _ = std::fs::remove_dir_all(&root);
}

struct OwnedRequest {
    entity_id: Uuid,
    path_type: PathType,
    old_path: Option<String>,
    new_path: String,
}

impl OwnedRequest {
    fn as_request(&self) -> MoveRequest<'_> {
        MoveRequest {
            entity_id: self.entity_id,
            owner_id: None,
            path_type: self.path_type,
            old_path: self.old_path.as_deref(),
            new_path: &self.new_path,
            asset_info: None,
        }
    }
}
