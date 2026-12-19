use crate::adapter::Req;
use chrono::Utc;
use http::HeaderValue;
use immich_core::enums::{AuthType, ImmichCookie};
use immich_core::error::ApiResult;
use immich_openapi::{
    DeletePasskeyParams, FinishAuthenticationRequest, FinishRegistrationRequest, GetPasskeyParams,
    LoginResponseDto, PasskeyAuthenticationOptionsDto, PasskeyRegistrationOptionsDto,
    PasskeyResponseDto, SearchPasskeysParams, UpdatePasskeyRequest,
};
use immich_services::auth_flows::{LoginDetails, cookies};
use immich_services::passkey;
use immich_services::{Auth, Ctx};

fn login_details(req: &Req) -> LoginDetails {
    let details = req.login_details();
    LoginDetails {
        is_secure: details.is_secure,
        client_ip: details.client_ip,
        device_type: details.device_type,
        device_os: details.device_os,
        app_version: details.app_version,
    }
}

fn origin(req: &Req) -> Option<String> {
    req.header("origin").map(str::to_owned)
}

pub async fn search_passkeys(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: SearchPasskeysParams,
) -> ApiResult<Vec<PasskeyResponseDto>> {
    passkey::search(ctx, &auth, input.id).await
}

pub async fn finish_authentication(
    ctx: &Ctx,
    req: &mut Req,
    input: FinishAuthenticationRequest,
) -> ApiResult<LoginResponseDto> {
    let details = login_details(req);
    let origin = origin(req);
    let body = passkey::finish_authentication(ctx, input.body, origin.as_deref(), &details).await?;
    let values = cookies::respond_with_cookie(
        &[
            (ImmichCookie::AccessToken, Some(body.access_token.as_str())),
            (ImmichCookie::AuthType, Some(AuthType::Passkey.as_str())),
            (ImmichCookie::IsAuthenticated, Some("true")),
        ],
        details.is_secure,
        Utc::now(),
    );
    for value in values {
        if let Ok(value) = HeaderValue::from_str(&value) {
            req.append_cookie(value);
        }
    }
    Ok(body)
}

pub async fn start_authentication(
    ctx: &Ctx,
    req: &mut Req,
) -> ApiResult<PasskeyAuthenticationOptionsDto> {
    let origin = origin(req);
    passkey::start_authentication(ctx, origin.as_deref()).await
}

pub async fn finish_registration(
    ctx: &Ctx,
    auth: Auth,
    req: &mut Req,
    input: FinishRegistrationRequest,
) -> ApiResult<PasskeyResponseDto> {
    let details = login_details(req);
    let origin = origin(req);
    passkey::finish_registration(ctx, &auth, input.body, origin.as_deref(), &details).await
}

pub async fn start_registration(
    ctx: &Ctx,
    auth: Auth,
    req: &mut Req,
) -> ApiResult<PasskeyRegistrationOptionsDto> {
    let origin = origin(req);
    passkey::start_registration(ctx, &auth, origin.as_deref()).await
}

pub async fn delete_passkey(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: DeletePasskeyParams,
) -> ApiResult<()> {
    passkey::delete(ctx, &auth, input.id).await
}

pub async fn get_passkey(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: GetPasskeyParams,
) -> ApiResult<PasskeyResponseDto> {
    passkey::get(ctx, &auth, input.id).await
}

pub async fn update_passkey(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UpdatePasskeyRequest,
) -> ApiResult<PasskeyResponseDto> {
    passkey::update(ctx, &auth, input.params.id, input.body).await
}
