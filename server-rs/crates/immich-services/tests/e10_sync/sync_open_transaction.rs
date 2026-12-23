use std::time::Duration;

use immich_openapi::{SyncEntityType, SyncRequestType, SyncStreamDto};
use immich_services::sync::{Disconnected, SyncSink};
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use tokio::sync::oneshot;

use crate::common::{SyncTest, asset_values, id, insert_with};

async fn wait() {
    tokio::time::sleep(Duration::from_millis(2)).await;
}

async fn run(conn: &mut PgConnection, sql: &str) {
    let result = sqlx::raw_sql(AssertSqlSafe(sql.to_owned()))
        .execute(&mut *conn)
        .await;
    assert!(result.is_ok(), "{sql}: {result:?}");
}

async fn open_transaction(t: &SyncTest) -> PgConnection {
    wait().await;
    let mut trx = t.connection().await;
    run(&mut trx, "begin").await;
    trx
}

async fn close(mut trx: PgConnection, statement: &str) {
    run(&mut trx, statement).await;
    let _ = trx.close().await;
}

fn pick(response: &[Value], kind: SyncEntityType, key: &str) -> Vec<Value> {
    response
        .iter()
        .filter(|item| item["type"] == kind.as_str())
        .map(|item| item["data"][key].clone())
        .collect()
}

fn ids(values: &[&Value]) -> Vec<Value> {
    values.iter().map(|value| value["id"].clone()).collect()
}

fn remove_asset(asset: &Value) -> String {
    format!("delete from \"asset\" where \"id\" = '{}'", id(asset))
}

fn remove_partner(shared_by_id: &str, shared_with_id: &str) -> String {
    format!(
        "delete from \"partner\" where \"sharedWithId\" = '{shared_with_id}' and \"sharedById\" = '{shared_by_id}'"
    )
}

fn partner_values(shared_by_id: &str, shared_with_id: &str) -> Value {
    json!({ "sharedById": shared_by_id, "sharedWithId": shared_with_id, "inTimeline": true })
}

#[tokio::test]
async fn should_sync_an_upsert_that_commits_after_a_newer_one_was_synced() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let mut trx = open_transaction(&t).await;
    let slow = insert_with(
        &mut trx,
        "asset",
        asset_values(json!({ "ownerId": id(&user) })),
    )
    .await;
    wait().await;
    let fast = t.new_asset(json!({ "ownerId": id(&user) })).await;

    let types = &[SyncRequestType::AssetsV2];
    let response = t.sync_stream(&auth, types).await;
    assert_eq!(
        pick(&response, SyncEntityType::AssetV2, "id"),
        ids(&[&fast])
    );
    t.sync_ack_all(&auth, &response).await;
    close(trx, "commit").await;

    let response = t.sync_stream(&auth, types).await;
    assert_eq!(
        pick(&response, SyncEntityType::AssetV2, "id"),
        ids(&[&slow, &fast])
    );
    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, types).await;
    t.finish().await;
}

#[tokio::test]
async fn should_sync_a_delete_that_commits_after_a_newer_one_was_synced() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let slow = t.new_asset(json!({ "ownerId": id(&user) })).await;
    let fast = t.new_asset(json!({ "ownerId": id(&user) })).await;
    let types = &[SyncRequestType::AssetsV2];
    let response = t.sync_stream(&auth, types).await;
    t.sync_ack_all(&auth, &response).await;

    let mut trx = open_transaction(&t).await;
    run(&mut trx, &remove_asset(&slow)).await;
    wait().await;
    t.exec(&remove_asset(&fast)).await;

    let response = t.sync_stream(&auth, types).await;
    assert_eq!(
        pick(&response, SyncEntityType::AssetDeleteV1, "assetId"),
        ids(&[&fast])
    );
    t.sync_ack_all(&auth, &response).await;
    close(trx, "commit").await;

    let response = t.sync_stream(&auth, types).await;
    assert_eq!(
        pick(&response, SyncEntityType::AssetDeleteV1, "assetId"),
        ids(&[&slow, &fast])
    );
    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, types).await;
    t.finish().await;
}

