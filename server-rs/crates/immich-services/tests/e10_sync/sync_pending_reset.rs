use std::time::Duration;

use immich_openapi::{SyncEntityType, SyncRequestType, SyncStreamDto};
use immich_services::Auth;
use immich_services::sync::{Disconnected, SyncSink};
use serde_json::{Value, json};
use sqlx::AssertSqlSafe;
use tokio::sync::oneshot;

use crate::common::{ANY, SyncTest, assert_matches, id, of_type, partial};
use crate::sync_asset_ocr::{delete_all_ocr, ocr_item, upsert_ocr};

const OPTED_IN: &[SyncRequestType] =
    &[SyncRequestType::AssetOcrV1, SyncRequestType::PendingResetV1];

fn reset() -> Value {
    json!({
        "type": SyncEntityType::SyncPendingResetV1.as_str(),
        "data": { "type": SyncRequestType::AssetOcrV1.as_str() },
        "ack": "SyncPendingResetV1|AssetOcrV1",
    })
}

async fn setup_unacked_ocr(t: &SyncTest) -> (Auth, Value, Vec<Value>) {
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    upsert_ocr(t, id(&asset), &[ocr_item("before")], "before").await;
    let response = t.sync_stream(&auth, OPTED_IN).await;
    (auth, asset, response)
}

async fn setup_synced_ocr(t: &SyncTest) -> (Auth, Value) {
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    upsert_ocr(t, id(&asset), &[ocr_item("before")], "before").await;
    let response = t.sync_stream(&auth, OPTED_IN).await;
    t.sync_ack_all(&auth, &response).await;
    (auth, asset)
}

struct FirstLineHoldingSink {
    lines: Vec<Vec<u8>>,
    first_line: Option<oneshot::Sender<()>>,
    release: Option<oneshot::Receiver<()>>,
}

impl SyncSink for FirstLineHoldingSink {
    async fn send(&mut self, line: Vec<u8>) -> Result<(), Disconnected> {
        self.lines.push(line);
        if self.lines.len() == 1 {
            if let Some(first_line) = self.first_line.take() {
                let _ = first_line.send(());
            }
            if let Some(release) = self.release.take() {
                let _ = release.await;
            }
        }
        Ok(())
    }
}

#[tokio::test]
async fn should_send_the_reset_followed_by_fresh_ocr_in_one_stream() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, asset) = setup_synced_ocr(&t).await;
    delete_all_ocr(&t).await;
    upsert_ocr(&t, id(&asset), &[ocr_item("after")], "after").await;

    let response = t.sync_stream(&auth, OPTED_IN).await;

    assert_matches(
        &response,
        &[
            reset(),
            json!({
                "type": SyncEntityType::AssetOcrV1.as_str(),
                "data": partial(json!({ "assetId": id(&asset), "text": "after" })),
                "ack": ANY,
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, OPTED_IN).await;
    t.finish().await;
}

#[tokio::test]
async fn should_not_replay_acked_deletes_after_the_reset() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, asset) = setup_synced_ocr(&t).await;
    upsert_ocr(&t, id(&asset), &[ocr_item("replaced")], "replaced").await;
    let response = t.sync_stream(&auth, OPTED_IN).await;
    t.sync_ack_all(&auth, &response).await;
    delete_all_ocr(&t).await;

    assert_matches(
        &t.sync_stream(&auth, OPTED_IN).await,
        &[reset(), of_type(SyncEntityType::SyncCompleteV1)],
    );
    t.finish().await;
}

