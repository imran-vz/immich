use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IssueCode {
    InvalidType,
    TooBig,
    TooSmall,
    InvalidFormat,
    NotMultipleOf,
    UnrecognizedKeys,
    InvalidUnion,
    InvalidKey,
    InvalidElement,
    InvalidValue,
    Custom,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ValidationIssue {
    pub code: IssueCode,
    pub path: Vec<String>,
    pub message: String,
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::js::number"
    )]
    pub minimum: Option<f64>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::js::number"
    )]
    pub maximum: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inclusive: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exact: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
}

impl ValidationIssue {
    pub fn new(code: IssueCode, path: Vec<String>, message: impl Into<String>) -> Self {
        Self {
            code,
            path,
            message: message.into(),
            minimum: None,
            maximum: None,
            inclusive: None,
            exact: None,
            format: None,
        }
    }
}
