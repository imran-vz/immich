use crate::adapter::Req;
use immich_core::error::ApiResult;
use immich_openapi::{
    AdminConfigFieldDto, PreviewStorageTemplateRequest, StorageTemplateOptionsResponseDto,
    StorageTemplatePreviewResponseDto, UpdateAdminConfigRequest,
};
use immich_services::{Auth, Ctx, storage, system_config};
use serde_json::Value;

pub async fn get_admin_config(ctx: &Ctx, _auth: Auth, _req: &mut Req) -> ApiResult<Value> {
    system_config::get_admin_config(ctx).await
}

pub async fn update_admin_config(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: UpdateAdminConfigRequest,
) -> ApiResult<Value> {
    system_config::update_admin_config(ctx, input.body).await
}

pub async fn get_admin_config_defaults(
    _ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
) -> ApiResult<Value> {
    Ok(system_config::get_admin_config_defaults())
}

pub async fn get_admin_config_fields(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
) -> ApiResult<Vec<AdminConfigFieldDto>> {
    system_config::get_admin_config_fields(ctx).await
}

pub async fn get_admin_storage_template_options(
    _ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
) -> ApiResult<StorageTemplateOptionsResponseDto> {
    storage::template_service::get_admin_storage_template_options()
}

pub async fn preview_storage_template(
    _ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: PreviewStorageTemplateRequest,
) -> ApiResult<StorageTemplatePreviewResponseDto> {
    storage::template_service::preview_storage_template(&input.body)
}