#[tokio::test]
async fn should_keep_the_reset_for_a_client_that_did_not_opt_in() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, asset) = setup_synced_ocr(&t).await;
    delete_all_ocr(&t).await;
    upsert_ocr(&t, id(&asset), &[ocr_item("after")], "after").await;

    let response = t.sync_stream(&auth, &[SyncRequestType::AssetOcrV1]).await;

    assert_matches(
        &response,
        &[
            of_type(SyncEntityType::AssetOcrV1),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.sync_ack_all(&auth, &response).await;
    assert_matches(
        &t.sync_stream(&auth, OPTED_IN).await,
        &[
            reset(),
            of_type(SyncEntityType::AssetOcrV1),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.finish().await;
}

#[tokio::test]
async fn should_accept_a_reset_ack_on_its_own() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _) = setup_synced_ocr(&t).await;
    delete_all_ocr(&t).await;
    let response = t.sync_stream(&auth, OPTED_IN).await;
    let reset = response.first().cloned().expect("reset");

    t.sync_ack_all(&auth, &[reset]).await;

    t.assert_sync_is_complete(&auth, OPTED_IN).await;
    t.finish().await;
}

#[tokio::test]
async fn should_reset_a_session_that_never_acked_ocr_only_once() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _, _) = t.new_sync_auth_user().await;
    delete_all_ocr(&t).await;

    let response = t.sync_stream(&auth, OPTED_IN).await;

    assert_matches(
        &response,
        &[reset(), of_type(SyncEntityType::SyncCompleteV1)],
    );
    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, OPTED_IN).await;
    t.finish().await;
}

#[tokio::test]
async fn should_send_all_ocr_to_a_client_that_never_acked_ocr_and_did_not_opt_in() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, asset, _) = setup_unacked_ocr(&t).await;
    delete_all_ocr(&t).await;
    upsert_ocr(&t, id(&asset), &[ocr_item("after")], "after").await;

    let response = t.sync_stream(&auth, &[SyncRequestType::AssetOcrV1]).await;

    assert_matches(
        &response,
        &[
            of_type(SyncEntityType::AssetOcrV1),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, &[SyncRequestType::AssetOcrV1])
        .await;
    t.finish().await;
}

#[tokio::test]
async fn should_reset_when_the_first_ocr_ack_arrives_after_the_truncate() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, asset, response) = setup_unacked_ocr(&t).await;
    delete_all_ocr(&t).await;
    upsert_ocr(&t, id(&asset), &[ocr_item("after")], "after").await;

    t.sync_ack_all(&auth, &response).await;

    assert_matches(
        &t.sync_stream(&auth, OPTED_IN).await,
        &[
            reset(),
            json!({
                "type": SyncEntityType::AssetOcrV1.as_str(),
                "data": partial(json!({ "assetId": id(&asset), "text": "after" })),
                "ack": ANY,
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.finish().await;
}

#[tokio::test]
async fn should_reset_when_the_first_ocr_ack_is_written_during_the_truncate() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _, response) = setup_unacked_ocr(&t).await;
    let ocr_ack = response
        .iter()
        .find(|item| item["type"] == SyncEntityType::AssetOcrV1.as_str())
        .and_then(|item| item["ack"].as_str())
        .expect("ocr ack")
        .to_owned();
    let session_id = auth.session.as_ref().expect("session").id;

    let mut acking = t.connection().await;
    sqlx::raw_sql(AssertSqlSafe(format!(
        "begin; insert into \"session_sync_checkpoint\" (\"sessionId\", \"type\", \"ack\") values ('{session_id}', 'AssetOcrV1', '{ocr_ack}') on conflict (\"sessionId\", \"type\") do update set \"ack\" = \"excluded\".\"ack\""
    )))
    .execute(&mut acking)
    .await
    .expect("ack inside transaction");
    let pool = t.ctx.db.api.clone();
    let mut truncate = tokio::spawn(async move {
        sqlx::raw_sql("begin; truncate \"asset_ocr\"; truncate \"ocr_search\"; commit;")
            .execute(&pool)
            .await
            .map(|_| ())
    });
    let _ = tokio::time::timeout(Duration::from_millis(500), &mut truncate).await;
    sqlx::raw_sql("commit")
        .execute(&mut acking)
        .await
        .expect("commit ack");
    truncate.await.expect("truncate task").expect("truncate");

    assert_matches(
        &t.sync_stream(&auth, OPTED_IN).await,
        &[reset(), of_type(SyncEntityType::SyncCompleteV1)],
    );
    t.finish().await;
}

#[tokio::test]
async fn should_reset_again_when_ocr_is_truncated_between_the_reset_ack_and_the_ocr_ack() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, asset) = setup_synced_ocr(&t).await;
    delete_all_ocr(&t).await;
    upsert_ocr(&t, id(&asset), &[ocr_item("replaced")], "replaced").await;
    let response = t.sync_stream(&auth, OPTED_IN).await;
    let (reset_item, ocr_item_response) = match response.as_slice() {
        [reset_item, ocr, ..] => (reset_item.clone(), ocr.clone()),
        _ => panic!("expected a reset and an OCR item"),
    };
    t.sync_ack_all(&auth, &[reset_item]).await;
    delete_all_ocr(&t).await;

    t.sync_ack_all(&auth, &[ocr_item_response]).await;

    assert_matches(
        &t.sync_stream(&auth, OPTED_IN).await,
        &[reset(), of_type(SyncEntityType::SyncCompleteV1)],
    );
    t.finish().await;
}

