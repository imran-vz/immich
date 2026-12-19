use std::sync::Arc;

use crate::adapter::Req;
use crate::express;
use crate::interim::Interim;
use axum::body::Body;
use axum::response::Response;
use bytes::Bytes;
use immich_core::error::ApiResult;
use immich_openapi::{
    CancelUploadParams, GetUploadStatusParams, ResumeUploadParams, StartUploadParams,
    UploadSidecarParams,
};
use immich_services::asset_upload::{
    self, InterimResponse, InterimSender, UploadReply, UploadRequest,
};
use immich_services::{Auth, Ctx};

fn render(reply: UploadReply) -> Response {
    match reply {
        UploadReply::Json {
            status,
            content_type,
            body,
        } => express::text(status, content_type, body),
        UploadReply::Empty(status) => {
            let mut response = Response::new(Body::from_stream(futures::stream::empty::<
                Result<Bytes, std::io::Error>,
            >()));
            *response.status_mut() = status;
            response
        }
        UploadReply::Destroy => Response::new(Body::from_stream(futures::stream::once(async {
            Err::<Bytes, _>(std::io::Error::from(std::io::ErrorKind::ConnectionAborted))
        }))),
    }
}

fn interim_sender(req: &Req) -> Option<InterimSender> {
    let interim = req.extensions.get::<Interim>()?.clone();
    Some(Arc::new(move |response: &InterimResponse| {
        let mut headers = vec![
            ("Location", response.location.clone()),
            ("Upload-Limit", response.limits.clone()),
        ];
        if let Some(version) = response
            .version
            .filter(|version| *version != 0.0 && !version.is_nan())
        {
            headers.push((
                "Upload-Draft-Interop-Version",
                immich_openapi::js::number_to_string(version),
            ));
        }
        interim.send(104, "Upload Resumption Supported", &headers);
    }))
}

fn upload_request(req: &Req, body: Body) -> UploadRequest {
    UploadRequest {
        headers: req.headers.clone(),
        body,
        interim: interim_sender(req),
    }
}

pub async fn get_upload_options(ctx: &Ctx, req: &mut Req) -> ApiResult<Response> {
    let reply = asset_upload::get_upload_options(ctx, &mut req.response_headers).await?;
    Ok(render(reply))
}

pub async fn start_upload(
    ctx: &Ctx,
    auth: Auth,
    req: &mut Req,
    _input: StartUploadParams,
    body: Body,
) -> ApiResult<Response> {
    let request = upload_request(req, body);
    let reply = asset_upload::start_upload(ctx, &auth, request, &mut req.response_headers).await?;
    Ok(render(reply))
}

pub async fn cancel_upload(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: CancelUploadParams,
) -> ApiResult<Response> {
    let reply = asset_upload::cancel_upload(ctx, &auth, input.id).await?;
    Ok(render(reply))
}

pub async fn get_upload_status(
    ctx: &Ctx,
    auth: Auth,
    req: &mut Req,
    input: GetUploadStatusParams,
) -> ApiResult<Response> {
    let reply =
        asset_upload::get_upload_status(ctx, &auth, input.id, &mut req.response_headers).await?;
    Ok(render(reply))
}

pub async fn resume_upload(
    ctx: &Ctx,
    auth: Auth,
    req: &mut Req,
    input: ResumeUploadParams,
    body: Body,
) -> ApiResult<Response> {
    let request = upload_request(req, body);
    let reply =
        asset_upload::resume_upload(ctx, &auth, input.id, request, &mut req.response_headers)
            .await?;
    Ok(render(reply))
}

pub async fn upload_sidecar(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UploadSidecarParams,
    body: Body,
) -> ApiResult<Response> {
    let reply = asset_upload::upload_sidecar(ctx, &auth, input.id, body).await?;
    Ok(render(reply))
}
