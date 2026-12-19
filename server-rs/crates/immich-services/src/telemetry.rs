use immich_core::enums::ImmichTelemetry;
use immich_core::error::ApiResult;
use immich_core::telemetry;
use immich_db::repos::user as user_repo;

use crate::Ctx;

pub async fn on_bootstrap(ctx: &Ctx) -> ApiResult<()> {
    if !telemetry::is_enabled(ImmichTelemetry::Api) {
        return Ok(());
    }
    let count = user_repo::get_count(&ctx.db.api).await?;
    telemetry::on_users_bootstrap(count);
    Ok(())
}
