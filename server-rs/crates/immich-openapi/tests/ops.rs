use std::collections::HashSet;

use immich_openapi::meta::route_to_error_message;
use immich_openapi::{
    HttpMethod, OPERATIONS, OperationId, Permission, PermissionRequirement, RequestBody,
    ResponseKind,
};

#[test]
fn has_every_operation_once() {
    assert_eq!(OPERATIONS.len(), 302);
    assert_eq!(OperationId::ALL.len(), 302);
    let mut routes = HashSet::new();
    for (index, meta) in OPERATIONS.iter().enumerate() {
        assert_eq!(meta.id.index(), index);
        assert_eq!(meta.id.as_str(), meta.operation_id);
        assert_eq!(meta.operation_id.parse::<OperationId>(), Ok(meta.id));
        assert!(
            routes.insert((meta.method, meta.path)),
            "duplicate route {} {}",
            meta.method,
            meta.path
        );
        assert!(meta.path.starts_with('/') && !meta.path.starts_with("/api/"));
        assert!(!meta.path.contains(':'));
    }
}

#[test]
fn error_messages_follow_route_to_error_message() {
    for meta in OPERATIONS {
        assert_eq!(
            meta.error_message,
            route_to_error_message(meta.operation_id)
        );
    }
    assert_eq!(
        OperationId::GetAssetInfo.meta().error_message,
        "Failed to get asset info"
    );
    assert_eq!(
        route_to_error_message("getAPIKeys"),
        "Failed to get apikeys"
    );
}

#[test]
fn metadata_matches_spec() {
    let meta = OperationId::GetAssetInfo.meta();
    assert_eq!(meta.method, HttpMethod::Get);
    assert_eq!(meta.path, "/assets/{id}");
    assert_eq!(meta.full_path(), "/api/assets/{id}");
    assert_eq!(meta.success_status, 200);
    assert!(meta.auth.shared_link);
    assert_eq!(
        meta.auth.permission,
        PermissionRequirement::Required(Permission::AssetRead)
    );
    assert_eq!(
        meta.response,
        ResponseKind::Json {
            schema: "AssetResponseDto",
            array: false
        }
    );

    let login = OperationId::Login.meta();
    assert!(login.auth.public);
    assert_eq!(login.success_status, 201);
    assert_eq!(
        login.request_body,
        RequestBody::Json {
            schema: "LoginCredentialDto",
            required: true
        }
    );

    assert!(OperationId::SignUpAdmin.meta().auth.setup);
    assert_eq!(
        OperationId::GetMyApiKey.meta().auth.permission,
        PermissionRequirement::NotRequired
    );
    assert!(OperationId::SearchUsersAdmin.meta().auth.admin_only);
    assert_eq!(
        OperationId::UploadAsset.meta().request_body,
        RequestBody::Multipart {
            schema: "AssetMediaCreateDto",
            required: true
        }
    );
    assert_eq!(
        OperationId::DownloadAsset.meta().response,
        ResponseKind::Binary {
            content_type: "application/octet-stream"
        }
    );
    assert_eq!(
        OperationId::DeleteAlbum.meta().response,
        ResponseKind::Empty
    );
}

#[test]
fn counts_match_spec_extensions() {
    let public = OPERATIONS.iter().filter(|meta| meta.auth.public).count();
    let admin = OPERATIONS
        .iter()
        .filter(|meta| meta.auth.admin_only)
        .count();
    let permission = OPERATIONS
        .iter()
        .filter(|meta| matches!(meta.auth.permission, PermissionRequirement::Required(_)))
        .count();
    assert_eq!(public, 21);
    assert_eq!(admin, 62);
    assert_eq!(permission, 267);
}
