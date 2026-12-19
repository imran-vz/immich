pub mod host;
pub mod runtime;
pub mod sync;
#[cfg(test)]
mod tests;

use immich_core::enums::ImmichEnvironment;
use immich_core::error::{ApiError, ApiResult};
use immich_core::events::{Event, EventBusBuilder, EventName, HandlerOptions};
use immich_db::Db;
use immich_db::repos::workflow::{
    self as repo, NewWorkflowLog, WorkflowAssetV1Row, WorkflowRunRow, WorkflowSearch,
};
use immich_openapi::{
    AssetVisibility, UpdateAssetDto, WorkflowResult, WorkflowTrigger, WorkflowType,
};
use serde_json::{Map, Value, json};
use uuid::Uuid;

use crate::auth::{Auth, AuthSession, AuthUser};
use crate::ctx::Ctx;
use crate::jobs::{self, JobItem, JobResult, JobStatus, WorkflowAssetTriggerJob};
use runtime::PluginKey;

const LOG_TARGET: &str = "WorkflowExecutionService";
const DUMMY_SESSION_ID: Uuid = Uuid::from_u128(0x0000_0000_0000_4000_a000_0000_0000_0000);
const SIDECAR_WRITE_SOURCE: &str = "sidecar-write";

pub async fn on_bootstrap(ctx: &Ctx) -> anyhow::Result<()> {
    let force = ctx.env.environment == ImmichEnvironment::Development;
    ctx.db
        .with_lock(immich_core::enums::DatabaseLock::PluginImport, || async {
            sync::import_folder(ctx, &ctx.env.resource_paths.core_plugin, force).await;
            if ctx.env.external_plugins.allow
                && let Some(folder) = &ctx.env.external_plugins.install_folder
            {
                sync::import_folders(ctx, folder).await;
            }
            Ok::<(), sqlx::Error>(())
        })
        .await?;
    runtime::reset().await;
    Ok(())
}

async fn on_asset_trigger(
    db: &Db,
    user_id: Uuid,
    asset_id: Uuid,
    trigger: WorkflowTrigger,
) -> anyhow::Result<()> {
    let workflows = repo::search(
        &db.api,
        &WorkflowSearch {
            user_id: Some(user_id),
            trigger: Some(trigger.as_str().to_owned()),
            ..WorkflowSearch::default()
        },
    )
    .await?;
    jobs::queue_in(
        &db.api,
        workflows.iter().map(|workflow| {
            JobItem::WorkflowAssetTrigger(WorkflowAssetTriggerJob {
                workflow_id: workflow.id,
                asset_id,
                trigger,
            })
        }),
    )
    .await
    .map_err(|error| anyhow::anyhow!("{error}"))?;
    Ok(())
}

pub fn register_events(builder: &mut EventBusBuilder, db: Db) -> &mut EventBusBuilder {
    for (name, label) in [
        (
            EventName::AssetCreate,
            "WorkflowExecutionService.onAssetCreate",
        ),
        (
            EventName::AssetMetadataExtracted,
            "WorkflowExecutionService.onAssetMetadataExtracted",
        ),
        (
            EventName::AssetOcrExtracted,
            "WorkflowExecutionService.onAssetOcrExtracted",
        ),
        (
            EventName::AssetTag,
            "WorkflowExecutionService.onAssetTagged",
        ),
    ] {
        let db = db.clone();
        builder.on(name, HandlerOptions::new(label), move |event| {
            let db = db.clone();
            async move {
                let target = match event.as_ref() {
                    Event::AssetCreate(event) => {
                        Some((event.owner_id, event.asset_id, WorkflowTrigger::AssetCreate))
                    }
                    Event::AssetMetadataExtracted(event)
                        if event.source.as_deref() != Some(SIDECAR_WRITE_SOURCE) =>
                    {
                        Some((
                            event.user_id,
                            event.asset_id,
                            WorkflowTrigger::AssetMetadataExtraction,
                        ))
                    }
                    Event::AssetOcrExtracted(event) => Some((
                        event.user_id,
                        event.asset_id,
                        WorkflowTrigger::AssetOcrExtraction,
                    )),
                    Event::AssetTag(event) => {
                        Some((event.user_id, event.asset_id, WorkflowTrigger::AssetTagged))
                    }
                    _ => None,
                };
                match target {
                    Some((user_id, asset_id, trigger)) => {
                        on_asset_trigger(&db, user_id, asset_id, trigger).await
                    }
                    None => Ok(()),
                }
            }
        });
    }
    builder
}

fn iso(value: chrono::DateTime<chrono::Utc>) -> Value {
    Value::String(immich_openapi::js::JsDate(value).to_iso_string())
}

fn uuid_or_null(value: Option<Uuid>) -> Value {
    value.map_or(Value::Null, |value| Value::String(value.to_string()))
}

