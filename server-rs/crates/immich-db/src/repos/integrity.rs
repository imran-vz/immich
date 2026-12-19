use chrono::{DateTime, Utc};
use futures::stream::BoxStream;
use sqlx::{PgExecutor, PgPool};
use uuid::Uuid;

pub const TYPE_UNTRACKED_FILE: &str = "untracked_file";
pub const TYPE_MISSING_FILE: &str = "missing_file";
pub const TYPE_CHECKSUM_MISMATCH: &str = "checksum_mismatch";
const ASSET_FILE_TYPE_ENCODED_VIDEO: &str = "encoded_video";

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct IntegrityReportRow {
    pub id: Uuid,
    #[sqlx(rename = "type")]
    pub report_type: String,
    pub path: String,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[sqlx(rename = "assetId")]
    pub asset_id: Option<Uuid>,
    #[sqlx(rename = "fileAssetId")]
    pub file_asset_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct IntegrityReportListRow {
    pub id: Uuid,
    #[sqlx(rename = "type")]
    pub report_type: String,
    pub path: String,
    #[sqlx(rename = "assetId")]
    pub asset_id: Option<Uuid>,
    #[sqlx(rename = "fileAssetId")]
    pub file_asset_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct IntegrityReportRefRow {
    pub id: Uuid,
    pub path: String,
    #[sqlx(rename = "assetId")]
    pub asset_id: Option<Uuid>,
    #[sqlx(rename = "fileAssetId")]
    pub file_asset_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct ReportWithChecksumRow {
    #[sqlx(rename = "reportId")]
    pub report_id: Uuid,
    pub path: String,
    pub checksum: Option<Vec<u8>>,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct AssetPathRow {
    #[sqlx(rename = "originalPath")]
    pub original_path: String,
    #[sqlx(rename = "encodedVideoPath")]
    pub encoded_video_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct MissingFileCandidateRow {
    pub path: String,
    #[sqlx(rename = "assetId")]
    pub asset_id: Option<Uuid>,
    #[sqlx(rename = "fileAssetId")]
    pub file_asset_id: Option<Uuid>,
    #[sqlx(rename = "reportId")]
    pub report_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct AssetChecksumRow {
    #[sqlx(rename = "originalPath")]
    pub original_path: String,
    pub checksum: Vec<u8>,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[sqlx(rename = "assetId")]
    pub asset_id: Uuid,
    #[sqlx(rename = "reportId")]
    pub report_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntegrityReportInsert {
    pub report_type: String,
    pub path: String,
    pub asset_id: Option<Uuid>,
    pub file_asset_id: Option<Uuid>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportProperty {
    AssetId,
    FileAssetId,
}

pub async fn create(
    executor: impl PgExecutor<'_>,
    reports: &[IntegrityReportInsert],
) -> Result<(), sqlx::Error> {
    if reports.is_empty() {
        return Ok(());
    }
    let types: Vec<&str> = reports.iter().map(|r| r.report_type.as_str()).collect();
    let paths: Vec<&str> = reports.iter().map(|r| r.path.as_str()).collect();
    let asset_ids: Vec<Option<Uuid>> = reports.iter().map(|r| r.asset_id).collect();
    let file_asset_ids: Vec<Option<Uuid>> = reports.iter().map(|r| r.file_asset_id).collect();
    sqlx::query(
        r#"insert into "integrity_report" ("type", "path", "assetId", "fileAssetId")
select * from unnest($1::varchar[], $2::varchar[], $3::uuid[], $4::uuid[])
on conflict ("path", "type") do update set "assetId" = "excluded"."assetId", "fileAssetId" = "excluded"."fileAssetId"
returning *"#,
    )
    .bind(types)
    .bind(paths)
    .bind(asset_ids)
    .bind(file_asset_ids)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn get_by_id(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<IntegrityReportRow, sqlx::Error> {
    sqlx::query_as(r#"select "integrity_report".* from "integrity_report" where "id" = $1"#)
        .bind(id)
        .fetch_one(executor)
        .await
}

pub async fn get_integrity_report_summary(
    executor: impl PgExecutor<'_>,
) -> Result<Vec<(String, i64)>, sqlx::Error> {
    sqlx::query_as(r#"select "type", count(*) as "count" from "integrity_report" group by "type""#)
        .fetch_all(executor)
        .await
}

pub async fn get_integrity_report(
    executor: impl PgExecutor<'_>,
    report_type: &str,
    cursor: Option<&str>,
    limit: i64,
) -> Result<Vec<IntegrityReportRow>, sqlx::Error> {
    let take = limit.saturating_add(1);
    match cursor {
        Some(cursor) => {
            sqlx::query_as(
                r#"select "id", "type", "path", "assetId", "fileAssetId", "createdAt" from "integrity_report" where "type" = $1 and "id" <= $2::uuid order by "id" desc limit $3"#,
            )
            .bind(report_type)
            .bind(cursor)
            .bind(take)
            .fetch_all(executor)
            .await
        }
        None => {
            sqlx::query_as(
                r#"select "id", "type", "path", "assetId", "fileAssetId", "createdAt" from "integrity_report" where "type" = $1 order by "id" desc limit $2"#,
            )
            .bind(report_type)
            .bind(take)
            .fetch_all(executor)
            .await
        }
    }
}

pub async fn get_asset_paths_by_paths(
    executor: impl PgExecutor<'_>,
    paths: &[String],
) -> Result<Vec<AssetPathRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select "asset"."originalPath", "asset_file"."path" as "encodedVideoPath"
from "asset"
  left join "asset_file" on "asset"."id" = "asset_file"."assetId" and "asset_file"."type" = $1
where ("originalPath" = any ($2::text[]) or "asset_file"."path" = any ($2::text[]))
union all
select "asset_upload"."path" as "originalPath", null as "encodedVideoPath"
from "asset_upload"
where "asset_upload"."path" = any ($2::text[])"#,
    )
    .bind(ASSET_FILE_TYPE_ENCODED_VIDEO)
    .bind(paths)
    .fetch_all(executor)
    .await
}

pub async fn get_asset_file_paths_by_paths(
    executor: impl PgExecutor<'_>,
    paths: &[String],
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(r#"select "path" from "asset_file" where "path" = any ($1::text[])"#)
        .bind(paths)
        .fetch_all(executor)
        .await
}

pub async fn get_person_thumbnail_paths_by_paths(
    executor: impl PgExecutor<'_>,
    paths: &[String],
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(
        r#"select "person"."thumbnailPath" from "person" where "person"."thumbnailPath" = any ($1::text[])"#,
    )
    .bind(paths)
    .fetch_all(executor)
    .await
}

pub async fn get_tracked_paths(
    executor: impl PgExecutor<'_>,
    paths: &[String],
) -> Result<Vec<String>, sqlx::Error> {
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    sqlx::query_scalar(
        r#"select "asset"."originalPath" as "path" from "asset" where "asset"."originalPath" = any ($1::text[])
union
select "asset_file"."path" as "path" from "asset_file" where "asset_file"."path" = any ($1::text[])
union
select "person"."thumbnailPath" as "path" from "person" where "person"."thumbnailPath" = any ($1::text[])"#,
    )
    .bind(paths)
    .fetch_all(executor)
    .await
}

pub async fn get_asset_count(executor: impl PgExecutor<'_>) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(r#"select count(*) as "count" from "asset""#)
        .fetch_one(executor)
        .await
}

pub fn stream_asset_paths_for_missing_files(
    pool: &PgPool,
) -> BoxStream<'_, Result<MissingFileCandidateRow, sqlx::Error>> {
    sqlx::query_as(
        r#"select
  "allPaths"."path" as "path",
  "allPaths"."assetId",
  "allPaths"."fileAssetId",
  "integrity_report"."id" as "reportId"
from
  (
    select "asset"."originalPath" as "path", "asset"."id" as "assetId", null::uuid as "fileAssetId"
    from "asset"
    where "asset"."deletedAt" is null
    union all
    select "path", null::uuid as "assetId", "asset_file"."id" as "fileAssetId"
    from "asset_file"
  ) as "allPaths"
  left join "integrity_report" on "integrity_report"."type" = $1
  and (
    "integrity_report"."assetId" = "allPaths"."assetId"
    or "integrity_report"."fileAssetId" = "allPaths"."fileAssetId"
  )"#,
    )
    .bind(TYPE_MISSING_FILE)
    .fetch(pool)
}

pub fn stream_asset_checksums(
    pool: &PgPool,
    start_marker: Option<DateTime<Utc>>,
) -> BoxStream<'_, Result<AssetChecksumRow, sqlx::Error>> {
    match start_marker {
        Some(start) => sqlx::query_as(
            r#"select "asset"."originalPath", "asset"."checksum", "asset"."createdAt", "asset"."id" as "assetId", "integrity_report"."id" as "reportId"
from "asset"
  left join "integrity_report" on "integrity_report"."assetId" = "asset"."id" and "integrity_report"."type" = $1
where "asset"."deletedAt" is null and "asset"."isExternal" = false and "asset"."createdAt" >= $2
order by "asset"."createdAt" asc"#,
        )
        .bind(TYPE_CHECKSUM_MISMATCH)
        .bind(start)
        .fetch(pool),
        None => sqlx::query_as(
            r#"select "asset"."originalPath", "asset"."checksum", "asset"."createdAt", "asset"."id" as "assetId", "integrity_report"."id" as "reportId"
from "asset"
  left join "integrity_report" on "integrity_report"."assetId" = "asset"."id" and "integrity_report"."type" = $1
where "asset"."deletedAt" is null and "asset"."isExternal" = false
order by "asset"."createdAt" asc"#,
        )
        .bind(TYPE_CHECKSUM_MISMATCH)
        .fetch(pool),
    }
}

pub fn stream_integrity_reports<'a>(
    pool: &'a PgPool,
    report_type: &'a str,
) -> BoxStream<'a, Result<IntegrityReportListRow, sqlx::Error>> {
    sqlx::query_as(
        r#"select "id", "type", "path", "assetId", "fileAssetId" from "integrity_report" where "type" = $1 order by "createdAt" desc"#,
    )
    .bind(report_type)
    .fetch(pool)
}

pub fn stream_integrity_reports_with_asset_checksum<'a>(
    pool: &'a PgPool,
    report_type: &'a str,
) -> BoxStream<'a, Result<ReportWithChecksumRow, sqlx::Error>> {
    if report_type == TYPE_CHECKSUM_MISMATCH {
        sqlx::query_as(
            r#"select "integrity_report"."id" as "reportId", "integrity_report"."path", "asset"."checksum"
from "integrity_report"
  left join "asset" on "integrity_report"."path" = "asset"."originalPath"
where "integrity_report"."type" = $1"#,
        )
        .bind(report_type)
        .fetch(pool)
    } else {
        sqlx::query_as(
            r#"select "integrity_report"."id" as "reportId", "integrity_report"."path", null::bytea as "checksum"
from "integrity_report"
where "integrity_report"."type" = $1"#,
        )
        .bind(report_type)
        .fetch(pool)
    }
}

pub fn stream_integrity_reports_by_property<'a>(
    pool: &'a PgPool,
    property: Option<ReportProperty>,
    filter_type: Option<&'a str>,
) -> BoxStream<'a, Result<IntegrityReportRefRow, sqlx::Error>> {
    let sql = match property {
        None => {
            r#"select "id", "path", "assetId", "fileAssetId" from "integrity_report" where ($1::varchar is null or "type" = $1) and "assetId" is null and "fileAssetId" is null"#
        }
        Some(ReportProperty::AssetId) => {
            r#"select "id", "path", "assetId", "fileAssetId" from "integrity_report" where ($1::varchar is null or "type" = $1) and "assetId" is not null"#
        }
        Some(ReportProperty::FileAssetId) => {
            r#"select "id", "path", "assetId", "fileAssetId" from "integrity_report" where ($1::varchar is null or "type" = $1) and "fileAssetId" is not null"#
        }
    };
    sqlx::query_as(sql).bind(filter_type).fetch(pool)
}

pub async fn delete_by_id(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(r#"delete from "integrity_report" where "id" = $1"#)
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn delete_by_ids(executor: impl PgExecutor<'_>, ids: &[Uuid]) -> Result<(), sqlx::Error> {
    if ids.is_empty() {
        return Ok(());
    }
    sqlx::query(r#"delete from "integrity_report" where "id" = any ($1::uuid[])"#)
        .bind(ids)
        .execute(executor)
        .await?;
    Ok(())
}
