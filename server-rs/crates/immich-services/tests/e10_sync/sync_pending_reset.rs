use std::time::Duration;

use immich_openapi::{SyncEntityType, SyncRequestType, SyncStreamDto};
use immich_services::Auth;
use immich_services::sync::{Disconnected, SyncSink};
use serde_json::{Value, json};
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
async fn should_not_reset_a_session_that_never_synced_ocr() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _, _) = t.new_sync_auth_user().await;
    let response = t.sync_stream(&auth, &[SyncRequestType::AuthUsersV1]).await;
    t.sync_ack_all(&auth, &response).await;
    delete_all_ocr(&t).await;

    t.assert_sync_is_complete(&auth, OPTED_IN).await;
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
