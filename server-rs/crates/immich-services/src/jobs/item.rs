use immich_openapi::{JobName, QueueName};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::payload::*;

macro_rules! job_items {
    ($($name:ident($payload:ty)),* $(,)?) => {
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
        #[serde(tag = "name", content = "data")]
        pub enum JobItem {
            $($name($payload),)*
        }

        impl JobItem {
            pub const fn name(&self) -> JobName {
                match self {
                    $(JobItem::$name(_) => JobName::$name,)*
                }
            }
        }
    };
}

job_items! {
    AuditTableCleanup(BaseJob),
    DatabaseBackup(BaseJob),
    AssetEncodeVideoQueueAll(BaseJob),
    AssetEncodeVideo(EntityJob),
    AssetGenerateThumbnailsQueueAll(BaseJob),
    AssetGenerateThumbnails(EntityJob),
    UserDeleteCheck(BaseJob),
    UserDelete(EntityJob),
    UserSyncUsage(BaseJob),
    StorageTemplateMigration(BaseJob),
    StorageTemplateMigrationSingle(EntityJob),
    FileMigrationQueueAll(BaseJob),
    AssetFileMigration(EntityJob),
    PersonFileMigration(PersonJob),
    AssetExtractMetadataQueueAll(BaseJob),
    AssetExtractMetadata(EntityJob),
    NotificationsCleanup(BaseJob),
    SidecarQueueAll(BaseJob),
    SidecarCheck(EntityJob),
    SidecarWrite(EntityJob),
    AssetDetectFacesQueueAll(BaseJob),
    AssetDetectFaces(EntityJob),
    FacialRecognitionQueueAll(FacialRecognitionQueueAllJob),
    FacialRecognition(DeferrableJob),
    PersonGenerateThumbnail(PersonJob),
    SmartSearchQueueAll(BaseJob),
    SmartSearch(EntityJob),
    AssetEmptyTrash(BaseJob),
    AssetDetectDuplicatesQueueAll(BaseJob),
    AssetDetectDuplicates(EntityJob),
    MemoryCleanup(BaseJob),
    MemoryGenerate(BaseJob),
    FileDelete(DeleteFilesJob),
    SessionCleanup(BaseJob),
    AuthChallengeCleanup(BaseJob),
    HlsSessionCleanup(BaseJob),
    TagCleanup(BaseJob),
    PersonCleanup(BaseJob),
    AssetDelete(AssetDeleteJob),
    AssetDeleteCheck(BaseJob),
    AssetUploadCleanup(EntityJob),
    AssetUploadCleanupQueueAll(BaseJob),
    LibrarySyncFiles(LibraryFileJob),
    LibrarySyncFilesQueueAll(EntityJob),
    LibraryOfflineAssets(LibraryFileJob),
    LibraryDelete(EntityJob),
    LibraryScanQueueAll(BaseJob),
    LibraryDeleteCheck(BaseJob),
    SendMail(EmailJob),
    SendApprise(AppriseJob),
    NotifyAlbumInvite(NotifyAlbumInviteJob),
    NotifyAlbumUpdate(NotifyAlbumUpdateJob),
    NotifyUserSignup(NotifySignupJob),
    VersionCheck(BaseJob),
    OcrQueueAll(BaseJob),
    Ocr(EntityJob),
    WorkflowAssetTrigger(WorkflowAssetTriggerJob),
    IntegrityUntrackedFilesQueueAll(IntegrityJob),
    IntegrityUntrackedFiles(IntegrityUntrackedFilesJob),
    IntegrityUntrackedRefresh(IntegrityPathWithReportJob),
    IntegrityMissingFilesQueueAll(IntegrityJob),
    IntegrityMissingFiles(IntegrityMissingFilesJob),
    IntegrityMissingFilesRefresh(IntegrityPathWithReportJob),
    IntegrityChecksumFiles(IntegrityJob),
    IntegrityChecksumFilesRefresh(IntegrityPathWithChecksumJob),
    IntegrityDeleteReportType(IntegrityDeleteReportTypeJob),
    IntegrityDeleteReports(IntegrityDeleteReportsJob),
    AssetEditThumbnailGeneration(EntityJob),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JobOptions {
    pub job_id: Option<String>,
    pub delay: Option<u64>,
    pub priority: Option<u32>,
    pub deduplication_id: Option<String>,
}

impl JobItem {
    pub const fn queue(&self) -> QueueName {
        queue_for(self.name())
    }

    pub fn data(&self) -> Result<Value, serde_json::Error> {
        match serde_json::to_value(self)? {
            Value::Object(mut tagged) => Ok(tagged
                .remove("data")
                .unwrap_or_else(|| Value::Object(Map::new()))),
            _ => Ok(Value::Object(Map::new())),
        }
    }

    pub fn from_parts(name: &str, data: Value) -> Result<Self, serde_json::Error> {
        let data = match data {
            Value::Null => Value::Object(Map::new()),
            other => other,
        };
        let mut tagged = Map::with_capacity(2);
        tagged.insert("name".to_owned(), Value::String(name.to_owned()));
        tagged.insert("data".to_owned(), data);
        serde_json::from_value(Value::Object(tagged))
    }

    pub fn options(&self) -> JobOptions {
        match self {
            JobItem::NotifyAlbumUpdate(data) => JobOptions {
                job_id: Some(format!("{}/{}", data.id, data.recipient_id)),
                delay: data.delay,
                ..JobOptions::default()
            },
            JobItem::StorageTemplateMigrationSingle(data) => JobOptions {
                job_id: Some(data.id.to_string()),
                ..JobOptions::default()
            },
            JobItem::PersonGenerateThumbnail(_) => JobOptions {
                priority: Some(1),
                ..JobOptions::default()
            },
            JobItem::FacialRecognitionQueueAll(_)
            | JobItem::VersionCheck(_)
            | JobItem::DatabaseBackup(_) => JobOptions {
                deduplication_id: Some(self.name().as_str().to_owned()),
                ..JobOptions::default()
            },
            _ => JobOptions::default(),
        }
    }
}

pub const fn queue_for(name: JobName) -> QueueName {
    match name {
        JobName::AssetDelete
        | JobName::AssetDeleteCheck
        | JobName::AssetEmptyTrash
        | JobName::AssetUploadCleanup
        | JobName::AssetUploadCleanupQueueAll
        | JobName::AuditTableCleanup
        | JobName::AuthChallengeCleanup
        | JobName::FileDelete
        | JobName::HlsSessionCleanup
        | JobName::MemoryCleanup
        | JobName::MemoryGenerate
        | JobName::NotificationsCleanup
        | JobName::PersonCleanup
        | JobName::SessionCleanup
        | JobName::TagCleanup
        | JobName::UserDelete
        | JobName::UserDeleteCheck
        | JobName::UserSyncUsage
        | JobName::VersionCheck => QueueName::BackgroundTask,
        JobName::AssetDetectDuplicates | JobName::AssetDetectDuplicatesQueueAll => {
            QueueName::DuplicateDetection
        }
        JobName::AssetDetectFaces | JobName::AssetDetectFacesQueueAll => QueueName::FaceDetection,
        JobName::AssetEditThumbnailGeneration => QueueName::Editor,
        JobName::AssetEncodeVideo | JobName::AssetEncodeVideoQueueAll => QueueName::VideoConversion,
        JobName::AssetExtractMetadata | JobName::AssetExtractMetadataQueueAll => {
            QueueName::MetadataExtraction
        }
        JobName::AssetFileMigration
        | JobName::FileMigrationQueueAll
        | JobName::PersonFileMigration => QueueName::Migration,
        JobName::AssetGenerateThumbnails
        | JobName::AssetGenerateThumbnailsQueueAll
        | JobName::PersonGenerateThumbnail => QueueName::ThumbnailGeneration,
        JobName::DatabaseBackup => QueueName::BackupDatabase,
        JobName::FacialRecognition | JobName::FacialRecognitionQueueAll => {
            QueueName::FacialRecognition
        }
        JobName::IntegrityChecksumFiles
        | JobName::IntegrityChecksumFilesRefresh
        | JobName::IntegrityDeleteReports
        | JobName::IntegrityDeleteReportType
        | JobName::IntegrityMissingFiles
        | JobName::IntegrityMissingFilesQueueAll
        | JobName::IntegrityMissingFilesRefresh
        | JobName::IntegrityUntrackedFiles
        | JobName::IntegrityUntrackedFilesQueueAll
        | JobName::IntegrityUntrackedRefresh => QueueName::IntegrityCheck,
        JobName::LibraryDelete
        | JobName::LibraryDeleteCheck
        | JobName::LibraryOfflineAssets
        | JobName::LibraryScanQueueAll
        | JobName::LibrarySyncFiles
        | JobName::LibrarySyncFilesQueueAll => QueueName::Library,
        JobName::NotifyAlbumInvite
        | JobName::NotifyAlbumUpdate
        | JobName::NotifyUserSignup
        | JobName::SendApprise
        | JobName::SendMail => QueueName::Notifications,
        JobName::Ocr | JobName::OcrQueueAll => QueueName::Ocr,
        JobName::SidecarCheck | JobName::SidecarQueueAll | JobName::SidecarWrite => {
            QueueName::Sidecar
        }
        JobName::SmartSearch | JobName::SmartSearchQueueAll => QueueName::SmartSearch,
        JobName::StorageTemplateMigration | JobName::StorageTemplateMigrationSingle => {
            QueueName::StorageTemplateMigration
        }
        JobName::WorkflowAssetTrigger => QueueName::Workflow,
    }
}
