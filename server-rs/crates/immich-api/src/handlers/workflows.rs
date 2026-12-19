use crate::adapter::Req;
use immich_core::error::ApiResult;
use immich_openapi::{
    CreateWorkflowRequest, DeleteWorkflowParams, GetWorkflowForShareParams, GetWorkflowLogsParams,
    GetWorkflowParams, SearchWorkflowsParams, UpdateWorkflowRequest, WorkflowTriggerResponseDto,
};
use immich_services::workflow::{
    self, WorkflowLogEntryDto, WorkflowResponseDto, WorkflowShareResponseDto,
};
use immich_services::{Auth, Ctx};

pub async fn search_workflows(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: SearchWorkflowsParams,
) -> ApiResult<Vec<WorkflowResponseDto>> {
    workflow::search(ctx, &auth, input).await
}

pub async fn create_workflow(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: CreateWorkflowRequest,
) -> ApiResult<WorkflowResponseDto> {
    workflow::create(ctx, &auth, input.body).await
}

pub async fn get_workflow_triggers(
    _ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
) -> ApiResult<Vec<WorkflowTriggerResponseDto>> {
    Ok(workflow::get_triggers())
}

pub async fn delete_workflow(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: DeleteWorkflowParams,
) -> ApiResult<()> {
    workflow::delete(ctx, &auth, input.id).await
}

pub async fn get_workflow(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetWorkflowParams,
) -> ApiResult<WorkflowResponseDto> {
    workflow::get(ctx, &auth, input.id).await
}

pub async fn update_workflow(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UpdateWorkflowRequest,
) -> ApiResult<WorkflowResponseDto> {
    workflow::update(ctx, &auth, input.params.id, input.body).await
}

pub async fn get_workflow_logs(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetWorkflowLogsParams,
) -> ApiResult<Vec<WorkflowLogEntryDto>> {
    workflow::get_logs(ctx, &auth, input).await
}

pub async fn get_workflow_for_share(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetWorkflowForShareParams,
) -> ApiResult<WorkflowShareResponseDto> {
    workflow::share(ctx, &auth, input.id).await
}
