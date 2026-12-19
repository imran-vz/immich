use crate::adapter::Req;
use immich_core::error::ApiResult;
use immich_openapi::{
    GetMapMarkersParams, MapMarkerResponseDto, MapReverseGeocodeResponseDto, ReverseGeocodeParams,
};
use immich_services::{Auth, Ctx, map};

pub async fn get_map_markers(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetMapMarkersParams,
) -> ApiResult<Vec<MapMarkerResponseDto>> {
    map::get_map_markers(ctx, &auth, input).await
}

pub async fn reverse_geocode(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: ReverseGeocodeParams,
) -> ApiResult<Vec<MapReverseGeocodeResponseDto>> {
    map::reverse_geocode(ctx, input).await
}
