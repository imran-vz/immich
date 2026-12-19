use crate::adapter::Req;
use immich_core::error::ApiResult;
use immich_openapi::{SystemConfigTemplateStorageOptionDto, UpdateConfigRequest};
use immich_services::{Auth, Ctx, system_config};
use serde_json::Value;

pub async fn get_config(ctx: &Ctx, _auth: Auth, _req: &mut Req) -> ApiResult<Value> {
    system_config::get_admin_config(ctx).await
}

pub async fn update_config(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: UpdateConfigRequest,
) -> ApiResult<Value> {
    system_config::update_admin_config(ctx, input.body).await
}

pub async fn get_config_defaults(_ctx: &Ctx, _auth: Auth, _req: &mut Req) -> ApiResult<Value> {
    Ok(system_config::get_admin_config_defaults())
}

pub async fn get_storage_template_options(
    _ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
) -> ApiResult<SystemConfigTemplateStorageOptionDto> {
    Ok(system_config::get_storage_template_options())
}
