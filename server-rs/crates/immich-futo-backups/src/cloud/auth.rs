use futures::future::BoxFuture;
use http::Method;
use serde_json::{Map, Value, json};

use super::client::{self, ApiOptions};
use super::telemetry::error_value;
use super::util::{js_error_string, prop, template};
use crate::Orchestrator;
use crate::consts::{REPOSITORY_DEFAULT_CLOUD_UUID, SESSION_TTL_MS};
use crate::enums::CookieName;
use crate::error::{FutoError, FutoResult, HttpError};
use crate::http::{HandlerResult, HttpRequest, Reply, Route, route};
use crate::js;

const REASON_NOT_CONNECTED: &str = "NOT_CONNECTED";
const REASON_DEVICE_FLOW_FAILED: &str = "DEVICE_FLOW_FAILED";
const REASON_WRONG_ACCOUNT: &str = "WRONG_ACCOUNT";
const REASON_UNKNOWN: &str = "UNKNOWN";
const STATUS_SUCCESS: &str = "SUCCESS";
const STATUS_FAILURE: &str = "FAILURE";

fn exception_with_body(status: u16, name: &str, message: &str, reason: &str) -> FutoError {
    FutoError::Http(Box::new(HttpError {
        status,
        message: message.to_owned(),
        name: name.to_owned(),
        body: Some(json!({ "message": message, "reason": reason })),
    }))
}

fn failure(reason: &str) -> Value {
    json!({ "status": STATUS_FAILURE, "reason": reason })
}

fn poll_status(poll_result: &Value) -> FutoResult<Option<Value>> {
    if poll_result.is_null() {
        return Err(FutoError::type_error(
            "Cannot read properties of null (reading 'status')",
        ));
    }
    Ok(poll_result.get("status").cloned())
}

fn token_options(endpoint: &str, access_token: Option<&Value>) -> ApiOptions {
    ApiOptions::with_token(endpoint, &template(access_token))
}

fn user_subject(user_id: &Value) -> FutoResult<String> {
    user_id
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| FutoError::error("\"subject\" must be a string"))
}

pub fn connection_name_from_url(external: Option<&str>) -> Option<String> {
    let url = url::Url::parse(external?).ok()?;
    let host = url.host_str().unwrap_or_default();
    Some(match url.port() {
        Some(port) => format!("{host}:{port}"),
        None => host.to_owned(),
    })
}

pub fn session_cookie(token: &str, secure: bool, now_ms: i64) -> String {
    let expires = js::from_ms(now_ms + SESSION_TTL_MS)
        .map(|date| date.format("%a, %d %b %Y %H:%M:%S GMT").to_string())
        .unwrap_or_default();
    let mut cookie = format!(
        "{}={}; Max-Age={}; Path=/; Expires={expires}; HttpOnly",
        CookieName::SessionToken.as_str(),
        client::encode_uri_component(token),
        SESSION_TTL_MS / 1000,
    );
    if secure {
        cookie.push_str("; Secure");
    }
    cookie.push_str("; SameSite=Lax");
    cookie
}

