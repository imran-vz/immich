mod asset;
mod files;
pub mod jobs;
mod tasks;
#[cfg(test)]
mod tests;
mod user;

pub use asset::{deletion_files, handle_asset_deletion, handle_asset_deletion_check};
pub use files::handle_delete_files;
pub use tasks::{
    handle_asset_upload_cleanup, handle_asset_upload_cleanup_queue_all, handle_audit_table_cleanup,
    handle_auth_challenge_cleanup, handle_hls_session_cleanup, handle_notifications_cleanup,
    handle_person_cleanup,
};
pub use user::{
    handle_user_delete, handle_user_delete_check, handle_user_sync_usage, is_ready_for_deletion,
    user_folders,
};
