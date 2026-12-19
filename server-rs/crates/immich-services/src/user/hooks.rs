use immich_core::ApiResult;
use uuid::Uuid;

use crate::ctx::Ctx;
use crate::jobs::{self, DeleteFilesJob, EntityJob, JobItem, NotifySignupJob};

pub fn file_delete_job(files: Vec<String>) -> JobItem {
    JobItem::FileDelete(DeleteFilesJob {
        files: files.into_iter().map(Some).collect(),
        force: None,
    })
}

pub async fn queue_file_delete(ctx: &Ctx, files: Vec<String>) -> ApiResult<()> {
    jobs::queue(ctx, file_delete_job(files)).await
}

fn spawn_queue(ctx: &Ctx, item: JobItem) {
    let ctx = ctx.clone();
    tokio::spawn(async move {
        let name = item.name().as_str();
        if let Err(error) = jobs::queue(&ctx, item).await {
            tracing::error!(target: "JobRepository", "Unable to queue {name} job: {error}");
        }
    });
}

pub fn user_delete_job(id: Uuid, force: bool) -> JobItem {
    JobItem::UserDelete(EntityJob {
        force: Some(force),
        ..EntityJob::new(id)
    })
}

pub fn user_signup_job(id: Uuid, password: Option<&str>) -> JobItem {
    JobItem::NotifyUserSignup(NotifySignupJob {
        id,
        password: password.map(str::to_owned),
        ..NotifySignupJob::default()
    })
}

pub fn queue_user_delete(ctx: &Ctx, id: Uuid, force: bool) {
    spawn_queue(ctx, user_delete_job(id, force));
}

pub fn on_user_signup(ctx: &Ctx, notify: bool, id: Uuid, password: Option<&str>) {
    if notify {
        spawn_queue(ctx, user_signup_job(id, password));
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn file_delete_job_matches_node_payload() {
        let item = file_delete_job(vec!["/a".to_owned(), "/b".to_owned()]);
        assert_eq!(item.name().as_str(), "FileDelete");
        assert_eq!(item.data().ok(), Some(json!({ "files": ["/a", "/b"] })));
    }

    #[test]
    fn user_delete_job_matches_node_payload() {
        let id = Uuid::from_u128(3);
        let item = user_delete_job(id, true);
        assert_eq!(item.name().as_str(), "UserDelete");
        assert_eq!(item.data().ok(), Some(json!({ "id": id, "force": true })));
    }

    #[test]
    fn user_signup_job_matches_node_payload() {
        let id = Uuid::from_u128(4);
        let item = user_signup_job(id, Some("secret"));
        assert_eq!(item.name().as_str(), "NotifyUserSignup");
        assert_eq!(
            item.data().ok(),
            Some(json!({ "id": id, "password": "secret" }))
        );
        assert_eq!(
            user_signup_job(id, None).data().ok(),
            Some(json!({ "id": id }))
        );
    }
}
