pub mod manifest;

use immich_core::error::{ApiError, ApiResult};
use immich_db::repos::plugin::{
    self as repo, PluginMethodJson, PluginMethodSearch, PluginMethodSearchRow, PluginRow,
    PluginSearch,
};
use immich_openapi::{GetPluginParams, SearchPluginMethodsParams, SearchPluginsParams};
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use crate::asset::normalize_js_value;
use crate::ctx::Ctx;
use crate::workflow::{as_plugin_key, is_method_compatible};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PluginMethodResponseDto {
    pub key: String,
    pub name: String,
    pub title: String,
    #[serde(rename = "hostFunctions")]
    pub host_functions: bool,
    #[serde(rename = "uiHints")]
    pub ui_hints: Vec<String>,
    pub description: String,
    pub types: Vec<String>,
    pub schema: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PluginResponseDto {
    pub id: Uuid,
    pub name: String,
    pub title: String,
    pub description: String,
    pub author: String,
    pub version: String,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
    pub methods: Vec<PluginMethodResponseDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PluginTemplateStepResponseDto {
    pub method: Value,
    pub config: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PluginTemplateResponseDto {
    pub key: String,
    pub title: Value,
    pub description: Value,
    pub trigger: Value,
    pub steps: Vec<PluginTemplateStepResponseDto>,
    #[serde(rename = "uiHints")]
    pub ui_hints: Value,
}

fn iso(value: chrono::DateTime<chrono::Utc>) -> String {
    immich_openapi::js::JsDate(value).to_iso_string()
}

fn map_method_json(method: &PluginMethodJson) -> PluginMethodResponseDto {
    PluginMethodResponseDto {
        key: as_plugin_key(&method.plugin_name, &method.name),
        name: method.name.clone(),
        title: method.title.clone(),
        host_functions: method.host_functions,
        ui_hints: method.ui_hints.clone(),
        description: method.description.clone(),
        types: method.types.clone(),
        schema: method
            .schema
            .clone()
            .map_or(Value::Null, normalize_js_value),
    }
}

fn map_method_row(method: &PluginMethodSearchRow) -> PluginMethodResponseDto {
    PluginMethodResponseDto {
        key: as_plugin_key(&method.plugin_name, &method.name),
        name: method.name.clone(),
        title: method.title.clone(),
        host_functions: method.host_functions,
        ui_hints: method.ui_hints.clone(),
        description: method.description.clone(),
        types: method.types.clone(),
        schema: method
            .schema
            .as_ref()
            .map_or(Value::Null, |schema| normalize_js_value(schema.0.clone())),
    }
}

pub fn map_plugin(plugin: &PluginRow) -> PluginResponseDto {
    PluginResponseDto {
        id: plugin.id,
        name: plugin.name.clone(),
        title: plugin.title.clone(),
        description: plugin.description.clone(),
        author: plugin.author.clone(),
        version: plugin.version.clone(),
        created_at: iso(plugin.created_at),
        updated_at: iso(plugin.updated_at),
        methods: plugin.methods.0.iter().map(map_method_json).collect(),
    }
}

fn field(template: &Value, key: &str) -> Value {
    template
        .get(key)
        .cloned()
        .map_or(Value::Null, normalize_js_value)
}

pub fn map_template(plugin_name: &str, template: &Value) -> PluginTemplateResponseDto {
    let name = template
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let steps = template
        .get("steps")
        .and_then(Value::as_array)
        .map(|steps| {
            steps
                .iter()
                .map(|step| PluginTemplateStepResponseDto {
                    method: field(step, "method"),
                    config: field(step, "config"),
                    enabled: step.get("enabled").cloned(),
                })
                .collect()
        })
        .unwrap_or_default();
    PluginTemplateResponseDto {
        key: as_plugin_key(plugin_name, name),
        title: field(template, "title"),
        description: field(template, "description"),
        trigger: field(template, "trigger"),
        steps,
        ui_hints: template
            .get("uiHints")
            .filter(|hints| !hints.is_null())
            .cloned()
            .unwrap_or_else(|| Value::Array(Vec::new())),
    }
}

pub async fn search(ctx: &Ctx, dto: SearchPluginsParams) -> ApiResult<Vec<PluginResponseDto>> {
    let plugins = repo::search(
        &ctx.db.api,
        &PluginSearch {
            id: dto.id,
            name: dto.name,
            title: dto.title,
            description: dto.description,
            version: dto.version,
        },
    )
    .await?;
    Ok(plugins.iter().map(map_plugin).collect())
}

pub async fn get(ctx: &Ctx, dto: GetPluginParams) -> ApiResult<PluginResponseDto> {
    let plugin = repo::get(&ctx.db.api, dto.id)
        .await?
        .ok_or_else(|| ApiError::bad_request("Plugin not found"))?;
    Ok(map_plugin(&plugin))
}

pub async fn search_methods(
    ctx: &Ctx,
    dto: SearchPluginMethodsParams,
) -> ApiResult<Vec<PluginMethodResponseDto>> {
    let methods = repo::search_methods(
        &ctx.db.api,
        &PluginMethodSearch {
            id: dto.id,
            name: dto.name,
            title: dto.title,
            method_type: dto.r#type.map(|kind| kind.as_str().to_owned()),
            description: dto.description,
            plugin_version: dto.plugin_version,
            plugin_name: dto.plugin_name,
        },
    )
    .await?;
    Ok(methods
        .iter()
        .filter(|method| {
            dto.trigger
                .is_none_or(|trigger| is_method_compatible(&method.types, trigger))
        })
        .map(map_method_row)
        .collect())
}

pub async fn search_templates(ctx: &Ctx) -> ApiResult<Vec<PluginTemplateResponseDto>> {
    let plugins = repo::search(&ctx.db.api, &PluginSearch::default()).await?;
    Ok(plugins
        .iter()
        .flat_map(|plugin| {
            plugin
                .templates
                .0
                .as_array()
                .map(|templates| {
                    templates
                        .iter()
                        .map(|template| map_template(&plugin.name, template))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        })
        .collect())
}
