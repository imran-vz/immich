use crate::adapter::Req;
use immich_core::error::ApiResult;
use immich_openapi::{
    BulkIdResponseDto, BulkTagAssetsRequest, BulkUntagAssetsRequest, CreateTagRequest,
    DeleteTagParams, GetTagByIdParams, QueryTagsForAssetsRequest, TagAssetsRequest,
    TagBulkAssetsResponseDto, TagResponseDto, TagsForAssetsResponseDto, UntagAssetsRequest,
    UpdateTagRequest, UpsertTagsRequest,
};
use immich_services::{Auth, Ctx, tag};

pub async fn get_all_tags(ctx: &Ctx, auth: Auth, _req: &mut Req) -> ApiResult<Vec<TagResponseDto>> {
    tag::get_all(ctx, &auth).await
}

pub async fn create_tag(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: CreateTagRequest,
) -> ApiResult<TagResponseDto> {
    tag::create(ctx, &auth, input.body).await
}

pub async fn upsert_tags(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UpsertTagsRequest,
) -> ApiResult<Vec<TagResponseDto>> {
    tag::upsert(ctx, &auth, input.body).await
}

pub async fn bulk_untag_assets(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: BulkUntagAssetsRequest,
) -> ApiResult<TagBulkAssetsResponseDto> {
    tag::bulk_untag_assets(ctx, &auth, input.body).await
}

pub async fn bulk_tag_assets(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: BulkTagAssetsRequest,
) -> ApiResult<TagBulkAssetsResponseDto> {
    tag::bulk_tag_assets(ctx, &auth, input.body).await
}

pub async fn query_tags_for_assets(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: QueryTagsForAssetsRequest,
) -> ApiResult<Vec<TagsForAssetsResponseDto>> {
    tag::get_all_for_assets(ctx, &auth, &input.body.asset_ids).await
}

pub async fn delete_tag(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: DeleteTagParams,
) -> ApiResult<()> {
    tag::remove(ctx, &auth, input.id).await
}

pub async fn get_tag_by_id(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetTagByIdParams,
) -> ApiResult<TagResponseDto> {
    tag::get(ctx, &auth, input.id).await
}

pub async fn update_tag(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UpdateTagRequest,
) -> ApiResult<TagResponseDto> {
    tag::update(ctx, &auth, input.params.id, input.body).await
}

pub async fn untag_assets(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UntagAssetsRequest,
) -> ApiResult<Vec<BulkIdResponseDto>> {
    tag::remove_assets(ctx, &auth, input.params.id, input.body).await
}

pub async fn tag_assets(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: TagAssetsRequest,
) -> ApiResult<Vec<BulkIdResponseDto>> {
    tag::add_assets(ctx, &auth, input.params.id, input.body).await
}