impl Orchestrator {
    fn auth_connection_type(&self) -> &'static str {
        if self.config().immich_integration.is_some() {
            "immich"
        } else {
            "standalone"
        }
    }

    async fn auth_connection_name(&self) -> FutoResult<String> {
        let external = self.config().external_base_url;
        if let Some(name) =
            connection_name_from_url(external.as_deref().filter(|external| !external.is_empty()))
        {
            return Ok(name);
        }
        let installation_id = self.get_installation_id().await?;
        let prefix: String = installation_id.chars().take(8).collect();
        Ok(format!("{}-{prefix}", self.auth_connection_type()))
    }

    async fn auth_adopt_own_repositories(&self, endpoint: &str, access_token: Option<&Value>) {
        let result: FutoResult<()> = async {
            let options = token_options(endpoint, access_token);
            let auth = client::get_auth(&options).await?;
            let Some(connection_id) = auth.get("connectionId").filter(|value| js::truthy(value))
            else {
                return Ok(());
            };
            let repositories = self.repository_repo_get_all().await?;
            let repository_ids: Vec<Value> = repositories
                .iter()
                .filter(|row| js::get_str(row, "backendId") == Some(REPOSITORY_DEFAULT_CLOUD_UUID))
                .map(|row| row.get("remoteId").cloned().unwrap_or(Value::Null))
                .collect();
            if repository_ids.is_empty() {
                return Ok(());
            }
            let count = repository_ids.len();
            client::adopt_repositories(
                &js::to_string(connection_id),
                &json!({ "repositoryIds": repository_ids }),
                &options,
            )
            .await?;
            self.submit_structured_log(
                "Adopted repositories into instance connection",
                json!({ "connectionId": connection_id, "count": count }),
            );
            Ok(())
        }
        .await;
        if let Err(error) = result {
            self.submit_structured_log(
                "Repository adoption skipped",
                json!({ "error": js_error_string(&error) }),
            );
        }
    }

    async fn auth_fetch_backend_user_id(
        &self,
        endpoint: &str,
        access_token: Option<&Value>,
    ) -> FutoResult<Value> {
        let auth = client::get_auth(&token_options(endpoint, access_token)).await?;
        Ok(auth.get("id").cloned().unwrap_or(Value::Null))
    }

    async fn auth_connect_backend(
        &self,
        endpoint: &str,
        access_token: &Value,
        user_id: &Value,
    ) -> FutoResult<()> {
        self.backend_repo_update(
            REPOSITORY_DEFAULT_CLOUD_UUID,
            &json!({ "type": "yucca", "accessToken": access_token, "userId": user_id }),
        )
        .await?;
        let orchestrator = self.clone();
        tokio::spawn(async move {
            let _ = orchestrator.restic_endpoints_sync().await;
        });
        self.auth_adopt_own_repositories(endpoint, Some(access_token))
            .await;
        self.submit_structured_log(
            "Connected FUTO Backups backend",
            json!({ "backendId": REPOSITORY_DEFAULT_CLOUD_UUID }),
        );
        self.publish(json!({
            "type": "BackendCreate",
            "backend": { "id": REPOSITORY_DEFAULT_CLOUD_UUID, "type": "yucca", "isOnline": true },
        }));
        Ok(())
    }

    pub async fn auth_connect_device_authorize(&self) -> FutoResult<Value> {
        let result: FutoResult<Value> = async {
            let endpoint = self.well_known.get_base_url().await?;
            client::oidc_device_authorize(&ApiOptions::new(endpoint)).await
        }
        .await;
        result.map_err(|error| {
            self.submit_structured_log(
                "Device flow authentication errored",
                json!({ "error": error_value(&error) }),
            );
            exception_with_body(
                502,
                "BadGatewayException",
                "Could not start a FUTO Backups login",
                REASON_UNKNOWN,
            )
        })
    }

    pub async fn auth_connect_device_token(&self, dto: Option<&Value>) -> Value {
        let result: FutoResult<Value> = async {
            let endpoint = self.well_known.get_base_url().await?;
            let mut body = Map::new();
            if let Some(device_code) = prop(dto, "deviceCode")? {
                body.insert("deviceCode".to_owned(), device_code);
            }
            body.insert(
                "connectionType".to_owned(),
                Value::String(self.auth_connection_type().to_owned()),
            );
            body.insert(
                "connectionName".to_owned(),
                Value::String(self.auth_connection_name().await?),
            );
            let poll_result =
                client::oidc_device_token(&Value::Object(body), &ApiOptions::new(endpoint.clone()))
                    .await?;
            let status = poll_status(&poll_result)?;
            if status.as_ref().and_then(Value::as_str) == Some(STATUS_FAILURE) {
                self.submit_structured_log(
                    "Device flow authentication failed",
                    reason_data(poll_result.get("reason")),
                );
                return Ok(failure(REASON_DEVICE_FLOW_FAILED));
            }
            if status.as_ref().and_then(Value::as_str) != Some(STATUS_SUCCESS) {
                return Ok(status_only(status));
            }
            let Some(user_id) = poll_result.get("userId").filter(|value| js::truthy(value)) else {
                return Err(FutoError::error("Device flow succeeded without a user"));
            };
            let Some(access_token) = poll_result
                .get("accessToken")
                .filter(|value| js::truthy(value))
            else {
                return Err(FutoError::error(
                    "Device flow succeeded without an access token",
                ));
            };
            self.auth_connect_backend(&endpoint, access_token, user_id)
                .await?;
            let configuration = self.session_cloud_configuration().await?;
            let mut response = json!({ "status": STATUS_SUCCESS });
            if self.session_is_required(&configuration) {
                let token = self.session_issue(&user_subject(user_id)?).await?;
                response["accessToken"] = Value::String(token);
            }
            response["backendId"] = Value::String(REPOSITORY_DEFAULT_CLOUD_UUID.to_owned());
            Ok(response)
        }
        .await;
        result.unwrap_or_else(|error| {
            self.submit_structured_log(
                "Device flow authentication errored",
                json!({ "error": error_value(&error) }),
            );
            failure(REASON_UNKNOWN)
        })
    }

    pub async fn auth_session_device_authorize(&self) -> FutoResult<Value> {
        let cloud = self.session_cloud_configuration().await?;
        if !js::truthy(&cloud) {
            return Err(exception_with_body(
                400,
                "BadRequestException",
                "Connect this instance to a FUTO Backups account before signing in",
                REASON_NOT_CONNECTED,
            ));
        }
        self.auth_connect_device_authorize().await
    }

    pub async fn auth_session_device_token(&self, dto: Option<&Value>) -> Value {
        let result: FutoResult<Value> = async {
            let cloud = self.session_cloud_configuration().await?;
            if !js::truthy(&cloud) {
                return Ok(failure(REASON_NOT_CONNECTED));
            }
            let endpoint = self.well_known.get_base_url().await?;
            let mut body = Map::new();
            if let Some(device_code) = prop(dto, "deviceCode")? {
                body.insert("deviceCode".to_owned(), device_code);
            }
            let poll_result = client::oidc_device_identity(
                &Value::Object(body),
                &ApiOptions::new(endpoint.clone()),
            )
            .await?;
            let status = poll_status(&poll_result)?;
            if status.as_ref().and_then(Value::as_str) == Some(STATUS_FAILURE) {
                self.submit_structured_log(
                    "Device flow authentication failed",
                    reason_data(poll_result.get("reason")),
                );
                return Ok(failure(REASON_DEVICE_FLOW_FAILED));
            }
            if status.as_ref().and_then(Value::as_str) != Some(STATUS_SUCCESS) {
                return Ok(status_only(status));
            }
            let Some(user_id) = poll_result.get("userId").filter(|value| js::truthy(value)) else {
                return Err(FutoError::error("Device flow succeeded without a user"));
            };
            let mut claimed_user_id = cloud.get("userId").cloned().unwrap_or(Value::Null);
            if !js::truthy(&claimed_user_id) {
                claimed_user_id = self
                    .auth_fetch_backend_user_id(&endpoint, cloud.get("accessToken"))
                    .await?;
                let mut updated = cloud.clone();
                if let Some(object) = updated.as_object_mut() {
                    object.insert("userId".to_owned(), claimed_user_id.clone());
                }
                self.backend_repo_update(REPOSITORY_DEFAULT_CLOUD_UUID, &updated)
                    .await?;
            }
            if !strict_equals(user_id, &claimed_user_id) {
                return Ok(failure(REASON_WRONG_ACCOUNT));
            }
            let mut response = json!({ "status": STATUS_SUCCESS });
            if self.session_is_required(&cloud) {
                let token = self.session_issue(&user_subject(user_id)?).await?;
                response["accessToken"] = Value::String(token);
            }
            Ok(response)
        }
        .await;
        result.unwrap_or_else(|error| {
            self.submit_structured_log(
                "Device flow authentication errored",
                json!({ "error": error_value(&error) }),
            );
            failure(REASON_UNKNOWN)
        })
    }

    pub async fn auth_create_ticket(&self, dto: Option<&Value>) -> FutoResult<Value> {
        let repository_id = prop(dto, "repositoryId")?;
        let local_repository = match repository_id.filter(|id| !id.is_null()) {
            Some(id) => self.repository_repo_get(&js::to_string(&id)).await?,
            None => None,
        };
        let Some(local_repository) = local_repository else {
            return Err(FutoError::not_found("Repository not found locally"));
        };
        let backend_id = local_repository
            .get("backendId")
            .map(js::to_string)
            .unwrap_or_default();
        let Some(row) = self.backend_repo_get(&backend_id).await? else {
            return Err(FutoError::not_found("Backend not found locally"));
        };
        let mut ticket = Map::new();
        if let Some(action) = prop(dto, "action")? {
            ticket.insert("action".to_owned(), action);
        }
        if let Some(remote_id) = local_repository.get("remoteId") {
            ticket.insert("repositoryId".to_owned(), remote_id.clone());
        }
        match row.backend()?.create_ticket(&Value::Object(ticket)).await {
            Ok(value) => Ok(value),
            Err(error) if error.is_not_found() => {
                Err(FutoError::gone("Repository not found remotely"))
            }
            Err(error) => Err(error),
        }
    }
}

