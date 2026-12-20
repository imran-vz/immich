use std::collections::BTreeMap;
use std::sync::LazyLock;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use immich_core::error::{ApiError, default_message};
use immich_openapi::{
    AlbumsAddAssetsDto, BulkIdsDto, CreateAlbumDto, GetAllAlbumsParams, TagBulkAssetsDto,
};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use uuid::Uuid;

use super::runtime::HostContext;
use crate::auth::{Auth, AuthUser};
use crate::workflow::is_allowed_host;

const LOG_TARGET: &str = "WorkflowExecutionService";

static JWT_SECRET: LazyLock<String> =
    LazyLock::new(|| immich_core::crypto::random_bytes_as_text(32));
static HTTP: LazyLock<reqwest::Client> = LazyLock::new(crate::http_client::with_default_timeouts);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostFunction {
    SearchAlbums,
    CreateAlbum,
    AddAssetsToAlbum,
    AddAssetsToAlbums,
    HttpRequest,
    BulkTagAssets,
}

impl HostFunction {
    pub const ALL: &'static [HostFunction] = &[
        HostFunction::SearchAlbums,
        HostFunction::CreateAlbum,
        HostFunction::AddAssetsToAlbum,
        HostFunction::AddAssetsToAlbums,
        HostFunction::HttpRequest,
        HostFunction::BulkTagAssets,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            HostFunction::SearchAlbums => "searchAlbums",
            HostFunction::CreateAlbum => "createAlbum",
            HostFunction::AddAssetsToAlbum => "addAssetsToAlbum",
            HostFunction::AddAssetsToAlbums => "addAssetsToAlbums",
            HostFunction::HttpRequest => "httpRequest",
            HostFunction::BulkTagAssets => "bulkTagAssets",
        }
    }
}

enum HostError {
    Http(ApiError),
    Internal(String),
}

impl From<ApiError> for HostError {
    fn from(error: ApiError) -> Self {
        match error {
            ApiError::Http { .. } | ApiError::Validation(_) => HostError::Http(error),
            other => HostError::Internal(format!("Error: {other}")),
        }
    }
}

fn internal(error: impl std::fmt::Display) -> HostError {
    HostError::Internal(format!("Error: {error}"))
}

fn sign_part(value: &Value) -> String {
    URL_SAFE_NO_PAD.encode(value.to_string())
}

fn hmac(data: &str) -> String {
    let key = ring::hmac::Key::new(ring::hmac::HMAC_SHA256, JWT_SECRET.as_bytes());
    URL_SAFE_NO_PAD.encode(ring::hmac::sign(&key, data.as_bytes()).as_ref())
}

pub fn sign(user_id: Uuid) -> String {
    let iat = chrono::Utc::now().timestamp();
    let data = format!(
        "{}.{}",
        sign_part(&json!({ "alg": "HS256", "typ": "JWT" })),
        sign_part(&json!({ "userId": user_id, "iat": iat }))
    );
    let signature = hmac(&data);
    format!("{data}.{signature}")
}

fn verify(token: &str) -> Option<Uuid> {
    let (data, signature) = token.rsplit_once('.')?;
    let (header, payload) = data.split_once('.')?;
    let key = ring::hmac::Key::new(ring::hmac::HMAC_SHA256, JWT_SECRET.as_bytes());
    let signature = URL_SAFE_NO_PAD.decode(signature).ok()?;
    ring::hmac::verify(&key, data.as_bytes(), &signature).ok()?;
    let header: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(header).ok()?).ok()?;
    if header.get("alg").and_then(Value::as_str) != Some("HS256") {
        return None;
    }
    let payload: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(payload).ok()?).ok()?;
    if let Some(exp) = payload.get("exp").and_then(Value::as_f64)
        && exp <= chrono::Utc::now().timestamp() as f64
    {
        return None;
    }
    let user_id = payload.get("userId").and_then(Value::as_str)?;
    user_id.parse().ok()
}

fn validate(token: &str) -> Result<Auth, HostError> {
    match verify(token) {
        Some(user_id) => Ok(Auth {
            user: AuthUser {
                id: user_id,
                is_admin: false,
                name: String::new(),
                email: String::new(),
                quota_usage_in_bytes: 0,
                quota_size_in_bytes: None,
            },
            api_key: None,
            shared_link: None,
            session: None,
        }),
        None => {
            tracing::error!(target: LOG_TARGET, "Token validation failed: invalid token");
            Err(HostError::Http(ApiError::unauthorized("Invalid token")))
        }
    }
}

fn arg<T: DeserializeOwned>(args: &[Value], index: usize) -> Result<T, HostError> {
    serde_json::from_value(args.get(index).cloned().unwrap_or(Value::Null)).map_err(internal)
}

fn to_json(value: impl serde::Serialize) -> Result<Value, HostError> {
    serde_json::to_value(value).map_err(internal)
}

#[derive(Debug, Default, Deserialize)]
struct HttpOptions {
    method: Option<String>,
    headers: Option<BTreeMap<String, String>>,
    body: Option<String>,
}

