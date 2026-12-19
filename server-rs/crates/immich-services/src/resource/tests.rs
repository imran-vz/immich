use immich_core::CorrelationId;
use immich_core::env::Env;
use immich_core::events::ClientTarget;
use immich_db::Db;
use immich_openapi::QueueName;
use serde_json::json;
use uuid::Uuid;

use super::*;

fn lazy_ctx() -> Ctx {
    let env = match Env::from_vars([
        ("DB_URL", "postgres://postgres:postgres@127.0.0.1:1/unused"),
        ("IMMICH_RS_API_DB_POOL", "1"),
        ("IMMICH_RS_JOBS_DB_POOL", "1"),
    ]) {
        Ok(env) => env,
        Err(error) => panic!("env: {error}"),
    };
    let db = match Db::connect_lazy(&env) {
        Ok(db) => db,
        Err(error) => panic!("db: {error}"),
    };
    Ctx::from_db(db, env)
}

#[test]
fn skips_empty_events() {
    let user = Uuid::new_v4();
    assert!(
        to_payload(&ResourceEvent {
            user_ids: vec![],
            changed: vec![paths::albums()],
            deleted: vec![],
        })
        .is_none()
    );
    assert!(
        to_payload(&ResourceEvent {
            user_ids: vec![user],
            ..ResourceEvent::default()
        })
        .is_none()
    );
}

#[test]
fn dedupes_users_and_paths_in_order() {
    let a = Uuid::new_v4();
    let b = Uuid::new_v4();
    let album = Uuid::new_v4();
    let payload = to_payload(&ResourceEvent {
        user_ids: vec![a, b, a],
        changed: vec![
            paths::album(album),
            paths::album_statistics(),
            paths::album(album),
        ],
        deleted: vec![paths::tag(album), paths::tag(album)],
    });
    let Some((rooms, payload)) = payload else {
        panic!("expected payload");
    };
    assert_eq!(rooms, vec![a.to_string(), b.to_string()]);
    assert_eq!(
        serde_json::to_value(&payload).ok(),
        Some(json!({
            "changed": [format!("/albums/{album}"), "/albums/statistics"],
            "deleted": [format!("/tags/{album}")],
        }))
    );
}

#[tokio::test]
async fn sends_resource_event_with_correlation_id() {
    let ctx = lazy_ctx();
    let mut receiver = ctx.ws.subscribe();
    let user = Uuid::new_v4();
    with_correlation_id(Some(CorrelationId::new("abc12345")), async {
        send(
            &ctx,
            ResourceEvent {
                user_ids: vec![user],
                changed: vec![],
                deleted: vec![paths::api_key(user)],
            },
        );
    })
    .await;
    let message = match receiver.recv().await {
        Ok(message) => message,
        Err(error) => panic!("recv: {error}"),
    };
    assert_eq!(message.target, ClientTarget::Rooms(vec![user.to_string()]));
    assert_eq!(message.payload.name(), "ResourceEventV1");
    assert_eq!(
        message.payload.args().ok(),
        Some(vec![json!({
            "changed": [],
            "deleted": [format!("/api-keys/{user}")],
            "correlationId": "abc12345",
        })])
    );

    send(
        &ctx,
        ResourceEvent {
            user_ids: vec![user],
            changed: vec![paths::queue(QueueName::ThumbnailGeneration), paths::jobs()],
            deleted: vec![],
        },
    );
    let message = match receiver.recv().await {
        Ok(message) => message,
        Err(error) => panic!("recv: {error}"),
    };
    assert_eq!(
        message.payload.args().ok(),
        Some(vec![json!({
            "changed": ["/queues/thumbnailGeneration", "/jobs"],
            "deleted": [],
        })])
    );

    send(
        &ctx,
        ResourceEvent {
            user_ids: vec![user],
            ..ResourceEvent::default()
        },
    );
    assert!(receiver.try_recv().is_err());
}

#[test]
fn resource_paths() {
    let id = Uuid::nil();
    assert_eq!(paths::activities(), "/activities");
    assert_eq!(
        paths::admin_user_preferences(id),
        format!("/admin/users/{id}/preferences")
    );
    assert_eq!(paths::asset_file(id), format!("/asset-files/{id}"));
    assert_eq!(
        paths::cluster_group_requests_for_group(id),
        format!("/cluster-groups/{id}/requests")
    );
    assert_eq!(paths::my_user(), "/users/me");
    assert_eq!(
        paths::admin_onboarding(),
        "/system-metadata/admin-onboarding"
    );
    assert_eq!(paths::workflow(id), format!("/workflows/{id}"));
}
