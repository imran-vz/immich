use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use sqlx::{PgExecutor, Postgres, QueryBuilder};
use uuid::Uuid;

use crate::repos::asset::PgText;
use crate::repos::person::{PersonObject, with_sharing};

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct FaceRow {
    pub id: Uuid,
    #[sqlx(rename = "assetId")]
    pub asset_id: Uuid,
    #[sqlx(rename = "personGroupId")]
    pub person_group_id: Option<Uuid>,
    #[sqlx(rename = "imageWidth")]
    pub image_width: i32,
    #[sqlx(rename = "imageHeight")]
    pub image_height: i32,
    #[sqlx(rename = "boundingBoxX1")]
    pub bounding_box_x1: i32,
    #[sqlx(rename = "boundingBoxY1")]
    pub bounding_box_y1: i32,
    #[sqlx(rename = "boundingBoxX2")]
    pub bounding_box_x2: i32,
    #[sqlx(rename = "boundingBoxY2")]
    pub bounding_box_y2: i32,
    #[sqlx(rename = "sourceType")]
    pub source_type: PgText,
    #[sqlx(rename = "deletedAt")]
    pub deleted_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
    #[sqlx(rename = "isVisible")]
    pub is_visible: bool,
    #[sqlx(rename = "ownerId")]
    pub owner_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct FaceWithPersonRow {
    #[sqlx(flatten)]
    pub face: FaceRow,
    pub person: Option<Json<PersonObject>>,
}

impl FaceWithPersonRow {
    pub fn person(&self) -> Option<&PersonObject> {
        self.person.as_ref().map(|json| &json.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FaceAssetJson {
    pub owner_id: Uuid,
    pub visibility: String,
    pub file_created_at: String,
    pub cluster_group_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FaceSearchJson {
    pub face_id: Uuid,
    pub embedding: String,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct FaceForRecognitionRow {
    pub id: Uuid,
    #[sqlx(rename = "personGroupId")]
    pub person_group_id: Option<Uuid>,
    #[sqlx(rename = "sourceType")]
    pub source_type: PgText,
    pub asset: Option<Json<FaceAssetJson>>,
    #[sqlx(rename = "faceSearch")]
    pub face_search: Option<Json<FaceSearchJson>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FaceInsert {
    pub asset_id: Uuid,
    pub person_group_id: Option<Uuid>,
    pub image_width: i32,
    pub image_height: i32,
    pub bounding_box_x1: i32,
    pub bounding_box_y1: i32,
    pub bounding_box_x2: i32,
    pub bounding_box_y2: i32,
    pub source_type: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReassignFaces {
    pub old_person_group_id: Option<Uuid>,
    pub face_ids: Option<Vec<Uuid>>,
    pub owner_id: Option<Uuid>,
    pub new_person_group_id: Uuid,
}

fn with_person(user: &str) -> String {
    format!(
        r#"(
    select
      to_json(obj)
    from
      (
        select
          "person".*,
          {}
        from
          "person"
        where
          "person"."personGroupId" = "asset_face"."personGroupId"
          and "person"."ownerId" = {user}
      ) as obj
  ) as "person""#,
        with_sharing(user)
    )
}

pub async fn get_faces(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
    viewing_user_id: Uuid,
    is_visible: Option<bool>,
) -> Result<Vec<FaceWithPersonRow>, sqlx::Error> {
    let sql = format!(
        "select\n  \"asset_face\".*,\n  {}\nfrom\n  \"asset_face\"\nwhere\n  \"asset_face\".\"assetId\" = $2\n  and \"asset_face\".\"deletedAt\" is null\n  and ($3::boolean is null or \"asset_face\".\"isVisible\" = $3)\norder by\n  \"asset_face\".\"boundingBoxX1\" asc",
        with_person("$1")
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(viewing_user_id)
        .bind(asset_id)
        .bind(is_visible)
        .fetch_all(executor)
        .await
}

pub async fn get_face_by_id(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    viewing_user_id: Uuid,
) -> Result<Option<FaceWithPersonRow>, sqlx::Error> {
    let sql = format!(
        "select\n  \"asset_face\".*,\n  {}\nfrom\n  \"asset_face\"\nwhere\n  \"asset_face\".\"id\" = $2\n  and \"asset_face\".\"deletedAt\" is null",
        with_person("$1")
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(viewing_user_id)
        .bind(id)
        .fetch_optional(executor)
        .await
}

pub async fn get_faces_by_ids(
    executor: impl PgExecutor<'_>,
    ids: &[(Uuid, Uuid)],
    viewing_user_id: Uuid,
) -> Result<Vec<FaceWithPersonRow>, sqlx::Error> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let (asset_ids, person_group_ids): (Vec<Uuid>, Vec<Uuid>) = ids.iter().copied().unzip();
    let sql = format!(
        "select\n  \"asset_face\".*,\n  {}\nfrom\n  \"asset_face\"\nwhere\n  \"asset_face\".\"assetId\" = any($2::uuid[])\n  and \"asset_face\".\"personGroupId\" = any($3::uuid[])\n  and \"asset_face\".\"deletedAt\" is null",
        with_person("$1")
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(viewing_user_id)
        .bind(asset_ids)
        .bind(person_group_ids)
        .fetch_all(executor)
        .await
}

pub async fn get_face_for_facial_recognition_job(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<FaceForRecognitionRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "asset_face"."id",
  "asset_face"."personGroupId",
  "asset_face"."sourceType",
  (
    select
      to_json(obj)
    from
      (
        select
          "asset"."ownerId",
          "asset"."visibility",
          "asset"."fileCreatedAt",
          "user"."clusterGroupId"
        from
          "asset"
          inner join "user" on "user"."id" = "asset"."ownerId"
        where
          "asset"."id" = "asset_face"."assetId"
      ) as obj
  ) as "asset",
  (
    select
      to_json(obj)
    from
      (
        select
          "face_search".*
        from
          "face_search"
        where
          "face_search"."faceId" = "asset_face"."id"
      ) as obj
  ) as "faceSearch"
from
  "asset_face"
where
  "asset_face"."id" = $1
  and "asset_face"."deletedAt" is null"#,
    )
    .bind(id)
    .fetch_optional(executor)
    .await
}

pub async fn reassign_face(
    executor: impl PgExecutor<'_>,
    asset_face_id: Uuid,
    new_person_group_id: Uuid,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        r#"update "asset_face"
set
  "personGroupId" = $1
where
  "asset_face"."id" = $2"#,
    )
    .bind(new_person_group_id)
    .bind(asset_face_id)
    .execute(executor)
    .await?;
    Ok(result.rows_affected())
}

pub async fn reassign_faces(
    executor: impl PgExecutor<'_>,
    data: &ReassignFaces,
) -> Result<u64, sqlx::Error> {
    let mut builder: QueryBuilder<Postgres> =
        QueryBuilder::new(r#"update "asset_face" set "personGroupId" = "#);
    builder.push_bind(data.new_person_group_id);
    builder.push(r#" from "asset" where "asset_face"."assetId" = "asset"."id""#);
    if let Some(old) = data.old_person_group_id {
        builder.push(r#" and "asset_face"."personGroupId" = "#);
        builder.push_bind(old);
    }
    if let Some(face_ids) = &data.face_ids {
        builder.push(r#" and "asset_face"."id" = any("#);
        builder.push_bind(face_ids.clone());
        builder.push("::uuid[])");
    }
    if let Some(owner_id) = data.owner_id {
        builder.push(r#" and "asset"."ownerId" = "#);
        builder.push_bind(owner_id);
    }
    let result = builder.build().execute(executor).await?;
    Ok(result.rows_affected())
}

pub async fn get_random_face(
    executor: impl PgExecutor<'_>,
    person_group_id: Uuid,
) -> Result<Option<FaceRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "asset_face".*
from
  "asset_face"
where
  "asset_face"."personGroupId" = $1
  and "asset_face"."deletedAt" is null
  and "asset_face"."isVisible" is true"#,
    )
    .bind(person_group_id)
    .fetch_optional(executor)
    .await
}

pub async fn create_asset_face(
    executor: impl PgExecutor<'_>,
    face: &FaceInsert,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"insert into "asset_face" ("assetId", "personGroupId", "imageWidth", "imageHeight", "boundingBoxX1", "boundingBoxY1", "boundingBoxX2", "boundingBoxY2", "sourceType")
values ($1, $2, $3, $4, $5, $6, $7, $8, $9::sourcetype)"#,
    )
    .bind(face.asset_id)
    .bind(face.person_group_id)
    .bind(face.image_width)
    .bind(face.image_height)
    .bind(face.bounding_box_x1)
    .bind(face.bounding_box_y1)
    .bind(face.bounding_box_x2)
    .bind(face.bounding_box_y2)
    .bind(face.source_type)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn delete_asset_face(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(r#"delete from "asset_face" where "asset_face"."id" = $1"#)
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn soft_delete_asset_faces(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(r#"update "asset_face" set "deletedAt" = now() where "asset_face"."id" = $1"#)
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn get_for_feature_face_update(
    executor: impl PgExecutor<'_>,
    person_group_id: Uuid,
    asset_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        r#"select
  "asset_face"."id"
from
  "asset_face"
  inner join "asset" on "asset"."id" = "asset_face"."assetId"
  and "asset"."isOffline" = false
where
  "asset_face"."assetId" = $1
  and "asset_face"."personGroupId" = $2
  and "asset_face"."deletedAt" is null"#,
    )
    .bind(asset_id)
    .bind(person_group_id)
    .fetch_optional(executor)
    .await
}
