use crate::adapter::Req;
use chrono::Utc;
use http::HeaderValue;
use immich_core::enums::{AuthType, ImmichCookie};
use immich_core::error::ApiResult;
use immich_openapi::{
    AuthCodeResponseDto, AuthStatusResponseDto, ChangePasswordRequest, ChangePinCodeRequest,
    CreateAuthCodeRequest, ExchangeAuthCodeRequest, FinishOAuthRequest, LinkOAuthAccountRequest,
    LoginRequest, LoginResponseDto, LogoutOAuthRequest, LogoutResponseDto,
    OAuthAuthorizeResponseDto, ResetPinCodeRequest, SetupPinCodeRequest, SignUpAdminRequest,
    StartOAuthRequest, UnlockAuthSessionRequest, UserAdminResponseDto,
    ValidateAccessTokenResponseDto,
};
use immich_services::auth::cookie_value;
use immich_services::auth_flows::{self, LoginDetails, cookies};
use immich_services::file_response::Redirect;
use immich_services::oauth;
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

fn append_cookies(req: &mut Req, values: Vec<String>) {
    for value in values {
        if let Ok(value) = HeaderValue::from_str(&value) {
            req.append_cookie(value);
        }
    }
}

fn respond_with_login_cookies(
    req: &mut Req,
    body: &LoginResponseDto,
    auth_type: AuthType,
    is_secure: bool,
) {
    let values = cookies::respond_with_cookie(
        &[
            (ImmichCookie::AccessToken, Some(body.access_token.as_str())),
            (ImmichCookie::AuthType, Some(auth_type.as_str())),
            (ImmichCookie::IsAuthenticated, Some("true")),
        ],
        is_secure,
        Utc::now(),
    );
    append_cookies(req, values);
}

pub async fn sign_up_admin(
    ctx: &Ctx,
    _req: &mut Req,
    input: SignUpAdminRequest,
) -> ApiResult<UserAdminResponseDto> {
    auth_flows::sign_up_admin(ctx, input.body).await
}

pub async fn change_password(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: ChangePasswordRequest,
) -> ApiResult<UserAdminResponseDto> {
    auth_flows::change_password(ctx, &auth, input.body).await
}

pub async fn create_auth_code(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: CreateAuthCodeRequest,
) -> ApiResult<AuthCodeResponseDto> {
    auth_flows::create_code(ctx, &auth, input.body).await
}

pub async fn exchange_auth_code(
    ctx: &Ctx,
    req: &mut Req,
    input: ExchangeAuthCodeRequest,
) -> ApiResult<LoginResponseDto> {
    let details = login_details(req);
    let body = auth_flows::exchange_code(ctx, input.body, &details).await?;
    respond_with_login_cookies(req, &body, AuthType::Code, details.is_secure);
    Ok(body)
}

pub async fn login(ctx: &Ctx, req: &mut Req, input: LoginRequest) -> ApiResult<LoginResponseDto> {
    let details = login_details(req);
    let body = auth_flows::login(ctx, input.body, &details).await?;
    respond_with_login_cookies(req, &body, AuthType::Password, details.is_secure);
    Ok(body)
}

pub async fn logout(ctx: &Ctx, auth: Auth, req: &mut Req) -> ApiResult<LogoutResponseDto> {
    let auth_type = cookie_value(&req.headers, ImmichCookie::AuthType.as_str());
    let body = auth_flows::logout(ctx, &auth, auth_type.as_deref()).await?;
    append_cookies(
        req,
        cookies::respond_without_cookie(&[
            ImmichCookie::AccessToken,
            ImmichCookie::AuthType,
            ImmichCookie::IsAuthenticated,
        ]),
    );
    Ok(body)
}

pub async fn reset_pin_code(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: ResetPinCodeRequest,
) -> ApiResult<()> {
    auth_flows::reset_pin_code(ctx, &auth, input.body).await
}

pub async fn setup_pin_code(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: SetupPinCodeRequest,
) -> ApiResult<()> {
    auth_flows::setup_pin_code(ctx, &auth, input.body).await
}

pub async fn change_pin_code(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: ChangePinCodeRequest,
) -> ApiResult<()> {
    auth_flows::change_pin_code(ctx, &auth, input.body).await
}

pub async fn lock_auth_session(ctx: &Ctx, auth: Auth, _req: &mut Req) -> ApiResult<()> {
    auth_flows::lock_session(ctx, &auth).await
}

pub async fn unlock_auth_session(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
    input: UnlockAuthSessionRequest,
) -> ApiResult<()> {
    auth_flows::unlock_session(ctx, &auth, input.body).await
}

pub async fn get_auth_status(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
) -> ApiResult<AuthStatusResponseDto> {
    auth_flows::get_auth_status(ctx, &auth).await
}

pub async fn validate_access_token(
    _ctx: &Ctx,
    _auth: Auth,
    _req: &mut Req,
) -> ApiResult<ValidateAccessTokenResponseDto> {
    Ok(auth_flows::validate_access_token())
}

pub async fn start_o_auth(
    ctx: &Ctx,
    req: &mut Req,
    input: StartOAuthRequest,
) -> ApiResult<OAuthAuthorizeResponseDto> {
    let details = login_details(req);
    let result = oauth::authorize(ctx, input.body).await?;
    let values = cookies::respond_with_cookie(
        &[
            (ImmichCookie::OAuthState, result.state_cookie.as_deref()),
            (
                ImmichCookie::OAuthCodeVerifier,
                result.code_verifier_cookie.as_deref(),
            ),
        ],
        details.is_secure,
        Utc::now(),
    );
    append_cookies(req, values);
    Ok(result.body)
}

pub async fn logout_o_auth(ctx: &Ctx, _req: &mut Req, input: LogoutOAuthRequest) -> ApiResult<()> {
    oauth::backchannel_logout(ctx, input.body).await
}

pub async fn finish_o_auth(
    ctx: &Ctx,
    req: &mut Req,
    input: FinishOAuthRequest,
) -> ApiResult<LoginResponseDto> {
    let details = login_details(req);
    let body = oauth::callback(ctx, input.body, &req.headers, &details).await?;
    append_cookies(
        req,
        cookies::respond_without_cookie(&[
            ImmichCookie::OAuthState,
            ImmichCookie::OAuthCodeVerifier,
        ]),
    );
    respond_with_login_cookies(req, &body, AuthType::OAuth, details.is_secure);
    Ok(body)
}

pub async fn link_o_auth_account(
    ctx: &Ctx,
    auth: Auth,
    req: &mut Req,
    input: LinkOAuthAccountRequest,
) -> ApiResult<UserAdminResponseDto> {
    oauth::link(ctx, &auth, input.body, &req.headers).await
}

pub async fn redirect_o_auth_to_mobile(_ctx: &Ctx, req: &mut Req) -> ApiResult<Redirect> {
    Ok(Redirect {
        status: http::StatusCode::TEMPORARY_REDIRECT,
        url: oauth::mobile_redirect(req.url()),
    })
}

pub async fn unlink_o_auth_account(
    ctx: &Ctx,
    auth: Auth,
    _req: &mut Req,
) -> ApiResult<UserAdminResponseDto> {
    oauth::unlink(ctx, &auth).await
}
