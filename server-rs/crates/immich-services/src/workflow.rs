use std::sync::LazyLock;

use immich_core::error::{ApiError, ApiResult};
use immich_db::repos::plugin::{self as plugin_repo, PluginMethodValidationRow};
use immich_db::repos::workflow::{
    self as repo, NewWorkflow, WorkflowLogSearch, WorkflowRow, WorkflowSearch, WorkflowStepUpsert,
    WorkflowUpdate,
};
use immich_openapi::{
    Permission, WorkflowCreateDto, WorkflowStepDto, WorkflowTrigger, WorkflowTriggerResponseDto,
    WorkflowType, WorkflowUpdateDto,
};
use regex::Regex;
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use crate::access::require_access;
use crate::asset::normalize_js_value;
use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::resource::{self, ResourceEvent, paths};

static METHOD_REGEX: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^(?<name>[^@#\s]+)(?:@(?<version>[^#\s]*))?#(?<method>[^@#\s]+)$").ok()
});

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WorkflowStepResponseDto {
    pub method: String,
    pub config: Value,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WorkflowResponseDto {
    pub id: Uuid,
    pub enabled: bool,
    pub trigger: String,
    pub logging: bool,
    pub name: Option<String>,
    pub description: Option<String>,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
    pub steps: Vec<WorkflowStepResponseDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WorkflowShareStepResponseDto {
    pub method: String,
    pub config: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WorkflowShareResponseDto {
    pub trigger: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub steps: Vec<WorkflowShareStepResponseDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WorkflowLogLastStepDto {
    pub index: i64,
    pub method: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WorkflowLogEntryDto {
    pub id: Uuid,
    pub at: immich_openapi::js::JsDate,
    pub result: String,
    #[serde(rename = "triggerDataId", skip_serializing_if = "Option::is_none")]
    pub trigger_data_id: Option<Uuid>,
    #[serde(rename = "lastStep", skip_serializing_if = "Option::is_none")]
    pub last_step: Option<WorkflowLogLastStepDto>,
}

pub fn trigger_types(trigger: WorkflowTrigger) -> &'static [WorkflowType] {
    match trigger {
        WorkflowTrigger::AssetCreate
        | WorkflowTrigger::AssetMetadataExtraction
        | WorkflowTrigger::AssetOcrExtraction
        | WorkflowTrigger::AssetTagged => &[WorkflowType::AssetV1],
    }
}

fn with_implied_items(kind: &str) -> Vec<String> {
    vec![kind.to_owned()]
}

pub fn is_method_compatible(types: &[String], trigger: WorkflowTrigger) -> bool {
    let compatibility: Vec<Vec<String>> =
        types.iter().map(|kind| with_implied_items(kind)).collect();
    trigger_types(trigger).iter().any(|requested| {
        compatibility
            .iter()
            .any(|group| group.iter().any(|kind| kind == requested.as_str()))
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MethodString {
    pub plugin_name: String,
    pub version: Option<String>,
    pub method_name: String,
}

pub fn parse_method_string(method: &str) -> Option<MethodString> {
    let captures = METHOD_REGEX.as_ref()?.captures(method)?;
    Some(MethodString {
        plugin_name: captures.name("name")?.as_str().to_owned(),
        version: captures
            .name("version")
            .map(|version| version.as_str().to_owned()),
        method_name: captures.name("method")?.as_str().to_owned(),
    })
}

pub fn resolve_method<'a>(
    methods: &'a [PluginMethodValidationRow],
    method: &str,
) -> Option<&'a PluginMethodValidationRow> {
    let parsed = parse_method_string(method)?;
    methods
        .iter()
        .find(|item| item.plugin_name == parsed.plugin_name && item.name == parsed.method_name)
}

pub fn as_plugin_key(plugin_name: &str, name: &str) -> String {
    format!("{plugin_name}#{name}")
}

pub fn is_allowed_host(hostname: &str, allowed_hosts: &[String]) -> bool {
    let target = hostname.to_lowercase();
    allowed_hosts.iter().any(|pattern| {
        let source = pattern
            .to_lowercase()
            .split('*')
            .map(regex::escape)
            .collect::<Vec<_>>()
            .join(".*");
        Regex::new(&format!("^{source}$")).is_ok_and(|regex| regex.is_match(&target))
    })
}

fn iso(value: chrono::DateTime<chrono::Utc>) -> String {
    immich_openapi::js::JsDate(value).to_iso_string()
}

pub fn map_workflow(workflow: &WorkflowRow, with_steps: bool) -> WorkflowResponseDto {
    WorkflowResponseDto {
        id: workflow.id,
        enabled: workflow.enabled,
        trigger: workflow.trigger.clone(),
        logging: workflow.logging,
        name: workflow.name.clone(),
        description: workflow.description.clone(),
        created_at: iso(workflow.created_at),
        updated_at: iso(workflow.updated_at),
        steps: if with_steps {
            workflow
                .steps
                .0
                .iter()
                .map(|step| WorkflowStepResponseDto {
                    method: as_plugin_key(&step.plugin_name, &step.method_name),
                    config: step.config.clone().map_or(Value::Null, normalize_js_value),
                    enabled: step.enabled,
                })
                .collect()
        } else {
            Vec::new()
        },
    }
}

pub fn map_workflow_share(workflow: &WorkflowRow) -> WorkflowShareResponseDto {
    WorkflowShareResponseDto {
        trigger: workflow.trigger.clone(),
        name: workflow.name.clone(),
        description: workflow.description.clone(),
        steps: workflow
            .steps
            .0
            .iter()
            .map(|step| WorkflowShareStepResponseDto {
                method: as_plugin_key(&step.plugin_name, &step.method_name),
                config: step.config.clone().map_or(Value::Null, normalize_js_value),
                enabled: (!step.enabled).then_some(false),
            })
            .collect(),
    }
}

fn send(ctx: &Ctx, auth: &Auth, changed: Vec<String>, deleted: Vec<String>) {
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user_id()],
            changed,
            deleted,
        },
    );
}

async fn find_or_fail(ctx: &Ctx, id: Uuid) -> ApiResult<WorkflowRow> {
    repo::get(&ctx.db.api, id)
        .await?
        .ok_or_else(|| ApiError::bad_request("Workflow not found"))
}

async fn resolve_and_validate_steps(
    ctx: &Ctx,
    steps: &[WorkflowStepDto],
    trigger: WorkflowTrigger,
) -> ApiResult<Vec<WorkflowStepUpsert>> {
    let methods = plugin_repo::get_for_validation(&ctx.db.api).await?;
    let mut results = Vec::with_capacity(steps.len());
    for step in steps {
        let Some(method) = resolve_method(&methods, &step.method) else {
            return Err(ApiError::bad_request(format!(
                "Unknown method {}",
                step.method
            )));
        };
        if !is_method_compatible(&method.types, trigger) {
            return Err(ApiError::bad_request(format!(
                "Method \"{}\" is incompatible with workflow trigger: \"{}\"",
                step.method,
                trigger.as_str()
            )));
        }
        results.push(WorkflowStepUpsert {
            enabled: step.enabled.unwrap_or(true),
            plugin_method_id: method.id,
            config: step
                .config
                .as_ref()
                .map(|config| Value::Object(config.clone().into_iter().collect())),
        });
    }
    Ok(results)
}

pub fn get_triggers() -> Vec<WorkflowTriggerResponseDto> {
    WorkflowTrigger::ALL
        .iter()
        .map(|trigger| WorkflowTriggerResponseDto {
            trigger: *trigger,
            types: trigger_types(*trigger).to_vec(),
        })
        .collect()
}

pub async fn search(
    ctx: &Ctx,
    auth: &Auth,
    dto: immich_openapi::SearchWorkflowsParams,
) -> ApiResult<Vec<WorkflowResponseDto>> {
    let workflows = repo::search(
        &ctx.db.api,
        &WorkflowSearch {
            id: dto.id,
            user_id: Some(auth.user_id()),
            trigger: dto.trigger.map(|trigger| trigger.as_str().to_owned()),
            enabled: dto.enabled,
        },
    )
    .await?;
    Ok(workflows
        .iter()
        .map(|workflow| map_workflow(workflow, true))
        .collect())
}

pub async fn get(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<WorkflowResponseDto> {
    require_access(ctx, auth, Permission::WorkflowRead, &[id]).await?;
    let workflow = find_or_fail(ctx, id).await?;
    Ok(map_workflow(&workflow, true))
}

pub async fn share(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<WorkflowShareResponseDto> {
    require_access(ctx, auth, Permission::WorkflowRead, &[id]).await?;
    let workflow = find_or_fail(ctx, id).await?;
    Ok(map_workflow_share(&workflow))
}

pub async fn create(
    ctx: &Ctx,
    auth: &Auth,
    dto: WorkflowCreateDto,
) -> ApiResult<WorkflowResponseDto> {
    let steps =
        resolve_and_validate_steps(ctx, dto.steps.as_deref().unwrap_or_default(), dto.trigger)
            .await?;
    let workflow = repo::create(
        &ctx.db.api,
        &NewWorkflow {
            owner_id: auth.user_id(),
            trigger: dto.trigger.as_str().to_owned(),
            name: dto.name.flatten(),
            description: dto.description.flatten(),
            enabled: dto.enabled,
            logging: dto.logging,
        },
        Some(&steps),
    )
    .await?;
    send(ctx, auth, vec![paths::workflows()], Vec::new());
    Ok(map_workflow(&workflow, false))
}

pub async fn update(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    dto: WorkflowUpdateDto,
) -> ApiResult<WorkflowResponseDto> {
    require_access(ctx, auth, Permission::WorkflowUpdate, &[id]).await?;
    let current = find_or_fail(ctx, id).await?;
    let steps = match &dto.steps {
        Some(steps) => {
            let trigger = match dto.trigger {
                Some(trigger) => trigger,
                None => current
                    .trigger
                    .parse::<WorkflowTrigger>()
                    .map_err(ApiError::internal)?,
            };
            Some(resolve_and_validate_steps(ctx, steps, trigger).await?)
        }
        None => None,
    };
    let workflow = repo::update(
        &ctx.db.api,
        id,
        &WorkflowUpdate {
            trigger: dto.trigger.map(|trigger| trigger.as_str().to_owned()),
            name: dto.name,
            description: dto.description,
            enabled: dto.enabled,
            logging: dto.logging,
        },
        steps.as_deref(),
    )
    .await?;
    send(ctx, auth, vec![paths::workflow(id)], Vec::new());
    Ok(map_workflow(&workflow, true))
}

pub async fn delete(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<()> {
    require_access(ctx, auth, Permission::WorkflowDelete, &[id]).await?;
    repo::delete(&ctx.db.api, id).await?;
    send(ctx, auth, Vec::new(), vec![paths::workflow(id)]);
    Ok(())
}

pub async fn get_logs(
    ctx: &Ctx,
    auth: &Auth,
    dto: immich_openapi::GetWorkflowLogsParams,
) -> ApiResult<Vec<WorkflowLogEntryDto>> {
    require_access(ctx, auth, Permission::WorkflowLogs, &[dto.id]).await?;
    let logs = repo::get_logs(
        &ctx.db.api,
        dto.id,
        &WorkflowLogSearch {
            result: dto.result.map(|result| result.as_str().to_owned()),
            before: dto.before.map(|before| before.0),
            limit: dto.limit,
        },
    )
    .await?;
    Ok(logs
        .into_iter()
        .map(|entry| WorkflowLogEntryDto {
            id: entry.id,
            at: immich_openapi::js::JsDate(entry.created_at),
            result: entry.result,
            trigger_data_id: entry.trigger_data_id,
            last_step: entry.step.map(|step| WorkflowLogLastStepDto {
                index: step.0.order,
                method: as_plugin_key(&step.0.plugin_id.to_string(), &step.0.method_name),
            }),
        })
        .collect())
}
