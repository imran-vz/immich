use immich_db::repos::ocr::{self as ocr_repo, OcrInsert};
use immich_openapi::{SyncEntityType, SyncRequestType};
use immich_services::sync::from_ack;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::common::{ANY, SyncTest, assert_matches, id, of_type, partial};

const TYPES: &[SyncRequestType] = &[SyncRequestType::AssetOcrV1];

pub(crate) struct OcrItem {
    pub coords: [f64; 8],
    pub box_score: f64,
    pub text_score: f64,
    pub text: &'static str,
    pub is_visible: bool,
}

pub(crate) fn ocr_item(text: &'static str) -> OcrItem {
    OcrItem {
        coords: [0.1, 0.2, 0.9, 0.2, 0.9, 0.8, 0.1, 0.8],
        box_score: 0.95,
        text_score: 0.92,
        text,
        is_visible: true,
    }
}

fn quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

pub(crate) async fn upsert_ocr(t: &SyncTest, asset_id: &str, items: &[OcrItem], search_text: &str) {
    let deleted = format!("begin; delete from \"asset_ocr\" where \"assetId\" = '{asset_id}';");
    let sql = if items.is_empty() {
        format!("{deleted} delete from \"ocr_search\" where \"assetId\" = '{asset_id}'; commit;")
    } else {
        let values: Vec<String> = items
            .iter()
            .map(|item| {
                let coords: Vec<String> = item.coords.iter().map(f64::to_string).collect();
                format!(
                    "('{asset_id}', {}, {}, {}, {}, {})",
                    coords.join(", "),
                    item.box_score,
                    item.text_score,
                    quote(item.text),
                    item.is_visible
                )
            })
            .collect();
        format!(
            "{deleted} insert into \"asset_ocr\" (\"assetId\", \"x1\", \"y1\", \"x2\", \"y2\", \"x3\", \"y3\", \"x4\", \"y4\", \"boxScore\", \"textScore\", \"text\", \"isVisible\") values {}; insert into \"ocr_search\" (\"assetId\", \"text\") values ('{asset_id}', {}) on conflict (\"assetId\") do update set \"text\" = excluded.\"text\"; commit;",
            values.join(", "),
            quote(search_text)
        )
    };
    t.exec(&sql).await;
}

pub(crate) async fn delete_all_ocr(t: &SyncTest) {
    t.exec("begin; truncate \"asset_ocr\"; truncate \"ocr_search\"; commit;")
        .await;
}

fn ocr_data(asset_id: &str, item: &OcrItem) -> Value {
    let [x1, y1, x2, y2, x3, y3, x4, y4] = item.coords;
    json!({
        "id": ANY,
        "assetId": asset_id,
        "x1": x1,
        "y1": y1,
        "x2": x2,
        "y2": y2,
        "x3": x3,
        "y3": y3,
        "x4": x4,
        "y4": y4,
        "boxScore": item.box_score,
        "textScore": item.text_score,
        "text": item.text,
        "isVisible": item.is_visible,
    })
}

fn ocr_line(asset_id: &str, item: &OcrItem) -> Value {
    json!({ "ack": ANY, "data": ocr_data(asset_id, item), "type": "AssetOcrV1" })
}

fn ocr_delete_line(asset_id: &str) -> Value {
    json!({
        "ack": ANY,
        "data": { "id": ANY, "assetId": asset_id, "deletedAt": ANY },
        "type": "AssetOcrDeleteV1",
    })
}