#[tokio::test]
async fn should_backfill_an_album_that_is_shared_after_a_newer_one_was_backfilled() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let slow_asset = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    let fast_asset = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    let slow = t.new_album(id(&user2), json!({}), &[id(&slow_asset)]).await;
    let fast = t.new_album(id(&user2), json!({}), &[id(&fast_asset)]).await;
    wait().await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    t.new_album(id(&user), json!({}), &[id(&asset)]).await;
    let types = &[SyncRequestType::AlbumToAssetsV1];
    let response = t.sync_stream(&auth, types).await;
    t.sync_ack_all(&auth, &response).await;

    let mut trx = open_transaction(&t).await;
    insert_with(
        &mut trx,
        "album_user",
        json!({ "albumId": id(&slow), "userId": id(&user), "role": "editor" }),
    )
    .await;
    wait().await;
    t.new_album_user(id(&fast), id(&user), "editor").await;

    let response = t.sync_stream(&auth, types).await;
    assert_eq!(
        pick(&response, SyncEntityType::AlbumToAssetBackfillV1, "assetId"),
        ids(&[&fast_asset])
    );
    t.sync_ack_all(&auth, &response).await;
    close(trx, "commit").await;

    let response = t.sync_stream(&auth, types).await;
    assert_eq!(
        pick(&response, SyncEntityType::AlbumToAssetBackfillV1, "assetId"),
        ids(&[&slow_asset, &fast_asset])
    );
    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, types).await;
    t.finish().await;
}

#[tokio::test]
async fn should_backfill_a_partner_that_is_added_after_the_first_sync_skipped_the_backfill() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let user3 = t.new_user(json!({})).await;
    let slow_asset = t.new_asset(json!({ "ownerId": id(&user2) })).await;
    wait().await;
    let fast_asset = t.new_asset(json!({ "ownerId": id(&user3) })).await;

    let mut trx = open_transaction(&t).await;
    insert_with(&mut trx, "partner", partner_values(id(&user2), id(&user))).await;
    wait().await;
    t.new_partner(id(&user3), id(&user)).await;

    let types = &[SyncRequestType::PartnerAssetsV2];
    let response = t.sync_stream(&auth, types).await;
    assert_eq!(
        pick(&response, SyncEntityType::PartnerAssetV2, "id"),
        ids(&[&fast_asset])
    );
    t.sync_ack_all(&auth, &response).await;
    close(trx, "commit").await;

    let response = t.sync_stream(&auth, types).await;
    assert_eq!(
        pick(&response, SyncEntityType::PartnerAssetBackfillV2, "id"),
        ids(&[&slow_asset, &fast_asset])
    );
    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, types).await;
    t.finish().await;
}

#[tokio::test]
async fn should_sync_an_album_asset_update_that_commits_after_the_asset_was_synced() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let asset = t
        .new_asset(json!({ "ownerId": id(&user2), "originalFileName": "before.jpg" }))
        .await;
    let album = t.new_album(id(&user2), json!({}), &[id(&asset)]).await;
    t.new_album_user(id(&album), id(&user), "editor").await;

    let mut trx = open_transaction(&t).await;
    run(
        &mut trx,
        &format!(
            "update \"asset\" set \"originalFileName\" = 'after.jpg' where \"id\" = '{}'",
            id(&asset)
        ),
    )
    .await;

    let types = &[SyncRequestType::AlbumAssetsV2];
    let response = t.sync_stream(&auth, types).await;
    assert_eq!(
        pick(
            &response,
            SyncEntityType::AlbumAssetCreateV2,
            "originalFileName"
        ),
        vec![json!("before.jpg")]
    );
    t.sync_ack_all(&auth, &response).await;
    close(trx, "commit").await;

    let response = t.sync_stream(&auth, types).await;
    assert_eq!(
        pick(
            &response,
            SyncEntityType::AlbumAssetUpdateV2,
            "originalFileName"
        ),
        vec![json!("after.jpg")]
    );
    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, types).await;
    t.finish().await;
}

