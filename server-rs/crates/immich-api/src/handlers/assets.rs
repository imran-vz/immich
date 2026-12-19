use crate::adapter::Req;
use axum::body::Body;
use axum::response::Response;
use http::StatusCode;
use immich_core::error::{ApiError, ApiResult};
use immich_openapi::{
    AssetMetadataBulkResponseDto, AssetMetadataResponseDto, AssetStatsResponseDto,
    CheckBulkUploadRequest, CopyAssetRequest, DeleteAssetMetadataParams, DeleteAssetsRequest,
    DeleteBulkAssetMetadataRequest, DownloadAssetParams, EditAssetRequest, EndSessionParams,
    GetAssetEditsParams, GetAssetInfoParams, GetAssetMetadataByKeyParams, GetAssetMetadataParams,
    GetAssetOcrParams, GetAssetStatisticsParams, GetMainPlaylistParams, GetMediaPlaylistParams,
    GetSegmentParams, PlayAssetVideoParams, RemoveAssetEditsParams, RunAssetJobsRequest,
    UpdateAssetMetadataRequest, UpdateAssetRequest, UpdateAssetsRequest,
    UpdateBulkAssetMetadataRequest, UploadAssetParams, ViewAssetParams,
};
use immich_services::asset_media::upload::{BulkUploadCheckResponse, UploadRequest, UploadResult};
use immich_services::{Auth, Ctx};

pub async fn delete_assets(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: DeleteAssetsRequest,
) -> ApiResult<()> {
    immich_services::asset::delete_all(ctx, &auth, &input.body).await
}

pub async fn update_assets(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UpdateAssetsRequest,
) -> ApiResult<()> {
    immich_services::asset::update_all(ctx, &auth, &input.body).await
}

pub async fn upload_asset(
    ctx: &Ctx,
    auth: Auth,
    req: &mut Req,
    _input: UploadAssetParams,
    body: Body,
) -> ApiResult<UploadResult> {
    let request = UploadRequest::new(&req.headers, req.body.as_deref().cloned(), body);
    let result = immich_services::asset_media::upload::upload_asset(ctx, &auth, request).await?;
    req.set_status(if result.is_duplicate() {
        StatusCode::OK
    } else {
        StatusCode::CREATED
    });
    Ok(result)
}

pub async fn check_bulk_upload(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: CheckBulkUploadRequest,
) -> ApiResult<BulkUploadCheckResponse> {
    immich_services::asset_media::upload::bulk_upload_check(ctx, &auth, &input.body).await
}

pub async fn copy_asset(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: CopyAssetRequest,
) -> ApiResult<()> {
    immich_services::asset::copy(ctx, &auth, &input.body).await
}

pub async fn run_asset_jobs(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: RunAssetJobsRequest,
) -> ApiResult<()> {
    immich_services::asset::run(ctx, &auth, &input.body).await
}

pub async fn delete_bulk_asset_metadata(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: DeleteBulkAssetMetadataRequest,
) -> ApiResult<()> {
    immich_services::asset::delete_bulk_metadata(ctx, &auth, &input.body).await
}

pub async fn update_bulk_asset_metadata(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UpdateBulkAssetMetadataRequest,
) -> ApiResult<Vec<AssetMetadataBulkResponseDto>> {
    immich_services::asset::upsert_bulk_metadata(ctx, &auth, &input.body).await
}

pub async fn get_asset_statistics(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetAssetStatisticsParams,
) -> ApiResult<AssetStatsResponseDto> {
    immich_services::asset::get_statistics(ctx, &auth, &input).await
}

pub async fn get_asset_info(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetAssetInfoParams,
) -> ApiResult<immich_services::asset::AssetResponseDto> {
    immich_services::asset::get(ctx, &auth, input.id).await
}

pub async fn update_asset(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UpdateAssetRequest,
) -> ApiResult<immich_services::asset::AssetResponseDto> {
    immich_services::asset::update(ctx, &auth, input.params.id, &input.body).await
}

pub async fn remove_asset_edits(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: RemoveAssetEditsParams,
) -> ApiResult<()> {
    immich_services::asset::remove_asset_edits(ctx, &auth, input.id).await
}

pub async fn get_asset_edits(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetAssetEditsParams,
) -> ApiResult<immich_services::asset::AssetEditsResponseDto> {
    immich_services::asset::get_asset_edits(ctx, &auth, input.id).await
}

pub async fn edit_asset(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: EditAssetRequest,
) -> ApiResult<immich_services::asset::AssetEditsResponseDto> {
    immich_services::asset::edit_asset(ctx, &auth, input.params.id, &input.body).await
}

