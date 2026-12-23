use crate::adapter::Req;
use immich_core::error::ApiResult;
use immich_openapi::{
    AddAssetsToAlbumRequest, AddAssetsToAlbumsRequest, AddUsersToAlbumRequest,
    AlbumStatisticsResponseDto, AlbumsAddAssetsResponseDto, BulkIdResponseDto, CreateAlbumRequest,
    DeleteAlbumParams, GetAlbumContributionsParams, GetAlbumInfoParams, GetAlbumMapMarkersParams,
    GetAllAlbumsParams, MapMarkerResponseDto, RemoveAssetFromAlbumRequest,
    RemoveUserFromAlbumParams, UpdateAlbumInfoRequest, UpdateAlbumUserRequest,
};
use immich_services::album::{self, AlbumResponseDto, ContributorCountResponseDto};
use immich_services::{Auth, Ctx};

pub async fn get_all_albums(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetAllAlbumsParams,
) -> ApiResult<Vec<AlbumResponseDto>> {
    album::get_all(ctx, &auth, input).await
}

pub async fn create_album(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: CreateAlbumRequest,
) -> ApiResult<AlbumResponseDto> {
    album::create(ctx, &auth, input.body).await
}

pub async fn add_assets_to_albums(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: AddAssetsToAlbumsRequest,
) -> ApiResult<AlbumsAddAssetsResponseDto> {
    album::add_assets_to_albums(ctx, &auth, input.body).await
}

pub async fn get_album_statistics(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
) -> ApiResult<AlbumStatisticsResponseDto> {
    album::get_statistics(ctx, &auth).await
}

pub async fn delete_album(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: DeleteAlbumParams,
) -> ApiResult<()> {
    album::delete(ctx, &auth, input.id).await
}

pub async fn get_album_info(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetAlbumInfoParams,
) -> ApiResult<AlbumResponseDto> {
    album::get(ctx, &auth, input.id).await
}

pub async fn update_album_info(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UpdateAlbumInfoRequest,
) -> ApiResult<AlbumResponseDto> {
    album::update(ctx, &auth, input.params.id, input.body).await
}

pub async fn remove_asset_from_album(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: RemoveAssetFromAlbumRequest,
) -> ApiResult<Vec<BulkIdResponseDto>> {
    album::remove_assets(ctx, &auth, input.params.id, input.body).await
}

pub async fn add_assets_to_album(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: AddAssetsToAlbumRequest,
) -> ApiResult<Vec<BulkIdResponseDto>> {
    album::add_assets(ctx, &auth, input.params.id, input.body).await
}

pub async fn get_album_map_markers(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetAlbumMapMarkersParams,
) -> ApiResult<Vec<MapMarkerResponseDto>> {
    album::get_map_markers(ctx, &auth, input.id).await
}

pub async fn remove_user_from_album(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: RemoveUserFromAlbumParams,
) -> ApiResult<()> {
    album::remove_user(ctx, &auth, input.id, input.user_id).await
}

pub async fn update_album_user(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UpdateAlbumUserRequest,
) -> ApiResult<()> {
    album::update_user(
        ctx,
        &auth,
        input.params.id,
        input.params.user_id,
        input.body,
    )
    .await
}

pub async fn add_users_to_album(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: AddUsersToAlbumRequest,
) -> ApiResult<AlbumResponseDto> {
    album::add_users(ctx, &auth, input.params.id, input.body).await
}

pub async fn get_album_contributions(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetAlbumContributionsParams,
) -> ApiResult<Vec<ContributorCountResponseDto>> {
    album::get_contributions(ctx, &auth, input.id).await
}