fn reason_data(reason: Option<&Value>) -> Value {
    let mut data = Map::new();
    if let Some(reason) = reason {
        data.insert("reason".to_owned(), reason.clone());
    }
    Value::Object(data)
}

fn status_only(status: Option<Value>) -> Value {
    let mut data = Map::new();
    if let Some(status) = status {
        data.insert("status".to_owned(), status);
    }
    Value::Object(data)
}

fn strict_equals(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Object(_) | Value::Array(_), _) | (_, Value::Object(_) | Value::Array(_)) => false,
        _ => left == right,
    }
}

fn connect_device_authorize(request: &mut HttpRequest) -> BoxFuture<'_, HandlerResult> {
    Box::pin(async move {
        Ok(Reply::Json(
            request.orchestrator.auth_connect_device_authorize().await?,
        ))
    })
}

fn connect_device_token(request: &mut HttpRequest) -> BoxFuture<'_, HandlerResult> {
    Box::pin(async move {
        let body = request.body.clone();
        Ok(Reply::Json(
            request
                .orchestrator
                .auth_connect_device_token(body.as_ref())
                .await,
        ))
    })
}

fn session_device_authorize(request: &mut HttpRequest) -> BoxFuture<'_, HandlerResult> {
    Box::pin(async move {
        Ok(Reply::Json(
            request.orchestrator.auth_session_device_authorize().await?,
        ))
    })
}