#[tokio::test]
async fn should_sync_an_insert_that_was_still_waiting_when_a_newer_one_was_synced() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let user3 = t.new_user(json!({})).await;
    let mut trx = open_transaction(&t).await;
    run(&mut trx, "select pg_advisory_xact_lock(1)").await;
    let mut waiting = t.connection().await;
    let statement = format!(
        "insert into partner (\"sharedById\", \"sharedWithId\", \"updateId\")
select '{}', '{}', stamp.id
from (select immich_uuid_v7() as id offset 0) as stamp, lateral pg_advisory_xact_lock_shared(1)",
        id(&user2),
        id(&user)
    );
    let insert = tokio::spawn(async move {
        run(&mut waiting, &statement).await;
        let _ = waiting.close().await;
    });
    loop {
        let blocked = t
            .query(
                "select 1 from pg_locks where locktype = 'advisory' and not granted and database = (select oid from pg_database where datname = current_database())",
            )
            .await;
        if !blocked.is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    wait().await;
    t.new_partner(id(&user3), id(&user)).await;

    let types = &[SyncRequestType::PartnersV1];
    let response = t.sync_stream(&auth, types).await;
    assert_eq!(
        pick(&response, SyncEntityType::PartnerV1, "sharedById"),
        ids(&[&user3])
    );
    t.sync_ack_all(&auth, &response).await;
    close(trx, "commit").await;
    insert.await.expect("insert");

    let response = t.sync_stream(&auth, types).await;
    assert_eq!(
        pick(&response, SyncEntityType::PartnerV1, "sharedById"),
        ids(&[&user2, &user3])
    );
    t.finish().await;
}

#[tokio::test]
async fn should_not_replay_a_delete_from_before_the_last_ack() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let user3 = t.new_user(json!({})).await;
    let user4 = t.new_user(json!({})).await;
    t.new_partner(id(&user2), id(&user)).await;
    t.new_partner(id(&user3), id(&user)).await;

    let types = &[SyncRequestType::PartnersV1];
    let mut trx = open_transaction(&t).await;
    run(&mut trx, "select \"sharedById\" from \"partner\"").await;
    wait().await;
    t.exec(&remove_partner(id(&user2), id(&user))).await;
    t.new_partner(id(&user2), id(&user)).await;
    let response = t.sync_stream(&auth, types).await;
    t.sync_ack_all(&auth, &response).await;

    insert_with(&mut trx, "partner", partner_values(id(&user4), id(&user))).await;
    t.exec(&remove_partner(id(&user3), id(&user))).await;
    let response = t.sync_stream(&auth, types).await;
    t.sync_ack_all(&auth, &response).await;

    let response = t.sync_stream(&auth, types).await;
    assert_eq!(
        pick(&response, SyncEntityType::PartnerDeleteV1, "sharedById"),
        ids(&[&user3])
    );
    close(trx, "rollback").await;
    t.finish().await;
}

#[tokio::test]
async fn should_ignore_a_transaction_that_has_not_written_anything() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let mut trx = open_transaction(&t).await;
    run(&mut trx, "select \"id\" from \"asset\"").await;
    t.new_asset(json!({ "ownerId": id(&user) })).await;

    let types = &[SyncRequestType::AssetsV2];
    let response = t.sync_stream(&auth, types).await;
    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, types).await;
    close(trx, "rollback").await;
    t.finish().await;
}

struct StalledSink {
    started: Option<oneshot::Sender<()>>,
    release: Option<oneshot::Receiver<()>>,
}

impl SyncSink for StalledSink {
    async fn send(&mut self, _line: Vec<u8>) -> Result<(), Disconnected> {
        if let Some(started) = self.started.take() {
            let _ = started.send(());
        }
        if let Some(release) = self.release.take() {
            let _ = release.await;
        }
        Err(Disconnected)
    }
}

#[tokio::test]
async fn should_ignore_the_first_sync_of_another_session() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let user2 = t.new_user(json!({})).await;
    let (auth2, user_of_auth2, _) = t.new_sync_auth_user().await;
    t.new_asset(json!({ "ownerId": id(&user2) })).await;
    t.new_partner(id(&user2), id(&user_of_auth2)).await;
    wait().await;

    let (started_sender, started) = oneshot::channel();
    let (release, release_receiver) = oneshot::channel();
    let mut sink = StalledSink {
        started: Some(started_sender),
        release: Some(release_receiver),
    };
    let ctx = t.ctx.clone();
    let first_sync = tokio::spawn(async move {
        let dto = SyncStreamDto {
            types: vec![SyncRequestType::PartnerAssetsV2],
            reset: None,
        };
        immich_services::sync::stream(&ctx, &auth2, &dto, &mut sink).await
    });
    started.await.expect("first sync started");
    t.new_asset(json!({ "ownerId": id(&user) })).await;

    let types = &[SyncRequestType::AssetsV2];
    let response = t.sync_stream(&auth, types).await;
    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, types).await;

    let _ = release.send(());
    first_sync
        .await
        .expect("first sync task")
        .expect("first sync");
    t.finish().await;
}
