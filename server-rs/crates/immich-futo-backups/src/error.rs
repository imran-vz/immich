use std::fmt;

use http::StatusCode;
use immich_core::error::ApiError;
use serde_json::{Value, json};

use crate::restic::ResticError;

pub const RESTIC_NOT_FOUND_MESSAGE: &str = "restic was not found on PATH. Your Immich image does not include it; use the official Immich image or the FUTO Backups standalone container.";

#[derive(Debug, Clone)]
pub struct HttpError {
    pub status: u16,
    pub message: String,
    pub name: String,
    pub body: Option<Value>,
}

#[derive(Debug, Clone)]
pub struct UpstreamError {
    pub status: u16,
    pub data: Value,
    pub message: String,
}

#[derive(Debug, Clone)]
pub enum FutoError {
    Http(Box<HttpError>),
    Restic(ResticError),
    Upstream(Box<UpstreamError>),
    Cancelled,
    LeadershipLost,
    Shutdown,
    Warnings(Vec<FutoError>),
    Js { name: String, message: String },
}

pub type FutoResult<T> = Result<T, FutoError>;

fn http(status: u16, name: &str, message: impl Into<String>) -> FutoError {
    FutoError::Http(Box::new(HttpError {
        status,
        message: message.into(),
        name: name.to_owned(),
        body: None,
    }))
}

impl FutoError {
    pub fn bad_request(message: impl Into<String>) -> Self {
        http(400, "BadRequestException", message)
    }

    pub fn unauthorized(message: impl Into<String>) -> Self {
        http(401, "UnauthorizedException", message)
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        http(403, "ForbiddenException", message)
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        http(404, "NotFoundException", message)
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        http(409, "ConflictException", message)
    }

    pub fn gone(message: impl Into<String>) -> Self {
        http(410, "GoneException", message)
    }

    pub fn unprocessable(message: impl Into<String>) -> Self {
        http(422, "UnprocessableEntityException", message)
    }

    pub fn internal_exception(message: impl Into<String>) -> Self {
        http(500, "InternalServerErrorException", message)
    }

    pub fn service_unavailable(message: impl Into<String>) -> Self {
        http(503, "ServiceUnavailableException", message)
    }

    pub fn http_exception(status: u16, message: impl Into<String>) -> Self {
        http(status, "HttpException", message)
    }

    pub fn named_http(status: u16, name: &str, message: impl Into<String>) -> Self {
        http(status, name, message)
    }

    pub fn restic_not_found() -> Self {
        http(503, "ResticNotFoundError", RESTIC_NOT_FOUND_MESSAGE)
    }

    pub fn restore_only() -> Self {
        http(400, "RestoreOnlyRepositoryError", "This repository is restore-only")
    }

    pub fn scoped_excludes_unsupported() -> Self {
        http(
            400,
            "ScopedExcludesUnsupportedError",
            "Excluding files and folders needs the FUTO build of restic, which this installation does not have. Remove the exclusions or use the FUTO Backups standalone container.",
        )
    }

    pub fn cloud_signed_out() -> Self {
        http(
            409,
            "CloudSignedOutError",
            "Signed out of FUTO Backups; log in again to resume backups",
        )
    }

    pub fn error(message: impl Into<String>) -> Self {
        FutoError::Js {
            name: "Error".to_owned(),
            message: message.into(),
        }
    }

    pub fn type_error(message: impl Into<String>) -> Self {
        FutoError::Js {
            name: "TypeError".to_owned(),
            message: message.into(),
        }
    }

    pub fn internal(error: impl fmt::Display) -> Self {
        Self::error(error.to_string())
    }

    pub fn status(&self) -> Option<u16> {
        match self {
            FutoError::Http(error) => Some(error.status),
            FutoError::Upstream(error) => Some(error.status),
            _ => None,
        }
    }

    pub fn is_not_found(&self) -> bool {
        self.status() == Some(404)
    }

    pub fn is_unauthorized(&self) -> bool {
        self.status() == Some(401)
    }

    pub fn is_http_exception(&self) -> bool {
        matches!(self, FutoError::Http(_))
    }

    pub fn is_restic_not_found(&self) -> bool {
        matches!(self, FutoError::Http(error) if error.name == "ResticNotFoundError")
    }

    pub fn is_cloud_signed_out(&self) -> bool {
        matches!(self, FutoError::Http(error) if error.name == "CloudSignedOutError")
    }

    pub fn is_interruption(&self) -> bool {
        matches!(self, FutoError::LeadershipLost | FutoError::Shutdown)
    }

    pub fn name(&self) -> String {
        match self {
            FutoError::Http(error) => error.name.clone(),
            FutoError::Restic(_) | FutoError::Cancelled | FutoError::LeadershipLost | FutoError::Shutdown => {
                "Error".to_owned()
            }
            FutoError::Upstream(_) => "Error".to_owned(),
            FutoError::Warnings(_) => "AggregateError".to_owned(),
            FutoError::Js { name, .. } => name.clone(),
        }
    }

    pub fn message(&self) -> String {
        match self {
            FutoError::Http(error) => error.message.clone(),
            FutoError::Restic(error) => error.message.clone(),
            FutoError::Upstream(error) => error.message.clone(),
            FutoError::Cancelled => "Cancelled by user action".to_owned(),
            FutoError::LeadershipLost => {
                "Interrupted because this instance stopped being the leader".to_owned()
            }
            FutoError::Shutdown => "Interrupted because the server shut down".to_owned(),
            FutoError::Warnings(_) => "Task finished with warnings".to_owned(),
            FutoError::Js { message, .. } => message.clone(),
        }
    }

    pub fn explain_upstream(self) -> Self {
        if let FutoError::Upstream(error) = &self
            && (400..500).contains(&error.status)
            && let Some(message) = error.data.get("message").and_then(Value::as_str)
        {
            return FutoError::http_exception(error.status, message);
        }
        self
    }

    pub fn to_api_error(&self) -> ApiError {
        match self {
            FutoError::Http(error) => match StatusCode::from_u16(error.status) {
                Ok(status) => ApiError::http(status, error.message.clone()),
                Err(_) => ApiError::internal(anyhow::anyhow!(self.to_string())),
            },
            _ => ApiError::internal(anyhow::anyhow!(self.to_string())),
        }
    }

    pub fn response_body(&self) -> Option<Value> {
        match self {
            FutoError::Http(error) => Some(
                error
                    .body
                    .clone()
                    .unwrap_or_else(|| json!({ "message": error.message })),
            ),
            _ => None,
        }
    }
}

impl fmt::Display for FutoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = self.name();
        let message = self.message();
        if message.is_empty() {
            f.write_str(&name)
        } else {
            write!(f, "{name}: {message}")
        }
    }
}

impl std::error::Error for FutoError {}

impl From<sqlx::Error> for FutoError {
    fn from(error: sqlx::Error) -> Self {
        FutoError::error(error.to_string())
    }
}

impl From<std::io::Error> for FutoError {
    fn from(error: std::io::Error) -> Self {
        FutoError::error(error.to_string())
    }
}

impl From<serde_json::Error> for FutoError {
    fn from(error: serde_json::Error) -> Self {
        FutoError::Js {
            name: "SyntaxError".to_owned(),
            message: error.to_string(),
        }
    }
}

impl From<ResticError> for FutoError {
    fn from(error: ResticError) -> Self {
        FutoError::Restic(error)
    }
}

impl From<anyhow::Error> for FutoError {
    fn from(error: anyhow::Error) -> Self {
        FutoError::error(format!("{error:#}"))
    }
}
