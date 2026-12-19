use chrono::{DateTime, Utc};
use sqlx::{AssertSqlSafe, PgExecutor, PgPool};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub struct OcrInsert {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
    pub x3: f64,
    pub y3: f64,
    pub x4: f64,
    pub y4: f64,
    pub text: String,
    pub box_score: f64,
    pub text_score: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct OcrAsset {
    #[sqlx(rename = "ownerId")]
    pub owner_id: Uuid,
    pub visibility: String,
    #[sqlx(rename = "previewFile")]
    pub preview_file: Option<String>,
}

pub fn js_number_text(value: f64) -> String {
    if value.is_nan() {
        return "NaN".to_owned();
    }
    if value.is_infinite() {
        return if value > 0.0 { "Infinity" } else { "-Infinity" }.to_owned();
    }
    format!("{value}")
}

pub async fn delete_all(pool: &PgPool) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query(r#"truncate "asset_ocr""#)
        .execute(&mut *tx)
        .await?;
    sqlx::query(r#"truncate "ocr_search""#)
        .execute(&mut *tx)
        .await?;
    tx.commit().await
}

pub async fn upsert(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
    rows: &[OcrInsert],
    search_text: &str,
) -> Result<(), sqlx::Error> {
    if rows.is_empty() {
        sqlx::query(
            r#"with
  "deleted_ocr" as (
    delete from "asset_ocr"
    where
      "assetId" = $1
  ),
  "deleted_search" as (
    delete from "ocr_search"
    where
      "assetId" = $1
  )
select
  1 as "dummy""#,
        )
        .bind(asset_id)
        .execute(executor)
        .await?;
        return Ok(());
    }

    let column = |pick: fn(&OcrInsert) -> f64| -> Vec<String> {
        rows.iter().map(|row| js_number_text(pick(row))).collect()
    };
    let texts: Vec<String> = rows.iter().map(|row| row.text.clone()).collect();
    sqlx::query(
        r#"with
  "deleted_ocr" as (
    delete from "asset_ocr"
    where
      "assetId" = $1
  ),
  "inserted_ocr" as (
    insert into
      "asset_ocr" (
        "assetId",
        "x1",
        "y1",
        "x2",
        "y2",
        "x3",
        "y3",
        "x4",
        "y4",
        "text",
        "boxScore",
        "textScore"
      )
    select
      $1,
      "x1"::real,
      "y1"::real,
      "x2"::real,
      "y2"::real,
      "x3"::real,
      "y3"::real,
      "x4"::real,
      "y4"::real,
      "text",
      "boxScore"::real,
      "textScore"::real
    from
      unnest(
        $2::text[],
        $3::text[],
        $4::text[],
        $5::text[],
        $6::text[],
        $7::text[],
        $8::text[],
        $9::text[],
        $10::text[],
        $11::text[],
        $12::text[]
      ) with ordinality as "t" ("x1", "y1", "x2", "y2", "x3", "y3", "x4", "y4", "text", "boxScore", "textScore", "ord")
    order by
      "ord"
  ),
  "inserted_search" as (
    insert into
      "ocr_search" ("assetId", "text")
    values
      ($1, $13)
    on conflict ("assetId") do update
    set
      "text" = "excluded"."text"
  )
select
  1 as "dummy""#,
    )
    .bind(asset_id)
    .bind(column(|row| row.x1))
    .bind(column(|row| row.y1))
    .bind(column(|row| row.x2))
    .bind(column(|row| row.y2))
    .bind(column(|row| row.x3))
    .bind(column(|row| row.y3))
    .bind(column(|row| row.x4))
    .bind(column(|row| row.y4))
    .bind(texts)
    .bind(column(|row| row.box_score))
    .bind(column(|row| row.text_score))
    .bind(search_text)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn get_for_ocr(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<OcrAsset>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "asset"."ownerId",
  "asset"."visibility"::text as "visibility",
  (
    select
      "asset_file"."path"
    from
      "asset_file"
    where
      "asset_file"."assetId" = "asset"."id"
      and "asset_file"."type" = 'preview'
      and "asset_file"."isEdited" = false
  ) as "previewFile"
from
  "asset"
where
  "asset"."id" = $1"#,
    )
    .bind(id)
    .fetch_optional(executor)
    .await
}

pub async fn stream_for_ocr_job(
    executor: impl PgExecutor<'_>,
    force: bool,
) -> Result<Vec<Uuid>, sqlx::Error> {
    let (join, filter) = if force {
        ("", "")
    } else {
        (
            "\n  inner join \"asset_job_status\" on \"asset_job_status\".\"assetId\" = \"asset\".\"id\"",
            "\n  \"asset_job_status\".\"ocrAt\" is null\n  and",
        )
    };
    sqlx::query_scalar(AssertSqlSafe(format!(
        r#"select
  "asset"."id"
from
  "asset"{join}
where{filter}
  "asset"."deletedAt" is null
  and "asset"."visibility" != 'hidden'"#
    )))
    .fetch_all(executor)
    .await
}

pub async fn upsert_ocr_at(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
    ocr_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"insert into "asset_job_status" ("assetId", "ocrAt") values ($1::uuid, $2) on conflict ("assetId") do update set "ocrAt" = "excluded"."ocrAt""#,
    )
    .bind(asset_id)
    .bind(ocr_at)
    .execute(executor)
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_render_like_js() {
        assert_eq!(js_number_text(0.5), "0.5");
        assert_eq!(js_number_text(1.0), "1");
        assert_eq!(
            js_number_text(0.123_456_789_012_345_68),
            "0.12345678901234568"
        );
        assert_eq!(js_number_text(f64::NAN), "NaN");
    }
}
