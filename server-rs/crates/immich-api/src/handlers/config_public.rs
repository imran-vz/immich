use crate::adapter::Req;
use immich_core::error::ApiResult;
use immich_services::{Ctx, system_config};
use serde_json::Value;

pub async fn get_public_config(ctx: &Ctx, _req: &mut Req) -> ApiResult<Value> {
    system_config::get_public_config(ctx).await
}

pub async fn get_public_config_defaults(_ctx: &Ctx, _req: &mut Req) -> ApiResult<Value> {
    Ok(system_config::get_public_config_defaults())
}
