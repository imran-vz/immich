#![allow(clippy::too_many_lines)]

use crate::adapter::Call;
use crate::handlers;

use axum::Router;
use axum::extract::{Request, State};
use axum::response::Response;
use axum::routing::{delete, get, options, post, put};
use immich_core::error::ApiResult;
use immich_openapi::OperationId;
use immich_services::Ctx;

pub const ROUTE_TEMPLATES: &[&str] = &[
    "/api/activities",
    "/api/activities/statistics",
    "/api/activities/{id}",
    "/api/admin/auth/unlink-all",
    "/api/admin/config",
    "/api/admin/config/defaults",
    "/api/admin/config/fields",
    "/api/admin/config/storage-template",
    "/api/admin/config/storage-template/preview",
    "/api/admin/database-backups",
    "/api/admin/database-backups/start-restore",
    "/api/admin/database-backups/upload",
    "/api/admin/database-backups/{filename}",
    "/api/admin/integrity/report",
    "/api/admin/integrity/report/{id}",
    "/api/admin/integrity/report/{id}/file",
    "/api/admin/integrity/report/{type}/csv",
    "/api/admin/integrity/summary",
    "/api/admin/maintenance",
    "/api/admin/maintenance/detect-install",
    "/api/admin/maintenance/login",
    "/api/admin/maintenance/status",
    "/api/admin/notifications",
    "/api/admin/notifications/templates/{name}",
    "/api/admin/notifications/templates/{name}/preview",
    "/api/admin/notifications/test-apprise",
    "/api/admin/notifications/test-email",
    "/api/admin/users",
    "/api/admin/users/{id}",
    "/api/admin/users/{id}/calendar-heatmap",
    "/api/admin/users/{id}/preferences",
    "/api/admin/users/{id}/restore",
    "/api/admin/users/{id}/sessions",
    "/api/admin/users/{id}/statistics",
    "/api/albums",
    "/api/albums/assets",
    "/api/albums/statistics",
    "/api/albums/{id}",
    "/api/albums/{id}/assets",
    "/api/albums/{id}/contributions",
    "/api/albums/{id}/map-markers",
    "/api/albums/{id}/user/{userId}",
    "/api/albums/{id}/users",
    "/api/api-keys",
    "/api/api-keys/me",
    "/api/api-keys/{id}",
    "/api/api-keys/{id}/rotate",
    "/api/asset-files",
    "/api/asset-files/{id}",
    "/api/asset-files/{id}/download",
    "/api/assets",
    "/api/assets/bulk-upload-check",
    "/api/assets/copy",
    "/api/assets/jobs",
    "/api/assets/metadata",
    "/api/assets/statistics",
    "/api/assets/{id}",
    "/api/assets/{id}/edits",
    "/api/assets/{id}/metadata",
    "/api/assets/{id}/metadata/{key}",
    "/api/assets/{id}/ocr",
    "/api/assets/{id}/original",
    "/api/assets/{id}/thumbnail",
    "/api/assets/{id}/video/playback",
    "/api/assets/{id}/video/stream/main.m3u8",
    "/api/assets/{id}/video/stream/{sessionId}",
    "/api/assets/{id}/video/stream/{sessionId}/{variantIndex}/playlist.m3u8",
    "/api/assets/{id}/video/stream/{sessionId}/{variantIndex}/{filename}",
    "/api/auth/admin-sign-up",
    "/api/auth/change-password",
    "/api/auth/code",
    "/api/auth/exchange",
    "/api/auth/login",
    "/api/auth/logout",
    "/api/auth/pin-code",
    "/api/auth/session/lock",
    "/api/auth/session/unlock",
    "/api/auth/status",
    "/api/auth/validateToken",
    "/api/cluster-groups/requests",
    "/api/cluster-groups/requests/{id}",
    "/api/cluster-groups/requests/{id}/accept",
    "/api/cluster-groups/{id}/leave",
    "/api/cluster-groups/{id}/regenerate-people",
    "/api/cluster-groups/{id}/requests",
    "/api/cluster-groups/{id}/users",
    "/api/config",
    "/api/config/defaults",
    "/api/download/archive",
    "/api/download/info",
    "/api/duplicates",
    "/api/duplicates/resolve",
    "/api/duplicates/{id}",
    "/api/faces",
    "/api/faces/{id}",
    "/api/jobs",
    "/api/jobs/{name}",
    "/api/libraries",
    "/api/libraries/{id}",
    "/api/libraries/{id}/scan",
    "/api/libraries/{id}/statistics",
    "/api/libraries/{id}/validate",
    "/api/map/markers",
    "/api/map/reverse-geocode",
    "/api/memories",
    "/api/memories/statistics",
    "/api/memories/{id}",
    "/api/memories/{id}/assets",
    "/api/notifications",
    "/api/notifications/apprise/tags",
    "/api/notifications/{id}",
    "/api/oauth/authorize",
    "/api/oauth/backchannel-logout",
    "/api/oauth/callback",
    "/api/oauth/link",
    "/api/oauth/mobile-redirect",
    "/api/oauth/unlink",
    "/api/partners",
    "/api/partners/{id}",
    "/api/passkeys",
    "/api/passkeys/authentication/finish",
    "/api/passkeys/authentication/start",
    "/api/passkeys/registration/finish",
    "/api/passkeys/registration/start",
    "/api/passkeys/{id}",
    "/api/people",
    "/api/people/merge",
    "/api/people/users",
    "/api/people/{id}",
    "/api/people/{id}/merge",
    "/api/people/{id}/reassign",
    "/api/people/{id}/statistics",
    "/api/people/{id}/thumbnail",
    "/api/plugins",
    "/api/plugins/methods",
    "/api/plugins/templates",
    "/api/plugins/{id}",
    "/api/public/config",
    "/api/public/config/defaults",
    "/api/queues",
    "/api/queues/{name}",
    "/api/queues/{name}/jobs",
    "/api/search/cities",
    "/api/search/explore",
    "/api/search/large-assets",
    "/api/search/metadata",
    "/api/search/person",
    "/api/search/places",
    "/api/search/random",
    "/api/search/smart",
    "/api/search/statistics",
    "/api/search/suggestions",
    "/api/server/about",
    "/api/server/apk-links",
    "/api/server/config",
    "/api/server/features",
    "/api/server/license",
    "/api/server/media-types",
    "/api/server/ping",
    "/api/server/statistics",
    "/api/server/storage",
    "/api/server/version",
    "/api/server/version-check",
    "/api/server/version-history",
    "/api/sessions",
    "/api/sessions/{id}",
    "/api/sessions/{id}/lock",
    "/api/shared-links",
    "/api/shared-links/login",
    "/api/shared-links/me",
    "/api/shared-links/{id}",
    "/api/shared-links/{id}/assets",
    "/api/stacks",
    "/api/stacks/{id}",
    "/api/stacks/{id}/assets/{assetId}",
    "/api/sync/ack",
    "/api/sync/stream",
    "/api/system-config",
    "/api/system-config/defaults",
    "/api/system-config/storage-template-options",
    "/api/system-metadata/admin-onboarding",
    "/api/system-metadata/reverse-geocoding-state",
    "/api/system-metadata/version-check-state",
    "/api/tags",
    "/api/tags/assets",
    "/api/tags/assets/search",
    "/api/tags/{id}",
    "/api/tags/{id}/assets",
    "/api/timeline/bucket",
    "/api/timeline/buckets",
    "/api/trash/empty",
    "/api/trash/restore",
    "/api/trash/restore/assets",
    "/api/uploads",
    "/api/uploads/{id}",
    "/api/uploads/{id}/sidecar",
    "/api/users",
    "/api/users/me",
    "/api/users/me/calendar-heatmap",
    "/api/users/me/license",
    "/api/users/me/onboarding",
    "/api/users/me/preferences",
    "/api/users/profile-image",
    "/api/users/{id}",
    "/api/users/{id}/profile-image",
    "/api/view/folder",
    "/api/view/folder/unique-paths",
    "/api/workflows",
    "/api/workflows/triggers",
    "/api/workflows/{id}",
    "/api/workflows/{id}/logs",
    "/api/workflows/{id}/share",
];

