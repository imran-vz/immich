use crate::adapter::Req;
use immich_core::error::ApiResult;
use immich_openapi::{
    CreateLibraryRequest, DeleteLibraryParams, GetLibraryParams, GetLibraryStatisticsParams,
    LibraryResponseDto, LibraryStatsResponseDto, ScanLibraryParams, UpdateLibraryRequest,
    ValidateLibraryResponseDto, ValidateRequest,
};
use immich_services::{Auth, Ctx, library};

pub async fn get_all_libraries(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
) -> ApiResult<Vec<LibraryResponseDto>> {
    library::get_all(ctx).await
}

pub async fn create_library(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: CreateLibraryRequest,
) -> ApiResult<LibraryResponseDto> {
    library::create(ctx, input.body).await
}

pub async fn delete_library(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: DeleteLibraryParams,
) -> ApiResult<()> {
    library::delete(ctx, input.id).await
}

pub async fn get_library(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: GetLibraryParams,
) -> ApiResult<LibraryResponseDto> {
    library::get(ctx, input.id).await
}

pub async fn update_library(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: UpdateLibraryRequest,
) -> ApiResult<LibraryResponseDto> {
    library::update(ctx, input.params.id, input.body).await
}

pub async fn scan_library(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: ScanLibraryParams,
) -> ApiResult<()> {
    library::queue_scan(ctx, input.id).await
}

pub async fn get_library_statistics(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: GetLibraryStatisticsParams,
) -> ApiResult<LibraryStatsResponseDto> {
    library::get_statistics(ctx, input.id).await
}

pub async fn validate(
    ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
    input: ValidateRequest,
) -> ApiResult<ValidateLibraryResponseDto> {
    library::validate(ctx, input.params.id, input.body).await
}
