use immich_openapi::JobName;

use super::registry::{DuplicateHandler, JobRegistry, JobStatus};

pub fn register_all(registry: &mut JobRegistry) -> Result<(), DuplicateHandler> {
    registry
        .register(
            JobName::SessionCleanup,
            "SessionService.handleCleanup",
            |ctx, _| async move {
                crate::session::handle_cleanup(&ctx).await?;
                Ok(JobStatus::Success)
            },
        )?
        .register(
            JobName::TagCleanup,
            "TagService.handleTagCleanup",
            |ctx, _| async move {
                crate::tag::handle_tag_cleanup(&ctx).await?;
                Ok(JobStatus::Success)
            },
        )?
        .register(
            JobName::AssetEmptyTrash,
            "TrashService.handleEmptyTrash",
            |ctx, _| async move {
                crate::trash::handle_empty_trash(&ctx).await?;
                Ok(JobStatus::Success)
            },
        )?
        .register(
            JobName::MemoryGenerate,
            "MemoryService.onMemoriesCreate",
            |ctx, _| async move {
                crate::memory::memory_generate(&ctx).await?;
                Ok(JobStatus::Success)
            },
        )?
        .register(
            JobName::MemoryCleanup,
            "MemoryService.onMemoriesCleanup",
            |ctx, _| async move {
                crate::memory::memory_cleanup(&ctx).await?;
                Ok(JobStatus::Success)
            },
        )?
        .register(JobName::AssetDelete, "AssetService.handleAssetDeletion", crate::cleanup::jobs::asset_delete)?
        .register(JobName::AssetDeleteCheck, "AssetService.handleAssetDeletionCheck", crate::cleanup::jobs::asset_delete_check)?
        .register(JobName::FileDelete, "StorageService.handleDeleteFiles", crate::cleanup::jobs::file_delete)?
        .register(JobName::UserDelete, "UserService.handleUserDelete", crate::cleanup::jobs::user_delete)?
        .register(JobName::UserDeleteCheck, "UserService.handleUserDeleteCheck", crate::cleanup::jobs::user_delete_check)?
        .register(JobName::UserSyncUsage, "UserService.handleUserSyncUsage", crate::cleanup::jobs::user_sync_usage)?
        .register(JobName::PersonCleanup, "PersonService.handlePersonCleanup", crate::cleanup::jobs::person_cleanup)?
        .register(JobName::AuditTableCleanup, "SyncService.onAuditTableCleanup", crate::cleanup::jobs::audit_table_cleanup)?
        .register(JobName::AuthChallengeCleanup, "PasskeyService.handleCleanup", crate::cleanup::jobs::auth_challenge_cleanup)?
        .register(JobName::NotificationsCleanup, "NotificationService.onNotificationsCleanup", crate::cleanup::jobs::notifications_cleanup)?
        .register(JobName::HlsSessionCleanup, "TranscodingService.onHlsSessionCleanup", crate::cleanup::jobs::hls_session_cleanup)?
        .register(JobName::AssetUploadCleanupQueueAll, "AssetUploadService.removeStaleUploads", crate::cleanup::jobs::asset_upload_cleanup_queue_all)?
        .register(JobName::AssetUploadCleanup, "AssetUploadService.removeStaleUpload", crate::cleanup::jobs::asset_upload_cleanup)?
        .register(JobName::AssetEncodeVideoQueueAll, "MediaService.handleQueueVideoConversion", crate::video::handle_queue_video_conversion_job)?
        .register(JobName::AssetEncodeVideo, "MediaService.handleVideoConversion", crate::video::handle_video_conversion_job)?
        .register(JobName::StorageTemplateMigration, "StorageTemplateService.handleMigration", crate::storage::jobs::storage_template_migration)?
        .register(JobName::StorageTemplateMigrationSingle, "StorageTemplateService.handleMigrationSingle", crate::storage::jobs::storage_template_migration_single)?
        .register(JobName::FileMigrationQueueAll, "MediaService.handleQueueMigration", crate::storage::jobs::file_migration_queue_all)?
        .register(JobName::AssetFileMigration, "MediaService.handleAssetMigration", crate::storage::jobs::asset_file_migration)?
        .register(JobName::PersonFileMigration, "PersonService.handlePersonMigration", crate::storage::jobs::person_file_migration)?
        .register(JobName::AssetGenerateThumbnailsQueueAll, "MediaService.handleQueueGenerateThumbnails", crate::media::handle_queue_generate_thumbnails)?
        .register(JobName::AssetGenerateThumbnails, "MediaService.handleGenerateThumbnails", crate::media::handle_generate_thumbnails)?
        .register(JobName::AssetEditThumbnailGeneration, "MediaService.handleAssetEditThumbnailGeneration", crate::media::handle_asset_edit_thumbnail_generation)?
        .register(JobName::AssetDetectFacesQueueAll, "PersonService.handleQueueDetectFaces", crate::face_jobs::handle_queue_detect_faces)?
        .register(JobName::AssetDetectFaces, "PersonService.handleDetectFaces", crate::face_jobs::handle_detect_faces)?
        .register(JobName::FacialRecognitionQueueAll, "PersonService.handleQueueRecognizeFaces", crate::face_jobs::handle_queue_recognize_faces)?
        .register(JobName::FacialRecognition, "PersonService.handleRecognizeFaces", crate::face_jobs::handle_recognize_faces)?
        .register(JobName::PersonGenerateThumbnail, "MediaService.handleGeneratePersonThumbnail", crate::media::handle_generate_person_thumbnail)?
        .register(JobName::AssetExtractMetadataQueueAll, "MetadataService.handleQueueMetadataExtraction", crate::metadata::handle_queue_metadata_extraction)?
        .register(JobName::AssetExtractMetadata, "MetadataService.handleMetadataExtraction", crate::metadata::handle_metadata_extraction)?
        .register(JobName::SidecarQueueAll, "MetadataService.handleQueueSidecar", crate::metadata::handle_queue_sidecar)?
        .register(JobName::SidecarCheck, "MetadataService.handleSidecarCheck", crate::metadata::handle_sidecar_check)?
        .register(JobName::SidecarWrite, "MetadataService.handleSidecarWrite", crate::metadata::handle_sidecar_write)?
        .register(JobName::SmartSearchQueueAll, "SmartInfoService.handleQueueEncodeClip", crate::smart_info::handle_queue_encode_clip)?
        .register(JobName::SmartSearch, "SmartInfoService.handleEncodeClip", crate::smart_info::handle_encode_clip)?
        .register(JobName::OcrQueueAll, "OcrService.handleQueueOcr", crate::ocr::handle_queue_ocr)?
        .register(JobName::Ocr, "OcrService.handleOcr", crate::ocr::handle_ocr)?
        .register(JobName::AssetDetectDuplicatesQueueAll, "DuplicateService.handleQueueSearchDuplicates", crate::duplicate::handle_queue_search_duplicates)?
        .register(JobName::AssetDetectDuplicates, "DuplicateService.handleSearchDuplicates", crate::duplicate::handle_search_duplicates)?
        .register(JobName::LibraryScanQueueAll, "LibraryService.handleQueueScanAll", crate::library::handle_queue_scan_all)?
        .register(JobName::LibrarySyncFilesQueueAll, "LibraryService.handleQueueSyncFiles", crate::library::handle_queue_sync_files)?
        .register(JobName::LibrarySyncFiles, "LibraryService.handleSyncFiles", crate::library::handle_sync_files)?
        .register(JobName::LibraryOfflineAssets, "LibraryService.handleOfflineAssets", crate::library::handle_offline_assets)?
        .register(JobName::LibraryDelete, "LibraryService.handleDeleteLibrary", crate::library::handle_delete_library)?
        .register(JobName::LibraryDeleteCheck, "LibraryService.handleQueueCleanup", crate::library::handle_queue_cleanup)?
        .register(JobName::NotifyUserSignup, "NotificationService.handleUserSignup", crate::notification::jobs::handle_user_signup)?
        .register(JobName::NotifyAlbumInvite, "NotificationService.handleAlbumInvite", crate::notification::jobs::handle_album_invite)?
        .register(JobName::NotifyAlbumUpdate, "NotificationService.handleAlbumUpdate", crate::notification::jobs::handle_album_update)?
        .register(JobName::SendMail, "NotificationService.handleSendEmail", crate::notification::jobs::handle_send_email)?
        .register(JobName::SendApprise, "NotificationService.handleSendApprise", crate::notification::jobs::handle_send_apprise)?
        .register(JobName::VersionCheck, "VersionService.handleVersionCheck", crate::version_check::handle_version_check)?
        .register(JobName::DatabaseBackup, "DatabaseBackupService.handleBackupDatabase", crate::database_backup::handle_backup_database)?
        .register(JobName::IntegrityUntrackedFilesQueueAll, "IntegrityService.handleUntrackedFilesQueueAll", crate::integrity::jobs::handle_untracked_files_queue_all)?
        .register(JobName::IntegrityUntrackedFiles, "IntegrityService.handleUntrackedFiles", crate::integrity::jobs::handle_untracked_files)?
        .register(JobName::IntegrityUntrackedRefresh, "IntegrityService.handleUntrackedRefresh", crate::integrity::jobs::handle_untracked_refresh)?
        .register(JobName::IntegrityMissingFilesQueueAll, "IntegrityService.handleMissingFilesQueueAll", crate::integrity::jobs::handle_missing_files_queue_all)?
        .register(JobName::IntegrityMissingFiles, "IntegrityService.handleMissingFiles", crate::integrity::jobs::handle_missing_files)?
        .register(JobName::IntegrityMissingFilesRefresh, "IntegrityService.handleMissingRefresh", crate::integrity::jobs::handle_missing_refresh)?
        .register(JobName::IntegrityChecksumFiles, "IntegrityService.handleChecksumFiles", crate::integrity::jobs::handle_checksum_files)?
        .register(JobName::IntegrityChecksumFilesRefresh, "IntegrityService.handleChecksumRefresh", crate::integrity::jobs::handle_checksum_refresh)?
        .register(JobName::IntegrityDeleteReportType, "IntegrityService.handleDeleteAllIntegrityReports", crate::integrity::jobs::handle_delete_report_type)?
        .register(JobName::IntegrityDeleteReports, "IntegrityService.handleDeleteIntegrityReports", crate::integrity::jobs::handle_delete_reports)?
        .register(JobName::WorkflowAssetTrigger, "WorkflowExecutionService.handleAssetTrigger", crate::workflow_execution::handle_asset_trigger)?
        .on_error(crate::notification::on_job_error);
    Ok(())
}

pub fn registry() -> Result<JobRegistry, DuplicateHandler> {
    let mut registry = JobRegistry::new();
    register_all(&mut registry)?;
    Ok(registry)
}
