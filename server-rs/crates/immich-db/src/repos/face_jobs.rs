use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::Value;
use sqlx::types::Json;
use sqlx::{AssertSqlSafe, PgExecutor, PgPool, Postgres, QueryBuilder};
use uuid::Uuid;

pub const SOURCE_TYPE_MACHINE_LEARNING: &str = "machine-learning";

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectFacesExif {
    pub exif_image_width: Option<i32>,
    pub exif_image_height: Option<i32>,
    pub orientation: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExistingFace {
    pub id: Uuid,
    pub source_type: String,
    pub image_width: i32,
    pub image_height: i32,
    #[serde(rename = "boundingBoxX1")]
    pub bounding_box_x1: i32,
    #[serde(rename = "boundingBoxY1")]
    pub bounding_box_y1: i32,
    #[serde(rename = "boundingBoxX2")]
    pub bounding_box_x2: i32,
    #[serde(rename = "boundingBoxY2")]
    pub bounding_box_y2: i32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DetectFacesEdit {
    pub action: String,
    pub parameters: Value,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectFacesPreviewFile {
    pub id: Uuid,
    pub path: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub is_edited: bool,
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct DetectFacesAssetRow {
    pub id: Uuid,
    pub visibility: String,
    #[sqlx(rename = "exifInfo")]
    pub exif_info: Json<DetectFacesExif>,
    pub faces: Json<Vec<ExistingFace>>,
    pub edits: Json<Vec<DetectFacesEdit>>,
    #[sqlx(rename = "previewFile")]
    pub preview_file: Option<Json<DetectFacesPreviewFile>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewFace {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub image_width: i32,
    pub image_height: i32,
    pub bounding_box_x1: i32,
    pub bounding_box_y1: i32,
    pub bounding_box_x2: i32,
    pub bounding_box_y2: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaceEmbedding {
    pub face_id: Uuid,
    pub embedding: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PersonGroupFilter {
    #[default]
    Any,
    Unassigned,
    Is(Uuid),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GetAllFacesOptions<'a> {
    pub person_group_id: PersonGroupFilter,
    pub asset_id: Option<Uuid>,
    pub source_type: Option<&'a str>,
    pub cluster_group_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FaceEmbeddingSearch<'a> {
    pub cluster_group_id: Uuid,
    pub embedding: &'a str,
    pub num_results: i64,
    pub max_distance: f64,
    pub has_person: bool,
    pub min_birth_date: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct FaceSearchMatch {
    pub id: Uuid,
    #[sqlx(rename = "personGroupId")]
    pub person_group_id: Option<Uuid>,
    pub distance: f64,
}

pub async fn get_for_detect_faces_job(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<DetectFacesAssetRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "asset"."id",
  "asset"."visibility"::text as "visibility",
  (
    select
      to_json(obj)
    from
      (
        select
          "asset_exif"."exifImageHeight",
          "asset_exif"."exifImageWidth",
          "asset_exif"."orientation"
        from
          "asset_exif"
        where
          "asset_exif"."assetId" = "asset"."id"
      ) as obj
  ) as "exifInfo",
  (
    select
      coalesce(json_agg(agg), '[]')
    from
      (
        select
          "asset_face".*
        from
          "asset_face"
        where
          "asset_face"."assetId" = "asset"."id"
      ) as agg
  ) as "faces",
  (
    select
      coalesce(json_agg(agg), '[]')
    from
      (
        select
          "asset_edit"."action",
          "asset_edit"."parameters"
        from
          "asset_edit"
        where
          "asset_edit"."assetId" = "asset"."id"
        order by
          "asset_edit"."sequence" asc
      ) as agg
  ) as "edits",
  (
    select
      to_json(obj)
    from
      (
        select
          "asset_file"."id",
          "asset_file"."path",
          "asset_file"."type",
          "asset_file"."isEdited"
        from
          "asset_file"
        where
          "asset_file"."assetId" = "asset"."id"
          and "asset_file"."type" = 'preview'
        order by
          "asset_file"."isEdited" desc
        limit
          1
      ) as obj
  ) as "previewFile"
from
  "asset"
  inner join "asset_exif" on "asset"."id" = "asset_exif"."assetId"
where
  "asset"."id" = $1"#,
    )
    .bind(id)
    .fetch_optional(executor)
    .await
}

pub async fn stream_for_detect_faces_job(
    executor: impl PgExecutor<'_>,
    force: Option<bool>,
) -> Result<Vec<Uuid>, sqlx::Error> {
    let filter = if force == Some(false) {
        "\n  and \"job_status\".\"facesRecognizedAt\" is null"
    } else {
        ""
    };
    let sql = format!(
        r#"select
  "asset"."id"
from
  "asset"
  inner join "asset_job_status" as "job_status" on "assetId" = "asset"."id"
where
  "asset"."visibility" != 'hidden'
  and "asset"."deletedAt" is null
  and exists (
    select
    from
      "asset_file"
    where
      "assetId" = "asset"."id"
      and "asset_file"."type" = 'preview'
  ){filter}
order by
  "asset"."fileCreatedAt" desc"#
    );
    sqlx::query_scalar(AssertSqlSafe(sql))
        .fetch_all(executor)
        .await
}

pub async fn refresh_faces(
    executor: impl PgExecutor<'_>,
    faces_to_add: &[NewFace],
    face_ids_to_remove: &[Uuid],
    embeddings_to_add: &[FaceEmbedding],
) -> Result<(), sqlx::Error> {
    let mut builder: QueryBuilder<Postgres> = QueryBuilder::new("");
    let mut ctes: Vec<&str> = Vec::new();
    if !faces_to_add.is_empty() {
        builder.push(
            r#"with "added" as (insert into "asset_face" ("boundingBoxX1", "boundingBoxY1", "boundingBoxX2", "boundingBoxY2", "imageWidth", "imageHeight", "id", "assetId") "#,
        );
        builder.push_values(faces_to_add, |mut row, face| {
            row.push_bind(face.bounding_box_x1)
                .push_bind(face.bounding_box_y1)
                .push_bind(face.bounding_box_x2)
                .push_bind(face.bounding_box_y2)
                .push_bind(face.image_width)
                .push_bind(face.image_height)
                .push_bind(face.id)
                .push_bind(face.asset_id);
        });
        builder.push(r#" returning "id")"#);
        ctes.push("added");
    }
    if !face_ids_to_remove.is_empty() {
        builder.push(if ctes.is_empty() { "with " } else { ", " });
        builder.push(r#""removed" as (delete from "asset_face" where "asset_face"."id" = any("#);
        builder.push_bind(face_ids_to_remove.to_vec());
        builder.push("::uuid[])");
        if !faces_to_add.is_empty() {
            builder.push(" and exists (select from added)");
        }
        builder.push(")");
        ctes.push("removed");
    }
    if !embeddings_to_add.is_empty() {
        builder.push(if ctes.is_empty() { "with " } else { ", " });
        builder
            .push(r#""added_embeddings" as (insert into "face_search" ("faceId", "embedding") "#);
        builder.push_values(embeddings_to_add, |mut row, embedding| {
            row.push_bind(embedding.face_id)
                .push_unseparated(", ")
                .push_bind_unseparated(embedding.embedding.clone())
                .push_unseparated("::halfvec");
        });
        builder
            .push(r#" on conflict ("faceId") do update set "embedding" = "excluded"."embedding")"#);
        ctes.push("added_embeddings");
    }
    if ctes.is_empty() {
        return Ok(());
    }
    builder.push(r#" select from (select 1) as "dummy""#);
    builder.build().execute(executor).await?;
    Ok(())
}

pub async fn upsert_faces_recognized_at(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
    faces_recognized_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"insert into "asset_job_status" ("assetId", "facesRecognizedAt") values ($1, $2) on conflict ("assetId") do update set "facesRecognizedAt" = "excluded"."facesRecognizedAt""#,
    )
    .bind(asset_id)
    .bind(faces_recognized_at)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn delete_faces(
    executor: impl PgExecutor<'_>,
    source_type: &str,
) -> Result<u64, sqlx::Error> {
    let result =
        sqlx::query(r#"delete from "asset_face" where "asset_face"."sourceType" = $1::sourcetype"#)
            .bind(source_type)
            .execute(executor)
            .await?;
    Ok(result.rows_affected())
}

pub async fn unassign_faces(
    executor: impl PgExecutor<'_>,
    source_type: &str,
    cluster_group_id: Option<Uuid>,
) -> Result<u64, sqlx::Error> {
    let result = match cluster_group_id {
        Some(cluster_group_id) => {
            sqlx::query(
                r#"update "asset_face"
set
  "personGroupId" = null
from
  "asset"
  inner join "user" on "user"."id" = "asset"."ownerId"
where
  "asset_face"."assetId" = "asset"."id"
  and "asset_face"."sourceType" = $1::sourcetype
  and "user"."clusterGroupId" = $2"#,
            )
            .bind(source_type)
            .bind(cluster_group_id)
            .execute(executor)
            .await?
        }
        None => {
            sqlx::query(
                r#"update "asset_face"
set
  "personGroupId" = null
from
  "asset"
where
  "asset_face"."assetId" = "asset"."id"
  and "asset_face"."sourceType" = $1::sourcetype"#,
            )
            .bind(source_type)
            .execute(executor)
            .await?
        }
    };
    Ok(result.rows_affected())
}

pub async fn get_all_faces(
    executor: impl PgExecutor<'_>,
    options: &GetAllFacesOptions<'_>,
) -> Result<Vec<Uuid>, sqlx::Error> {
    let mut builder: QueryBuilder<Postgres> =
        QueryBuilder::new(r#"select "asset_face".* from "asset_face""#);
    if options.cluster_group_id.is_some() {
        builder.push(
            r#" inner join "asset" on "asset"."id" = "asset_face"."assetId" inner join "user" on "user"."id" = "asset"."ownerId""#,
        );
    }
    builder.push(r#" where "asset_face"."deletedAt" is null and "asset_face"."isVisible" is true"#);
    match options.person_group_id {
        PersonGroupFilter::Any => {}
        PersonGroupFilter::Unassigned => {
            builder.push(r#" and "asset_face"."personGroupId" is null"#);
        }
        PersonGroupFilter::Is(id) => {
            builder.push(r#" and "asset_face"."personGroupId" = "#);
            builder.push_bind(id);
        }
    }
    if let Some(source_type) = options.source_type {
        builder.push(r#" and "asset_face"."sourceType" = "#);
        builder.push_bind(source_type.to_owned());
        builder.push("::sourcetype");
    }
    if let Some(asset_id) = options.asset_id {
        builder.push(r#" and "asset_face"."assetId" = "#);
        builder.push_bind(asset_id);
    }
    if let Some(cluster_group_id) = options.cluster_group_id {
        builder.push(r#" and "user"."clusterGroupId" = "#);
        builder.push_bind(cluster_group_id);
    }
    let rows: Vec<FaceIdRow> = builder.build_query_as().fetch_all(executor).await?;
    Ok(rows.into_iter().map(|row| row.id).collect())
}

#[derive(Debug, Clone, Copy, sqlx::FromRow)]
struct FaceIdRow {
    id: Uuid,
}

pub async fn get_latest_face_date(
    executor: impl PgExecutor<'_>,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar(
        r#"select max("asset_job_status"."facesRecognizedAt")::text as "latestDate" from "asset_job_status""#,
    )
    .fetch_one(executor)
    .await
}

pub async fn search_faces(
    pool: &PgPool,
    search: &FaceEmbeddingSearch<'_>,
) -> Result<Vec<FaceSearchMatch>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query(AssertSqlSafe(format!(
        "set local vchordrq.probes = {}",
        super::smart_search::probes(immich_core::enums::VectorIndex::Face)
    )))
    .execute(&mut *tx)
    .await?;
    let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(
        r#"with "cte" as (select "asset_face"."id", "asset_face"."personGroupId", face_search.embedding <=> "#,
    );
    builder.push_bind(search.embedding.to_owned());
    builder.push(
        r#"::halfvec as "distance" from "asset_face" inner join "asset" on "asset"."id" = "asset_face"."assetId" inner join "face_search" on "face_search"."faceId" = "asset_face"."id" where "asset"."ownerId" in (select "user"."id" from "user" where "user"."clusterGroupId" = "#,
    );
    builder.push_bind(search.cluster_group_id);
    builder.push(r#") and "asset"."deletedAt" is null"#);
    if search.has_person {
        builder.push(r#" and "asset_face"."personGroupId" is not null"#);
    }
    if let Some(min_birth_date) = search.min_birth_date {
        builder.push(
            r#" and not exists (select "person"."personGroupId" from "person" where "person"."personGroupId" = "asset_face"."personGroupId" and "person"."birthDate" > "#,
        );
        builder.push_bind(min_birth_date);
        builder.push(")");
    }
    builder.push(r#" order by "distance" limit "#);
    builder.push_bind(search.num_results);
    builder.push(r#") select * from "cte" where "cte"."distance" <= "#);
    builder.push_bind(search.max_distance);
    let rows = builder
        .build_query_as::<FaceSearchMatch>()
        .fetch_all(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(rows)
}

pub async fn vacuum_analyze(pool: &PgPool, table: &str) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(AssertSqlSafe(format!("VACUUM ANALYZE {table}")))
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn reindex_concurrently(pool: &PgPool, table: &str) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(AssertSqlSafe(format!("REINDEX TABLE CONCURRENTLY {table}")))
        .execute(pool)
        .await?;
    Ok(())
}
