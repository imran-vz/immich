use immich_core::ApiResult;
use immich_db::repos::view as repo;

use crate::asset::mapper::{AssetResponseDto, MapAssetOptions, map_asset};
use crate::auth::Auth;
use crate::ctx::Ctx;

pub async fn get_unique_original_paths(ctx: &Ctx, auth: &Auth) -> ApiResult<Vec<String>> {
    Ok(repo::get_unique_original_paths(&ctx.db.api, auth.user.id).await?)
}

pub async fn get_assets_by_original_path(
    ctx: &Ctx,
    auth: &Auth,
    path: &str,
) -> ApiResult<Vec<AssetResponseDto>> {
    let assets = repo::get_assets_by_original_path(&ctx.db.api, auth.user.id, path).await?;
    let options = MapAssetOptions::for_auth(auth);
    Ok(assets
        .iter()
        .map(|asset| map_asset(asset, &options))
        .collect())
}
