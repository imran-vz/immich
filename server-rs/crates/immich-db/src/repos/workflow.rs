use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::Value;
use sqlx::types::Json;
use sqlx::{PgConnection, PgExecutor, PgPool, Postgres, QueryBuilder};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct WorkflowStepJson {
    #[serde(rename = "pluginName")]
    pub plugin_name: String,
    #[serde(rename = "methodName")]
    pub method_name: String,
    pub config: Option<Value>,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct WorkflowRow {
    pub id: Uuid,
    pub name: Option<String>,
    pub description: Option<String>,
    pub trigger: String,
    pub enabled: bool,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[sqlx(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
    pub logging: bool,
    pub steps: Json<Vec<WorkflowStepJson>>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct WorkflowRunStep {
    pub id: Uuid,
    pub config: Option<Value>,
    #[serde(rename = "pluginId")]
    pub plugin_id: Uuid,
    #[serde(rename = "methodName")]
    pub method_name: String,
    pub types: Vec<String>,
    #[serde(rename = "hostFunctions")]
    pub host_functions: bool,
    #[serde(rename = "allowedHosts")]
    pub allowed_hosts: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct WorkflowRunRow {
    pub id: Uuid,
    pub name: Option<String>,
    pub trigger: String,
    pub logging: bool,
    pub steps: Json<Vec<WorkflowRunStep>>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct WorkflowLogStep {
    #[serde(rename = "pluginId")]
    pub plugin_id: Uuid,
    #[serde(rename = "methodName")]
    pub method_name: String,
    pub order: i64,
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct WorkflowLogRow {
    pub id: Uuid,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    pub result: String,
    #[sqlx(rename = "workflowId")]
    pub workflow_id: Uuid,
    #[sqlx(rename = "workflowStepId")]
    pub workflow_step_id: Option<Uuid>,
    #[sqlx(rename = "triggerDataId")]
    pub trigger_data_id: Option<Uuid>,
    pub step: Option<Json<WorkflowLogStep>>,
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct WorkflowAssetV1Row {
    pub id: Uuid,
    #[sqlx(rename = "ownerId")]
    pub owner_id: Uuid,
    #[sqlx(rename = "stackId")]
    pub stack_id: Option<Uuid>,
    #[sqlx(rename = "livePhotoVideoId")]
    pub live_photo_video_id: Option<Uuid>,
    #[sqlx(rename = "libraryId")]
    pub library_id: Option<Uuid>,
    #[sqlx(rename = "duplicateId")]
    pub duplicate_id: Option<Uuid>,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[sqlx(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
    #[sqlx(rename = "deletedAt")]
    pub deleted_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "fileCreatedAt")]
    pub file_created_at: DateTime<Utc>,
    #[sqlx(rename = "fileModifiedAt")]
    pub file_modified_at: DateTime<Utc>,
    #[sqlx(rename = "localDateTime")]
    pub local_date_time: DateTime<Utc>,
    #[sqlx(rename = "type")]
    pub asset_type: String,
    pub status: String,
    pub visibility: String,
    pub duration: Option<String>,
    pub checksum: Vec<u8>,
    #[sqlx(rename = "originalPath")]
    pub original_path: String,
    #[sqlx(rename = "originalFileName")]
    pub original_file_name: String,
    #[sqlx(rename = "isOffline")]
    pub is_offline: bool,
    #[sqlx(rename = "isFavorite")]
    pub is_favorite: bool,
    #[sqlx(rename = "isExternal")]
    pub is_external: bool,
    #[sqlx(rename = "isEdited")]
    pub is_edited: bool,
    pub tags: Json<Value>,
    #[sqlx(rename = "exifInfo")]
    pub exif_info: Option<Json<Value>>,
    pub ocr: Option<Json<Value>>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct WorkflowSearch {
    pub id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub trigger: Option<String>,
    pub enabled: Option<bool>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NewWorkflow {
    pub owner_id: Uuid,
    pub trigger: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub enabled: Option<bool>,
    pub logging: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct WorkflowUpdate {
    pub trigger: Option<String>,
    pub name: Option<Option<String>>,
    pub description: Option<Option<String>>,
    pub enabled: Option<bool>,
    pub logging: Option<bool>,
}

impl WorkflowUpdate {
    fn is_empty(&self) -> bool {
        self.trigger.is_none()
            && self.name.is_none()
            && self.description.is_none()
            && self.enabled.is_none()
            && self.logging.is_none()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorkflowStepUpsert {
    pub enabled: bool,
    pub plugin_method_id: Uuid,
    pub config: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct WorkflowLogSearch {
    pub result: Option<String>,
    pub before: Option<DateTime<Utc>>,
    pub limit: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NewWorkflowLog {
    pub workflow_id: Uuid,
    pub result: String,
    pub workflow_step_id: Option<Uuid>,
    pub trigger_data_id: Option<Uuid>,
    pub run_id: Uuid,
}

const SELECT_WORKFLOW: &str = r#"select
  "workflow"."id",
  "workflow"."name",
  "workflow"."description",
  "workflow"."trigger",
  "workflow"."enabled",
  "workflow"."createdAt",
  "workflow"."updatedAt",
  "workflow"."logging",
  (
    select
      coalesce(json_agg(agg), '[]')
    from
      (
        select
          "plugin"."name" as "pluginName",
          "plugin_method"."name" as "methodName",
          "workflow_step"."config",
          "workflow_step"."enabled"
        from
          "workflow_step"
          inner join "plugin_method" on "plugin_method"."id" = "workflow_step"."pluginMethodId"
          inner join "plugin" on "plugin"."id" = "plugin_method"."pluginId"
        where
          "workflow"."id" = "workflow_step"."workflowId"
        order by
          "workflow_step"."order" asc
      ) as agg
  ) as "steps"
from
  "workflow""#;

pub async fn search(
    executor: impl PgExecutor<'_>,
    dto: &WorkflowSearch,
) -> sqlx::Result<Vec<WorkflowRow>> {
    let mut query = QueryBuilder::<Postgres>::new(SELECT_WORKFLOW);
    let mut first = true;
    let mut and = |query: &mut QueryBuilder<Postgres>| {
        query.push(if first { " where " } else { " and " });
        first = false;
    };
    if let Some(id) = dto.id {
        and(&mut query);
        query.push(r#""id" = "#).push_bind(id);
    }
    if let Some(user_id) = dto.user_id {
        and(&mut query);
        query.push(r#""ownerId" = "#).push_bind(user_id);
    }
    if let Some(trigger) = dto.trigger.as_deref().filter(|trigger| !trigger.is_empty()) {
        and(&mut query);
        query.push(r#""trigger" = "#).push_bind(trigger.to_owned());
    }
    if let Some(enabled) = dto.enabled {
        and(&mut query);
        query.push(r#""enabled" = "#).push_bind(enabled);
    }
    query.push(r#" order by "createdAt" desc"#);
    query.build_query_as().fetch_all(executor).await
}

pub async fn get(executor: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<WorkflowRow>> {
    let sql = format!(r#"{SELECT_WORKFLOW} where "id" = $1"#);
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(executor)
        .await
}

pub async fn get_for_workflow_run(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> sqlx::Result<Option<WorkflowRunRow>> {
    sqlx::query_as(
        r#"select
  "workflow"."id",
  "workflow"."name",
  "workflow"."trigger",
  "workflow"."logging",
  (
    select
      coalesce(json_agg(agg), '[]')
    from
      (
        select
          "workflow_step"."id",
          "workflow_step"."config",
          "plugin_method"."pluginId" as "pluginId",
          "plugin_method"."name" as "methodName",
          "plugin_method"."types" as "types",
          "plugin_method"."hostFunctions",
          "plugin_method"."allowedHosts"
        from
          "workflow_step"
          inner join "plugin_method" on "plugin_method"."id" = "workflow_step"."pluginMethodId"
        where
          "workflow_step"."workflowId" = "workflow"."id"
          and "workflow_step"."enabled" = $1
        order by
          "workflow_step"."order" asc
      ) as agg
  ) as "steps"
from
  "workflow"
where
  "id" = $2
  and "enabled" = $3"#,
    )
    .bind(true)
    .bind(id)
    .bind(true)
    .fetch_optional(executor)
    .await
}

async fn replace_and_return(
    tx: &mut PgConnection,
    workflow_id: Uuid,
    steps: Option<&[WorkflowStepUpsert]>,
) -> sqlx::Result<WorkflowRow> {
    if let Some(steps) = steps {
        sqlx::query(r#"delete from "workflow_step" where "workflowId" = $1"#)
            .bind(workflow_id)
            .execute(&mut *tx)
            .await?;
        if !steps.is_empty() {
            let mut query = QueryBuilder::<Postgres>::new(
                r#"insert into "workflow_step" ("workflowId", "enabled", "pluginMethodId", "config", "order") "#,
            );
            query.push_values(steps.iter().enumerate(), |mut row, (index, step)| {
                row.push_bind(workflow_id)
                    .push_bind(step.enabled)
                    .push_bind(step.plugin_method_id)
                    .push_bind(step.config.as_ref().map(Json))
                    .push_bind(i32::try_from(index).unwrap_or(i32::MAX));
            });
            query.build().execute(&mut *tx).await?;
        }
    }
    let sql = format!(r#"{SELECT_WORKFLOW} where "id" = $1"#);
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(workflow_id)
        .fetch_one(&mut *tx)
        .await
}

pub async fn create(
    pool: &PgPool,
    dto: &NewWorkflow,
    steps: Option<&[WorkflowStepUpsert]>,
) -> sqlx::Result<WorkflowRow> {
    let mut tx = pool.begin().await?;
    let (id,): (Uuid,) = sqlx::query_as(
        r#"insert into "workflow" ("ownerId", "trigger", "name", "description", "enabled", "logging")
values ($1, $2, $3, $4, coalesce($5, true), coalesce($6, false))
returning "id""#,
    )
    .bind(dto.owner_id)
    .bind(&dto.trigger)
    .bind(&dto.name)
    .bind(&dto.description)
    .bind(dto.enabled)
    .bind(dto.logging)
    .fetch_one(&mut *tx)
    .await?;
    let row = replace_and_return(&mut tx, id, steps).await?;
    tx.commit().await?;
    Ok(row)
}

pub async fn update(
    pool: &PgPool,
    id: Uuid,
    dto: &WorkflowUpdate,
    steps: Option<&[WorkflowStepUpsert]>,
) -> sqlx::Result<WorkflowRow> {
    let mut tx = pool.begin().await?;
    if dto.logging == Some(false) {
        sqlx::query(r#"delete from "workflow_log" where "workflowId" = $1"#)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    if !dto.is_empty() {
        let mut query = QueryBuilder::<Postgres>::new(r#"update "workflow" set "#);
        let mut set = query.separated(", ");
        if let Some(trigger) = &dto.trigger {
            set.push(r#""trigger" = "#)
                .push_bind_unseparated(trigger.clone());
        }
        if let Some(name) = &dto.name {
            set.push(r#""name" = "#).push_bind_unseparated(name.clone());
        }
        if let Some(description) = &dto.description {
            set.push(r#""description" = "#)
                .push_bind_unseparated(description.clone());
        }
        if let Some(enabled) = dto.enabled {
            set.push(r#""enabled" = "#).push_bind_unseparated(enabled);
        }
        if let Some(logging) = dto.logging {
            set.push(r#""logging" = "#).push_bind_unseparated(logging);
        }
        query.push(r#" where "id" = "#).push_bind(id);
        let result = query.build().execute(&mut *tx).await?;
        if result.rows_affected() == 0 {
            return Err(sqlx::Error::RowNotFound);
        }
    }
    let row = replace_and_return(&mut tx, id, steps).await?;
    tx.commit().await?;
    Ok(row)
}

pub async fn get_logs(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    dto: &WorkflowLogSearch,
) -> sqlx::Result<Vec<WorkflowLogRow>> {
    let mut query = QueryBuilder::<Postgres>::new(
        r#"select
  "workflow_log"."id",
  "workflow_log"."createdAt",
  "workflow_log"."result",
  "workflow_log"."workflowId",
  "workflow_log"."workflowStepId",
  "workflow_log"."triggerDataId",
  (
    select
      to_json(obj)
    from
      (
        select
          "plugin_method"."pluginId",
          "plugin_method"."name" as "methodName",
          "workflow_step"."order"
        from
          "workflow_step"
          inner join "plugin_method" on "plugin_method"."id" = "workflow_step"."pluginMethodId"
        where
          "workflow_step"."id" = "workflow_log"."workflowStepId"
      ) as obj
  ) as "step"
from
  "workflow_log"
where
  "workflow_log"."workflowId" = "#,
    );
    query.push_bind(id);
    if let Some(result) = &dto.result {
        query
            .push(r#" and "workflow_log"."result" = "#)
            .push_bind(result.clone());
    }
    if let Some(before) = dto.before {
        query
            .push(r#" and "workflow_log"."createdAt" < "#)
            .push_bind(before);
    }
    query
        .push(r#" order by "workflow_log"."createdAt" desc limit "#)
        .push_bind(dto.limit);
    query.build_query_as().fetch_all(executor).await
}

pub async fn log(executor: impl PgExecutor<'_>, dto: &NewWorkflowLog) -> sqlx::Result<()> {
    sqlx::query(
        r#"insert into "workflow_log" ("workflowId", "result", "workflowStepId", "triggerDataId", "runId") values ($1, $2, $3, $4, $5)"#,
    )
    .bind(dto.workflow_id)
    .bind(&dto.result)
    .bind(dto.workflow_step_id)
    .bind(dto.trigger_data_id)
    .bind(dto.run_id)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn update_step_config(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    config: &Value,
) -> sqlx::Result<()> {
    sqlx::query(r#"update "workflow_step" set "config" = $1 where "workflow_step"."id" = $2"#)
        .bind(Json(config))
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn delete(executor: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<()> {
    sqlx::query(r#"delete from "workflow" where "id" = $1"#)
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn get_for_asset_v1(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
    with_ocr: bool,
) -> sqlx::Result<WorkflowAssetV1Row> {
    sqlx::query_as(
        r#"select
  "asset"."id",
  "asset"."ownerId",
  "asset"."stackId",
  "asset"."livePhotoVideoId",
  "asset"."libraryId",
  "asset"."duplicateId",
  "asset"."createdAt",
  "asset"."updatedAt",
  "asset"."deletedAt",
  "asset"."fileCreatedAt",
  "asset"."fileModifiedAt",
  "asset"."localDateTime",
  "asset"."type"::text as "type",
  "asset"."status"::text as "status",
  "asset"."visibility"::text as "visibility",
  "asset"."duration",
  "asset"."checksum",
  "asset"."originalPath",
  "asset"."originalFileName",
  "asset"."isOffline",
  "asset"."isFavorite",
  "asset"."isExternal",
  "asset"."isEdited",
  (
    select
      coalesce(json_agg(agg), '[]')
    from
      (
        select
          "tag"."id",
          "tag"."value",
          "tag"."createdAt",
          "tag"."updatedAt",
          "tag"."color",
          "tag"."parentId"
        from
          "tag"
          inner join "tag_asset" on "tag"."id" = "tag_asset"."tagId"
        where
          "asset"."id" = "tag_asset"."assetId"
      ) as agg
  ) as "tags",
  (
    select
      to_json(obj)
    from
      (
        select
          "asset_exif"."make",
          "asset_exif"."model",
          "asset_exif"."orientation",
          "asset_exif"."dateTimeOriginal",
          "asset_exif"."modifyDate",
          "asset_exif"."exifImageWidth",
          "asset_exif"."exifImageHeight",
          "asset_exif"."fileSizeInByte",
          "asset_exif"."lensModel",
          "asset_exif"."fNumber",
          "asset_exif"."focalLength",
          "asset_exif"."iso",
          "asset_exif"."latitude",
          "asset_exif"."longitude",
          "asset_exif"."city",
          "asset_exif"."state",
          "asset_exif"."country",
          "asset_exif"."description",
          "asset_exif"."fps",
          "asset_exif"."exposureTime",
          "asset_exif"."livePhotoCID",
          "asset_exif"."timeZone",
          "asset_exif"."projectionType",
          "asset_exif"."profileDescription",
          "asset_exif"."colorspace",
          "asset_exif"."bitsPerSample",
          "asset_exif"."autoStackId",
          "asset_exif"."rating",
          "asset_exif"."tags",
          "asset_exif"."updatedAt"
        from
          "asset_exif"
        where
          "asset_exif"."assetId" = "asset"."id"
      ) as obj
  ) as "exifInfo",
  case when $2 then (
    select
      coalesce(json_agg(agg), '[]')
    from
      (
        select
          "asset_ocr"."text",
          "asset_ocr"."textScore",
          "asset_ocr"."boxScore"
        from
          "asset_ocr"
        where
          "asset_ocr"."assetId" = "asset"."id"
          and "isVisible" = true
      ) as agg
  ) end as "ocr"
from
  "asset"
  left join "asset_exif" on "asset_exif"."assetId" = "asset"."id"
where
  "id" = $1"#,
    )
    .bind(asset_id)
    .bind(with_ocr)
    .fetch_one(executor)
    .await
}