pub fn asset_v1_data(row: WorkflowAssetV1Row, with_ocr: bool) -> Value {
    let mut asset = Map::new();
    asset.insert("id".into(), Value::String(row.id.to_string()));
    asset.insert("ownerId".into(), Value::String(row.owner_id.to_string()));
    asset.insert("stackId".into(), uuid_or_null(row.stack_id));
    asset.insert(
        "livePhotoVideoId".into(),
        uuid_or_null(row.live_photo_video_id),
    );
    asset.insert("libraryId".into(), uuid_or_null(row.library_id));
    asset.insert("duplicateId".into(), uuid_or_null(row.duplicate_id));
    asset.insert("createdAt".into(), iso(row.created_at));
    asset.insert("updatedAt".into(), iso(row.updated_at));
    asset.insert("deletedAt".into(), row.deleted_at.map_or(Value::Null, iso));
    asset.insert("fileCreatedAt".into(), iso(row.file_created_at));
    asset.insert("fileModifiedAt".into(), iso(row.file_modified_at));
    asset.insert("localDateTime".into(), iso(row.local_date_time));
    asset.insert("type".into(), Value::String(row.asset_type));
    asset.insert("status".into(), Value::String(row.status));
    asset.insert("visibility".into(), Value::String(row.visibility));
    asset.insert(
        "duration".into(),
        row.duration.map_or(Value::Null, Value::String),
    );
    asset.insert(
        "checksum".into(),
        json!({ "type": "Buffer", "data": row.checksum }),
    );
    asset.insert("originalPath".into(), Value::String(row.original_path));
    asset.insert(
        "originalFileName".into(),
        Value::String(row.original_file_name),
    );
    asset.insert("isOffline".into(), Value::Bool(row.is_offline));
    asset.insert("isFavorite".into(), Value::Bool(row.is_favorite));
    asset.insert("isExternal".into(), Value::Bool(row.is_external));
    asset.insert("isEdited".into(), Value::Bool(row.is_edited));
    asset.insert("tags".into(), row.tags.0);
    asset.insert(
        "exifInfo".into(),
        row.exif_info.map_or(Value::Null, |exif| exif.0),
    );
    if with_ocr {
        asset.insert(
            "ocr".into(),
            row.ocr
                .map_or_else(|| Value::Array(Vec::new()), |ocr| ocr.0),
        );
    }
    json!({ "asset": asset })
}

struct ReadResult {
    auth_user_id: Uuid,
    data: Value,
    entity_id: Option<Uuid>,
}

async fn read_asset_v1(
    ctx: &Ctx,
    asset_id: Uuid,
    trigger: WorkflowTrigger,
) -> ApiResult<ReadResult> {
    let with_ocr = trigger == WorkflowTrigger::AssetOcrExtraction;
    let row = repo::get_for_asset_v1(&ctx.db.jobs, asset_id, with_ocr).await?;
    let auth_user_id = row.owner_id;
    let entity_id = Some(row.id);
    Ok(ReadResult {
        auth_user_id,
        data: asset_v1_data(row, with_ocr),
        entity_id,
    })
}

fn non_null(value: Option<&Value>) -> Option<&Value> {
    value.filter(|value| !value.is_null())
}

fn changes_to_update(asset: &Value) -> ApiResult<UpdateAssetDto> {
    let exif = non_null(asset.get("exifInfo"));
    let exif_field = |key: &str| non_null(exif.and_then(|exif| exif.get(key)));
    let visibility = match non_null(asset.get("visibility")) {
        Some(value) => Some(
            serde_json::from_value::<AssetVisibility>(value.clone()).map_err(ApiError::internal)?,
        ),
        None => None,
    };
    let rating = match exif.and_then(|exif| exif.get("rating")) {
        None => None,
        Some(Value::Null) => Some(None),
        Some(value) => Some(Some(value.as_f64().map_or(0, |rating| rating as i64))),
    };
    Ok(UpdateAssetDto {
        is_favorite: non_null(asset.get("isFavorite")).and_then(Value::as_bool),
        visibility,
        date_time_original: exif_field("dateTimeOriginal")
            .and_then(Value::as_str)
            .map(str::to_owned),
        longitude: exif_field("longitude").and_then(Value::as_f64),
        latitude: exif_field("latitude").and_then(Value::as_f64),
        description: exif_field("description")
            .and_then(Value::as_str)
            .map(|description| Some(description.to_owned())),
        rating,
        ..UpdateAssetDto::default()
    })
}

fn write_auth(user_id: Uuid) -> Auth {
    Auth {
        user: AuthUser {
            id: user_id,
            is_admin: false,
            name: String::new(),
            email: String::new(),
            quota_usage_in_bytes: 0,
            quota_size_in_bytes: None,
        },
        api_key: None,
        shared_link: None,
        session: Some(AuthSession {
            id: DUMMY_SESSION_ID,
            has_elevated_permission: true,
            explicit: false,
        }),
    }
}

async fn write_asset_v1(ctx: &Ctx, auth: &Auth, asset_id: Uuid, changes: &Value) -> ApiResult<()> {
    let Some(asset) = changes.get("asset").filter(|asset| is_truthy(asset)) else {
        return Ok(());
    };
    let dto = changes_to_update(asset)?;
    crate::asset::update(ctx, auth, asset_id, &dto).await?;
    Ok(())
}

fn is_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(value) => *value,
        Value::Number(number) => number
            .as_f64()
            .is_some_and(|number| number != 0.0 && !number.is_nan()),
        Value::String(value) => !value.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