fn session_device_token(request: &mut HttpRequest) -> BoxFuture<'_, HandlerResult> {
    Box::pin(async move {
        let body = request.body.clone();
        Ok(Reply::Json(
            request
                .orchestrator
                .auth_session_device_token(body.as_ref())
                .await,
        ))
    })
}

fn create_session(request: &mut HttpRequest) -> BoxFuture<'_, HandlerResult> {
    Box::pin(async move {
        let body = request.body.clone();
        let token = prop(body.as_ref(), "token")?;
        let token_text = match &token {
            None => None,
            Some(Value::String(text)) => Some(text.clone()),
            Some(other) => Some(js::stringify(other)),
        };
        request
            .orchestrator
            .session_authenticate(token_text.as_deref())
            .await?;
        let cookie_value = match &token {
            Some(Value::Object(_) | Value::Array(_) | Value::Null) => {
                format!("j:{}", token_text.unwrap_or_default())
            }
            Some(value) => js::to_string(value),
            None => "undefined".to_owned(),
        };
        let cookie = session_cookie(&cookie_value, request.client.is_secure(), js::now_ms());
        request.append_cookie(&cookie);
        Ok(Reply::Empty)
    })
}

fn create_ticket(request: &mut HttpRequest) -> BoxFuture<'_, HandlerResult> {
    Box::pin(async move {
        let body = request.body.clone();
        Ok(Reply::Json(
            request
                .orchestrator
                .auth_create_ticket(body.as_ref())
                .await?,
        ))
    })
}

pub fn routes() -> Vec<Route> {
    vec![
        route(
            Method::POST,
            "/futo-backups/auth/oidc/device/authorize",
            "connectDeviceAuthorize",
            connect_device_authorize,
        ),
        route(
            Method::POST,
            "/futo-backups/auth/oidc/device/token",
            "connectDeviceToken",
            connect_device_token,
        )
        .status(200),
        route(
            Method::POST,
            "/futo-backups/auth/session/device/authorize",
            "sessionDeviceAuthorize",
            session_device_authorize,
        ),
        route(
            Method::POST,
            "/futo-backups/auth/session/device/token",
            "sessionDeviceToken",
            session_device_token,
        )
        .status(200),
        route(
            Method::POST,
            "/futo-backups/auth/session",
            "createSession",
            create_session,
        ),
        route(
            Method::POST,
            "/futo-backups/auth/ticket",
            "createTicket",
            create_ticket,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derives_connection_name_from_url() {
        assert_eq!(
            connection_name_from_url(Some("https://photos.example.com/")),
            Some("photos.example.com".to_owned())
        );
        assert_eq!(
            connection_name_from_url(Some("http://host:2283")),
            Some("host:2283".to_owned())
        );
        assert_eq!(
            connection_name_from_url(Some("https://host:443")),
            Some("host".to_owned())
        );
        assert_eq!(connection_name_from_url(Some("not a url")), None);
    }

    #[test]
    fn serializes_session_cookie() {
        let now = 1_000_000_000_000;
        assert_eq!(
            session_cookie("a.b c", false, now),
            "sdk-session=a.b%20c; Max-Age=2592000; Path=/; Expires=Tue, 09 Oct 2001 01:46:40 GMT; HttpOnly; SameSite=Lax"
        );
        assert!(session_cookie("t", true, now).ends_with("; HttpOnly; Secure; SameSite=Lax"));
    }

    #[test]
    fn builds_device_flow_failures() {
        assert_eq!(
            failure(REASON_UNKNOWN),
            json!({ "status": "FAILURE", "reason": "UNKNOWN" })
        );
        assert_eq!(
            status_only(Some(json!("PENDING"))),
            json!({ "status": "PENDING" })
        );
        assert_eq!(status_only(None), json!({}));
    }
}