async fn http_request(context: &HostContext, args: &[Value]) -> Result<Value, HostError> {
    let url: String = arg(args, 0)?;
    let options: Option<HttpOptions> = arg(args, 1)?;
    let options = options.unwrap_or_default();
    let parsed =
        url::Url::parse(&url).map_err(|_| HostError::Internal("TypeError: Invalid URL".into()))?;
    let hostname = parsed.host_str().unwrap_or_default();
    if !is_allowed_host(hostname, &context.allowed_hosts) {
        return Err(internal(
            "Hostname did not match any listed in methods[].allowedHosts in the plugin manifest",
        ));
    }
    let method = reqwest::Method::from_bytes(
        options
            .method
            .as_deref()
            .unwrap_or("GET")
            .to_uppercase()
            .as_bytes(),
    )
    .map_err(internal)?;
    let headers = options.headers.unwrap_or_default();
    let has_user_agent = headers
        .keys()
        .any(|name| name.eq_ignore_ascii_case("user-agent"));
    let mut request = HTTP.request(method, parsed);
    for (name, value) in headers {
        request = request.header(name, value);
    }
    if !has_user_agent {
        request = request.header(
            reqwest::header::USER_AGENT,
            format!("immich-server/{}", crate::version::SERVER_VERSION),
        );
    }
    if let Some(body) = options.body {
        request = request.body(body);
    }
    let response = request.send().await.map_err(|error| {
        let mut cause = error.to_string();
        let mut source = std::error::Error::source(&error);
        while let Some(inner) = source {
            cause.push_str(&format!(": {inner}"));
            source = inner.source();
        }
        tracing::debug!(target: LOG_TARGET, "Plugin httpRequest to {url} failed: {cause}");
        HostError::Internal("TypeError: fetch failed".into())
    })?;
    let status = response.status();
    let body = response.text().await.map_err(internal)?;
    Ok(json!({ "ok": status.is_success(), "status": status.as_u16(), "body": body }))
}

async fn call(
    context: &HostContext,
    function: HostFunction,
    auth: &Auth,
    args: &[Value],
) -> Result<Value, HostError> {
    let ctx = &context.ctx;
    match function {
        HostFunction::SearchAlbums => {
            let dto: GetAllAlbumsParams = arg(args, 0)?;
            to_json(crate::album::get_all(ctx, auth, dto).await?)
        }
        HostFunction::CreateAlbum => {
            let dto: CreateAlbumDto = arg(args, 0)?;
            to_json(crate::album::create(ctx, auth, dto).await?)
        }
        HostFunction::AddAssetsToAlbum => {
            let id: Uuid = arg(args, 0)?;
            let dto: BulkIdsDto = arg(args, 1)?;
            to_json(crate::album::add_assets(ctx, auth, id, dto).await?)
        }
        HostFunction::AddAssetsToAlbums => {
            let dto: AlbumsAddAssetsDto = arg(args, 0)?;
            to_json(crate::album::add_assets_to_albums(ctx, auth, dto).await?)
        }
        HostFunction::HttpRequest => http_request(context, args).await,
        HostFunction::BulkTagAssets => {
            let dto: TagBulkAssetsDto = arg(args, 0)?;
            to_json(crate::tag::bulk_tag_assets(ctx, auth, dto).await?)
        }
    }
}

#[derive(Deserialize)]
struct HostInput {
    #[serde(rename = "authToken")]
    auth_token: Option<String>,
    #[serde(default)]
    args: Vec<Value>,
}

fn http_message(error: &ApiError) -> Value {
    let status = error.status_code();
    let message = match error {
        ApiError::Http { message, .. } => Value::String(message.to_string()),
        ApiError::Validation(_) => {
            Value::String(immich_core::error::VALIDATION_FAILED_MESSAGE.to_owned())
        }
        _ => Value::String(default_message(status).to_owned()),
    };
    json!({ "message": message, "error": default_message(status), "statusCode": status.as_u16() })
}

async fn run(
    context: &HostContext,
    function: HostFunction,
    input: &str,
) -> Result<Value, HostError> {
    let input: HostInput = serde_json::from_str(input)
        .map_err(|error| HostError::Internal(format!("SyntaxError: {error}")))?;
    let Some(token) = input.auth_token.filter(|token| !token.is_empty()) else {
        return Err(internal("authToken is required"));
    };
    let auth = validate(&token)?;
    call(context, function, &auth, &input.args).await
}

pub async fn dispatch(
    context: &HostContext,
    function: HostFunction,
    input: Option<String>,
) -> String {
    let Some(input) = input else {
        return json!({ "success": false, "status": 400, "message": "Called host function without input" }).to_string();
    };
    match run(context, function, &input).await {
        Ok(response) => json!({ "success": true, "response": response }).to_string(),
        Err(HostError::Http(error)) => {
            tracing::error!(target: LOG_TARGET, "Plugin host exception: {error}");
            json!({
                "success": false,
                "status": error.status_code().as_u16(),
                "message": http_message(&error),
            })
            .to_string()
        }
        Err(HostError::Internal(error)) => {
            tracing::error!(target: LOG_TARGET, "Plugin host exception: {error}");
            json!({
                "success": false,
                "status": 500,
                "message": format!("Internal server error: {error}"),
            })
            .to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jwt_round_trip() {
        let user = Uuid::new_v4();
        let token = sign(user);
        assert_eq!(verify(&token), Some(user));
        assert_eq!(verify(&format!("{token}x")), None);
        assert_eq!(verify("a.b.c"), None);
    }
}