fn infer_type(workflow: &WorkflowRunRow) -> Option<WorkflowType> {
    WorkflowType::ALL.iter().copied().find(|kind| {
        !workflow
            .steps
            .0
            .iter()
            .any(|step| !step.types.iter().any(|item| item == kind.as_str()))
    })
}

async fn log_result(
    ctx: &Ctx,
    workflow: &WorkflowRunRow,
    result: WorkflowResult,
    step_id: Option<Uuid>,
    read: &ReadResult,
    run_id: Uuid,
) -> ApiResult<()> {
    if !workflow.logging {
        return Ok(());
    }
    repo::log(
        &ctx.db.jobs,
        &NewWorkflowLog {
            workflow_id: workflow.id,
            result: result.as_str().to_owned(),
            workflow_step_id: step_id,
            trigger_data_id: read.entity_id,
            run_id,
        },
    )
    .await?;
    Ok(())
}

enum StepOutcome {
    Continue,
    Halt,
}

async fn run_step(
    ctx: &Ctx,
    workflow: &WorkflowRunRow,
    step: &immich_db::repos::workflow::WorkflowRunStep,
    kind: WorkflowType,
    asset_id: Uuid,
    trigger: WorkflowTrigger,
    read: &mut ReadResult,
) -> anyhow::Result<StepOutcome> {
    let payload = json!({
        "trigger": workflow.trigger,
        "type": kind.as_str(),
        "config": step.config.clone().filter(|config| !config.is_null()).unwrap_or_else(|| json!({})),
        "workflow": {
            "id": workflow.id,
            "authToken": host::sign(read.auth_user_id),
            "stepId": step.id,
        },
        "data": read.data,
    });
    if step.method_name.starts_with("noop") {
        return Ok(StepOutcome::Continue);
    }
    let result = runtime::call_method(
        ctx,
        PluginKey {
            id: step.plugin_id,
            host_functions: step.host_functions,
        },
        &step.method_name,
        payload.to_string(),
        step.allowed_hosts.clone(),
    )
    .await?;
    let Some(result) = result.filter(is_truthy) else {
        return Ok(StepOutcome::Continue);
    };
    if let Some(changes) = result.get("changes").filter(|changes| is_truthy(changes)) {
        write_asset_v1(ctx, &write_auth(read.auth_user_id), asset_id, changes).await?;
        read.data = read_asset_v1(ctx, asset_id, trigger).await?.data;
    }
    if let Some(config) = result.get("config").filter(|config| is_truthy(config)) {
        repo::update_step_config(&ctx.db.jobs, step.id, config).await?;
    }
    let should_continue = non_null(
        result
            .get("workflow")
            .and_then(|workflow| workflow.get("continue")),
    )
    .is_none_or(is_truthy);
    Ok(if should_continue {
        StepOutcome::Continue
    } else {
        StepOutcome::Halt
    })
}

pub async fn execute_asset_trigger(ctx: &Ctx, job: &WorkflowAssetTriggerJob) -> JobResult {
    let workflow_id = job.workflow_id;
    let Some(workflow) = repo::get_for_workflow_run(&ctx.db.jobs, workflow_id).await? else {
        return Ok(JobStatus::Success);
    };
    let Some(kind) = infer_type(&workflow) else {
        return Err(ApiError::internal(anyhow::anyhow!(
            "Unable to infer workflow event type from steps"
        )));
    };
    let mut read = match kind {
        WorkflowType::AssetV1 => read_asset_v1(ctx, job.asset_id, job.trigger).await?,
    };
    let run_id = Uuid::new_v4();

    for step in &workflow.steps.0 {
        match run_step(
            ctx,
            &workflow,
            step,
            kind,
            job.asset_id,
            job.trigger,
            &mut read,
        )
        .await
        {
            Ok(StepOutcome::Continue) => {}
            Ok(StepOutcome::Halt) => {
                log_result(
                    ctx,
                    &workflow,
                    WorkflowResult::Halted,
                    Some(step.id),
                    &read,
                    run_id,
                )
                .await?;
                tracing::debug!(target: LOG_TARGET, "Workflow {workflow_id} run {run_id} stopped on step {}", step.id);
                return Ok(JobStatus::Success);
            }
            Err(error) => {
                tracing::error!(target: LOG_TARGET, "Error executing workflow {workflow_id} run {run_id}: {error:#}");
                log_result(
                    ctx,
                    &workflow,
                    WorkflowResult::Error,
                    Some(step.id),
                    &read,
                    run_id,
                )
                .await?;
                return Ok(JobStatus::Failed);
            }
        }
    }

    log_result(
        ctx,
        &workflow,
        WorkflowResult::Completed,
        None,
        &read,
        run_id,
    )
    .await?;
    tracing::debug!(target: LOG_TARGET, "Workflow {workflow_id} run {run_id} executed successfully");
    Ok(JobStatus::Success)
}

pub async fn handle_asset_trigger(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::WorkflowAssetTrigger(job) = item else {
        return Ok(JobStatus::Skipped);
    };
    execute_asset_trigger(&ctx, &job).await
}
