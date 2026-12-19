use std::fmt;

use crate::generated::ops::OperationId;
use crate::generated::types::Permission;

pub const API_PREFIX: &str = "/api";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Patch,
    Delete,
    Options,
}

impl HttpMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            HttpMethod::Get => "GET",
            HttpMethod::Post => "POST",
            HttpMethod::Put => "PUT",
            HttpMethod::Patch => "PATCH",
            HttpMethod::Delete => "DELETE",
            HttpMethod::Options => "OPTIONS",
        }
    }
}

impl fmt::Display for HttpMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestBody {
    None,
    Json {
        schema: &'static str,
        required: bool,
    },
    Multipart {
        schema: &'static str,
        required: bool,
    },
    FormUrlEncoded {
        schema: &'static str,
        required: bool,
    },
    Binary {
        content_type: &'static str,
        required: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResponseKind {
    Empty,
    Json { schema: &'static str, array: bool },
    Binary { content_type: &'static str },
    Other { content_type: &'static str },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionRequirement {
    All,
    NotRequired,
    Required(Permission),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuthMeta {
    pub public: bool,
    pub setup: bool,
    pub admin_only: bool,
    pub shared_link: bool,
    pub permission: PermissionRequirement,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Input {
    Path,
    Query,
    Headers,
    Body,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParamMeta {
    pub name: &'static str,
    pub location: Input,
    pub required: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperationMeta {
    pub id: OperationId,
    pub operation_id: &'static str,
    pub method: HttpMethod,
    pub path: &'static str,
    pub tag: &'static str,
    pub success_status: u16,
    pub statuses: &'static [u16],
    pub request_body: RequestBody,
    pub response: ResponseKind,
    pub auth: AuthMeta,
    pub error_message: &'static str,
    pub params: &'static [ParamMeta],
    pub validation_order: &'static [Input],
    pub deprecated: bool,
}

impl OperationMeta {
    pub fn full_path(&self) -> String {
        format!("{API_PREFIX}{}", self.path)
    }
}

pub fn route_to_error_message(method_name: &str) -> String {
    let mut out = String::from("Failed to ");
    let mut in_upper_run = false;
    for c in method_name.chars() {
        if c.is_ascii_uppercase() {
            if !in_upper_run {
                out.push(' ');
            }
            out.push(c.to_ascii_lowercase());
            in_upper_run = true;
        } else {
            out.push(c);
            in_upper_run = false;
        }
    }
    out
}
