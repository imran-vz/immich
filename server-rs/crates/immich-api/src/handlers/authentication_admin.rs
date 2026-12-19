use crate::adapter::Req;
use immich_core::error::ApiResult;
use immich_services::auth_flows;
use immich_services::{Auth, Ctx};

pub async fn unlink_all_o_auth_accounts_admin(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
) -> ApiResult<()> {
    auth_flows::unlink_all_oauth_accounts(ctx).await
}