#[tokio::test]
async fn should_truncate_while_a_session_is_being_deleted() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (_, _, session) = t.new_sync_auth_user().await;

    let mut deleting = t.connection().await;
    sqlx::raw_sql(AssertSqlSafe(format!(
        "begin; delete from \"session\" where \"id\" = '{}'",
        id(&session)
    )))
    .execute(&mut deleting)
    .await
    .expect("delete session inside transaction");

    let truncated = tokio::time::timeout(Duration::from_secs(2), delete_all_ocr(&t)).await;
    sqlx::raw_sql("rollback")
        .execute(&mut deleting)
        .await
        .expect("rollback");

    assert!(
        truncated.is_ok(),
        "truncate blocked on the session being deleted"
    );
    t.finish().await;
}

#[tokio::test]
async fn should_keep_the_reset_of_other_sessions_when_one_session_acks() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth1, _) = setup_synced_ocr(&t).await;
    let (auth2, _) = setup_synced_ocr(&t).await;
    delete_all_ocr(&t).await;

    let response = t.sync_stream(&auth1, OPTED_IN).await;
    t.sync_ack_all(&auth1, &response).await;

    t.assert_sync_is_complete(&auth1, OPTED_IN).await;
    assert_matches(
        &t.sync_stream(&auth2, OPTED_IN).await,
        &[reset(), of_type(SyncEntityType::SyncCompleteV1)],
    );
    t.finish().await;
}

#[tokio::test]
async fn should_clear_the_reset_on_a_full_sync_reset() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _) = setup_synced_ocr(&t).await;
    delete_all_ocr(&t).await;

    t.sync_stream_with(&auth, &[SyncRequestType::AuthUsersV1], Some(true))
        .await;

    t.assert_sync_is_complete(&auth, OPTED_IN).await;
    t.finish().await;
}

#[tokio::test]
async fn should_not_deadlock_when_ocr_is_truncated_mid_stream() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, asset) = setup_synced_ocr(&t).await;
    upsert_ocr(&t, id(&asset), &[ocr_item("after")], "after").await;
    tokio::time::sleep(Duration::from_millis(2)).await;

    let (first_line_tx, first_line_rx) = oneshot::channel();
    let (release_tx, release_rx) = oneshot::channel();
    let mut sink = FirstLineHoldingSink {
        lines: Vec::new(),
        first_line: Some(first_line_tx),
        release: Some(release_rx),
    };
    let dto = SyncStreamDto {
        types: vec![SyncRequestType::AssetOcrV1],
        reset: None,
    };
    let stream = immich_services::sync::stream(&t.ctx, &auth, &dto, &mut sink);
    let pool = t.ctx.db.api.clone();
    let control = async move {
        first_line_rx.await.expect("first line");
        let mut truncate = tokio::spawn(async move {
            sqlx::raw_sql("begin; truncate \"asset_ocr\"; truncate \"ocr_search\"; commit;")
                .execute(&pool)
                .await
                .map(|_| ())
        });
        let early = tokio::time::timeout(Duration::from_millis(500), &mut truncate)
            .await
            .ok();
        let _ = release_tx.send(());
        match early {
            Some(result) => result,
            None => truncate.await,
        }
    };

    let (stream_result, truncate_result) = tokio::time::timeout(Duration::from_secs(30), async {
        tokio::join!(stream, control)
    })
    .await
    .expect("stream and truncate deadlocked");
    stream_result.expect("stream");
    truncate_result.expect("truncate task").expect("truncate");
    t.finish().await;
}