pub fn router() -> Router<Ctx> {
    Router::new()
        .route("/api/activities", get(get_activities).post(create_activity))
        .route("/api/activities/statistics", get(get_activity_statistics))
        .route("/api/activities/{id}", delete(delete_activity))
        .route(
            "/api/admin/auth/unlink-all",
            post(unlink_all_o_auth_accounts_admin),
        )
        .route(
            "/api/admin/config",
            get(get_admin_config)
                .put(update_admin_config)
                .patch(update_admin_config_patch),
        )
        .route("/api/admin/config/defaults", get(get_admin_config_defaults))
        .route("/api/admin/config/fields", get(get_admin_config_fields))
        .route(
            "/api/admin/config/storage-template",
            get(get_admin_storage_template_options),
        )
        .route(
            "/api/admin/config/storage-template/preview",
            post(preview_storage_template),
        )
        .route(
            "/api/admin/database-backups",
            delete(delete_database_backup).get(list_database_backups),
        )
        .route(
            "/api/admin/database-backups/start-restore",
            post(start_database_restore_flow),
        )
        .route(
            "/api/admin/database-backups/upload",
            post(upload_database_backup),
        )
        .route(
            "/api/admin/database-backups/{filename}",
            get(download_database_backup),
        )
        .route("/api/admin/integrity/report", get(get_integrity_report))
        .route(
            "/api/admin/integrity/report/{id}",
            delete(delete_integrity_report),
        )
        .route(
            "/api/admin/integrity/report/{id}/file",
            get(get_integrity_report_file),
        )
        .route(
            "/api/admin/integrity/report/{type}/csv",
            get(get_integrity_report_csv),
        )
        .route(
            "/api/admin/integrity/summary",
            get(get_integrity_report_summary),
        )
        .route("/api/admin/maintenance", post(set_maintenance_mode))
        .route(
            "/api/admin/maintenance/detect-install",
            get(detect_prior_install),
        )
        .route("/api/admin/maintenance/login", post(maintenance_login))
        .route("/api/admin/maintenance/status", get(get_maintenance_status))
        .route("/api/admin/notifications", post(create_notification))
        .route(
            "/api/admin/notifications/templates/{name}",
            post(get_notification_template_admin),
        )
        .route(
            "/api/admin/notifications/templates/{name}/preview",
            post(preview_notification_template_admin),
        )
        .route(
            "/api/admin/notifications/test-apprise",
            post(send_test_apprise_admin),
        )
        .route(
            "/api/admin/notifications/test-email",
            post(send_test_email_admin),
        )
        .route(
            "/api/admin/users",
            get(search_users_admin).post(create_user_admin),
        )
        .route(
            "/api/admin/users/{id}",
            delete(delete_user_admin)
                .get(get_user_admin)
                .patch(update_user_admin)
                .put(update_user_admin_put),
        )
        .route(
            "/api/admin/users/{id}/calendar-heatmap",
            get(get_user_calendar_heatmap_admin),
        )
        .route(
            "/api/admin/users/{id}/preferences",
            get(get_user_preferences_admin)
                .patch(update_user_preferences_admin)
                .put(update_user_preferences_admin_put),
        )
        .route("/api/admin/users/{id}/restore", post(restore_user_admin))
        .route(
            "/api/admin/users/{id}/sessions",
            get(get_user_sessions_admin),
        )
        .route(
            "/api/admin/users/{id}/statistics",
            get(get_user_statistics_admin),
        )
        .route("/api/albums", get(get_all_albums).post(create_album))
        .route("/api/albums/assets", put(add_assets_to_albums))
        .route("/api/albums/statistics", get(get_album_statistics))
        .route(
            "/api/albums/{id}",
            delete(delete_album)
                .get(get_album_info)
                .patch(update_album_info),
        )
        .route(
            "/api/albums/{id}/assets",
            delete(remove_asset_from_album).put(add_assets_to_album),
        )
        .route(
            "/api/albums/{id}/contributions",
            get(get_album_contributions),
        )
        .route("/api/albums/{id}/map-markers", get(get_album_map_markers))
        .route(
            "/api/albums/{id}/user/{userId}",
            delete(remove_user_from_album).put(update_album_user),
        )
        .route("/api/albums/{id}/users", put(add_users_to_album))
        .route("/api/api-keys", get(get_api_keys).post(create_api_key))
        .route("/api/api-keys/me", get(get_my_api_key))
        .route(
            "/api/api-keys/{id}",
            delete(delete_api_key)
                .get(get_api_key)
                .patch(update_api_key)
                .put(update_api_key_put),
        )
        .route("/api/api-keys/{id}/rotate", post(rotate_api_key))
        .route("/api/asset-files", get(search_asset_files))
        .route(
            "/api/asset-files/{id}",
            delete(delete_asset_file).get(get_asset_file),
        )
        .route("/api/asset-files/{id}/download", get(download_asset_file))
        .route(
            "/api/assets",
            delete(delete_assets)
                .patch(update_assets)
                .post(upload_asset)
                .put(update_assets_put),
        )
        .route("/api/assets/bulk-upload-check", post(check_bulk_upload))
        .route("/api/assets/copy", put(copy_asset))
        .route("/api/assets/jobs", post(run_asset_jobs))
        .route(
            "/api/assets/metadata",
            delete(delete_bulk_asset_metadata).put(update_bulk_asset_metadata),
        )
        .route("/api/assets/statistics", get(get_asset_statistics))
        .route(
            "/api/assets/{id}",
            get(get_asset_info)
                .patch(update_asset)
                .put(update_asset_put),
        )
        .route(
            "/api/assets/{id}/edits",
            delete(remove_asset_edits)
                .get(get_asset_edits)
                .put(edit_asset),
        )
        .route(
            "/api/assets/{id}/metadata",
            get(get_asset_metadata).put(update_asset_metadata),
        )
        .route(
            "/api/assets/{id}/metadata/{key}",
            delete(delete_asset_metadata).get(get_asset_metadata_by_key),
        )
        .route("/api/assets/{id}/ocr", get(get_asset_ocr))
        .route("/api/assets/{id}/original", get(download_asset))
        .route("/api/assets/{id}/thumbnail", get(view_asset))
        .route("/api/assets/{id}/video/playback", get(play_asset_video))
        .route(
            "/api/assets/{id}/video/stream/main.m3u8",
            get(get_main_playlist),
        )
        .route(
            "/api/assets/{id}/video/stream/{sessionId}",
            delete(end_session),
        )
        .route(
            "/api/assets/{id}/video/stream/{sessionId}/{variantIndex}/playlist.m3u8",
            get(get_media_playlist),
        )
        .route(
            "/api/assets/{id}/video/stream/{sessionId}/{variantIndex}/{filename}",
            get(get_segment),
        )
        .route("/api/auth/admin-sign-up", post(sign_up_admin))
        .route("/api/auth/change-password", post(change_password))
        .route("/api/auth/code", post(create_auth_code))
        .route("/api/auth/exchange", post(exchange_auth_code))
        .route("/api/auth/login", post(login))
        .route("/api/auth/logout", post(logout))
        .route(
            "/api/auth/pin-code",
            delete(reset_pin_code)
                .post(setup_pin_code)
                .put(change_pin_code),
        )
        .route("/api/auth/session/lock", post(lock_auth_session))
        .route("/api/auth/session/unlock", post(unlock_auth_session))
        .route("/api/auth/status", get(get_auth_status))
        .route("/api/auth/validateToken", post(validate_access_token))
        .route(
            "/api/cluster-groups/requests",
            get(get_cluster_group_requests),
        )
        .route(
            "/api/cluster-groups/requests/{id}",
            delete(delete_cluster_group_request),
        )
        .route(
            "/api/cluster-groups/requests/{id}/accept",
            post(accept_cluster_group_request),
        )
        .route("/api/cluster-groups/{id}/leave", post(leave_cluster_group))
        .route(
            "/api/cluster-groups/{id}/regenerate-people",
            post(cluster_group_regenerate_people),
        )
        .route(
            "/api/cluster-groups/{id}/requests",
            get(get_cluster_group_requests_for_group).put(create_cluster_group_request),
        )
        .route(
            "/api/cluster-groups/{id}/users",
            get(get_cluster_group_users),
        )
        .route("/api/config", get(get_user_config))
        .route("/api/config/defaults", get(get_user_config_defaults))
        .route("/api/download/archive", post(download_archive))
        .route("/api/download/info", post(get_download_info))
        .route(
            "/api/duplicates",
            delete(delete_duplicates).get(get_asset_duplicates),
        )
        .route("/api/duplicates/resolve", post(resolve_duplicates))
        .route("/api/duplicates/{id}", delete(delete_duplicate))
        .route("/api/faces", get(get_faces).post(create_face))
        .route(
            "/api/faces/{id}",
            delete(delete_face).put(reassign_faces_by_id),
        )
        .route("/api/jobs", get(get_queues_legacy).post(create_job))
        .route("/api/jobs/{name}", put(run_queue_command_legacy))
        .route(
            "/api/libraries",
            get(get_all_libraries).post(create_library),
        )
        .route(
            "/api/libraries/{id}",
            delete(delete_library)
                .get(get_library)
                .patch(update_library)
                .put(update_library_put),
        )
        .route("/api/libraries/{id}/scan", post(scan_library))
        .route(
            "/api/libraries/{id}/statistics",
            get(get_library_statistics),
        )
        .route("/api/libraries/{id}/validate", post(validate))
        .route("/api/map/markers", get(get_map_markers))
        .route("/api/map/reverse-geocode", get(reverse_geocode))
        .route("/api/memories", get(search_memories).post(create_memory))
        .route("/api/memories/statistics", get(memories_statistics))
        .route(
            "/api/memories/{id}",
            delete(delete_memory)
                .get(get_memory)
                .patch(update_memory)
                .put(update_memory_put),
        )
        .route(
            "/api/memories/{id}/assets",
            delete(remove_memory_assets).put(add_memory_assets),
        )
        .route(
            "/api/notifications",
            delete(delete_notifications)
                .get(get_notifications)
                .put(update_notifications),
        )
        .route("/api/notifications/apprise/tags", get(get_apprise_tags))
        .route(
            "/api/notifications/{id}",
            delete(delete_notification)
                .get(get_notification)
                .put(update_notification),
        )
        .route("/api/oauth/authorize", post(start_o_auth))
        .route("/api/oauth/backchannel-logout", post(logout_o_auth))
        .route("/api/oauth/callback", post(finish_o_auth))
        .route("/api/oauth/link", post(link_o_auth_account))
        .route("/api/oauth/mobile-redirect", get(redirect_o_auth_to_mobile))
        .route("/api/oauth/unlink", post(unlink_o_auth_account))
        .route("/api/partners", get(get_partners).post(create_partner))
        .route(
            "/api/partners/{id}",
            delete(remove_partner).put(update_partner),
        )
        .route("/api/passkeys", get(search_passkeys))
        .route(
            "/api/passkeys/authentication/finish",
            post(finish_authentication),
        )
        .route(
            "/api/passkeys/authentication/start",
            post(start_authentication),
        )
        .route(
            "/api/passkeys/registration/finish",
            post(finish_registration),
        )
        .route("/api/passkeys/registration/start", post(start_registration))
        .route(
            "/api/passkeys/{id}",
            delete(delete_passkey)
                .get(get_passkey)
                .patch(update_passkey),
        )
        .route(
            "/api/people",
            delete(delete_people)
                .get(get_all_people)
                .post(create_person)
                .put(update_people),
        )
        .route("/api/people/merge", post(merge_people))
        .route(
            "/api/people/users",
            delete(remove_users_from_people)
                .get(get_users_for_people)
                .put(upsert_people_users),
        )
        .route(
            "/api/people/{id}",
            delete(delete_person)
                .get(get_person)
                .patch(update_person)
                .put(update_person_put),
        )
        .route("/api/people/{id}/merge", post(merge_person_legacy))
        .route("/api/people/{id}/reassign", put(reassign_faces))
        .route("/api/people/{id}/statistics", get(get_person_statistics))
        .route("/api/people/{id}/thumbnail", get(get_person_thumbnail))
        .route("/api/plugins", get(search_plugins))
        .route("/api/plugins/methods", get(search_plugin_methods))
        .route("/api/plugins/templates", get(search_plugin_templates))
        .route("/api/plugins/{id}", get(get_plugin))
        .route("/api/public/config", get(get_public_config))
        .route(
            "/api/public/config/defaults",
            get(get_public_config_defaults),
        )
        .route("/api/queues", get(get_queues))
        .route("/api/queues/{name}", get(get_queue).put(update_queue))
        .route(
            "/api/queues/{name}/jobs",
            delete(empty_queue).get(get_queue_jobs),
        )
        .route("/api/search/cities", get(get_assets_by_city))
        .route("/api/search/explore", get(get_explore_data))
        .route("/api/search/large-assets", post(search_large_assets))
        .route("/api/search/metadata", post(search_assets))
        .route("/api/search/person", get(search_person))
        .route("/api/search/places", get(search_places))
        .route("/api/search/random", post(search_random))
        .route("/api/search/smart", post(search_smart))
        .route("/api/search/statistics", post(search_asset_statistics))
        .route("/api/search/suggestions", get(get_search_suggestions))
        .route("/api/server/about", get(get_about_info))
        .route("/api/server/apk-links", get(get_apk_links))
        .route("/api/server/config", get(get_server_config))
        .route("/api/server/features", get(get_server_features))
        .route(
            "/api/server/license",
            delete(delete_server_license)
                .get(get_server_license)
                .put(set_server_license),
        )
        .route("/api/server/media-types", get(get_supported_media_types))
        .route("/api/server/ping", get(ping_server))
        .route("/api/server/statistics", get(get_server_statistics))
        .route("/api/server/storage", get(get_storage))
        .route("/api/server/version", get(get_server_version))
        .route("/api/server/version-check", get(get_version_check))
        .route("/api/server/version-history", get(get_version_history))
        .route(
            "/api/sessions",
            delete(delete_all_sessions)
                .get(get_sessions)
                .post(create_session),
        )
        .route(
            "/api/sessions/{id}",
            delete(delete_session)
                .patch(update_session)
                .put(update_session_put),
        )
        .route("/api/sessions/{id}/lock", post(lock_session))
        .route(
            "/api/shared-links",
            get(get_all_shared_links).post(create_shared_link),
        )
        .route("/api/shared-links/login", post(shared_link_login))
        .route("/api/shared-links/me", get(get_my_shared_link))
        .route(
            "/api/shared-links/{id}",
            delete(remove_shared_link)
                .get(get_shared_link_by_id)
                .patch(update_shared_link),
        )
        .route(
            "/api/shared-links/{id}/assets",
            delete(remove_shared_link_assets).put(add_shared_link_assets),
        )
        .route(
            "/api/stacks",
            delete(delete_stacks).get(search_stacks).post(create_stack),
        )
        .route(
            "/api/stacks/{id}",
            delete(delete_stack)
                .get(get_stack)
                .patch(update_stack)
                .put(update_stack_put),
        )
        .route(
            "/api/stacks/{id}/assets/{assetId}",
            delete(remove_asset_from_stack),
        )
        .route(
            "/api/sync/ack",
            delete(delete_sync_ack)
                .get(get_sync_ack)
                .post(send_sync_ack),
        )
        .route("/api/sync/stream", post(get_sync_stream))
        .route("/api/system-config", get(get_config).put(update_config))
        .route("/api/system-config/defaults", get(get_config_defaults))
        .route(
            "/api/system-config/storage-template-options",
            get(get_storage_template_options),
        )
        .route(
            "/api/system-metadata/admin-onboarding",
            get(get_admin_onboarding).post(update_admin_onboarding),
        )
        .route(
            "/api/system-metadata/reverse-geocoding-state",
            get(get_reverse_geocoding_state),
        )
        .route(
            "/api/system-metadata/version-check-state",
            get(get_version_check_state),
        )
        .route(
            "/api/tags",
            get(get_all_tags).post(create_tag).put(upsert_tags),
        )
        .route(
            "/api/tags/assets",
            delete(bulk_untag_assets).put(bulk_tag_assets),
        )
        .route("/api/tags/assets/search", post(query_tags_for_assets))
        .route(
            "/api/tags/{id}",
            delete(delete_tag)
                .get(get_tag_by_id)
                .patch(update_tag)
                .put(update_tag_put),
        )
        .route(
            "/api/tags/{id}/assets",
            delete(untag_assets).put(tag_assets),
        )
        .route("/api/timeline/bucket", get(get_time_bucket))
        .route("/api/timeline/buckets", get(get_time_buckets))
        .route("/api/trash/empty", post(empty_trash))
        .route("/api/trash/restore", post(restore_trash))
        .route("/api/trash/restore/assets", post(restore_assets))
        .route(
            "/api/uploads",
            options(get_upload_options).post(start_upload),
        )
        .route(
            "/api/uploads/{id}",
            delete(cancel_upload)
                .get(get_upload_status)
                .patch(resume_upload),
        )
        .route("/api/uploads/{id}/sidecar", put(upload_sidecar))
        .route("/api/users", get(search_users))
        .route(
            "/api/users/me",
            get(get_my_user)
                .patch(update_my_user)
                .put(update_my_user_put),
        )
        .route(
            "/api/users/me/calendar-heatmap",
            get(get_my_calendar_heatmap),
        )
        .route(
            "/api/users/me/license",
            delete(delete_user_license)
                .get(get_user_license)
                .put(set_user_license),
        )
        .route(
            "/api/users/me/onboarding",
            delete(delete_user_onboarding)
                .get(get_user_onboarding)
                .put(set_user_onboarding),
        )
        .route(
            "/api/users/me/preferences",
            get(get_my_preferences)
                .patch(update_my_preferences)
                .put(update_my_preferences_put),
        )
        .route(
            "/api/users/profile-image",
            delete(delete_profile_image).post(create_profile_image),
        )
        .route("/api/users/{id}", get(get_user))
        .route("/api/users/{id}/profile-image", get(get_profile_image))
        .route("/api/view/folder", get(get_assets_by_original_path))
        .route(
            "/api/view/folder/unique-paths",
            get(get_unique_original_paths),
        )
        .route(
            "/api/workflows",
            get(search_workflows).post(create_workflow),
        )
        .route("/api/workflows/triggers", get(get_workflow_triggers))
        .route(
            "/api/workflows/{id}",
            delete(delete_workflow)
                .get(get_workflow)
                .patch(update_workflow)
                .put(update_workflow_put),
        )
        .route("/api/workflows/{id}/logs", get(get_workflow_logs))
        .route("/api/workflows/{id}/share", get(get_workflow_for_share))
}

