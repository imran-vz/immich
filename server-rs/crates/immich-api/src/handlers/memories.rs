use crate::adapter::Req;
use immich_core::error::ApiResult;
use immich_openapi::{
    AddMemoryAssetsRequest, BulkIdResponseDto, CreateMemoryRequest, DeleteMemoryParams,
    GetMemoryParams, MemoriesStatisticsParams, MemoryStatisticsResponseDto,
    RemoveMemoryAssetsRequest, SearchMemoriesParams, UpdateMemoryRequest,
};
use immich_services::memory::{self, MemoryResponseDto};
use immich_services::{Auth, Ctx};

pub async fn search_memories(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: SearchMemoriesParams,
) -> ApiResult<Vec<MemoryResponseDto>> {
    memory::search(ctx, &auth, &input).await
}

pub async fn create_memory(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: CreateMemoryRequest,
) -> ApiResult<MemoryResponseDto> {
    memory::create(ctx, &auth, &input.body).await
}

pub async fn memories_statistics(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: MemoriesStatisticsParams,
) -> ApiResult<MemoryStatisticsResponseDto> {
    memory::statistics(ctx, &auth, &input).await
}

pub async fn delete_memory(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: DeleteMemoryParams,
) -> ApiResult<()> {
    memory::remove(ctx, &auth, input.id).await
}

pub async fn get_memory(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetMemoryParams,
) -> ApiResult<MemoryResponseDto> {
    memory::get(ctx, &auth, input.id).await
}

pub async fn update_memory(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UpdateMemoryRequest,
) -> ApiResult<MemoryResponseDto> {
    memory::update(ctx, &auth, input.params.id, &input.body).await
}

pub async fn remove_memory_assets(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: RemoveMemoryAssetsRequest,
) -> ApiResult<Vec<BulkIdResponseDto>> {
    memory::remove_assets(ctx, &auth, input.params.id, &input.body).await
}

pub async fn add_memory_assets(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: AddMemoryAssetsRequest,
) -> ApiResult<Vec<BulkIdResponseDto>> {
    memory::add_assets(ctx, &auth, input.params.id, &input.body).await
}