pub async fn get_asset_metadata(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetAssetMetadataParams,
) -> ApiResult<Vec<AssetMetadataResponseDto>> {
    immich_services::asset::get_metadata(ctx, &auth, input.id).await
}

pub async fn update_asset_metadata(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UpdateAssetMetadataRequest,
) -> ApiResult<Vec<AssetMetadataResponseDto>> {
    immich_services::asset::upsert_metadata(ctx, &auth, input.params.id, &input.body).await
}

pub async fn delete_asset_metadata(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: DeleteAssetMetadataParams,
) -> ApiResult<()> {
    immich_services::asset::delete_metadata_by_key(ctx, &auth, input.id, &input.key).await
}

pub async fn get_asset_metadata_by_key(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetAssetMetadataByKeyParams,
) -> ApiResult<AssetMetadataResponseDto> {
    immich_services::asset::get_metadata_by_key(ctx, &auth, input.id, &input.key).await
}

pub async fn get_asset_ocr(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetAssetOcrParams,
) -> ApiResult<Vec<immich_services::asset::AssetOcrResponseDto>> {
    immich_services::asset::get_ocr(ctx, &auth, input.id).await
}

pub async fn download_asset(
    ctx: &Ctx,
    auth: Auth,
    req: &mut Req,
    input: DownloadAssetParams,
) -> ApiResult<Response> {
    use immich_services::asset_media::serve;
    if let Some((name, value)) = serve::cross_origin_header(&auth) {
        req.set_header(name, value);
    }
    let request = immich_services::file_response::FileRequest {
        method: &req.method,
        headers: &req.headers,
    };
    serve::download_original(ctx, &auth, request, input.id, input.edited.unwrap_or(false)).await
}

pub async fn view_asset(
    ctx: &Ctx,
    auth: Auth,
    req: &mut Req,
    input: ViewAssetParams,
) -> ApiResult<Response> {
    use immich_services::asset_media::serve;
    if let Some((name, value)) = serve::cross_origin_header(&auth) {
        req.set_header(name, value);
    }
    let request = immich_services::file_response::FileRequest {
        method: &req.method,
        headers: &req.headers,
    };
    serve::view_thumbnail(
        ctx,
        &auth,
        request,
        req.url(),
        input.id,
        input.size,
        input.edited.unwrap_or(false),
    )
    .await
}

pub async fn play_asset_video(
    ctx: &Ctx,
    auth: Auth,
    req: &mut Req,
    input: PlayAssetVideoParams,
) -> ApiResult<Response> {
    use immich_services::asset_media::serve;
    if let Some((name, value)) = serve::cross_origin_header(&auth) {
        req.set_header(name, value);
    }
    let request = immich_services::file_response::FileRequest {
        method: &req.method,
        headers: &req.headers,
    };
    serve::playback_video(ctx, &auth, request, input.id).await
}

pub async fn get_main_playlist(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetMainPlaylistParams,
) -> ApiResult<Response> {
    let playlist = immich_services::hls::get_main_playlist(ctx, &auth, input.id).await?;
    Ok(crate::express::text(
        StatusCode::OK,
        crate::route_headers::HLS_PLAYLIST_CONTENT_TYPE,
        playlist,
    ))
}

pub async fn end_session(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: EndSessionParams,
) -> ApiResult<()> {
    immich_services::hls::end_session(ctx, &auth, input.id, input.session_id).await
}

pub async fn get_media_playlist(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetMediaPlaylistParams,
) -> ApiResult<Response> {
    let playlist = immich_services::hls::get_media_playlist(
        ctx,
        &auth,
        input.id,
        input.session_id,
        input.variant_index,
        input.x_immich_hls_pos,
    )
    .await?;
    Ok(crate::express::text(
        StatusCode::OK,
        crate::route_headers::HLS_PLAYLIST_CONTENT_TYPE,
        playlist,
    ))
}

pub async fn get_segment(
    ctx: &Ctx,
    auth: Auth,
    req: &mut Req,
    input: GetSegmentParams,
) -> ApiResult<Response> {
    let file = immich_services::hls::get_segment(
        ctx,
        &auth,
        input.id,
        input.session_id,
        input.variant_index,
        &input.filename,
        input.x_immich_hls_msn,
    )
    .await;
    let file = match file {
        Ok(file) => file,
        Err(error) => {
            tracing::debug!(target: "VideoStreamController", "Failed to serve file: {error}");
            return Err(ApiError::status(StatusCode::NOT_FOUND));
        }
    };
    let request = immich_services::file_response::FileRequest {
        method: &req.method,
        headers: &req.headers,
    };
    immich_services::file_response::send_file(request, file)
        .await
        .map_err(|_| ApiError::status(StatusCode::NOT_FOUND))
}