async fn get_activities(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetActivities, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_activities_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_activities_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetActivitiesParams::parse)?;
    let output = handlers::activities::get_activities(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn create_activity(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::CreateActivity, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        create_activity_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn create_activity_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::CreateActivityRequest::parse)?;
    let output = handlers::activities::create_activity(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_activity_statistics(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetActivityStatistics, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_activity_statistics_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_activity_statistics_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetActivityStatisticsParams::parse)?;
    let output =
        handlers::activities::get_activity_statistics(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn delete_activity(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteActivity, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_activity_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_activity_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::DeleteActivityParams::parse)?;
    handlers::activities::delete_activity(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn unlink_all_o_auth_accounts_admin(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UnlinkAllOAuthAccountsAdmin, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        unlink_all_o_auth_accounts_admin_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn unlink_all_o_auth_accounts_admin_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    handlers::authentication_admin::unlink_all_o_auth_accounts_admin(ctx, auth, &mut call.req)
        .await?;
    call.empty()
}

async fn get_admin_config(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetAdminConfig, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_admin_config_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_admin_config_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::config_admin::get_admin_config(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn update_admin_config(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateAdminConfig, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_admin_config_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_admin_config_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdateAdminConfigRequest::parse)?;
    let output =
        handlers::config_admin::update_admin_config(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_admin_config_defaults(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetAdminConfigDefaults, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_admin_config_defaults_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_admin_config_defaults_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output =
        handlers::config_admin::get_admin_config_defaults(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn get_admin_config_fields(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetAdminConfigFields, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_admin_config_fields_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_admin_config_fields_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::config_admin::get_admin_config_fields(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn get_admin_storage_template_options(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetAdminStorageTemplateOptions, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_admin_storage_template_options_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_admin_storage_template_options_inner(
    ctx: &Ctx,
    call: &mut Call,
) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output =
        handlers::config_admin::get_admin_storage_template_options(ctx, auth, &mut call.req)
            .await?;
    call.json(ctx, &output)
}

async fn preview_storage_template(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::PreviewStorageTemplate, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        preview_storage_template_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn preview_storage_template_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::PreviewStorageTemplateRequest::parse)?;
    let output =
        handlers::config_admin::preview_storage_template(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn delete_database_backup(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteDatabaseBackup, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_database_backup_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_database_backup_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::DeleteDatabaseBackupRequest::parse)?;
    handlers::database_backups_admin::delete_database_backup(ctx, auth, &mut call.req, input)
        .await?;
    call.empty()
}

async fn list_database_backups(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::ListDatabaseBackups, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        list_database_backups_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn list_database_backups_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output =
        handlers::database_backups_admin::list_database_backups(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn start_database_restore_flow(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::StartDatabaseRestoreFlow, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        start_database_restore_flow_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn start_database_restore_flow_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    call.public(ctx).await?;
    handlers::database_backups_admin::start_database_restore_flow(ctx, &mut call.req).await?;
    call.empty()
}

async fn upload_database_backup(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UploadDatabaseBackup, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        upload_database_backup_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn upload_database_backup_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let body = call.take_body();
    handlers::database_backups_admin::upload_database_backup(ctx, auth, &mut call.req, body)
        .await?;
    call.empty()
}

async fn download_database_backup(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DownloadDatabaseBackup, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        download_database_backup_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn download_database_backup_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::DownloadDatabaseBackupParams::parse)?;
    let output =
        handlers::database_backups_admin::download_database_backup(ctx, auth, &mut call.req, input)
            .await?;
    call.raw(output)
}

async fn get_integrity_report(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetIntegrityReport, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_integrity_report_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_integrity_report_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetIntegrityReportParams::parse)?;
    let output =
        handlers::maintenance_admin::get_integrity_report(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn delete_integrity_report(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteIntegrityReport, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_integrity_report_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_integrity_report_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::DeleteIntegrityReportParams::parse)?;
    handlers::maintenance_admin::delete_integrity_report(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_integrity_report_file(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetIntegrityReportFile, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_integrity_report_file_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_integrity_report_file_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetIntegrityReportFileParams::parse)?;
    let output =
        handlers::maintenance_admin::get_integrity_report_file(ctx, auth, &mut call.req, input)
            .await?;
    call.raw(output)
}

async fn get_integrity_report_csv(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetIntegrityReportCsv, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_integrity_report_csv_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_integrity_report_csv_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetIntegrityReportCsvParams::parse)?;
    let output =
        handlers::maintenance_admin::get_integrity_report_csv(ctx, auth, &mut call.req, input)
            .await?;
    call.raw(output)
}

async fn get_integrity_report_summary(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetIntegrityReportSummary, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_integrity_report_summary_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_integrity_report_summary_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output =
        handlers::maintenance_admin::get_integrity_report_summary(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn set_maintenance_mode(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::SetMaintenanceMode, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        set_maintenance_mode_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn set_maintenance_mode_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::SetMaintenanceModeRequest::parse)?;
    handlers::maintenance_admin::set_maintenance_mode(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn detect_prior_install(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DetectPriorInstall, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        detect_prior_install_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn detect_prior_install_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output =
        handlers::maintenance_admin::detect_prior_install(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn maintenance_login(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::MaintenanceLogin, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        maintenance_login_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn maintenance_login_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    call.public(ctx).await?;
    let input = call.parse(immich_openapi::MaintenanceLoginRequest::parse)?;
    let output = handlers::maintenance_admin::maintenance_login(ctx, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_maintenance_status(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetMaintenanceStatus, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_maintenance_status_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_maintenance_status_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    call.public(ctx).await?;
    let output = handlers::maintenance_admin::get_maintenance_status(ctx, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn create_notification(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::CreateNotification, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        create_notification_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn create_notification_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::CreateNotificationRequest::parse)?;
    let output =
        handlers::notifications_admin::create_notification(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_notification_template_admin(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetNotificationTemplateAdmin, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_notification_template_admin_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_notification_template_admin_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::GetNotificationTemplateAdminRequest::parse)?;
    let output = handlers::notifications_admin::get_notification_template_admin(
        ctx,
        auth,
        &mut call.req,
        input,
    )
    .await?;
    call.json(ctx, &output)
}

async fn preview_notification_template_admin(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::PreviewNotificationTemplateAdmin, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        preview_notification_template_admin_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn preview_notification_template_admin_inner(
    ctx: &Ctx,
    call: &mut Call,
) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    call.form_body().await?;
    let input = call.parse(immich_openapi::PreviewNotificationTemplateAdminRequest::parse)?;
    let output = handlers::notifications_admin::preview_notification_template_admin(
        ctx,
        auth,
        &mut call.req,
        input,
    )
    .await?;
    call.raw(output)
}

async fn send_test_apprise_admin(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::SendTestAppriseAdmin, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        send_test_apprise_admin_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn send_test_apprise_admin_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::SendTestAppriseAdminRequest::parse)?;
    handlers::notifications_admin::send_test_apprise_admin(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn send_test_email_admin(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::SendTestEmailAdmin, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        send_test_email_admin_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn send_test_email_admin_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::SendTestEmailAdminRequest::parse)?;
    let output =
        handlers::notifications_admin::send_test_email_admin(ctx, auth, &mut call.req, input)
            .await?;
    call.json(ctx, &output)
}

async fn search_users_admin(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::SearchUsersAdmin, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        search_users_admin_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn search_users_admin_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::SearchUsersAdminParams::parse)?;
    let output = handlers::users_admin::search_users_admin(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn create_user_admin(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::CreateUserAdmin, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        create_user_admin_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn create_user_admin_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::CreateUserAdminRequest::parse)?;
    let output = handlers::users_admin::create_user_admin(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn delete_user_admin(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteUserAdmin, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_user_admin_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_user_admin_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::DeleteUserAdminRequest::parse)?;
    let output = handlers::users_admin::delete_user_admin(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_user_admin(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetUserAdmin, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_user_admin_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_user_admin_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetUserAdminParams::parse)?;
    let output = handlers::users_admin::get_user_admin(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn update_user_admin(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateUserAdmin, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_user_admin_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_user_admin_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdateUserAdminRequest::parse)?;
    let output = handlers::users_admin::update_user_admin(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_user_calendar_heatmap_admin(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetUserCalendarHeatmapAdmin, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_user_calendar_heatmap_admin_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_user_calendar_heatmap_admin_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetUserCalendarHeatmapAdminParams::parse)?;
    let output =
        handlers::users_admin::get_user_calendar_heatmap_admin(ctx, auth, &mut call.req, input)
            .await?;
    call.json(ctx, &output)
}

async fn get_user_preferences_admin(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetUserPreferencesAdmin, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_user_preferences_admin_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_user_preferences_admin_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetUserPreferencesAdminParams::parse)?;
    let output =
        handlers::users_admin::get_user_preferences_admin(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn update_user_preferences_admin(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateUserPreferencesAdmin, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_user_preferences_admin_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_user_preferences_admin_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdateUserPreferencesAdminRequest::parse)?;
    let output =
        handlers::users_admin::update_user_preferences_admin(ctx, auth, &mut call.req, input)
            .await?;
    call.json(ctx, &output)
}

async fn restore_user_admin(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::RestoreUserAdmin, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        restore_user_admin_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn restore_user_admin_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::RestoreUserAdminParams::parse)?;
    let output = handlers::users_admin::restore_user_admin(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_user_sessions_admin(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetUserSessionsAdmin, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_user_sessions_admin_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_user_sessions_admin_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetUserSessionsAdminParams::parse)?;
    let output =
        handlers::users_admin::get_user_sessions_admin(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_user_statistics_admin(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetUserStatisticsAdmin, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_user_statistics_admin_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_user_statistics_admin_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetUserStatisticsAdminParams::parse)?;
    let output =
        handlers::users_admin::get_user_statistics_admin(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_all_albums(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetAllAlbums, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_all_albums_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_all_albums_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetAllAlbumsParams::parse)?;
    let output = handlers::albums::get_all_albums(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn create_album(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::CreateAlbum, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        create_album_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn create_album_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::CreateAlbumRequest::parse)?;
    let output = handlers::albums::create_album(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn add_assets_to_albums(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::AddAssetsToAlbums, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        add_assets_to_albums_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn add_assets_to_albums_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::AddAssetsToAlbumsRequest::parse)?;
    let output = handlers::albums::add_assets_to_albums(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_album_statistics(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetAlbumStatistics, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_album_statistics_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_album_statistics_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::albums::get_album_statistics(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn delete_album(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteAlbum, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_album_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_album_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::DeleteAlbumParams::parse)?;
    handlers::albums::delete_album(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_album_info(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetAlbumInfo, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_album_info_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_album_info_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetAlbumInfoParams::parse)?;
    let output = handlers::albums::get_album_info(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn update_album_info(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateAlbumInfo, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_album_info_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_album_info_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdateAlbumInfoRequest::parse)?;
    let output = handlers::albums::update_album_info(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn remove_asset_from_album(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::RemoveAssetFromAlbum, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        remove_asset_from_album_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn remove_asset_from_album_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::RemoveAssetFromAlbumRequest::parse)?;
    let output = handlers::albums::remove_asset_from_album(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn add_assets_to_album(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::AddAssetsToAlbum, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        add_assets_to_album_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn add_assets_to_album_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::AddAssetsToAlbumRequest::parse)?;
    let output = handlers::albums::add_assets_to_album(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_album_contributions(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetAlbumContributions, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_album_contributions_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_album_contributions_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetAlbumContributionsParams::parse)?;
    let output = handlers::albums::get_album_contributions(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_album_map_markers(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetAlbumMapMarkers, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_album_map_markers_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_album_map_markers_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetAlbumMapMarkersParams::parse)?;
    let output = handlers::albums::get_album_map_markers(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn remove_user_from_album(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::RemoveUserFromAlbum, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        remove_user_from_album_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn remove_user_from_album_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::RemoveUserFromAlbumParams::parse)?;
    handlers::albums::remove_user_from_album(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn update_album_user(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateAlbumUser, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_album_user_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_album_user_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdateAlbumUserRequest::parse)?;
    handlers::albums::update_album_user(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn add_users_to_album(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::AddUsersToAlbum, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        add_users_to_album_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn add_users_to_album_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::AddUsersToAlbumRequest::parse)?;
    let output = handlers::albums::add_users_to_album(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_api_keys(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetApiKeys, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_api_keys_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_api_keys_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::api_keys::get_api_keys(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn create_api_key(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::CreateApiKey, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        create_api_key_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn create_api_key_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::CreateApiKeyRequest::parse)?;
    let output = handlers::api_keys::create_api_key(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_my_api_key(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetMyApiKey, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_my_api_key_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_my_api_key_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::api_keys::get_my_api_key(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn delete_api_key(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteApiKey, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_api_key_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_api_key_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::DeleteApiKeyParams::parse)?;
    handlers::api_keys::delete_api_key(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_api_key(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetApiKey, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_api_key_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_api_key_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetApiKeyParams::parse)?;
    let output = handlers::api_keys::get_api_key(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn update_api_key(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateApiKey, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_api_key_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_api_key_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdateApiKeyRequest::parse)?;
    let output = handlers::api_keys::update_api_key(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn rotate_api_key(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::RotateApiKey, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        rotate_api_key_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn rotate_api_key_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::RotateApiKeyParams::parse)?;
    let output = handlers::api_keys::rotate_api_key(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn search_asset_files(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::SearchAssetFiles, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        search_asset_files_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn search_asset_files_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::SearchAssetFilesParams::parse)?;
    let output = handlers::asset_files::search_asset_files(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn delete_asset_file(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteAssetFile, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_asset_file_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_asset_file_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::DeleteAssetFileParams::parse)?;
    handlers::asset_files::delete_asset_file(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_asset_file(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetAssetFile, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_asset_file_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_asset_file_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetAssetFileParams::parse)?;
    let output = handlers::asset_files::get_asset_file(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn download_asset_file(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DownloadAssetFile, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        download_asset_file_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn download_asset_file_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::DownloadAssetFileParams::parse)?;
    let output =
        handlers::asset_files::download_asset_file(ctx, auth, &mut call.req, input).await?;
    call.raw(output)
}

async fn delete_assets(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteAssets, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_assets_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_assets_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::DeleteAssetsRequest::parse)?;
    handlers::assets::delete_assets(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn update_assets(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateAssets, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_assets_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_assets_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdateAssetsRequest::parse)?;
    handlers::assets::update_assets(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn upload_asset(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UploadAsset, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        upload_asset_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn upload_asset_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::UploadAssetParams::parse)?;
    let body = call.take_body();
    let output = handlers::assets::upload_asset(ctx, auth, &mut call.req, input, body).await?;
    call.json(ctx, &output)
}

async fn check_bulk_upload(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::CheckBulkUpload, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        check_bulk_upload_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn check_bulk_upload_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::CheckBulkUploadRequest::parse)?;
    let output = handlers::assets::check_bulk_upload(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn copy_asset(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::CopyAsset, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        copy_asset_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn copy_asset_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::CopyAssetRequest::parse)?;
    handlers::assets::copy_asset(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn run_asset_jobs(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::RunAssetJobs, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        run_asset_jobs_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn run_asset_jobs_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::RunAssetJobsRequest::parse)?;
    handlers::assets::run_asset_jobs(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn delete_bulk_asset_metadata(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteBulkAssetMetadata, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_bulk_asset_metadata_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_bulk_asset_metadata_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::DeleteBulkAssetMetadataRequest::parse)?;
    handlers::assets::delete_bulk_asset_metadata(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn update_bulk_asset_metadata(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateBulkAssetMetadata, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_bulk_asset_metadata_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_bulk_asset_metadata_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdateBulkAssetMetadataRequest::parse)?;
    let output =
        handlers::assets::update_bulk_asset_metadata(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_asset_statistics(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetAssetStatistics, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_asset_statistics_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_asset_statistics_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetAssetStatisticsParams::parse)?;
    let output = handlers::assets::get_asset_statistics(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_asset_info(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetAssetInfo, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_asset_info_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_asset_info_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetAssetInfoParams::parse)?;
    let output = handlers::assets::get_asset_info(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn update_asset(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateAsset, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_asset_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_asset_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdateAssetRequest::parse)?;
    let output = handlers::assets::update_asset(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn remove_asset_edits(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::RemoveAssetEdits, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        remove_asset_edits_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn remove_asset_edits_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::RemoveAssetEditsParams::parse)?;
    handlers::assets::remove_asset_edits(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_asset_edits(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetAssetEdits, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_asset_edits_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_asset_edits_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetAssetEditsParams::parse)?;
    let output = handlers::assets::get_asset_edits(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn edit_asset(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::EditAsset, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        edit_asset_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn edit_asset_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::EditAssetRequest::parse)?;
    let output = handlers::assets::edit_asset(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_asset_metadata(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetAssetMetadata, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_asset_metadata_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_asset_metadata_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetAssetMetadataParams::parse)?;
    let output = handlers::assets::get_asset_metadata(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn update_asset_metadata(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateAssetMetadata, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_asset_metadata_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_asset_metadata_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdateAssetMetadataRequest::parse)?;
    let output = handlers::assets::update_asset_metadata(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn delete_asset_metadata(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteAssetMetadata, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_asset_metadata_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_asset_metadata_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::DeleteAssetMetadataParams::parse)?;
    handlers::assets::delete_asset_metadata(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_asset_metadata_by_key(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetAssetMetadataByKey, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_asset_metadata_by_key_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_asset_metadata_by_key_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetAssetMetadataByKeyParams::parse)?;
    let output =
        handlers::assets::get_asset_metadata_by_key(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_asset_ocr(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetAssetOcr, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_asset_ocr_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_asset_ocr_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetAssetOcrParams::parse)?;
    let output = handlers::assets::get_asset_ocr(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn download_asset(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DownloadAsset, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        download_asset_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn download_asset_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    call.cross_origin_resource(&auth);
    let input = call.params(immich_openapi::DownloadAssetParams::parse)?;
    let output = handlers::assets::download_asset(ctx, auth, &mut call.req, input).await?;
    call.raw(output)
}

async fn view_asset(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::ViewAsset, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        view_asset_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn view_asset_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    call.cross_origin_resource(&auth);
    let input = call.params(immich_openapi::ViewAssetParams::parse)?;
    let output = handlers::assets::view_asset(ctx, auth, &mut call.req, input).await?;
    call.raw(output)
}

async fn play_asset_video(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::PlayAssetVideo, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        play_asset_video_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn play_asset_video_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    call.cross_origin_resource(&auth);
    let input = call.params(immich_openapi::PlayAssetVideoParams::parse)?;
    let output = handlers::assets::play_asset_video(ctx, auth, &mut call.req, input).await?;
    call.raw(output)
}

async fn get_main_playlist(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetMainPlaylist, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_main_playlist_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_main_playlist_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetMainPlaylistParams::parse)?;
    let output = handlers::assets::get_main_playlist(ctx, auth, &mut call.req, input).await?;
    call.raw(output)
}

async fn end_session(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::EndSession, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        end_session_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn end_session_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::EndSessionParams::parse)?;
    handlers::assets::end_session(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_media_playlist(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetMediaPlaylist, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_media_playlist_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_media_playlist_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input =
        call.params_with_headers(immich_openapi::GetMediaPlaylistParams::parse_with_headers)?;
    let output = handlers::assets::get_media_playlist(ctx, auth, &mut call.req, input).await?;
    call.raw(output)
}

async fn get_segment(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetSegment, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_segment_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_segment_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params_with_headers(immich_openapi::GetSegmentParams::parse_with_headers)?;
    let output = handlers::assets::get_segment(ctx, auth, &mut call.req, input).await?;
    call.raw(output)
}

async fn sign_up_admin(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::SignUpAdmin, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        sign_up_admin_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn sign_up_admin_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    call.public(ctx).await?;
    let input = call.parse(immich_openapi::SignUpAdminRequest::parse)?;
    let output = handlers::authentication::sign_up_admin(ctx, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn change_password(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::ChangePassword, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        change_password_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn change_password_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::ChangePasswordRequest::parse)?;
    let output = handlers::authentication::change_password(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn create_auth_code(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::CreateAuthCode, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        create_auth_code_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn create_auth_code_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::CreateAuthCodeRequest::parse)?;
    let output =
        handlers::authentication::create_auth_code(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn exchange_auth_code(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::ExchangeAuthCode, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        exchange_auth_code_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn exchange_auth_code_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    call.public(ctx).await?;
    let input = call.parse(immich_openapi::ExchangeAuthCodeRequest::parse)?;
    let output = handlers::authentication::exchange_auth_code(ctx, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn login(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::Login, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        login_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn login_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    call.public(ctx).await?;
    let input = call.parse(immich_openapi::LoginRequest::parse)?;
    let output = handlers::authentication::login(ctx, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn logout(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::Logout, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        logout_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn logout_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::authentication::logout(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn reset_pin_code(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::ResetPinCode, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        reset_pin_code_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn reset_pin_code_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::ResetPinCodeRequest::parse)?;
    handlers::authentication::reset_pin_code(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn setup_pin_code(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::SetupPinCode, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        setup_pin_code_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn setup_pin_code_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::SetupPinCodeRequest::parse)?;
    handlers::authentication::setup_pin_code(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn change_pin_code(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::ChangePinCode, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        change_pin_code_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn change_pin_code_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::ChangePinCodeRequest::parse)?;
    handlers::authentication::change_pin_code(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn lock_auth_session(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::LockAuthSession, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        lock_auth_session_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn lock_auth_session_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    handlers::authentication::lock_auth_session(ctx, auth, &mut call.req).await?;
    call.empty()
}

async fn unlock_auth_session(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UnlockAuthSession, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        unlock_auth_session_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn unlock_auth_session_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UnlockAuthSessionRequest::parse)?;
    handlers::authentication::unlock_auth_session(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_auth_status(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetAuthStatus, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_auth_status_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_auth_status_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::authentication::get_auth_status(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn validate_access_token(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::ValidateAccessToken, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        validate_access_token_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn validate_access_token_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::authentication::validate_access_token(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn get_cluster_group_requests(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetClusterGroupRequests, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_cluster_group_requests_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_cluster_group_requests_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output =
        handlers::cluster_groups::get_cluster_group_requests(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn delete_cluster_group_request(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteClusterGroupRequest, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_cluster_group_request_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_cluster_group_request_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::DeleteClusterGroupRequestParams::parse)?;
    handlers::cluster_groups::delete_cluster_group_request(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn accept_cluster_group_request(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::AcceptClusterGroupRequest, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        accept_cluster_group_request_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn accept_cluster_group_request_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::AcceptClusterGroupRequestParams::parse)?;
    handlers::cluster_groups::accept_cluster_group_request(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn leave_cluster_group(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::LeaveClusterGroup, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        leave_cluster_group_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn leave_cluster_group_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::LeaveClusterGroupParams::parse)?;
    handlers::cluster_groups::leave_cluster_group(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn cluster_group_regenerate_people(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::ClusterGroupRegeneratePeople, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        cluster_group_regenerate_people_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn cluster_group_regenerate_people_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::ClusterGroupRegeneratePeopleParams::parse)?;
    handlers::cluster_groups::cluster_group_regenerate_people(ctx, auth, &mut call.req, input)
        .await?;
    call.empty()
}

async fn get_cluster_group_requests_for_group(
    State(ctx): State<Ctx>,
    request: Request,
) -> Response {
    let mut call = Call::new(OperationId::GetClusterGroupRequestsForGroup, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_cluster_group_requests_for_group_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_cluster_group_requests_for_group_inner(
    ctx: &Ctx,
    call: &mut Call,
) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetClusterGroupRequestsForGroupParams::parse)?;
    let output = handlers::cluster_groups::get_cluster_group_requests_for_group(
        ctx,
        auth,
        &mut call.req,
        input,
    )
    .await?;
    call.json(ctx, &output)
}

async fn create_cluster_group_request(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::CreateClusterGroupRequest, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        create_cluster_group_request_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn create_cluster_group_request_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::CreateClusterGroupRequestRequest::parse)?;
    let output =
        handlers::cluster_groups::create_cluster_group_request(ctx, auth, &mut call.req, input)
            .await?;
    call.json(ctx, &output)
}

async fn get_cluster_group_users(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetClusterGroupUsers, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_cluster_group_users_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_cluster_group_users_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetClusterGroupUsersParams::parse)?;
    let output =
        handlers::cluster_groups::get_cluster_group_users(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_user_config(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetUserConfig, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_user_config_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_user_config_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::config_user::get_user_config(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn get_user_config_defaults(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetUserConfigDefaults, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_user_config_defaults_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_user_config_defaults_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::config_user::get_user_config_defaults(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn download_archive(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DownloadArchive, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        download_archive_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn download_archive_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    call.form_body().await?;
    let input = call.parse(immich_openapi::DownloadArchiveRequest::parse)?;
    let output = handlers::download::download_archive(ctx, auth, &mut call.req, input).await?;
    call.raw(output)
}

async fn get_download_info(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetDownloadInfo, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_download_info_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_download_info_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::GetDownloadInfoRequest::parse)?;
    let output = handlers::download::get_download_info(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn delete_duplicates(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteDuplicates, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_duplicates_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_duplicates_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::DeleteDuplicatesRequest::parse)?;
    handlers::duplicates::delete_duplicates(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_asset_duplicates(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetAssetDuplicates, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_asset_duplicates_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_asset_duplicates_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::duplicates::get_asset_duplicates(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn resolve_duplicates(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::ResolveDuplicates, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        resolve_duplicates_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn resolve_duplicates_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::ResolveDuplicatesRequest::parse)?;
    let output = handlers::duplicates::resolve_duplicates(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn delete_duplicate(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteDuplicate, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_duplicate_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_duplicate_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::DeleteDuplicateParams::parse)?;
    handlers::duplicates::delete_duplicate(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_faces(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetFaces, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_faces_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_faces_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetFacesParams::parse)?;
    let output = handlers::faces::get_faces(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn create_face(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::CreateFace, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        create_face_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn create_face_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::CreateFaceRequest::parse)?;
    handlers::faces::create_face(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn delete_face(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteFace, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_face_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_face_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::DeleteFaceRequest::parse)?;
    handlers::faces::delete_face(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn reassign_faces_by_id(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::ReassignFacesById, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        reassign_faces_by_id_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn reassign_faces_by_id_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::ReassignFacesByIdRequest::parse)?;
    let output = handlers::faces::reassign_faces_by_id(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_queues_legacy(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetQueuesLegacy, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_queues_legacy_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_queues_legacy_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::jobs::get_queues_legacy(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn create_job(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::CreateJob, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        create_job_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn create_job_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::CreateJobRequest::parse)?;
    handlers::jobs::create_job(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn run_queue_command_legacy(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::RunQueueCommandLegacy, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        run_queue_command_legacy_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn run_queue_command_legacy_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::RunQueueCommandLegacyRequest::parse)?;
    let output = handlers::jobs::run_queue_command_legacy(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_all_libraries(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetAllLibraries, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_all_libraries_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_all_libraries_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::libraries::get_all_libraries(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn create_library(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::CreateLibrary, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        create_library_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn create_library_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::CreateLibraryRequest::parse)?;
    let output = handlers::libraries::create_library(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn delete_library(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteLibrary, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_library_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_library_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::DeleteLibraryParams::parse)?;
    handlers::libraries::delete_library(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_library(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetLibrary, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_library_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_library_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetLibraryParams::parse)?;
    let output = handlers::libraries::get_library(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn update_library(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateLibrary, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_library_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_library_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdateLibraryRequest::parse)?;
    let output = handlers::libraries::update_library(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn scan_library(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::ScanLibrary, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        scan_library_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn scan_library_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::ScanLibraryParams::parse)?;
    handlers::libraries::scan_library(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_library_statistics(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetLibraryStatistics, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_library_statistics_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_library_statistics_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetLibraryStatisticsParams::parse)?;
    let output =
        handlers::libraries::get_library_statistics(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn validate(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::Validate, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        validate_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn validate_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::ValidateRequest::parse)?;
    let output = handlers::libraries::validate(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_map_markers(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetMapMarkers, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_map_markers_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_map_markers_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetMapMarkersParams::parse)?;
    let output = handlers::map::get_map_markers(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn reverse_geocode(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::ReverseGeocode, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        reverse_geocode_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn reverse_geocode_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::ReverseGeocodeParams::parse)?;
    let output = handlers::map::reverse_geocode(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn search_memories(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::SearchMemories, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        search_memories_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn search_memories_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::SearchMemoriesParams::parse)?;
    let output = handlers::memories::search_memories(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn create_memory(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::CreateMemory, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        create_memory_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn create_memory_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::CreateMemoryRequest::parse)?;
    let output = handlers::memories::create_memory(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn memories_statistics(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::MemoriesStatistics, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        memories_statistics_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn memories_statistics_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::MemoriesStatisticsParams::parse)?;
    let output = handlers::memories::memories_statistics(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn delete_memory(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteMemory, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_memory_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_memory_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::DeleteMemoryParams::parse)?;
    handlers::memories::delete_memory(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_memory(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetMemory, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_memory_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_memory_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetMemoryParams::parse)?;
    let output = handlers::memories::get_memory(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn update_memory(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateMemory, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_memory_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_memory_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdateMemoryRequest::parse)?;
    let output = handlers::memories::update_memory(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn remove_memory_assets(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::RemoveMemoryAssets, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        remove_memory_assets_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn remove_memory_assets_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::RemoveMemoryAssetsRequest::parse)?;
    let output = handlers::memories::remove_memory_assets(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn add_memory_assets(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::AddMemoryAssets, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        add_memory_assets_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn add_memory_assets_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::AddMemoryAssetsRequest::parse)?;
    let output = handlers::memories::add_memory_assets(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn delete_notifications(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteNotifications, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_notifications_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_notifications_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::DeleteNotificationsRequest::parse)?;
    handlers::notifications::delete_notifications(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_notifications(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetNotifications, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_notifications_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_notifications_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetNotificationsParams::parse)?;
    let output =
        handlers::notifications::get_notifications(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn update_notifications(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateNotifications, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_notifications_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_notifications_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdateNotificationsRequest::parse)?;
    handlers::notifications::update_notifications(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_apprise_tags(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetAppriseTags, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_apprise_tags_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_apprise_tags_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::notifications::get_apprise_tags(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn delete_notification(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteNotification, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_notification_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_notification_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::DeleteNotificationParams::parse)?;
    handlers::notifications::delete_notification(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_notification(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetNotification, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_notification_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_notification_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetNotificationParams::parse)?;
    let output = handlers::notifications::get_notification(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn update_notification(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateNotification, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_notification_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_notification_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdateNotificationRequest::parse)?;
    let output =
        handlers::notifications::update_notification(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn start_o_auth(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::StartOAuth, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        start_o_auth_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn start_o_auth_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    call.public(ctx).await?;
    let input = call.parse(immich_openapi::StartOAuthRequest::parse)?;
    let output = handlers::authentication::start_o_auth(ctx, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn logout_o_auth(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::LogoutOAuth, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        logout_o_auth_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn logout_o_auth_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    call.public(ctx).await?;
    call.form_body().await?;
    let input = call.parse(immich_openapi::LogoutOAuthRequest::parse)?;
    handlers::authentication::logout_o_auth(ctx, &mut call.req, input).await?;
    call.empty()
}

async fn finish_o_auth(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::FinishOAuth, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        finish_o_auth_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn finish_o_auth_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    call.public(ctx).await?;
    let input = call.parse(immich_openapi::FinishOAuthRequest::parse)?;
    let output = handlers::authentication::finish_o_auth(ctx, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn link_o_auth_account(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::LinkOAuthAccount, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        link_o_auth_account_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn link_o_auth_account_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::LinkOAuthAccountRequest::parse)?;
    let output =
        handlers::authentication::link_o_auth_account(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn redirect_o_auth_to_mobile(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::RedirectOAuthToMobile, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        redirect_o_auth_to_mobile_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn redirect_o_auth_to_mobile_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    call.public(ctx).await?;
    let output = handlers::authentication::redirect_o_auth_to_mobile(ctx, &mut call.req).await?;
    call.redirect(output)
}

async fn unlink_o_auth_account(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UnlinkOAuthAccount, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        unlink_o_auth_account_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn unlink_o_auth_account_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::authentication::unlink_o_auth_account(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn get_partners(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetPartners, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_partners_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_partners_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetPartnersParams::parse)?;
    let output = handlers::partners::get_partners(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn create_partner(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::CreatePartner, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        create_partner_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn create_partner_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::CreatePartnerRequest::parse)?;
    let output = handlers::partners::create_partner(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn remove_partner(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::RemovePartner, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        remove_partner_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn remove_partner_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::RemovePartnerParams::parse)?;
    handlers::partners::remove_partner(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn update_partner(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdatePartner, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_partner_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_partner_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdatePartnerRequest::parse)?;
    let output = handlers::partners::update_partner(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn search_passkeys(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::SearchPasskeys, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        search_passkeys_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn search_passkeys_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::SearchPasskeysParams::parse)?;
    let output = handlers::passkeys::search_passkeys(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn finish_authentication(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::FinishAuthentication, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        finish_authentication_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn finish_authentication_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    call.public(ctx).await?;
    let input = call.parse(immich_openapi::FinishAuthenticationRequest::parse)?;
    let output = handlers::passkeys::finish_authentication(ctx, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn start_authentication(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::StartAuthentication, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        start_authentication_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn start_authentication_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    call.public(ctx).await?;
    let output = handlers::passkeys::start_authentication(ctx, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn finish_registration(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::FinishRegistration, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        finish_registration_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn finish_registration_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::FinishRegistrationRequest::parse)?;
    let output = handlers::passkeys::finish_registration(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn start_registration(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::StartRegistration, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        start_registration_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn start_registration_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::passkeys::start_registration(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn delete_passkey(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeletePasskey, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_passkey_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_passkey_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::DeletePasskeyParams::parse)?;
    handlers::passkeys::delete_passkey(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_passkey(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetPasskey, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_passkey_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_passkey_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetPasskeyParams::parse)?;
    let output = handlers::passkeys::get_passkey(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn update_passkey(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdatePasskey, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_passkey_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_passkey_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdatePasskeyRequest::parse)?;
    let output = handlers::passkeys::update_passkey(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn delete_people(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeletePeople, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_people_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_people_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::DeletePeopleRequest::parse)?;
    handlers::people::delete_people(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_all_people(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetAllPeople, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_all_people_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_all_people_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetAllPeopleParams::parse)?;
    let output = handlers::people::get_all_people(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn create_person(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::CreatePerson, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        create_person_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn create_person_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::CreatePersonRequest::parse)?;
    let output = handlers::people::create_person(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn update_people(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdatePeople, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_people_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_people_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdatePeopleRequest::parse)?;
    let output = handlers::people::update_people(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn merge_people(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::MergePeople, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        merge_people_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn merge_people_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::MergePeopleRequest::parse)?;
    let output = handlers::people::merge_people(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn remove_users_from_people(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::RemoveUsersFromPeople, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        remove_users_from_people_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn remove_users_from_people_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::RemoveUsersFromPeopleRequest::parse)?;
    handlers::people::remove_users_from_people(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_users_for_people(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetUsersForPeople, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_users_for_people_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_users_for_people_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetUsersForPeopleParams::parse)?;
    let output = handlers::people::get_users_for_people(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn upsert_people_users(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpsertPeopleUsers, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        upsert_people_users_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn upsert_people_users_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpsertPeopleUsersRequest::parse)?;
    handlers::people::upsert_people_users(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn delete_person(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeletePerson, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_person_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_person_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::DeletePersonRequest::parse)?;
    handlers::people::delete_person(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_person(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetPerson, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_person_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_person_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetPersonParams::parse)?;
    let output = handlers::people::get_person(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn update_person(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdatePerson, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_person_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_person_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdatePersonRequest::parse)?;
    let output = handlers::people::update_person(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn merge_person_legacy(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::MergePersonLegacy, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        merge_person_legacy_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn merge_person_legacy_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::MergePersonLegacyRequest::parse)?;
    let output = handlers::people::merge_person_legacy(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn reassign_faces(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::ReassignFaces, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        reassign_faces_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn reassign_faces_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::ReassignFacesRequest::parse)?;
    let output = handlers::people::reassign_faces(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_person_statistics(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetPersonStatistics, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_person_statistics_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_person_statistics_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetPersonStatisticsParams::parse)?;
    let output = handlers::people::get_person_statistics(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_person_thumbnail(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetPersonThumbnail, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_person_thumbnail_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_person_thumbnail_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetPersonThumbnailParams::parse)?;
    let output = handlers::people::get_person_thumbnail(ctx, auth, &mut call.req, input).await?;
    call.raw(output)
}

async fn search_plugins(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::SearchPlugins, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        search_plugins_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn search_plugins_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::SearchPluginsParams::parse)?;
    let output = handlers::plugins::search_plugins(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn search_plugin_methods(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::SearchPluginMethods, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        search_plugin_methods_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn search_plugin_methods_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::SearchPluginMethodsParams::parse)?;
    let output = handlers::plugins::search_plugin_methods(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn search_plugin_templates(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::SearchPluginTemplates, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        search_plugin_templates_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn search_plugin_templates_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::plugins::search_plugin_templates(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn get_plugin(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetPlugin, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_plugin_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_plugin_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetPluginParams::parse)?;
    let output = handlers::plugins::get_plugin(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_public_config(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetPublicConfig, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_public_config_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_public_config_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    call.public(ctx).await?;
    let output = handlers::config_public::get_public_config(ctx, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn get_public_config_defaults(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetPublicConfigDefaults, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_public_config_defaults_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_public_config_defaults_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    call.public(ctx).await?;
    let output = handlers::config_public::get_public_config_defaults(ctx, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn get_queues(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetQueues, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_queues_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_queues_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::queues::get_queues(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn get_queue(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetQueue, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_queue_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_queue_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetQueueParams::parse)?;
    let output = handlers::queues::get_queue(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn update_queue(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateQueue, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_queue_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_queue_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdateQueueRequest::parse)?;
    let output = handlers::queues::update_queue(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn empty_queue(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::EmptyQueue, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        empty_queue_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn empty_queue_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::EmptyQueueRequest::parse)?;
    handlers::queues::empty_queue(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_queue_jobs(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetQueueJobs, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_queue_jobs_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_queue_jobs_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetQueueJobsParams::parse)?;
    let output = handlers::queues::get_queue_jobs(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_assets_by_city(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetAssetsByCity, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_assets_by_city_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_assets_by_city_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::search::get_assets_by_city(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn get_explore_data(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetExploreData, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_explore_data_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_explore_data_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::search::get_explore_data(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn search_large_assets(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::SearchLargeAssets, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        search_large_assets_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn search_large_assets_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::SearchLargeAssetsParams::parse)?;
    let output = handlers::search::search_large_assets(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn search_assets(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::SearchAssets, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        search_assets_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn search_assets_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::SearchAssetsRequest::parse)?;
    let output = handlers::search::search_assets(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn search_person(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::SearchPerson, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        search_person_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn search_person_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::SearchPersonParams::parse)?;
    let output = handlers::search::search_person(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn search_places(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::SearchPlaces, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        search_places_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn search_places_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::SearchPlacesParams::parse)?;
    let output = handlers::search::search_places(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn search_random(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::SearchRandom, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        search_random_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn search_random_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::SearchRandomRequest::parse)?;
    let output = handlers::search::search_random(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn search_smart(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::SearchSmart, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        search_smart_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn search_smart_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::SearchSmartRequest::parse)?;
    let output = handlers::search::search_smart(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn search_asset_statistics(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::SearchAssetStatistics, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        search_asset_statistics_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn search_asset_statistics_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::SearchAssetStatisticsRequest::parse)?;
    let output = handlers::search::search_asset_statistics(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_search_suggestions(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetSearchSuggestions, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_search_suggestions_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_search_suggestions_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetSearchSuggestionsParams::parse)?;
    let output = handlers::search::get_search_suggestions(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_about_info(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetAboutInfo, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_about_info_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_about_info_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::server::get_about_info(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn get_apk_links(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetApkLinks, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_apk_links_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_apk_links_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::server::get_apk_links(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn get_server_config(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetServerConfig, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_server_config_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_server_config_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    call.public(ctx).await?;
    let output = handlers::server::get_server_config(ctx, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn get_server_features(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetServerFeatures, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_server_features_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_server_features_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    call.public(ctx).await?;
    let output = handlers::server::get_server_features(ctx, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn delete_server_license(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteServerLicense, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_server_license_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_server_license_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    handlers::server::delete_server_license(ctx, auth, &mut call.req).await?;
    call.empty()
}

async fn get_server_license(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetServerLicense, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_server_license_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_server_license_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::server::get_server_license(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn set_server_license(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::SetServerLicense, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        set_server_license_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn set_server_license_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::SetServerLicenseRequest::parse)?;
    let output = handlers::server::set_server_license(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_supported_media_types(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetSupportedMediaTypes, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_supported_media_types_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_supported_media_types_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    call.public(ctx).await?;
    let output = handlers::server::get_supported_media_types(ctx, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn ping_server(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::PingServer, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        ping_server_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn ping_server_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    call.public(ctx).await?;
    let output = handlers::server::ping_server(ctx, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn get_server_statistics(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetServerStatistics, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_server_statistics_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_server_statistics_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::server::get_server_statistics(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn get_storage(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetStorage, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_storage_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_storage_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::server::get_storage(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn get_server_version(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetServerVersion, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_server_version_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_server_version_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    call.public(ctx).await?;
    let output = handlers::server::get_server_version(ctx, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn get_version_check(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetVersionCheck, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_version_check_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_version_check_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::server::get_version_check(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn get_version_history(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetVersionHistory, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_version_history_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_version_history_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    call.public(ctx).await?;
    let output = handlers::server::get_version_history(ctx, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn delete_all_sessions(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteAllSessions, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_all_sessions_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_all_sessions_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    handlers::sessions::delete_all_sessions(ctx, auth, &mut call.req).await?;
    call.empty()
}

async fn get_sessions(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetSessions, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_sessions_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_sessions_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::sessions::get_sessions(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn create_session(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::CreateSession, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        create_session_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn create_session_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::CreateSessionRequest::parse)?;
    let output = handlers::sessions::create_session(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn delete_session(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteSession, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_session_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_session_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::DeleteSessionParams::parse)?;
    handlers::sessions::delete_session(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn update_session(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateSession, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_session_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_session_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdateSessionRequest::parse)?;
    let output = handlers::sessions::update_session(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn lock_session(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::LockSession, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        lock_session_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn lock_session_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::LockSessionParams::parse)?;
    handlers::sessions::lock_session(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_all_shared_links(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetAllSharedLinks, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_all_shared_links_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_all_shared_links_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetAllSharedLinksParams::parse)?;
    let output =
        handlers::shared_links::get_all_shared_links(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn create_shared_link(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::CreateSharedLink, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        create_shared_link_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn create_shared_link_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::CreateSharedLinkRequest::parse)?;
    let output =
        handlers::shared_links::create_shared_link(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn shared_link_login(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::SharedLinkLogin, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        shared_link_login_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn shared_link_login_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::SharedLinkLoginRequest::parse)?;
    let output = handlers::shared_links::shared_link_login(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_my_shared_link(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetMySharedLink, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_my_shared_link_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_my_shared_link_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetMySharedLinkParams::parse)?;
    let output =
        handlers::shared_links::get_my_shared_link(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn remove_shared_link(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::RemoveSharedLink, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        remove_shared_link_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn remove_shared_link_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::RemoveSharedLinkParams::parse)?;
    handlers::shared_links::remove_shared_link(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_shared_link_by_id(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetSharedLinkById, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_shared_link_by_id_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_shared_link_by_id_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetSharedLinkByIdParams::parse)?;
    let output =
        handlers::shared_links::get_shared_link_by_id(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn update_shared_link(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateSharedLink, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_shared_link_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_shared_link_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdateSharedLinkRequest::parse)?;
    let output =
        handlers::shared_links::update_shared_link(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn remove_shared_link_assets(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::RemoveSharedLinkAssets, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        remove_shared_link_assets_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn remove_shared_link_assets_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::RemoveSharedLinkAssetsRequest::parse)?;
    let output =
        handlers::shared_links::remove_shared_link_assets(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn add_shared_link_assets(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::AddSharedLinkAssets, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        add_shared_link_assets_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn add_shared_link_assets_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::AddSharedLinkAssetsRequest::parse)?;
    let output =
        handlers::shared_links::add_shared_link_assets(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn delete_stacks(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteStacks, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_stacks_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_stacks_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::DeleteStacksRequest::parse)?;
    handlers::stacks::delete_stacks(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn search_stacks(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::SearchStacks, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        search_stacks_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn search_stacks_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::SearchStacksParams::parse)?;
    let output = handlers::stacks::search_stacks(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn create_stack(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::CreateStack, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        create_stack_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn create_stack_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::CreateStackRequest::parse)?;
    let output = handlers::stacks::create_stack(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn delete_stack(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteStack, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_stack_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_stack_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::DeleteStackParams::parse)?;
    handlers::stacks::delete_stack(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_stack(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetStack, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_stack_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_stack_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetStackParams::parse)?;
    let output = handlers::stacks::get_stack(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn update_stack(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateStack, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_stack_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_stack_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdateStackRequest::parse)?;
    let output = handlers::stacks::update_stack(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn remove_asset_from_stack(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::RemoveAssetFromStack, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        remove_asset_from_stack_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn remove_asset_from_stack_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::RemoveAssetFromStackParams::parse)?;
    handlers::stacks::remove_asset_from_stack(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn delete_sync_ack(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteSyncAck, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_sync_ack_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_sync_ack_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::DeleteSyncAckRequest::parse)?;
    handlers::sync::delete_sync_ack(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_sync_ack(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetSyncAck, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_sync_ack_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_sync_ack_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::sync::get_sync_ack(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn send_sync_ack(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::SendSyncAck, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        send_sync_ack_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn send_sync_ack_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::SendSyncAckRequest::parse)?;
    handlers::sync::send_sync_ack(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_sync_stream(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetSyncStream, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_sync_stream_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_sync_stream_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::GetSyncStreamRequest::parse)?;
    let output = handlers::sync::get_sync_stream(ctx, auth, &mut call.req, input).await?;
    call.raw(output)
}

async fn get_config(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetConfig, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_config_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_config_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::system_config::get_config(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn update_config(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateConfig, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_config_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_config_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdateConfigRequest::parse)?;
    let output = handlers::system_config::update_config(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_config_defaults(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetConfigDefaults, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_config_defaults_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_config_defaults_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::system_config::get_config_defaults(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn get_storage_template_options(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetStorageTemplateOptions, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_storage_template_options_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_storage_template_options_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output =
        handlers::system_config::get_storage_template_options(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn get_admin_onboarding(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetAdminOnboarding, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_admin_onboarding_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_admin_onboarding_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::system_metadata::get_admin_onboarding(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn update_admin_onboarding(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateAdminOnboarding, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_admin_onboarding_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_admin_onboarding_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdateAdminOnboardingRequest::parse)?;
    handlers::system_metadata::update_admin_onboarding(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_reverse_geocoding_state(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetReverseGeocodingState, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_reverse_geocoding_state_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_reverse_geocoding_state_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output =
        handlers::system_metadata::get_reverse_geocoding_state(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn get_version_check_state(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetVersionCheckState, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_version_check_state_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_version_check_state_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output =
        handlers::system_metadata::get_version_check_state(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn get_all_tags(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetAllTags, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_all_tags_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_all_tags_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::tags::get_all_tags(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn create_tag(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::CreateTag, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        create_tag_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn create_tag_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::CreateTagRequest::parse)?;
    let output = handlers::tags::create_tag(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn upsert_tags(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpsertTags, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        upsert_tags_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn upsert_tags_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpsertTagsRequest::parse)?;
    let output = handlers::tags::upsert_tags(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn bulk_untag_assets(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::BulkUntagAssets, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        bulk_untag_assets_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn bulk_untag_assets_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::BulkUntagAssetsRequest::parse)?;
    let output = handlers::tags::bulk_untag_assets(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn bulk_tag_assets(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::BulkTagAssets, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        bulk_tag_assets_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn bulk_tag_assets_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::BulkTagAssetsRequest::parse)?;
    let output = handlers::tags::bulk_tag_assets(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn query_tags_for_assets(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::QueryTagsForAssets, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        query_tags_for_assets_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn query_tags_for_assets_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::QueryTagsForAssetsRequest::parse)?;
    let output = handlers::tags::query_tags_for_assets(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn delete_tag(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteTag, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_tag_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_tag_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::DeleteTagParams::parse)?;
    handlers::tags::delete_tag(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_tag_by_id(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetTagById, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_tag_by_id_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_tag_by_id_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetTagByIdParams::parse)?;
    let output = handlers::tags::get_tag_by_id(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn update_tag(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateTag, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_tag_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_tag_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdateTagRequest::parse)?;
    let output = handlers::tags::update_tag(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn untag_assets(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UntagAssets, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        untag_assets_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn untag_assets_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UntagAssetsRequest::parse)?;
    let output = handlers::tags::untag_assets(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn tag_assets(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::TagAssets, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        tag_assets_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn tag_assets_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::TagAssetsRequest::parse)?;
    let output = handlers::tags::tag_assets(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_time_bucket(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetTimeBucket, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_time_bucket_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_time_bucket_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetTimeBucketParams::parse)?;
    let output = handlers::timeline::get_time_bucket(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_time_buckets(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetTimeBuckets, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_time_buckets_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_time_buckets_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetTimeBucketsParams::parse)?;
    let output = handlers::timeline::get_time_buckets(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn empty_trash(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::EmptyTrash, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        empty_trash_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn empty_trash_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::trash::empty_trash(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn restore_trash(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::RestoreTrash, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        restore_trash_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn restore_trash_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::trash::restore_trash(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn restore_assets(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::RestoreAssets, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        restore_assets_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn restore_assets_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::RestoreAssetsRequest::parse)?;
    let output = handlers::trash::restore_assets(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_upload_options(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetUploadOptions, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_upload_options_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_upload_options_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    call.public(ctx).await?;
    let output = handlers::upload::get_upload_options(ctx, &mut call.req).await?;
    call.raw(output)
}

async fn start_upload(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::StartUpload, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        start_upload_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn start_upload_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::StartUploadParams::parse)?;
    let body = call.take_body();
    let output = handlers::upload::start_upload(ctx, auth, &mut call.req, input, body).await?;
    call.raw(output)
}

async fn cancel_upload(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::CancelUpload, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        cancel_upload_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn cancel_upload_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::CancelUploadParams::parse)?;
    let output = handlers::upload::cancel_upload(ctx, auth, &mut call.req, input).await?;
    call.raw(output)
}

async fn get_upload_status(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetUploadStatus, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_upload_status_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_upload_status_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetUploadStatusParams::parse)?;
    let output = handlers::upload::get_upload_status(ctx, auth, &mut call.req, input).await?;
    call.raw(output)
}

async fn resume_upload(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::ResumeUpload, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        resume_upload_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn resume_upload_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::ResumeUploadParams::parse)?;
    let body = call.take_body();
    let output = handlers::upload::resume_upload(ctx, auth, &mut call.req, input, body).await?;
    call.raw(output)
}

async fn upload_sidecar(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UploadSidecar, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        upload_sidecar_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn upload_sidecar_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::UploadSidecarParams::parse)?;
    let body = call.take_body();
    let output = handlers::upload::upload_sidecar(ctx, auth, &mut call.req, input, body).await?;
    call.raw(output)
}

async fn search_users(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::SearchUsers, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        search_users_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn search_users_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::users::search_users(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn get_my_user(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetMyUser, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_my_user_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_my_user_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::users::get_my_user(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn update_my_user(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateMyUser, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_my_user_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_my_user_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdateMyUserRequest::parse)?;
    let output = handlers::users::update_my_user(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_my_calendar_heatmap(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetMyCalendarHeatmap, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_my_calendar_heatmap_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_my_calendar_heatmap_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetMyCalendarHeatmapParams::parse)?;
    let output = handlers::users::get_my_calendar_heatmap(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn delete_user_license(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteUserLicense, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_user_license_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_user_license_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    handlers::users::delete_user_license(ctx, auth, &mut call.req).await?;
    call.empty()
}

async fn get_user_license(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetUserLicense, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_user_license_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_user_license_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::users::get_user_license(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn set_user_license(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::SetUserLicense, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        set_user_license_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn set_user_license_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::SetUserLicenseRequest::parse)?;
    let output = handlers::users::set_user_license(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn delete_user_onboarding(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteUserOnboarding, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_user_onboarding_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_user_onboarding_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    handlers::users::delete_user_onboarding(ctx, auth, &mut call.req).await?;
    call.empty()
}

async fn get_user_onboarding(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetUserOnboarding, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_user_onboarding_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_user_onboarding_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::users::get_user_onboarding(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn set_user_onboarding(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::SetUserOnboarding, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        set_user_onboarding_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn set_user_onboarding_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::SetUserOnboardingRequest::parse)?;
    let output = handlers::users::set_user_onboarding(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_my_preferences(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetMyPreferences, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_my_preferences_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_my_preferences_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::users::get_my_preferences(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn update_my_preferences(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateMyPreferences, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_my_preferences_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_my_preferences_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdateMyPreferencesRequest::parse)?;
    let output = handlers::users::update_my_preferences(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn delete_profile_image(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteProfileImage, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_profile_image_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_profile_image_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    handlers::users::delete_profile_image(ctx, auth, &mut call.req).await?;
    call.empty()
}

async fn create_profile_image(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::CreateProfileImage, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        create_profile_image_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn create_profile_image_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let body = call.take_body();
    let output = handlers::users::create_profile_image(ctx, auth, &mut call.req, body).await?;
    call.json(ctx, &output)
}

async fn get_user(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetUser, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_user_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_user_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetUserParams::parse)?;
    let output = handlers::users::get_user(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_profile_image(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetProfileImage, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_profile_image_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_profile_image_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetProfileImageParams::parse)?;
    let output = handlers::users::get_profile_image(ctx, auth, &mut call.req, input).await?;
    call.raw(output)
}

async fn get_assets_by_original_path(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetAssetsByOriginalPath, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_assets_by_original_path_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_assets_by_original_path_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetAssetsByOriginalPathParams::parse)?;
    let output =
        handlers::views::get_assets_by_original_path(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_unique_original_paths(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetUniqueOriginalPaths, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_unique_original_paths_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_unique_original_paths_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::views::get_unique_original_paths(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn search_workflows(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::SearchWorkflows, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        search_workflows_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn search_workflows_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::SearchWorkflowsParams::parse)?;
    let output = handlers::workflows::search_workflows(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn create_workflow(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::CreateWorkflow, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        create_workflow_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn create_workflow_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::CreateWorkflowRequest::parse)?;
    let output = handlers::workflows::create_workflow(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_workflow_triggers(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetWorkflowTriggers, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_workflow_triggers_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_workflow_triggers_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let output = handlers::workflows::get_workflow_triggers(ctx, auth, &mut call.req).await?;
    call.json(ctx, &output)
}

async fn delete_workflow(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::DeleteWorkflow, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        delete_workflow_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn delete_workflow_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::DeleteWorkflowParams::parse)?;
    handlers::workflows::delete_workflow(ctx, auth, &mut call.req, input).await?;
    call.empty()
}

async fn get_workflow(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetWorkflow, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_workflow_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_workflow_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetWorkflowParams::parse)?;
    let output = handlers::workflows::get_workflow(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn update_workflow(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateWorkflow, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_workflow_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_workflow_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.parse(immich_openapi::UpdateWorkflowRequest::parse)?;
    let output = handlers::workflows::update_workflow(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_workflow_logs(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetWorkflowLogs, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_workflow_logs_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_workflow_logs_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetWorkflowLogsParams::parse)?;
    let output = handlers::workflows::get_workflow_logs(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn get_workflow_for_share(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::GetWorkflowForShare, request).await;
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        get_workflow_for_share_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn get_workflow_for_share_inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
    let auth = call.authenticate(ctx).await?;
    let input = call.params(immich_openapi::GetWorkflowForShareParams::parse)?;
    let output =
        handlers::workflows::get_workflow_for_share(ctx, auth, &mut call.req, input).await?;
    call.json(ctx, &output)
}

async fn update_api_key_put(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateApiKey, request)
        .await
        .with_handler_name("updateApiKeyPut");
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_api_key_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_assets_put(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateAssets, request)
        .await
        .with_handler_name("updateAssetsPut");
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_assets_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_asset_put(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateAsset, request)
        .await
        .with_handler_name("updateAssetPut");
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_asset_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_library_put(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateLibrary, request)
        .await
        .with_handler_name("updateLibraryPut");
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_library_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_memory_put(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateMemory, request)
        .await
        .with_handler_name("updateMemoryPut");
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_memory_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_person_put(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdatePerson, request)
        .await
        .with_handler_name("updatePersonPut");
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_person_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_session_put(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateSession, request)
        .await
        .with_handler_name("updateSessionPut");
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_session_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_stack_put(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateStack, request)
        .await
        .with_handler_name("updateStackPut");
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_stack_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_tag_put(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateTag, request)
        .await
        .with_handler_name("updateTagPut");
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_tag_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_user_admin_put(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateUserAdmin, request)
        .await
        .with_handler_name("updateUserAdminPut");
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_user_admin_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_user_preferences_admin_put(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateUserPreferencesAdmin, request)
        .await
        .with_handler_name("updateUserPreferencesAdminPut");
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_user_preferences_admin_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_my_user_put(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateMyUser, request)
        .await
        .with_handler_name("updateMyUserPut");
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_my_user_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_my_preferences_put(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateMyPreferences, request)
        .await
        .with_handler_name("updateMyPreferencesPut");
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_my_preferences_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_workflow_put(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateWorkflow, request)
        .await
        .with_handler_name("updateWorkflowPut");
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_workflow_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}

async fn update_admin_config_patch(State(ctx): State<Ctx>, request: Request) -> Response {
    let mut call = Call::new(OperationId::UpdateAdminConfig, request)
        .await
        .with_handler_name("updateAdminConfigPatch");
    let correlation_id = call.correlation_id();
    let result = immich_services::resource::with_correlation_id(
        correlation_id,
        update_admin_config_inner(&ctx, &mut call),
    )
    .await;
    call.finish(result).await
}