async fn setup_with_ocr(t: &SyncTest) -> (immich_services::Auth, Value, Vec<Value>) {
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    upsert_ocr(t, id(&asset), &[ocr_item("Hello World")], "Hello World").await;

    let response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &response,
        &[
            ocr_line(id(&asset), &ocr_item("Hello World")),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    (auth, asset, response)
}

#[tokio::test]
async fn should_detect_and_sync_new_asset_ocr() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, _, response) = setup_with_ocr(&t).await;

    t.sync_ack_all(&auth, &response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_update_asset_ocr() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, asset, response) = setup_with_ocr(&t).await;
    t.sync_ack_all(&auth, &response).await;

    let updated = OcrItem {
        coords: [0.15, 0.25, 0.85, 0.25, 0.85, 0.75, 0.15, 0.75],
        box_score: 0.98,
        text_score: 0.96,
        text: "Updated Text",
        is_visible: true,
    };
    upsert_ocr(
        &t,
        id(&asset),
        std::slice::from_ref(&updated),
        "Updated Text",
    )
    .await;

    let updated_response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &updated_response,
        &[
            ocr_delete_line(id(&asset)),
            ocr_line(id(&asset), &updated),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &updated_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_update_asset_ocr_visibility_flag() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, asset, response) = setup_with_ocr(&t).await;
    t.sync_ack_all(&auth, &response).await;

    let hidden = OcrItem {
        is_visible: false,
        ..ocr_item("Hello World")
    };
    upsert_ocr(&t, id(&asset), std::slice::from_ref(&hidden), "Hello World").await;

    let updated_response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &updated_response,
        &[
            ocr_delete_line(id(&asset)),
            ocr_line(id(&asset), &hidden),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &updated_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_sync_in_place_ocr_visibility_toggles_e_g_after_an_asset_edit() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, asset, response) = setup_with_ocr(&t).await;
    let ocr_id = response[0]["data"]["id"]
        .as_str()
        .expect("ocr id")
        .to_owned();
    t.sync_ack_all(&auth, &response).await;

    t.exec(&format!(
        "begin; update \"asset_ocr\" set \"isVisible\" = false where \"asset_ocr\".\"id\" in ('{ocr_id}'); update \"ocr_search\" set \"text\" = '' where \"assetId\" = '{}'; commit;",
        id(&asset)
    ))
    .await;

    let updated_response = t.sync_stream(&auth, TYPES).await;
    assert_matches(
        &updated_response,
        &[
            json!({
                "ack": ANY,
                "data": partial(json!({ "id": ocr_id, "assetId": id(&asset), "isVisible": false })),
                "type": "AssetOcrV1",
            }),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );

    t.sync_ack_all(&auth, &updated_response).await;
    t.assert_sync_is_complete(&auth, TYPES).await;
    t.finish().await;
}

#[tokio::test]
async fn should_delete_and_sync_asset_ocr() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, asset, response) = setup_with_ocr(&t).await;
    t.sync_ack_all(&auth, &response).await;

    upsert_ocr(&t, id(&asset), &[], "").await;

    assert_matches(
        &t.sync_stream(&auth, TYPES).await,
        &[
            ocr_delete_line(id(&asset)),
            of_type(SyncEntityType::SyncCompleteV1),
        ],
    );
    t.finish().await;
}

fn ack_times(response: &[Value], kind: SyncEntityType) -> Vec<u64> {
    response
        .iter()
        .filter(|item| item["type"] == kind.as_str())
        .map(|item| {
            let ack = from_ack(item["ack"].as_str().unwrap_or_default());
            let update_id = ack.update_id.unwrap_or_default().replace('-', "");
            u64::from_str_radix(&update_id[..12], 16).expect("timestamp")
        })
        .collect()
}

fn repo_item(text: &str) -> OcrInsert {
    OcrInsert {
        x1: 0.0,
        y1: 0.0,
        x2: 1.0,
        y2: 1.0,
        x3: 2.0,
        y3: 2.0,
        x4: 3.0,
        y4: 3.0,
        text: text.to_owned(),
        box_score: 1.0,
        text_score: 1.0,
    }
}

#[tokio::test]
async fn should_give_replaced_ocr_a_newer_id_than_the_delete_of_the_old_ocr() {
    let Some(t) = SyncTest::new().await else {
        return;
    };
    let (auth, user, _) = t.new_sync_auth_user().await;
    let asset = t.new_asset(json!({ "ownerId": id(&user) })).await;
    let asset_id = Uuid::parse_str(id(&asset)).expect("uuid");
    ocr_repo::upsert(&t.ctx.db.api, asset_id, &[repo_item("old")], "old")
        .await
        .expect("upsert");
    let response = t.sync_stream(&auth, TYPES).await;
    t.sync_ack_all(&auth, &response).await;

    let ocr: Vec<OcrInsert> = (0..500).map(|_| repo_item("new")).collect();
    ocr_repo::upsert(&t.ctx.db.api, asset_id, &ocr, "new")
        .await
        .expect("upsert");

    let response = t.sync_stream(&auth, TYPES).await;
    let delete_times = ack_times(&response, SyncEntityType::AssetOcrDeleteV1);
    let upsert_times = ack_times(&response, SyncEntityType::AssetOcrV1);
    assert_eq!(upsert_times.len(), ocr.len());
    assert!(delete_times[0] <= upsert_times[0]);
    t.finish().await;
}
