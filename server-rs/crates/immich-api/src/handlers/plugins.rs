use crate::adapter::Req;
use immich_core::error::ApiResult;
use immich_openapi::{GetPluginParams, SearchPluginMethodsParams, SearchPluginsParams};
use immich_services::plugin::{
    self, PluginMethodResponseDto, PluginResponseDto, PluginTemplateResponseDto,
};
use immich_services::{Auth, Ctx};

pub async fn search_plugins(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: SearchPluginsParams,
) -> ApiResult<Vec<PluginResponseDto>> {
    plugin::search(ctx, input).await
}

pub async fn search_plugin_methods(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: SearchPluginMethodsParams,
) -> ApiResult<Vec<PluginMethodResponseDto>> {
    plugin::search_methods(ctx, input).await
}

pub async fn search_plugin_templates(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
) -> ApiResult<Vec<PluginTemplateResponseDto>> {
    plugin::search_templates(ctx).await
}

pub async fn get_plugin(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: GetPluginParams,
) -> ApiResult<PluginResponseDto> {
    plugin::get(ctx, input).await
}
