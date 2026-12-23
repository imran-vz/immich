#![allow(clippy::unreadable_literal, clippy::excessive_precision)]
use crate::generated::types::*;
static PATTERN_0: crate::zod::Pattern = crate::zod::Pattern {
    source: "^([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-4[0-9a-fA-F]{3}-[89abAB][0-9a-fA-F]{3}-[0-9a-fA-F]{12})$",
    flags: "",
    regex: ::std::sync::LazyLock::new(|| {
        crate::zod::compile_js_regex(
            "^([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-4[0-9a-fA-F]{3}-[89abAB][0-9a-fA-F]{3}-[0-9a-fA-F]{12})$",
        )
    }),
};
static PATTERN_1: crate::zod::Pattern = crate::zod::Pattern {
    source: "^[a-zA-Z0-9_\\-.]+$",
    flags: "",
    regex: ::std::sync::LazyLock::new(|| crate::zod::compile_js_regex("^[a-zA-Z0-9_\\-.]+$")),
};
static PATTERN_2: crate::zod::Pattern = crate::zod::Pattern {
    source: "^([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-7[0-9a-fA-F]{3}-[89abAB][0-9a-fA-F]{3}-[0-9a-fA-F]{12})$",
    flags: "",
    regex: ::std::sync::LazyLock::new(|| {
        crate::zod::compile_js_regex(
            "^([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-7[0-9a-fA-F]{3}-[89abAB][0-9a-fA-F]{3}-[0-9a-fA-F]{12})$",
        )
    }),
};
static PATTERN_3: crate::zod::Pattern = crate::zod::Pattern {
    source: "^(?:(?:\\d\\d[2468][048]|\\d\\d[13579][26]|\\d\\d0[48]|[02468][048]00|[13579][26]00)-02-29|\\d{4}-(?:(?:0[13578]|1[02])-(?:0[1-9]|[12]\\d|3[01])|(?:0[469]|11)-(?:0[1-9]|[12]\\d|30)|(?:02)-(?:0[1-9]|1\\d|2[0-8])))$",
    flags: "",
    regex: ::std::sync::LazyLock::new(|| {
        crate::zod::compile_js_regex(
            "^(?:(?:\\d\\d[2468][048]|\\d\\d[13579][26]|\\d\\d0[48]|[02468][048]00|[13579][26]00)-02-29|\\d{4}-(?:(?:0[13578]|1[02])-(?:0[1-9]|[12]\\d|3[01])|(?:0[469]|11)-(?:0[1-9]|[12]\\d|30)|(?:02)-(?:0[1-9]|1\\d|2[0-8])))$",
        )
    }),
};
static PATTERN_4: crate::zod::Pattern = crate::zod::Pattern {
    source: "^(init\\.mp4|seg_\\d+\\.m4s)$",
    flags: "",
    regex: ::std::sync::LazyLock::new(|| {
        crate::zod::compile_js_regex("^(init\\.mp4|seg_\\d+\\.m4s)$")
    }),
};
static PATTERN_5: crate::zod::Pattern = crate::zod::Pattern {
    source: "^(?:(?:\\d\\d[2468][048]|\\d\\d[13579][26]|\\d\\d0[48]|[02468][048]00|[13579][26]00)-02-29|\\d{4}-(?:(?:0[13578]|1[02])-(?:0[1-9]|[12]\\d|3[01])|(?:0[469]|11)-(?:0[1-9]|[12]\\d|30)|(?:02)-(?:0[1-9]|1\\d|2[0-8])))T(?:(?:[01]\\d|2[0-3]):[0-5]\\d:[0-5]\\d(?:\\.\\d+)?(?:Z|([+-](?:[01]\\d|2[0-3]):[0-5]\\d)))$",
    flags: "",
    regex: ::std::sync::LazyLock::new(|| {
        crate::zod::compile_js_regex(
            "^(?:(?:\\d\\d[2468][048]|\\d\\d[13579][26]|\\d\\d0[48]|[02468][048]00|[13579][26]00)-02-29|\\d{4}-(?:(?:0[13578]|1[02])-(?:0[1-9]|[12]\\d|3[01])|(?:0[469]|11)-(?:0[1-9]|[12]\\d|30)|(?:02)-(?:0[1-9]|1\\d|2[0-8])))T(?:(?:[01]\\d|2[0-3]):[0-5]\\d:[0-5]\\d(?:\\.\\d+)?(?:Z|([+-](?:[01]\\d|2[0-3]):[0-5]\\d)))$",
        )
    }),
};
static PATTERN_6: crate::zod::Pattern = crate::zod::Pattern {
    source: "^([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[1-8][0-9a-fA-F]{3}-[89abAB][0-9a-fA-F]{3}-[0-9a-fA-F]{12}|00000000-0000-0000-0000-000000000000|ffffffff-ffff-ffff-ffff-ffffffffffff)$",
    flags: "",
    regex: ::std::sync::LazyLock::new(|| {
        crate::zod::compile_js_regex(
            "^([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[1-8][0-9a-fA-F]{3}-[89abAB][0-9a-fA-F]{3}-[0-9a-fA-F]{12}|00000000-0000-0000-0000-000000000000|ffffffff-ffff-ffff-ffff-ffffffffffff)$",
        )
    }),
};
pub static PARAM_PATTERNS: &[&crate::zod::Pattern] = &[
    &PATTERN_0, &PATTERN_1, &PATTERN_2, &PATTERN_3, &PATTERN_4, &PATTERN_5, &PATTERN_6,
];
static GET_ACTIVITIES_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getActivities.query",
    fields: &[
        crate::zod::Field {
            name: "albumId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "assetId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "type",
            node: crate::zod::Node::Ref(&super::bodies::REACTION_TYPE),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "level",
            node: crate::zod::Node::Ref(&super::bodies::REACTION_LEVEL),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "userId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_ACTIVITIES_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&GET_ACTIVITIES_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetActivitiesParams {
    #[serde(rename = "albumId")]
    pub album_id: ::uuid::Uuid,
    #[serde(rename = "assetId", default, skip_serializing_if = "Option::is_none")]
    pub asset_id: Option<::uuid::Uuid>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<ReactionType>,
    #[serde(rename = "level", default, skip_serializing_if = "Option::is_none")]
    pub level: Option<ReactionLevel>,
    #[serde(rename = "userId", default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<::uuid::Uuid>,
}
impl GetActivitiesParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_ACTIVITIES_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct CreateActivityRequest {
    pub body: ActivityCreateDto,
}
impl CreateActivityRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_activity_create_dto(body)?;
        Ok(Self { body })
    }
}
static GET_ACTIVITY_STATISTICS_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getActivityStatistics.query",
    fields: &[
        crate::zod::Field {
            name: "albumId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "assetId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_ACTIVITY_STATISTICS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&GET_ACTIVITY_STATISTICS_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetActivityStatisticsParams {
    #[serde(rename = "albumId")]
    pub album_id: ::uuid::Uuid,
    #[serde(rename = "assetId", default, skip_serializing_if = "Option::is_none")]
    pub asset_id: Option<::uuid::Uuid>,
}
impl GetActivityStatisticsParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_ACTIVITY_STATISTICS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static DELETE_ACTIVITY_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "deleteActivity.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static DELETE_ACTIVITY_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&DELETE_ACTIVITY_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DeleteActivityParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl DeleteActivityParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&DELETE_ACTIVITY_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateAdminConfigRequest {
    pub body: AdminConfigDto,
}
impl UpdateAdminConfigRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_admin_config_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct PreviewStorageTemplateRequest {
    pub body: StorageTemplatePreviewDto,
}
impl PreviewStorageTemplateRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_storage_template_preview_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct DeleteDatabaseBackupRequest {
    pub body: DatabaseBackupDeleteDto,
}
impl DeleteDatabaseBackupRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_database_backup_delete_dto(body)?;
        Ok(Self { body })
    }
}
static DOWNLOAD_DATABASE_BACKUP_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "downloadDatabaseBackup.path",
    fields: &[crate::zod::Field {
        name: "filename",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::None,
            pattern: Some(&PATTERN_1),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Fixed("Filename contains invalid characters"),
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static DOWNLOAD_DATABASE_BACKUP_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&DOWNLOAD_DATABASE_BACKUP_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DownloadDatabaseBackupParams {
    #[serde(rename = "filename")]
    pub filename: String,
}
impl DownloadDatabaseBackupParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&DOWNLOAD_DATABASE_BACKUP_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_INTEGRITY_REPORT_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getIntegrityReport.query",
    fields: &[
        crate::zod::Field {
            name: "type",
            node: crate::zod::Node::Ref(&super::bodies::INTEGRITY_REPORT),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "cursor",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "limit",
            node: crate::zod::Node::CoerceNumber(&crate::zod::NumberNode {
                integer: true,
                minimum: None,
                maximum: Some(9007199254740991f64),
                exclusive_minimum: Some(0f64),
                exclusive_maximum: None,
            }),
            optional: true,
            default: Some("500"),
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_INTEGRITY_REPORT_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&GET_INTEGRITY_REPORT_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetIntegrityReportParams {
    #[serde(rename = "type")]
    pub r#type: IntegrityReport,
    #[serde(rename = "cursor", default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(rename = "limit")]
    pub limit: i64,
}
impl GetIntegrityReportParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_INTEGRITY_REPORT_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static DELETE_INTEGRITY_REPORT_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "deleteIntegrityReport.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_2),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static DELETE_INTEGRITY_REPORT_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&DELETE_INTEGRITY_REPORT_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DeleteIntegrityReportParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl DeleteIntegrityReportParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&DELETE_INTEGRITY_REPORT_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_INTEGRITY_REPORT_FILE_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getIntegrityReportFile.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_2),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_INTEGRITY_REPORT_FILE_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_INTEGRITY_REPORT_FILE_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetIntegrityReportFileParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetIntegrityReportFileParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_INTEGRITY_REPORT_FILE_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_INTEGRITY_REPORT_CSV_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getIntegrityReportCsv.path",
    fields: &[crate::zod::Field {
        name: "type",
        node: crate::zod::Node::Ref(&super::bodies::INTEGRITY_REPORT),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_INTEGRITY_REPORT_CSV_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_INTEGRITY_REPORT_CSV_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetIntegrityReportCsvParams {
    #[serde(rename = "type")]
    pub r#type: IntegrityReport,
}
impl GetIntegrityReportCsvParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_INTEGRITY_REPORT_CSV_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct SetMaintenanceModeRequest {
    pub body: SetMaintenanceModeDto,
}
impl SetMaintenanceModeRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_set_maintenance_mode_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct MaintenanceLoginRequest {
    pub body: MaintenanceLoginDto,
}
impl MaintenanceLoginRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_maintenance_login_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct CreateNotificationRequest {
    pub body: NotificationCreateDto,
}
impl CreateNotificationRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_notification_create_dto(body)?;
        Ok(Self { body })
    }
}
static GET_NOTIFICATION_TEMPLATE_ADMIN_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getNotificationTemplateAdmin.path",
    fields: &[crate::zod::Field {
        name: "name",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::None,
            pattern: None,
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_NOTIFICATION_TEMPLATE_ADMIN_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_NOTIFICATION_TEMPLATE_ADMIN_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetNotificationTemplateAdminParams {
    #[serde(rename = "name")]
    pub name: String,
}
impl GetNotificationTemplateAdminParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_NOTIFICATION_TEMPLATE_ADMIN_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct GetNotificationTemplateAdminRequest {
    pub params: GetNotificationTemplateAdminParams,
    pub body: TemplateDto,
}
impl GetNotificationTemplateAdminRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_template_dto(body)?;
        let params = GetNotificationTemplateAdminParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static PREVIEW_NOTIFICATION_TEMPLATE_ADMIN_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "previewNotificationTemplateAdmin.path",
    fields: &[crate::zod::Field {
        name: "name",
        node: crate::zod::Node::Ref(&super::bodies::EMAIL_TEMPLATE),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static PREVIEW_NOTIFICATION_TEMPLATE_ADMIN_PARAMS: crate::zod::ParamsSpec =
    crate::zod::ParamsSpec {
        path: Some(&PREVIEW_NOTIFICATION_TEMPLATE_ADMIN_PATH),
        query: None,
        headers: None,
        passthrough: &[],
        order: &[crate::zod::ParamSource::Path],
    };
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PreviewNotificationTemplateAdminParams {
    #[serde(rename = "name")]
    pub name: EmailTemplate,
}
impl PreviewNotificationTemplateAdminParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value =
            crate::zod::parse_params(&PREVIEW_NOTIFICATION_TEMPLATE_ADMIN_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct PreviewNotificationTemplateAdminRequest {
    pub params: PreviewNotificationTemplateAdminParams,
    pub body: TemplateDto,
}
impl PreviewNotificationTemplateAdminRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_template_dto(body)?;
        let params = PreviewNotificationTemplateAdminParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct SendTestAppriseAdminRequest {
    pub body: AdminConfigAppriseDto,
}
impl SendTestAppriseAdminRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_admin_config_apprise_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct SendTestEmailAdminRequest {
    pub body: AdminConfigSmtpDto,
}
impl SendTestEmailAdminRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_admin_config_smtp_dto(body)?;
        Ok(Self { body })
    }
}
static SEARCH_USERS_ADMIN_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "searchUsersAdmin.query",
    fields: &[
        crate::zod::Field {
            name: "withDeleted",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "id",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static SEARCH_USERS_ADMIN_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&SEARCH_USERS_ADMIN_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SearchUsersAdminParams {
    #[serde(
        rename = "withDeleted",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub with_deleted: Option<bool>,
    #[serde(rename = "id", default, skip_serializing_if = "Option::is_none")]
    pub id: Option<::uuid::Uuid>,
}
impl SearchUsersAdminParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&SEARCH_USERS_ADMIN_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct CreateUserAdminRequest {
    pub body: UserAdminCreateDto,
}
impl CreateUserAdminRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_user_admin_create_dto(body)?;
        Ok(Self { body })
    }
}
static DELETE_USER_ADMIN_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "deleteUserAdmin.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static DELETE_USER_ADMIN_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&DELETE_USER_ADMIN_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DeleteUserAdminParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl DeleteUserAdminParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&DELETE_USER_ADMIN_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct DeleteUserAdminRequest {
    pub params: DeleteUserAdminParams,
    pub body: UserAdminDeleteDto,
}
impl DeleteUserAdminRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_user_admin_delete_dto(body)?;
        let params = DeleteUserAdminParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static GET_USER_ADMIN_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getUserAdmin.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_USER_ADMIN_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_USER_ADMIN_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetUserAdminParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetUserAdminParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_USER_ADMIN_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static UPDATE_USER_ADMIN_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "updateUserAdmin.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static UPDATE_USER_ADMIN_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&UPDATE_USER_ADMIN_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UpdateUserAdminParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl UpdateUserAdminParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&UPDATE_USER_ADMIN_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateUserAdminRequest {
    pub params: UpdateUserAdminParams,
    pub body: UserAdminUpdateDto,
}
impl UpdateUserAdminRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_user_admin_update_dto(body)?;
        let params = UpdateUserAdminParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static GET_USER_CALENDAR_HEATMAP_ADMIN_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getUserCalendarHeatmapAdmin.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_USER_CALENDAR_HEATMAP_ADMIN_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getUserCalendarHeatmapAdmin.query",
    fields: &[
        crate::zod::Field {
            name: "from",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Date,
                pattern: Some(&PATTERN_3),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO date string (YYYY-MM-DD), received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO date string (YYYY-MM-DD), received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "to",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Date,
                pattern: Some(&PATTERN_3),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO date string (YYYY-MM-DD), received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO date string (YYYY-MM-DD), received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "type",
            node: crate::zod::Node::Ref(&super::bodies::CALENDAR_HEATMAP_TYPE),
            optional: true,
            default: Some("\"Upload\""),
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_USER_CALENDAR_HEATMAP_ADMIN_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_USER_CALENDAR_HEATMAP_ADMIN_PATH),
    query: Some(&GET_USER_CALENDAR_HEATMAP_ADMIN_QUERY),
    headers: None,
    passthrough: &[],
    order: &[
        crate::zod::ParamSource::Query,
        crate::zod::ParamSource::Path,
    ],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetUserCalendarHeatmapAdminParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
    #[serde(rename = "from", default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(rename = "to", default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    #[serde(rename = "type")]
    pub r#type: CalendarHeatmapType,
}
impl GetUserCalendarHeatmapAdminParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_USER_CALENDAR_HEATMAP_ADMIN_PARAMS, path, query)?;
        let mut parsed: Self = crate::zod::deserialize(value)?;
        let mut issues = Vec::new();
        crate::refine::params::get_user_calendar_heatmap_admin(&mut parsed, &mut issues);
        if !issues.is_empty() {
            return Err(issues);
        }
        Ok(parsed)
    }
}
static GET_USER_PREFERENCES_ADMIN_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getUserPreferencesAdmin.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_USER_PREFERENCES_ADMIN_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_USER_PREFERENCES_ADMIN_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetUserPreferencesAdminParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetUserPreferencesAdminParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_USER_PREFERENCES_ADMIN_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static UPDATE_USER_PREFERENCES_ADMIN_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "updateUserPreferencesAdmin.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static UPDATE_USER_PREFERENCES_ADMIN_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&UPDATE_USER_PREFERENCES_ADMIN_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UpdateUserPreferencesAdminParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl UpdateUserPreferencesAdminParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&UPDATE_USER_PREFERENCES_ADMIN_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateUserPreferencesAdminRequest {
    pub params: UpdateUserPreferencesAdminParams,
    pub body: UserPreferencesUpdateDto,
}
impl UpdateUserPreferencesAdminRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_user_preferences_update_dto(body)?;
        let params = UpdateUserPreferencesAdminParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static RESTORE_USER_ADMIN_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "restoreUserAdmin.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static RESTORE_USER_ADMIN_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&RESTORE_USER_ADMIN_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct RestoreUserAdminParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl RestoreUserAdminParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&RESTORE_USER_ADMIN_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_USER_SESSIONS_ADMIN_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getUserSessionsAdmin.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_USER_SESSIONS_ADMIN_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_USER_SESSIONS_ADMIN_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetUserSessionsAdminParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetUserSessionsAdminParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_USER_SESSIONS_ADMIN_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_USER_STATISTICS_ADMIN_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getUserStatisticsAdmin.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_USER_STATISTICS_ADMIN_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getUserStatisticsAdmin.query",
    fields: &[
        crate::zod::Field {
            name: "visibility",
            node: crate::zod::Node::Ref(&super::bodies::ASSET_VISIBILITY),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isFavorite",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isTrashed",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_USER_STATISTICS_ADMIN_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_USER_STATISTICS_ADMIN_PATH),
    query: Some(&GET_USER_STATISTICS_ADMIN_QUERY),
    headers: None,
    passthrough: &[],
    order: &[
        crate::zod::ParamSource::Query,
        crate::zod::ParamSource::Path,
    ],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetUserStatisticsAdminParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
    #[serde(
        rename = "visibility",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub visibility: Option<AssetVisibility>,
    #[serde(
        rename = "isFavorite",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_favorite: Option<bool>,
    #[serde(rename = "isTrashed", default, skip_serializing_if = "Option::is_none")]
    pub is_trashed: Option<bool>,
}
impl GetUserStatisticsAdminParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_USER_STATISTICS_ADMIN_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_ALL_ALBUMS_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getAllAlbums.query",
    fields: &[
        crate::zod::Field {
            name: "id",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "name",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isOwned",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isShared",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "assetId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_ALL_ALBUMS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&GET_ALL_ALBUMS_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetAllAlbumsParams {
    #[serde(rename = "id", default, skip_serializing_if = "Option::is_none")]
    pub id: Option<::uuid::Uuid>,
    #[serde(rename = "name", default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(rename = "isOwned", default, skip_serializing_if = "Option::is_none")]
    pub is_owned: Option<bool>,
    #[serde(rename = "isShared", default, skip_serializing_if = "Option::is_none")]
    pub is_shared: Option<bool>,
    #[serde(rename = "assetId", default, skip_serializing_if = "Option::is_none")]
    pub asset_id: Option<::uuid::Uuid>,
}
impl GetAllAlbumsParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_ALL_ALBUMS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct CreateAlbumRequest {
    pub body: CreateAlbumDto,
}
impl CreateAlbumRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_create_album_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct AddAssetsToAlbumsRequest {
    pub body: AlbumsAddAssetsDto,
}
impl AddAssetsToAlbumsRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_albums_add_assets_dto(body)?;
        Ok(Self { body })
    }
}
static DELETE_ALBUM_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "deleteAlbum.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static DELETE_ALBUM_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&DELETE_ALBUM_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DeleteAlbumParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl DeleteAlbumParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&DELETE_ALBUM_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_ALBUM_INFO_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getAlbumInfo.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_ALBUM_INFO_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_ALBUM_INFO_PATH),
    query: None,
    headers: None,
    passthrough: &["key", "slug"],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetAlbumInfoParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
    #[serde(rename = "key", default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(rename = "slug", default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}
impl GetAlbumInfoParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_ALBUM_INFO_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static UPDATE_ALBUM_INFO_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "updateAlbumInfo.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static UPDATE_ALBUM_INFO_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&UPDATE_ALBUM_INFO_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UpdateAlbumInfoParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl UpdateAlbumInfoParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&UPDATE_ALBUM_INFO_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateAlbumInfoRequest {
    pub params: UpdateAlbumInfoParams,
    pub body: UpdateAlbumDto,
}
impl UpdateAlbumInfoRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_update_album_dto(body)?;
        let params = UpdateAlbumInfoParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static REMOVE_ASSET_FROM_ALBUM_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "removeAssetFromAlbum.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static REMOVE_ASSET_FROM_ALBUM_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&REMOVE_ASSET_FROM_ALBUM_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct RemoveAssetFromAlbumParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl RemoveAssetFromAlbumParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&REMOVE_ASSET_FROM_ALBUM_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct RemoveAssetFromAlbumRequest {
    pub params: RemoveAssetFromAlbumParams,
    pub body: BulkIdsDto,
}
impl RemoveAssetFromAlbumRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let params = RemoveAssetFromAlbumParams::parse(path, query)?;
        let body = super::bodies::parse_bulk_ids_dto(body)?;
        Ok(Self { params, body })
    }
}
static ADD_ASSETS_TO_ALBUM_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "addAssetsToAlbum.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static ADD_ASSETS_TO_ALBUM_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&ADD_ASSETS_TO_ALBUM_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AddAssetsToAlbumParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl AddAssetsToAlbumParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&ADD_ASSETS_TO_ALBUM_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct AddAssetsToAlbumRequest {
    pub params: AddAssetsToAlbumParams,
    pub body: BulkIdsDto,
}
impl AddAssetsToAlbumRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_bulk_ids_dto(body)?;
        let params = AddAssetsToAlbumParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static GET_ALBUM_CONTRIBUTIONS_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getAlbumContributions.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_ALBUM_CONTRIBUTIONS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_ALBUM_CONTRIBUTIONS_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetAlbumContributionsParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetAlbumContributionsParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_ALBUM_CONTRIBUTIONS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_ALBUM_MAP_MARKERS_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getAlbumMapMarkers.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_ALBUM_MAP_MARKERS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_ALBUM_MAP_MARKERS_PATH),
    query: None,
    headers: None,
    passthrough: &["key", "slug"],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetAlbumMapMarkersParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
    #[serde(rename = "key", default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(rename = "slug", default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}
impl GetAlbumMapMarkersParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_ALBUM_MAP_MARKERS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static REMOVE_USER_FROM_ALBUM_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "removeUserFromAlbum.path",
    fields: &[
        crate::zod::Field {
            name: "id",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "userId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static REMOVE_USER_FROM_ALBUM_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&REMOVE_USER_FROM_ALBUM_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct RemoveUserFromAlbumParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
    #[serde(rename = "userId")]
    pub user_id: ::uuid::Uuid,
}
impl RemoveUserFromAlbumParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&REMOVE_USER_FROM_ALBUM_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static UPDATE_ALBUM_USER_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "updateAlbumUser.path",
    fields: &[
        crate::zod::Field {
            name: "id",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "userId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static UPDATE_ALBUM_USER_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&UPDATE_ALBUM_USER_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UpdateAlbumUserParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
    #[serde(rename = "userId")]
    pub user_id: ::uuid::Uuid,
}
impl UpdateAlbumUserParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&UPDATE_ALBUM_USER_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateAlbumUserRequest {
    pub params: UpdateAlbumUserParams,
    pub body: UpdateAlbumUserDto,
}
impl UpdateAlbumUserRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_update_album_user_dto(body)?;
        let params = UpdateAlbumUserParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static ADD_USERS_TO_ALBUM_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "addUsersToAlbum.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static ADD_USERS_TO_ALBUM_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&ADD_USERS_TO_ALBUM_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AddUsersToAlbumParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl AddUsersToAlbumParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&ADD_USERS_TO_ALBUM_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct AddUsersToAlbumRequest {
    pub params: AddUsersToAlbumParams,
    pub body: AddUsersDto,
}
impl AddUsersToAlbumRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_add_users_dto(body)?;
        let params = AddUsersToAlbumParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct CreateApiKeyRequest {
    pub body: ApiKeyCreateDto,
}
impl CreateApiKeyRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_api_key_create_dto(body)?;
        Ok(Self { body })
    }
}
static DELETE_API_KEY_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "deleteApiKey.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static DELETE_API_KEY_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&DELETE_API_KEY_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DeleteApiKeyParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl DeleteApiKeyParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&DELETE_API_KEY_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_API_KEY_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getApiKey.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_API_KEY_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_API_KEY_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetApiKeyParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetApiKeyParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_API_KEY_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static UPDATE_API_KEY_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "updateApiKey.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static UPDATE_API_KEY_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&UPDATE_API_KEY_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UpdateApiKeyParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl UpdateApiKeyParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&UPDATE_API_KEY_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateApiKeyRequest {
    pub params: UpdateApiKeyParams,
    pub body: ApiKeyUpdateDto,
}
impl UpdateApiKeyRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_api_key_update_dto(body)?;
        let params = UpdateApiKeyParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static ROTATE_API_KEY_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "rotateApiKey.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static ROTATE_API_KEY_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&ROTATE_API_KEY_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct RotateApiKeyParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl RotateApiKeyParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&ROTATE_API_KEY_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static SEARCH_ASSET_FILES_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "searchAssetFiles.query",
    fields: &[
        crate::zod::Field {
            name: "assetId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "type",
            node: crate::zod::Node::Ref(&super::bodies::ASSET_FILE_TYPE),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isEdited",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isProgressive",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isTransparent",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static SEARCH_ASSET_FILES_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&SEARCH_ASSET_FILES_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SearchAssetFilesParams {
    #[serde(rename = "assetId")]
    pub asset_id: ::uuid::Uuid,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<AssetFileType>,
    #[serde(rename = "isEdited", default, skip_serializing_if = "Option::is_none")]
    pub is_edited: Option<bool>,
    #[serde(
        rename = "isProgressive",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_progressive: Option<bool>,
    #[serde(
        rename = "isTransparent",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_transparent: Option<bool>,
}
impl SearchAssetFilesParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&SEARCH_ASSET_FILES_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static DELETE_ASSET_FILE_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "deleteAssetFile.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static DELETE_ASSET_FILE_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&DELETE_ASSET_FILE_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DeleteAssetFileParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl DeleteAssetFileParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&DELETE_ASSET_FILE_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_ASSET_FILE_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getAssetFile.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_ASSET_FILE_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_ASSET_FILE_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetAssetFileParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetAssetFileParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_ASSET_FILE_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static DOWNLOAD_ASSET_FILE_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "downloadAssetFile.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static DOWNLOAD_ASSET_FILE_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&DOWNLOAD_ASSET_FILE_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DownloadAssetFileParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl DownloadAssetFileParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&DOWNLOAD_ASSET_FILE_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct DeleteAssetsRequest {
    pub body: AssetBulkDeleteDto,
}
impl DeleteAssetsRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_asset_bulk_delete_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateAssetsRequest {
    pub body: AssetBulkUpdateDto,
}
impl UpdateAssetsRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_asset_bulk_update_dto(body)?;
        Ok(Self { body })
    }
}
static UPLOAD_ASSET_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: None,
    headers: None,
    passthrough: &["key", "slug"],
    order: &[],
};
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UploadAssetParams {
    #[serde(rename = "key", default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(rename = "slug", default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}
impl UploadAssetParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&UPLOAD_ASSET_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct CheckBulkUploadRequest {
    pub body: AssetBulkUploadCheckDto,
}
impl CheckBulkUploadRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_asset_bulk_upload_check_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct CopyAssetRequest {
    pub body: AssetCopyDto,
}
impl CopyAssetRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_asset_copy_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct RunAssetJobsRequest {
    pub body: AssetJobsDto,
}
impl RunAssetJobsRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_asset_jobs_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct DeleteBulkAssetMetadataRequest {
    pub body: AssetMetadataBulkDeleteDto,
}
impl DeleteBulkAssetMetadataRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_asset_metadata_bulk_delete_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateBulkAssetMetadataRequest {
    pub body: AssetMetadataBulkUpsertDto,
}
impl UpdateBulkAssetMetadataRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_asset_metadata_bulk_upsert_dto(body)?;
        Ok(Self { body })
    }
}
static GET_ASSET_STATISTICS_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getAssetStatistics.query",
    fields: &[
        crate::zod::Field {
            name: "visibility",
            node: crate::zod::Node::Ref(&super::bodies::ASSET_VISIBILITY),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isFavorite",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isTrashed",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_ASSET_STATISTICS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&GET_ASSET_STATISTICS_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetAssetStatisticsParams {
    #[serde(
        rename = "visibility",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub visibility: Option<AssetVisibility>,
    #[serde(
        rename = "isFavorite",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_favorite: Option<bool>,
    #[serde(rename = "isTrashed", default, skip_serializing_if = "Option::is_none")]
    pub is_trashed: Option<bool>,
}
impl GetAssetStatisticsParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_ASSET_STATISTICS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_ASSET_INFO_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getAssetInfo.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_ASSET_INFO_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_ASSET_INFO_PATH),
    query: None,
    headers: None,
    passthrough: &["key", "slug"],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetAssetInfoParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
    #[serde(rename = "key", default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(rename = "slug", default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}
impl GetAssetInfoParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_ASSET_INFO_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static UPDATE_ASSET_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "updateAsset.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static UPDATE_ASSET_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&UPDATE_ASSET_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UpdateAssetParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl UpdateAssetParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&UPDATE_ASSET_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateAssetRequest {
    pub params: UpdateAssetParams,
    pub body: UpdateAssetDto,
}
impl UpdateAssetRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_update_asset_dto(body)?;
        let params = UpdateAssetParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static REMOVE_ASSET_EDITS_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "removeAssetEdits.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static REMOVE_ASSET_EDITS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&REMOVE_ASSET_EDITS_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct RemoveAssetEditsParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl RemoveAssetEditsParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&REMOVE_ASSET_EDITS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_ASSET_EDITS_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getAssetEdits.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_ASSET_EDITS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_ASSET_EDITS_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetAssetEditsParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetAssetEditsParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_ASSET_EDITS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static EDIT_ASSET_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "editAsset.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static EDIT_ASSET_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&EDIT_ASSET_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct EditAssetParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl EditAssetParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&EDIT_ASSET_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct EditAssetRequest {
    pub params: EditAssetParams,
    pub body: AssetEditsCreateDto,
}
impl EditAssetRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_asset_edits_create_dto(body)?;
        let params = EditAssetParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static GET_ASSET_METADATA_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getAssetMetadata.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_ASSET_METADATA_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_ASSET_METADATA_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetAssetMetadataParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetAssetMetadataParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_ASSET_METADATA_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static UPDATE_ASSET_METADATA_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "updateAssetMetadata.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static UPDATE_ASSET_METADATA_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&UPDATE_ASSET_METADATA_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UpdateAssetMetadataParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl UpdateAssetMetadataParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&UPDATE_ASSET_METADATA_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateAssetMetadataRequest {
    pub params: UpdateAssetMetadataParams,
    pub body: AssetMetadataUpsertDto,
}
impl UpdateAssetMetadataRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_asset_metadata_upsert_dto(body)?;
        let params = UpdateAssetMetadataParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static DELETE_ASSET_METADATA_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "deleteAssetMetadata.path",
    fields: &[
        crate::zod::Field {
            name: "id",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "key",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static DELETE_ASSET_METADATA_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&DELETE_ASSET_METADATA_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DeleteAssetMetadataParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
    #[serde(rename = "key")]
    pub key: String,
}
impl DeleteAssetMetadataParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&DELETE_ASSET_METADATA_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_ASSET_METADATA_BY_KEY_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getAssetMetadataByKey.path",
    fields: &[
        crate::zod::Field {
            name: "id",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "key",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_ASSET_METADATA_BY_KEY_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_ASSET_METADATA_BY_KEY_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetAssetMetadataByKeyParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
    #[serde(rename = "key")]
    pub key: String,
}
impl GetAssetMetadataByKeyParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_ASSET_METADATA_BY_KEY_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_ASSET_OCR_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getAssetOcr.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_ASSET_OCR_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_ASSET_OCR_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetAssetOcrParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetAssetOcrParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_ASSET_OCR_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static DOWNLOAD_ASSET_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "downloadAsset.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static DOWNLOAD_ASSET_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "downloadAsset.query",
    fields: &[crate::zod::Field {
        name: "edited",
        node: crate::zod::Node::StringBool,
        optional: true,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static DOWNLOAD_ASSET_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&DOWNLOAD_ASSET_PATH),
    query: Some(&DOWNLOAD_ASSET_QUERY),
    headers: None,
    passthrough: &["key", "slug"],
    order: &[
        crate::zod::ParamSource::Query,
        crate::zod::ParamSource::Path,
    ],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DownloadAssetParams {
    #[serde(rename = "edited", default, skip_serializing_if = "Option::is_none")]
    pub edited: Option<bool>,
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
    #[serde(rename = "key", default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(rename = "slug", default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}
impl DownloadAssetParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&DOWNLOAD_ASSET_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static VIEW_ASSET_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "viewAsset.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static VIEW_ASSET_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "viewAsset.query",
    fields: &[
        crate::zod::Field {
            name: "size",
            node: crate::zod::Node::Ref(&super::bodies::ASSET_MEDIA_SIZE),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "edited",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static VIEW_ASSET_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&VIEW_ASSET_PATH),
    query: Some(&VIEW_ASSET_QUERY),
    headers: None,
    passthrough: &["key", "slug"],
    order: &[
        crate::zod::ParamSource::Query,
        crate::zod::ParamSource::Path,
    ],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ViewAssetParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
    #[serde(rename = "size", default, skip_serializing_if = "Option::is_none")]
    pub size: Option<AssetMediaSize>,
    #[serde(rename = "edited", default, skip_serializing_if = "Option::is_none")]
    pub edited: Option<bool>,
    #[serde(rename = "key", default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(rename = "slug", default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}
impl ViewAssetParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&VIEW_ASSET_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static PLAY_ASSET_VIDEO_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "playAssetVideo.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static PLAY_ASSET_VIDEO_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&PLAY_ASSET_VIDEO_PATH),
    query: None,
    headers: None,
    passthrough: &["key", "slug"],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct PlayAssetVideoParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
    #[serde(rename = "key", default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(rename = "slug", default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}
impl PlayAssetVideoParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&PLAY_ASSET_VIDEO_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_MAIN_PLAYLIST_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getMainPlaylist.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_MAIN_PLAYLIST_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_MAIN_PLAYLIST_PATH),
    query: None,
    headers: None,
    passthrough: &["key", "slug"],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetMainPlaylistParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
    #[serde(rename = "key", default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(rename = "slug", default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}
impl GetMainPlaylistParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_MAIN_PLAYLIST_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static END_SESSION_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "endSession.path",
    fields: &[
        crate::zod::Field {
            name: "id",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "sessionId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static END_SESSION_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&END_SESSION_PATH),
    query: None,
    headers: None,
    passthrough: &["key", "slug"],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct EndSessionParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
    #[serde(rename = "sessionId")]
    pub session_id: ::uuid::Uuid,
    #[serde(rename = "key", default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(rename = "slug", default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}
impl EndSessionParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&END_SESSION_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_MEDIA_PLAYLIST_HEADERS: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getMediaPlaylist.headers",
    fields: &[crate::zod::Field {
        name: "x-immich-hls-pos",
        node: crate::zod::Node::CoerceNumber(&crate::zod::NumberNode {
            integer: false,
            minimum: Some(0f64),
            maximum: None,
            exclusive_minimum: None,
            exclusive_maximum: None,
        }),
        optional: true,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_MEDIA_PLAYLIST_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getMediaPlaylist.path",
    fields: &[
        crate::zod::Field {
            name: "id",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "sessionId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "variantIndex",
            node: crate::zod::Node::CoerceNumber(&crate::zod::NumberNode {
                integer: true,
                minimum: Some(0f64),
                maximum: Some(9007199254740991f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: false,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_MEDIA_PLAYLIST_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_MEDIA_PLAYLIST_PATH),
    query: None,
    headers: Some(&GET_MEDIA_PLAYLIST_HEADERS),
    passthrough: &["key", "slug"],
    order: &[
        crate::zod::ParamSource::Path,
        crate::zod::ParamSource::Headers,
    ],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetMediaPlaylistParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
    #[serde(rename = "sessionId")]
    pub session_id: ::uuid::Uuid,
    #[serde(rename = "variantIndex")]
    pub variant_index: i64,
    #[serde(
        rename = "x-immich-hls-pos",
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::js::number"
    )]
    pub x_immich_hls_pos: Option<f64>,
    #[serde(rename = "key", default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(rename = "slug", default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}
impl GetMediaPlaylistParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        Self::parse_with_headers(path, query, &[])
    }
    pub fn parse_with_headers(
        path: &[(String, String)],
        query: &[(String, String)],
        headers: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params_with_headers(
            &GET_MEDIA_PLAYLIST_PARAMS,
            path,
            query,
            headers,
        )?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_SEGMENT_HEADERS: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getSegment.headers",
    fields: &[crate::zod::Field {
        name: "x-immich-hls-msn",
        node: crate::zod::Node::CoerceNumber(&crate::zod::NumberNode {
            integer: true,
            minimum: Some(0f64),
            maximum: Some(9007199254740991f64),
            exclusive_minimum: None,
            exclusive_maximum: None,
        }),
        optional: true,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_SEGMENT_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getSegment.path",
    fields: &[
        crate::zod::Field {
            name: "filename",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: Some(&PATTERN_4),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Fixed("Invalid HLS segment filename"),
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "id",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "sessionId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "variantIndex",
            node: crate::zod::Node::CoerceNumber(&crate::zod::NumberNode {
                integer: true,
                minimum: Some(0f64),
                maximum: Some(9007199254740991f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: false,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_SEGMENT_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_SEGMENT_PATH),
    query: None,
    headers: Some(&GET_SEGMENT_HEADERS),
    passthrough: &["key", "slug"],
    order: &[
        crate::zod::ParamSource::Path,
        crate::zod::ParamSource::Headers,
    ],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetSegmentParams {
    #[serde(rename = "filename")]
    pub filename: String,
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
    #[serde(rename = "sessionId")]
    pub session_id: ::uuid::Uuid,
    #[serde(rename = "variantIndex")]
    pub variant_index: i64,
    #[serde(
        rename = "x-immich-hls-msn",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub x_immich_hls_msn: Option<i64>,
    #[serde(rename = "key", default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(rename = "slug", default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}
impl GetSegmentParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        Self::parse_with_headers(path, query, &[])
    }
    pub fn parse_with_headers(
        path: &[(String, String)],
        query: &[(String, String)],
        headers: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value =
            crate::zod::parse_params_with_headers(&GET_SEGMENT_PARAMS, path, query, headers)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct SignUpAdminRequest {
    pub body: SignUpDto,
}
impl SignUpAdminRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_sign_up_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct ChangePasswordRequest {
    pub body: ChangePasswordDto,
}
impl ChangePasswordRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_change_password_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct CreateAuthCodeRequest {
    pub body: AuthCodeCreateDto,
}
impl CreateAuthCodeRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_auth_code_create_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct ExchangeAuthCodeRequest {
    pub body: AuthCodeExchangeDto,
}
impl ExchangeAuthCodeRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_auth_code_exchange_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct LoginRequest {
    pub body: LoginCredentialDto,
}
impl LoginRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_login_credential_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct ResetPinCodeRequest {
    pub body: PinCodeResetDto,
}
impl ResetPinCodeRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_pin_code_reset_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct SetupPinCodeRequest {
    pub body: PinCodeSetupDto,
}
impl SetupPinCodeRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_pin_code_setup_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct ChangePinCodeRequest {
    pub body: PinCodeChangeDto,
}
impl ChangePinCodeRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_pin_code_change_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UnlockAuthSessionRequest {
    pub body: SessionUnlockDto,
}
impl UnlockAuthSessionRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_session_unlock_dto(body)?;
        Ok(Self { body })
    }
}
static DELETE_CLUSTER_GROUP_REQUEST_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "deleteClusterGroupRequest.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static DELETE_CLUSTER_GROUP_REQUEST_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&DELETE_CLUSTER_GROUP_REQUEST_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DeleteClusterGroupRequestParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl DeleteClusterGroupRequestParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&DELETE_CLUSTER_GROUP_REQUEST_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static ACCEPT_CLUSTER_GROUP_REQUEST_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "acceptClusterGroupRequest.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static ACCEPT_CLUSTER_GROUP_REQUEST_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&ACCEPT_CLUSTER_GROUP_REQUEST_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AcceptClusterGroupRequestParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl AcceptClusterGroupRequestParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&ACCEPT_CLUSTER_GROUP_REQUEST_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static LEAVE_CLUSTER_GROUP_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "leaveClusterGroup.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static LEAVE_CLUSTER_GROUP_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&LEAVE_CLUSTER_GROUP_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct LeaveClusterGroupParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl LeaveClusterGroupParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&LEAVE_CLUSTER_GROUP_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static CLUSTER_GROUP_REGENERATE_PEOPLE_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "clusterGroupRegeneratePeople.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static CLUSTER_GROUP_REGENERATE_PEOPLE_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&CLUSTER_GROUP_REGENERATE_PEOPLE_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ClusterGroupRegeneratePeopleParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl ClusterGroupRegeneratePeopleParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&CLUSTER_GROUP_REGENERATE_PEOPLE_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_CLUSTER_GROUP_REQUESTS_FOR_GROUP_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getClusterGroupRequestsForGroup.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_CLUSTER_GROUP_REQUESTS_FOR_GROUP_PARAMS: crate::zod::ParamsSpec =
    crate::zod::ParamsSpec {
        path: Some(&GET_CLUSTER_GROUP_REQUESTS_FOR_GROUP_PATH),
        query: None,
        headers: None,
        passthrough: &[],
        order: &[crate::zod::ParamSource::Path],
    };
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetClusterGroupRequestsForGroupParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetClusterGroupRequestsForGroupParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value =
            crate::zod::parse_params(&GET_CLUSTER_GROUP_REQUESTS_FOR_GROUP_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static CREATE_CLUSTER_GROUP_REQUEST_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "createClusterGroupRequest.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static CREATE_CLUSTER_GROUP_REQUEST_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&CREATE_CLUSTER_GROUP_REQUEST_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct CreateClusterGroupRequestParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl CreateClusterGroupRequestParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&CREATE_CLUSTER_GROUP_REQUEST_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct CreateClusterGroupRequestRequest {
    pub params: CreateClusterGroupRequestParams,
    pub body: ClusterGroupRequestCreateDto,
}
impl CreateClusterGroupRequestRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_cluster_group_request_create_dto(body)?;
        let params = CreateClusterGroupRequestParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static GET_CLUSTER_GROUP_USERS_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getClusterGroupUsers.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_CLUSTER_GROUP_USERS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_CLUSTER_GROUP_USERS_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetClusterGroupUsersParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetClusterGroupUsersParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_CLUSTER_GROUP_USERS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static DOWNLOAD_ARCHIVE_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: None,
    headers: None,
    passthrough: &["key", "slug"],
    order: &[],
};
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DownloadArchiveParams {
    #[serde(rename = "key", default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(rename = "slug", default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}
impl DownloadArchiveParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&DOWNLOAD_ARCHIVE_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct DownloadArchiveRequest {
    pub params: DownloadArchiveParams,
    pub body: DownloadArchiveDto,
}
impl DownloadArchiveRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_download_archive_dto(body)?;
        let params = DownloadArchiveParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static GET_DOWNLOAD_INFO_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: None,
    headers: None,
    passthrough: &["key", "slug"],
    order: &[],
};
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetDownloadInfoParams {
    #[serde(rename = "key", default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(rename = "slug", default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}
impl GetDownloadInfoParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_DOWNLOAD_INFO_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct GetDownloadInfoRequest {
    pub params: GetDownloadInfoParams,
    pub body: DownloadInfoDto,
}
impl GetDownloadInfoRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_download_info_dto(body)?;
        let params = GetDownloadInfoParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct DeleteDuplicatesRequest {
    pub body: BulkIdsDto,
}
impl DeleteDuplicatesRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_bulk_ids_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct ResolveDuplicatesRequest {
    pub body: DuplicateResolveDto,
}
impl ResolveDuplicatesRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_duplicate_resolve_dto(body)?;
        Ok(Self { body })
    }
}
static DELETE_DUPLICATE_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "deleteDuplicate.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static DELETE_DUPLICATE_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&DELETE_DUPLICATE_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DeleteDuplicateParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl DeleteDuplicateParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&DELETE_DUPLICATE_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_FACES_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getFaces.query",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_FACES_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&GET_FACES_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetFacesParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetFacesParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_FACES_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct CreateFaceRequest {
    pub body: AssetFaceCreateDto,
}
impl CreateFaceRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_asset_face_create_dto(body)?;
        Ok(Self { body })
    }
}
static DELETE_FACE_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "deleteFace.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static DELETE_FACE_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&DELETE_FACE_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DeleteFaceParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl DeleteFaceParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&DELETE_FACE_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct DeleteFaceRequest {
    pub params: DeleteFaceParams,
    pub body: AssetFaceDeleteDto,
}
impl DeleteFaceRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_asset_face_delete_dto(body)?;
        let params = DeleteFaceParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static REASSIGN_FACES_BY_ID_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "reassignFacesById.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static REASSIGN_FACES_BY_ID_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&REASSIGN_FACES_BY_ID_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ReassignFacesByIdParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl ReassignFacesByIdParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&REASSIGN_FACES_BY_ID_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct ReassignFacesByIdRequest {
    pub params: ReassignFacesByIdParams,
    pub body: FaceDto,
}
impl ReassignFacesByIdRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_face_dto(body)?;
        let params = ReassignFacesByIdParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct CreateJobRequest {
    pub body: JobCreateDto,
}
impl CreateJobRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_job_create_dto(body)?;
        Ok(Self { body })
    }
}
static RUN_QUEUE_COMMAND_LEGACY_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "runQueueCommandLegacy.path",
    fields: &[crate::zod::Field {
        name: "name",
        node: crate::zod::Node::Ref(&super::bodies::QUEUE_NAME),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static RUN_QUEUE_COMMAND_LEGACY_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&RUN_QUEUE_COMMAND_LEGACY_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct RunQueueCommandLegacyParams {
    #[serde(rename = "name")]
    pub name: QueueName,
}
impl RunQueueCommandLegacyParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&RUN_QUEUE_COMMAND_LEGACY_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct RunQueueCommandLegacyRequest {
    pub params: RunQueueCommandLegacyParams,
    pub body: QueueCommandDto,
}
impl RunQueueCommandLegacyRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_queue_command_dto(body)?;
        let params = RunQueueCommandLegacyParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct CreateLibraryRequest {
    pub body: CreateLibraryDto,
}
impl CreateLibraryRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_create_library_dto(body)?;
        Ok(Self { body })
    }
}
static DELETE_LIBRARY_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "deleteLibrary.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static DELETE_LIBRARY_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&DELETE_LIBRARY_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DeleteLibraryParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl DeleteLibraryParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&DELETE_LIBRARY_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_LIBRARY_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getLibrary.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_LIBRARY_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_LIBRARY_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetLibraryParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetLibraryParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_LIBRARY_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static UPDATE_LIBRARY_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "updateLibrary.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static UPDATE_LIBRARY_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&UPDATE_LIBRARY_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UpdateLibraryParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl UpdateLibraryParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&UPDATE_LIBRARY_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateLibraryRequest {
    pub params: UpdateLibraryParams,
    pub body: UpdateLibraryDto,
}
impl UpdateLibraryRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_update_library_dto(body)?;
        let params = UpdateLibraryParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static SCAN_LIBRARY_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "scanLibrary.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static SCAN_LIBRARY_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&SCAN_LIBRARY_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ScanLibraryParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl ScanLibraryParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&SCAN_LIBRARY_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_LIBRARY_STATISTICS_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getLibraryStatistics.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_LIBRARY_STATISTICS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_LIBRARY_STATISTICS_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetLibraryStatisticsParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetLibraryStatisticsParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_LIBRARY_STATISTICS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static VALIDATE_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "validate.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static VALIDATE_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&VALIDATE_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ValidateParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl ValidateParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&VALIDATE_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct ValidateRequest {
    pub params: ValidateParams,
    pub body: ValidateLibraryDto,
}
impl ValidateRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_validate_library_dto(body)?;
        let params = ValidateParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static GET_MAP_MARKERS_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getMapMarkers.query",
    fields: &[
        crate::zod::Field {
            name: "isArchived",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isFavorite",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "fileCreatedAfter",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::DateTime,
                pattern: Some(&PATTERN_5),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "fileCreatedBefore",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::DateTime,
                pattern: Some(&PATTERN_5),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "withPartners",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "withSharedAlbums",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_MAP_MARKERS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&GET_MAP_MARKERS_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetMapMarkersParams {
    #[serde(
        rename = "isArchived",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_archived: Option<bool>,
    #[serde(
        rename = "isFavorite",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_favorite: Option<bool>,
    #[serde(
        rename = "fileCreatedAfter",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub file_created_after: Option<crate::js::JsDate>,
    #[serde(
        rename = "fileCreatedBefore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub file_created_before: Option<crate::js::JsDate>,
    #[serde(
        rename = "withPartners",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub with_partners: Option<bool>,
    #[serde(
        rename = "withSharedAlbums",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub with_shared_albums: Option<bool>,
}
impl GetMapMarkersParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_MAP_MARKERS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static REVERSE_GEOCODE_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "reverseGeocode.query",
    fields: &[
        crate::zod::Field {
            name: "lat",
            node: crate::zod::Node::CoerceNumber(&crate::zod::NumberNode {
                integer: false,
                minimum: None,
                maximum: None,
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "lon",
            node: crate::zod::Node::CoerceNumber(&crate::zod::NumberNode {
                integer: false,
                minimum: None,
                maximum: None,
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: false,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static REVERSE_GEOCODE_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&REVERSE_GEOCODE_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ReverseGeocodeParams {
    #[serde(rename = "lat", serialize_with = "crate::js::number")]
    pub lat: f64,
    #[serde(rename = "lon", serialize_with = "crate::js::number")]
    pub lon: f64,
}
impl ReverseGeocodeParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&REVERSE_GEOCODE_PARAMS, path, query)?;
        let mut parsed: Self = crate::zod::deserialize(value)?;
        let mut issues = Vec::new();
        crate::refine::params::reverse_geocode(&mut parsed, &mut issues);
        if !issues.is_empty() {
            return Err(issues);
        }
        Ok(parsed)
    }
}
static SEARCH_MEMORIES_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "searchMemories.query",
    fields: &[
        crate::zod::Field {
            name: "id",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "type",
            node: crate::zod::Node::Ref(&super::bodies::MEMORY_TYPE),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "for",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Date,
                pattern: Some(&PATTERN_3),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO date string (YYYY-MM-DD), received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO date string (YYYY-MM-DD), received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isTrashed",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isSaved",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isUpcoming",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "size",
            node: crate::zod::Node::CoerceNumber(&crate::zod::NumberNode {
                integer: true,
                minimum: Some(1f64),
                maximum: Some(9007199254740991f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "page",
            node: crate::zod::Node::CoerceNumber(&crate::zod::NumberNode {
                integer: true,
                minimum: Some(1f64),
                maximum: Some(9007199254740991f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "order",
            node: crate::zod::Node::Ref(&super::bodies::MEMORY_SEARCH_ORDER),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static SEARCH_MEMORIES_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&SEARCH_MEMORIES_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SearchMemoriesParams {
    #[serde(rename = "id", default, skip_serializing_if = "Option::is_none")]
    pub id: Option<::uuid::Uuid>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<MemoryType>,
    #[serde(rename = "for", default, skip_serializing_if = "Option::is_none")]
    pub r#for: Option<String>,
    #[serde(rename = "isTrashed", default, skip_serializing_if = "Option::is_none")]
    pub is_trashed: Option<bool>,
    #[serde(rename = "isSaved", default, skip_serializing_if = "Option::is_none")]
    pub is_saved: Option<bool>,
    #[serde(
        rename = "isUpcoming",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_upcoming: Option<bool>,
    #[serde(rename = "size", default, skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
    #[serde(rename = "page", default, skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(rename = "order", default, skip_serializing_if = "Option::is_none")]
    pub order: Option<MemorySearchOrder>,
}
impl SearchMemoriesParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&SEARCH_MEMORIES_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct CreateMemoryRequest {
    pub body: MemoryCreateDto,
}
impl CreateMemoryRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_memory_create_dto(body)?;
        Ok(Self { body })
    }
}
static MEMORIES_STATISTICS_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "memoriesStatistics.query",
    fields: &[
        crate::zod::Field {
            name: "id",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "type",
            node: crate::zod::Node::Ref(&super::bodies::MEMORY_TYPE),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "for",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Date,
                pattern: Some(&PATTERN_3),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO date string (YYYY-MM-DD), received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO date string (YYYY-MM-DD), received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isTrashed",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isSaved",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isUpcoming",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "size",
            node: crate::zod::Node::CoerceNumber(&crate::zod::NumberNode {
                integer: true,
                minimum: Some(1f64),
                maximum: Some(9007199254740991f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "page",
            node: crate::zod::Node::CoerceNumber(&crate::zod::NumberNode {
                integer: true,
                minimum: Some(1f64),
                maximum: Some(9007199254740991f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "order",
            node: crate::zod::Node::Ref(&super::bodies::MEMORY_SEARCH_ORDER),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static MEMORIES_STATISTICS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&MEMORIES_STATISTICS_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct MemoriesStatisticsParams {
    #[serde(rename = "id", default, skip_serializing_if = "Option::is_none")]
    pub id: Option<::uuid::Uuid>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<MemoryType>,
    #[serde(rename = "for", default, skip_serializing_if = "Option::is_none")]
    pub r#for: Option<String>,
    #[serde(rename = "isTrashed", default, skip_serializing_if = "Option::is_none")]
    pub is_trashed: Option<bool>,
    #[serde(rename = "isSaved", default, skip_serializing_if = "Option::is_none")]
    pub is_saved: Option<bool>,
    #[serde(
        rename = "isUpcoming",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_upcoming: Option<bool>,
    #[serde(rename = "size", default, skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
    #[serde(rename = "page", default, skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(rename = "order", default, skip_serializing_if = "Option::is_none")]
    pub order: Option<MemorySearchOrder>,
}
impl MemoriesStatisticsParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&MEMORIES_STATISTICS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static DELETE_MEMORY_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "deleteMemory.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static DELETE_MEMORY_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&DELETE_MEMORY_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DeleteMemoryParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl DeleteMemoryParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&DELETE_MEMORY_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_MEMORY_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getMemory.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_MEMORY_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_MEMORY_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetMemoryParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetMemoryParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_MEMORY_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static UPDATE_MEMORY_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "updateMemory.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static UPDATE_MEMORY_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&UPDATE_MEMORY_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UpdateMemoryParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl UpdateMemoryParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&UPDATE_MEMORY_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateMemoryRequest {
    pub params: UpdateMemoryParams,
    pub body: MemoryUpdateDto,
}
impl UpdateMemoryRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_memory_update_dto(body)?;
        let params = UpdateMemoryParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static REMOVE_MEMORY_ASSETS_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "removeMemoryAssets.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static REMOVE_MEMORY_ASSETS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&REMOVE_MEMORY_ASSETS_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct RemoveMemoryAssetsParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl RemoveMemoryAssetsParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&REMOVE_MEMORY_ASSETS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct RemoveMemoryAssetsRequest {
    pub params: RemoveMemoryAssetsParams,
    pub body: BulkIdsDto,
}
impl RemoveMemoryAssetsRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let params = RemoveMemoryAssetsParams::parse(path, query)?;
        let body = super::bodies::parse_bulk_ids_dto(body)?;
        Ok(Self { params, body })
    }
}
static ADD_MEMORY_ASSETS_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "addMemoryAssets.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static ADD_MEMORY_ASSETS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&ADD_MEMORY_ASSETS_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AddMemoryAssetsParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl AddMemoryAssetsParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&ADD_MEMORY_ASSETS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct AddMemoryAssetsRequest {
    pub params: AddMemoryAssetsParams,
    pub body: BulkIdsDto,
}
impl AddMemoryAssetsRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_bulk_ids_dto(body)?;
        let params = AddMemoryAssetsParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct DeleteNotificationsRequest {
    pub body: NotificationDeleteAllDto,
}
impl DeleteNotificationsRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_notification_delete_all_dto(body)?;
        Ok(Self { body })
    }
}
static GET_NOTIFICATIONS_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getNotifications.query",
    fields: &[
        crate::zod::Field {
            name: "id",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "level",
            node: crate::zod::Node::Ref(&super::bodies::NOTIFICATION_LEVEL),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "type",
            node: crate::zod::Node::Ref(&super::bodies::NOTIFICATION_TYPE),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "unread",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_NOTIFICATIONS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&GET_NOTIFICATIONS_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetNotificationsParams {
    #[serde(rename = "id", default, skip_serializing_if = "Option::is_none")]
    pub id: Option<::uuid::Uuid>,
    #[serde(rename = "level", default, skip_serializing_if = "Option::is_none")]
    pub level: Option<NotificationLevel>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<NotificationType>,
    #[serde(rename = "unread", default, skip_serializing_if = "Option::is_none")]
    pub unread: Option<bool>,
}
impl GetNotificationsParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_NOTIFICATIONS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateNotificationsRequest {
    pub body: NotificationUpdateAllDto,
}
impl UpdateNotificationsRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_notification_update_all_dto(body)?;
        Ok(Self { body })
    }
}
static DELETE_NOTIFICATION_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "deleteNotification.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static DELETE_NOTIFICATION_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&DELETE_NOTIFICATION_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DeleteNotificationParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl DeleteNotificationParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&DELETE_NOTIFICATION_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_NOTIFICATION_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getNotification.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_NOTIFICATION_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_NOTIFICATION_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetNotificationParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetNotificationParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_NOTIFICATION_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static UPDATE_NOTIFICATION_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "updateNotification.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static UPDATE_NOTIFICATION_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&UPDATE_NOTIFICATION_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UpdateNotificationParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl UpdateNotificationParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&UPDATE_NOTIFICATION_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateNotificationRequest {
    pub params: UpdateNotificationParams,
    pub body: NotificationUpdateDto,
}
impl UpdateNotificationRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_notification_update_dto(body)?;
        let params = UpdateNotificationParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct StartOAuthRequest {
    pub body: OAuthConfigDto,
}
impl StartOAuthRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_o_auth_config_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct LogoutOAuthRequest {
    pub body: OAuthBackchannelLogoutDto,
}
impl LogoutOAuthRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_o_auth_backchannel_logout_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct FinishOAuthRequest {
    pub body: OAuthCallbackDto,
}
impl FinishOAuthRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_o_auth_callback_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct LinkOAuthAccountRequest {
    pub body: OAuthCallbackDto,
}
impl LinkOAuthAccountRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_o_auth_callback_dto(body)?;
        Ok(Self { body })
    }
}
static GET_PARTNERS_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getPartners.query",
    fields: &[crate::zod::Field {
        name: "direction",
        node: crate::zod::Node::Ref(&super::bodies::PARTNER_DIRECTION),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_PARTNERS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&GET_PARTNERS_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetPartnersParams {
    #[serde(rename = "direction")]
    pub direction: PartnerDirection,
}
impl GetPartnersParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_PARTNERS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct CreatePartnerRequest {
    pub body: PartnerCreateDto,
}
impl CreatePartnerRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_partner_create_dto(body)?;
        Ok(Self { body })
    }
}
static REMOVE_PARTNER_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "removePartner.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static REMOVE_PARTNER_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&REMOVE_PARTNER_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct RemovePartnerParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl RemovePartnerParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&REMOVE_PARTNER_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static UPDATE_PARTNER_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "updatePartner.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static UPDATE_PARTNER_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&UPDATE_PARTNER_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UpdatePartnerParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl UpdatePartnerParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&UPDATE_PARTNER_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatePartnerRequest {
    pub params: UpdatePartnerParams,
    pub body: PartnerUpdateDto,
}
impl UpdatePartnerRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_partner_update_dto(body)?;
        let params = UpdatePartnerParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static SEARCH_PASSKEYS_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "searchPasskeys.query",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: true,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static SEARCH_PASSKEYS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&SEARCH_PASSKEYS_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SearchPasskeysParams {
    #[serde(rename = "id", default, skip_serializing_if = "Option::is_none")]
    pub id: Option<::uuid::Uuid>,
}
impl SearchPasskeysParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&SEARCH_PASSKEYS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct FinishAuthenticationRequest {
    pub body: PasskeyAuthenticationFinishDto,
}
impl FinishAuthenticationRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_passkey_authentication_finish_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct FinishRegistrationRequest {
    pub body: PasskeyRegistrationFinishDto,
}
impl FinishRegistrationRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_passkey_registration_finish_dto(body)?;
        Ok(Self { body })
    }
}
static DELETE_PASSKEY_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "deletePasskey.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static DELETE_PASSKEY_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&DELETE_PASSKEY_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DeletePasskeyParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl DeletePasskeyParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&DELETE_PASSKEY_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_PASSKEY_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getPasskey.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_PASSKEY_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_PASSKEY_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetPasskeyParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetPasskeyParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_PASSKEY_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static UPDATE_PASSKEY_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "updatePasskey.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static UPDATE_PASSKEY_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&UPDATE_PASSKEY_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UpdatePasskeyParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl UpdatePasskeyParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&UPDATE_PASSKEY_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatePasskeyRequest {
    pub params: UpdatePasskeyParams,
    pub body: PasskeyUpdateDto,
}
impl UpdatePasskeyRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_passkey_update_dto(body)?;
        let params = UpdatePasskeyParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct DeletePeopleRequest {
    pub body: PeopleDeleteDto,
}
impl DeletePeopleRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_people_delete_dto(body)?;
        Ok(Self { body })
    }
}
static GET_ALL_PEOPLE_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getAllPeople.query",
    fields: &[
        crate::zod::Field {
            name: "withHidden",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "closestPersonId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "closestAssetId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "page",
            node: crate::zod::Node::CoerceNumber(&crate::zod::NumberNode {
                integer: true,
                minimum: Some(1f64),
                maximum: Some(9007199254740991f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: true,
            default: Some("1"),
            check: None,
        },
        crate::zod::Field {
            name: "size",
            node: crate::zod::Node::CoerceNumber(&crate::zod::NumberNode {
                integer: true,
                minimum: Some(1f64),
                maximum: Some(1000f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: true,
            default: Some("500"),
            check: None,
        },
        crate::zod::Field {
            name: "sharedById",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_6),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "sharedWithId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_6),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isFavorite",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isHidden",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "name",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_ALL_PEOPLE_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&GET_ALL_PEOPLE_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetAllPeopleParams {
    #[serde(
        rename = "withHidden",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub with_hidden: Option<bool>,
    #[serde(
        rename = "closestPersonId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub closest_person_id: Option<::uuid::Uuid>,
    #[serde(
        rename = "closestAssetId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub closest_asset_id: Option<::uuid::Uuid>,
    #[serde(rename = "page")]
    pub page: i64,
    #[serde(rename = "size")]
    pub size: i64,
    #[serde(
        rename = "sharedById",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub shared_by_id: Option<::uuid::Uuid>,
    #[serde(
        rename = "sharedWithId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub shared_with_id: Option<::uuid::Uuid>,
    #[serde(
        rename = "isFavorite",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_favorite: Option<bool>,
    #[serde(rename = "isHidden", default, skip_serializing_if = "Option::is_none")]
    pub is_hidden: Option<bool>,
    #[serde(rename = "name", default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}
impl GetAllPeopleParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_ALL_PEOPLE_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct CreatePersonRequest {
    pub body: PersonCreateDto,
}
impl CreatePersonRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_person_create_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatePeopleRequest {
    pub body: PeopleUpdateDto,
}
impl UpdatePeopleRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_people_update_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct MergePeopleRequest {
    pub body: MergePersonDto,
}
impl MergePeopleRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_merge_person_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct RemoveUsersFromPeopleRequest {
    pub body: PersonUsersDeleteDto,
}
impl RemoveUsersFromPeopleRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_person_users_delete_dto(body)?;
        Ok(Self { body })
    }
}
static GET_USERS_FOR_PEOPLE_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getUsersForPeople.query",
    fields: &[
        crate::zod::Field {
            name: "personId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_6),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "direction",
            node: crate::zod::Node::Ref(&super::bodies::SHARING_DIRECTION),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "sharedById",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_6),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "sharedWithId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_6),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "role",
            node: crate::zod::Node::Ref(&super::bodies::PERSON_USER_ROLE),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_USERS_FOR_PEOPLE_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&GET_USERS_FOR_PEOPLE_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetUsersForPeopleParams {
    #[serde(rename = "personId", default, skip_serializing_if = "Option::is_none")]
    pub person_id: Option<::uuid::Uuid>,
    #[serde(rename = "direction", default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<SharingDirection>,
    #[serde(
        rename = "sharedById",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub shared_by_id: Option<::uuid::Uuid>,
    #[serde(
        rename = "sharedWithId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub shared_with_id: Option<::uuid::Uuid>,
    #[serde(rename = "role", default, skip_serializing_if = "Option::is_none")]
    pub role: Option<PersonUserRole>,
}
impl GetUsersForPeopleParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_USERS_FOR_PEOPLE_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpsertPeopleUsersRequest {
    pub body: PeopleUsersUpsertDto,
}
impl UpsertPeopleUsersRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_people_users_upsert_dto(body)?;
        Ok(Self { body })
    }
}
static DELETE_PERSON_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "deletePerson.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static DELETE_PERSON_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&DELETE_PERSON_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DeletePersonParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl DeletePersonParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&DELETE_PERSON_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct DeletePersonRequest {
    pub params: DeletePersonParams,
    pub body: PersonDeleteDto,
}
impl DeletePersonRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_person_delete_dto(body)?;
        let params = DeletePersonParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static GET_PERSON_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getPerson.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_PERSON_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_PERSON_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetPersonParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetPersonParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_PERSON_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static UPDATE_PERSON_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "updatePerson.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static UPDATE_PERSON_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&UPDATE_PERSON_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UpdatePersonParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl UpdatePersonParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&UPDATE_PERSON_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatePersonRequest {
    pub params: UpdatePersonParams,
    pub body: PersonUpdateDto,
}
impl UpdatePersonRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_person_update_dto(body)?;
        let params = UpdatePersonParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static MERGE_PERSON_LEGACY_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "mergePersonLegacy.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static MERGE_PERSON_LEGACY_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&MERGE_PERSON_LEGACY_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct MergePersonLegacyParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl MergePersonLegacyParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&MERGE_PERSON_LEGACY_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct MergePersonLegacyRequest {
    pub params: MergePersonLegacyParams,
    pub body: MergePersonDto,
}
impl MergePersonLegacyRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_merge_person_dto(body)?;
        let params = MergePersonLegacyParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static REASSIGN_FACES_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "reassignFaces.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static REASSIGN_FACES_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&REASSIGN_FACES_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ReassignFacesParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl ReassignFacesParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&REASSIGN_FACES_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct ReassignFacesRequest {
    pub params: ReassignFacesParams,
    pub body: AssetFaceUpdateDto,
}
impl ReassignFacesRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_asset_face_update_dto(body)?;
        let params = ReassignFacesParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static GET_PERSON_STATISTICS_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getPersonStatistics.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_PERSON_STATISTICS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_PERSON_STATISTICS_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetPersonStatisticsParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetPersonStatisticsParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_PERSON_STATISTICS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_PERSON_THUMBNAIL_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getPersonThumbnail.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_PERSON_THUMBNAIL_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_PERSON_THUMBNAIL_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetPersonThumbnailParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetPersonThumbnailParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_PERSON_THUMBNAIL_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static SEARCH_PLUGINS_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "searchPlugins.query",
    fields: &[
        crate::zod::Field {
            name: "id",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "enabled",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "name",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "version",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "title",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "description",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static SEARCH_PLUGINS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&SEARCH_PLUGINS_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SearchPluginsParams {
    #[serde(rename = "id", default, skip_serializing_if = "Option::is_none")]
    pub id: Option<::uuid::Uuid>,
    #[serde(rename = "enabled", default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(rename = "name", default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(rename = "version", default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(rename = "title", default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(
        rename = "description",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<String>,
}
impl SearchPluginsParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&SEARCH_PLUGINS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static SEARCH_PLUGIN_METHODS_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "searchPluginMethods.query",
    fields: &[
        crate::zod::Field {
            name: "id",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "enabled",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "name",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "title",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "description",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "type",
            node: crate::zod::Node::Ref(&super::bodies::WORKFLOW_TYPE),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "trigger",
            node: crate::zod::Node::Ref(&super::bodies::WORKFLOW_TRIGGER),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "pluginName",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "pluginVersion",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static SEARCH_PLUGIN_METHODS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&SEARCH_PLUGIN_METHODS_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SearchPluginMethodsParams {
    #[serde(rename = "id", default, skip_serializing_if = "Option::is_none")]
    pub id: Option<::uuid::Uuid>,
    #[serde(rename = "enabled", default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(rename = "name", default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(rename = "title", default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(
        rename = "description",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<String>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<WorkflowType>,
    #[serde(rename = "trigger", default, skip_serializing_if = "Option::is_none")]
    pub trigger: Option<WorkflowTrigger>,
    #[serde(
        rename = "pluginName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub plugin_name: Option<String>,
    #[serde(
        rename = "pluginVersion",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub plugin_version: Option<String>,
}
impl SearchPluginMethodsParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&SEARCH_PLUGIN_METHODS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_PLUGIN_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getPlugin.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_PLUGIN_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_PLUGIN_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetPluginParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetPluginParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_PLUGIN_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_QUEUE_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getQueue.path",
    fields: &[crate::zod::Field {
        name: "name",
        node: crate::zod::Node::Ref(&super::bodies::QUEUE_NAME),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_QUEUE_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_QUEUE_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetQueueParams {
    #[serde(rename = "name")]
    pub name: QueueName,
}
impl GetQueueParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_QUEUE_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static UPDATE_QUEUE_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "updateQueue.path",
    fields: &[crate::zod::Field {
        name: "name",
        node: crate::zod::Node::Ref(&super::bodies::QUEUE_NAME),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static UPDATE_QUEUE_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&UPDATE_QUEUE_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UpdateQueueParams {
    #[serde(rename = "name")]
    pub name: QueueName,
}
impl UpdateQueueParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&UPDATE_QUEUE_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateQueueRequest {
    pub params: UpdateQueueParams,
    pub body: QueueUpdateDto,
}
impl UpdateQueueRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_queue_update_dto(body)?;
        let params = UpdateQueueParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static EMPTY_QUEUE_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "emptyQueue.path",
    fields: &[crate::zod::Field {
        name: "name",
        node: crate::zod::Node::Ref(&super::bodies::QUEUE_NAME),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static EMPTY_QUEUE_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&EMPTY_QUEUE_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct EmptyQueueParams {
    #[serde(rename = "name")]
    pub name: QueueName,
}
impl EmptyQueueParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&EMPTY_QUEUE_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct EmptyQueueRequest {
    pub params: EmptyQueueParams,
    pub body: QueueDeleteDto,
}
impl EmptyQueueRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_queue_delete_dto(body)?;
        let params = EmptyQueueParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static GET_QUEUE_JOBS_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getQueueJobs.path",
    fields: &[crate::zod::Field {
        name: "name",
        node: crate::zod::Node::Ref(&super::bodies::QUEUE_NAME),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_QUEUE_JOBS_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getQueueJobs.query",
    fields: &[crate::zod::Field {
        name: "status",
        node: crate::zod::Node::CommaSplit(&crate::zod::ArrayNode {
            items: crate::zod::Node::Ref(&super::bodies::QUEUE_JOB_STATUS),
            min_items: None,
            max_items: None,
        }),
        optional: true,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_QUEUE_JOBS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_QUEUE_JOBS_PATH),
    query: Some(&GET_QUEUE_JOBS_QUERY),
    headers: None,
    passthrough: &[],
    order: &[
        crate::zod::ParamSource::Query,
        crate::zod::ParamSource::Path,
    ],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetQueueJobsParams {
    #[serde(rename = "name")]
    pub name: QueueName,
    #[serde(rename = "status", default, skip_serializing_if = "Option::is_none")]
    pub status: Option<Vec<QueueJobStatus>>,
}
impl GetQueueJobsParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_QUEUE_JOBS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static SEARCH_LARGE_ASSETS_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "searchLargeAssets.query",
    fields: &[
        crate::zod::Field {
            name: "libraryId",
            node: crate::zod::Node::Nullable(&crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            })),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "type",
            node: crate::zod::Node::Ref(&super::bodies::ASSET_TYPE_ENUM),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isEncoded",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isFavorite",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isMotion",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isOffline",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "visibility",
            node: crate::zod::Node::Ref(&super::bodies::ASSET_VISIBILITY),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "createdBefore",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::DateTime,
                pattern: Some(&PATTERN_5),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "createdAfter",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::DateTime,
                pattern: Some(&PATTERN_5),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "updatedBefore",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::DateTime,
                pattern: Some(&PATTERN_5),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "updatedAfter",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::DateTime,
                pattern: Some(&PATTERN_5),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "trashedBefore",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::DateTime,
                pattern: Some(&PATTERN_5),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "trashedAfter",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::DateTime,
                pattern: Some(&PATTERN_5),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "takenBefore",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::DateTime,
                pattern: Some(&PATTERN_5),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "takenAfter",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::DateTime,
                pattern: Some(&PATTERN_5),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "city",
            node: crate::zod::Node::Nullable(&crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            })),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "state",
            node: crate::zod::Node::Nullable(&crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            })),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "country",
            node: crate::zod::Node::Nullable(&crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            })),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "make",
            node: crate::zod::Node::Nullable(&crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            })),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "model",
            node: crate::zod::Node::Nullable(&crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            })),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "lensModel",
            node: crate::zod::Node::Nullable(&crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            })),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isNotInAlbum",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "personIds",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                min_items: None,
                max_items: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "tagIds",
            node: crate::zod::Node::Nullable(&crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                min_items: None,
                max_items: None,
            })),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "albumIds",
            node: crate::zod::Node::Array(&crate::zod::ArrayNode {
                items: crate::zod::Node::String(&crate::zod::StringNode {
                    format: crate::zod::StringFormat::Uuid,
                    pattern: Some(&PATTERN_0),
                    min_length: None,
                    max_length: None,
                    type_message: crate::zod::Message::Default,
                    format_message: crate::zod::Message::Default,
                }),
                min_items: None,
                max_items: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "rating",
            node: crate::zod::Node::Nullable(&crate::zod::Node::Number(&crate::zod::NumberNode {
                integer: true,
                minimum: Some(1f64),
                maximum: Some(5f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            })),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "ocr",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "withDeleted",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "withExif",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "size",
            node: crate::zod::Node::CoerceNumber(&crate::zod::NumberNode {
                integer: true,
                minimum: Some(1f64),
                maximum: Some(1000f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: true,
            default: Some("250"),
            check: None,
        },
        crate::zod::Field {
            name: "minFileSize",
            node: crate::zod::Node::CoerceNumber(&crate::zod::NumberNode {
                integer: true,
                minimum: Some(0f64),
                maximum: Some(9007199254740991f64),
                exclusive_minimum: None,
                exclusive_maximum: None,
            }),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static SEARCH_LARGE_ASSETS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&SEARCH_LARGE_ASSETS_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SearchLargeAssetsParams {
    #[serde(rename = "libraryId", default, skip_serializing_if = "Option::is_none")]
    pub library_id: Option<Option<::uuid::Uuid>>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<AssetTypeEnum>,
    #[serde(rename = "isEncoded", default, skip_serializing_if = "Option::is_none")]
    pub is_encoded: Option<bool>,
    #[serde(
        rename = "isFavorite",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_favorite: Option<bool>,
    #[serde(rename = "isMotion", default, skip_serializing_if = "Option::is_none")]
    pub is_motion: Option<bool>,
    #[serde(rename = "isOffline", default, skip_serializing_if = "Option::is_none")]
    pub is_offline: Option<bool>,
    #[serde(
        rename = "visibility",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub visibility: Option<AssetVisibility>,
    #[serde(
        rename = "createdBefore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub created_before: Option<crate::js::JsDate>,
    #[serde(
        rename = "createdAfter",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub created_after: Option<crate::js::JsDate>,
    #[serde(
        rename = "updatedBefore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub updated_before: Option<crate::js::JsDate>,
    #[serde(
        rename = "updatedAfter",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub updated_after: Option<crate::js::JsDate>,
    #[serde(
        rename = "trashedBefore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub trashed_before: Option<crate::js::JsDate>,
    #[serde(
        rename = "trashedAfter",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub trashed_after: Option<crate::js::JsDate>,
    #[serde(
        rename = "takenBefore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub taken_before: Option<crate::js::JsDate>,
    #[serde(
        rename = "takenAfter",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub taken_after: Option<crate::js::JsDate>,
    #[serde(rename = "city", default, skip_serializing_if = "Option::is_none")]
    pub city: Option<Option<String>>,
    #[serde(rename = "state", default, skip_serializing_if = "Option::is_none")]
    pub state: Option<Option<String>>,
    #[serde(rename = "country", default, skip_serializing_if = "Option::is_none")]
    pub country: Option<Option<String>>,
    #[serde(rename = "make", default, skip_serializing_if = "Option::is_none")]
    pub make: Option<Option<String>>,
    #[serde(rename = "model", default, skip_serializing_if = "Option::is_none")]
    pub model: Option<Option<String>>,
    #[serde(rename = "lensModel", default, skip_serializing_if = "Option::is_none")]
    pub lens_model: Option<Option<String>>,
    #[serde(
        rename = "isNotInAlbum",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_not_in_album: Option<bool>,
    #[serde(rename = "personIds", default, skip_serializing_if = "Option::is_none")]
    pub person_ids: Option<Vec<::uuid::Uuid>>,
    #[serde(rename = "tagIds", default, skip_serializing_if = "Option::is_none")]
    pub tag_ids: Option<Option<Vec<::uuid::Uuid>>>,
    #[serde(rename = "albumIds", default, skip_serializing_if = "Option::is_none")]
    pub album_ids: Option<Vec<::uuid::Uuid>>,
    #[serde(rename = "rating", default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<Option<i64>>,
    #[serde(rename = "ocr", default, skip_serializing_if = "Option::is_none")]
    pub ocr: Option<String>,
    #[serde(
        rename = "withDeleted",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub with_deleted: Option<bool>,
    #[serde(rename = "withExif", default, skip_serializing_if = "Option::is_none")]
    pub with_exif: Option<bool>,
    #[serde(rename = "size")]
    pub size: i64,
    #[serde(
        rename = "minFileSize",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub min_file_size: Option<i64>,
}
impl SearchLargeAssetsParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&SEARCH_LARGE_ASSETS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static SEARCH_ASSETS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: None,
    headers: None,
    passthrough: &["key", "slug"],
    order: &[],
};
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SearchAssetsParams {
    #[serde(rename = "key", default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(rename = "slug", default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}
impl SearchAssetsParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&SEARCH_ASSETS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct SearchAssetsRequest {
    pub params: SearchAssetsParams,
    pub body: MetadataSearchDto,
}
impl SearchAssetsRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_metadata_search_dto(body)?;
        let params = SearchAssetsParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static SEARCH_PERSON_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "searchPerson.query",
    fields: &[
        crate::zod::Field {
            name: "name",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "withHidden",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static SEARCH_PERSON_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&SEARCH_PERSON_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SearchPersonParams {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(
        rename = "withHidden",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub with_hidden: Option<bool>,
}
impl SearchPersonParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&SEARCH_PERSON_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static SEARCH_PLACES_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "searchPlaces.query",
    fields: &[crate::zod::Field {
        name: "name",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::None,
            pattern: None,
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static SEARCH_PLACES_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&SEARCH_PLACES_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SearchPlacesParams {
    #[serde(rename = "name")]
    pub name: String,
}
impl SearchPlacesParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&SEARCH_PLACES_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct SearchRandomRequest {
    pub body: RandomSearchDto,
}
impl SearchRandomRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_random_search_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct SearchSmartRequest {
    pub body: SmartSearchDto,
}
impl SearchSmartRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_smart_search_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct SearchAssetStatisticsRequest {
    pub body: StatisticsSearchDto,
}
impl SearchAssetStatisticsRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_statistics_search_dto(body)?;
        Ok(Self { body })
    }
}
static GET_SEARCH_SUGGESTIONS_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getSearchSuggestions.query",
    fields: &[
        crate::zod::Field {
            name: "type",
            node: crate::zod::Node::Ref(&super::bodies::SEARCH_SUGGESTION_TYPE),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "country",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "state",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "make",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "model",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "lensModel",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "includeNull",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_SEARCH_SUGGESTIONS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&GET_SEARCH_SUGGESTIONS_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetSearchSuggestionsParams {
    #[serde(rename = "type")]
    pub r#type: SearchSuggestionType,
    #[serde(rename = "country", default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    #[serde(rename = "state", default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(rename = "make", default, skip_serializing_if = "Option::is_none")]
    pub make: Option<String>,
    #[serde(rename = "model", default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(rename = "lensModel", default, skip_serializing_if = "Option::is_none")]
    pub lens_model: Option<String>,
    #[serde(
        rename = "includeNull",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub include_null: Option<bool>,
}
impl GetSearchSuggestionsParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_SEARCH_SUGGESTIONS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct SetServerLicenseRequest {
    pub body: LicenseKeyDto,
}
impl SetServerLicenseRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_license_key_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct CreateSessionRequest {
    pub body: SessionCreateDto,
}
impl CreateSessionRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_session_create_dto(body)?;
        Ok(Self { body })
    }
}
static DELETE_SESSION_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "deleteSession.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static DELETE_SESSION_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&DELETE_SESSION_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DeleteSessionParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl DeleteSessionParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&DELETE_SESSION_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static UPDATE_SESSION_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "updateSession.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static UPDATE_SESSION_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&UPDATE_SESSION_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UpdateSessionParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl UpdateSessionParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&UPDATE_SESSION_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateSessionRequest {
    pub params: UpdateSessionParams,
    pub body: SessionUpdateDto,
}
impl UpdateSessionRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_session_update_dto(body)?;
        let params = UpdateSessionParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static LOCK_SESSION_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "lockSession.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static LOCK_SESSION_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&LOCK_SESSION_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct LockSessionParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl LockSessionParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&LOCK_SESSION_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_ALL_SHARED_LINKS_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getAllSharedLinks.query",
    fields: &[
        crate::zod::Field {
            name: "albumId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "id",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_ALL_SHARED_LINKS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&GET_ALL_SHARED_LINKS_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetAllSharedLinksParams {
    #[serde(rename = "albumId", default, skip_serializing_if = "Option::is_none")]
    pub album_id: Option<::uuid::Uuid>,
    #[serde(rename = "id", default, skip_serializing_if = "Option::is_none")]
    pub id: Option<::uuid::Uuid>,
}
impl GetAllSharedLinksParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_ALL_SHARED_LINKS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct CreateSharedLinkRequest {
    pub body: SharedLinkCreateDto,
}
impl CreateSharedLinkRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_shared_link_create_dto(body)?;
        Ok(Self { body })
    }
}
static SHARED_LINK_LOGIN_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: None,
    headers: None,
    passthrough: &["key", "slug"],
    order: &[],
};
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SharedLinkLoginParams {
    #[serde(rename = "key", default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(rename = "slug", default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}
impl SharedLinkLoginParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&SHARED_LINK_LOGIN_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct SharedLinkLoginRequest {
    pub params: SharedLinkLoginParams,
    pub body: SharedLinkLoginDto,
}
impl SharedLinkLoginRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_shared_link_login_dto(body)?;
        let params = SharedLinkLoginParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static GET_MY_SHARED_LINK_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: None,
    headers: None,
    passthrough: &["key", "slug"],
    order: &[],
};
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetMySharedLinkParams {
    #[serde(rename = "key", default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(rename = "slug", default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}
impl GetMySharedLinkParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_MY_SHARED_LINK_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static REMOVE_SHARED_LINK_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "removeSharedLink.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static REMOVE_SHARED_LINK_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&REMOVE_SHARED_LINK_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct RemoveSharedLinkParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl RemoveSharedLinkParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&REMOVE_SHARED_LINK_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_SHARED_LINK_BY_ID_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getSharedLinkById.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_SHARED_LINK_BY_ID_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_SHARED_LINK_BY_ID_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetSharedLinkByIdParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetSharedLinkByIdParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_SHARED_LINK_BY_ID_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static UPDATE_SHARED_LINK_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "updateSharedLink.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static UPDATE_SHARED_LINK_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&UPDATE_SHARED_LINK_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UpdateSharedLinkParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl UpdateSharedLinkParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&UPDATE_SHARED_LINK_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateSharedLinkRequest {
    pub params: UpdateSharedLinkParams,
    pub body: SharedLinkEditDto,
}
impl UpdateSharedLinkRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_shared_link_edit_dto(body)?;
        let params = UpdateSharedLinkParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static REMOVE_SHARED_LINK_ASSETS_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "removeSharedLinkAssets.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static REMOVE_SHARED_LINK_ASSETS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&REMOVE_SHARED_LINK_ASSETS_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct RemoveSharedLinkAssetsParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl RemoveSharedLinkAssetsParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&REMOVE_SHARED_LINK_ASSETS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct RemoveSharedLinkAssetsRequest {
    pub params: RemoveSharedLinkAssetsParams,
    pub body: AssetIdsDto,
}
impl RemoveSharedLinkAssetsRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_asset_ids_dto(body)?;
        let params = RemoveSharedLinkAssetsParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static ADD_SHARED_LINK_ASSETS_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "addSharedLinkAssets.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static ADD_SHARED_LINK_ASSETS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&ADD_SHARED_LINK_ASSETS_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct AddSharedLinkAssetsParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl AddSharedLinkAssetsParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&ADD_SHARED_LINK_ASSETS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct AddSharedLinkAssetsRequest {
    pub params: AddSharedLinkAssetsParams,
    pub body: AssetIdsDto,
}
impl AddSharedLinkAssetsRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_asset_ids_dto(body)?;
        let params = AddSharedLinkAssetsParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct DeleteStacksRequest {
    pub body: BulkIdsDto,
}
impl DeleteStacksRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_bulk_ids_dto(body)?;
        Ok(Self { body })
    }
}
static SEARCH_STACKS_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "searchStacks.query",
    fields: &[crate::zod::Field {
        name: "primaryAssetId",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: true,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static SEARCH_STACKS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&SEARCH_STACKS_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SearchStacksParams {
    #[serde(
        rename = "primaryAssetId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub primary_asset_id: Option<::uuid::Uuid>,
}
impl SearchStacksParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&SEARCH_STACKS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct CreateStackRequest {
    pub body: StackCreateDto,
}
impl CreateStackRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_stack_create_dto(body)?;
        Ok(Self { body })
    }
}
static DELETE_STACK_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "deleteStack.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static DELETE_STACK_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&DELETE_STACK_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DeleteStackParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl DeleteStackParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&DELETE_STACK_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_STACK_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getStack.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_STACK_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_STACK_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetStackParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetStackParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_STACK_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static UPDATE_STACK_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "updateStack.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static UPDATE_STACK_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&UPDATE_STACK_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UpdateStackParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl UpdateStackParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&UPDATE_STACK_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateStackRequest {
    pub params: UpdateStackParams,
    pub body: StackUpdateDto,
}
impl UpdateStackRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_stack_update_dto(body)?;
        let params = UpdateStackParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static REMOVE_ASSET_FROM_STACK_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "removeAssetFromStack.path",
    fields: &[
        crate::zod::Field {
            name: "assetId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "id",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static REMOVE_ASSET_FROM_STACK_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&REMOVE_ASSET_FROM_STACK_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct RemoveAssetFromStackParams {
    #[serde(rename = "assetId")]
    pub asset_id: ::uuid::Uuid,
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl RemoveAssetFromStackParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&REMOVE_ASSET_FROM_STACK_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct DeleteSyncAckRequest {
    pub body: SyncAckDeleteDto,
}
impl DeleteSyncAckRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_sync_ack_delete_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct SendSyncAckRequest {
    pub body: SyncAckSetDto,
}
impl SendSyncAckRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_sync_ack_set_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct GetSyncStreamRequest {
    pub body: SyncStreamDto,
}
impl GetSyncStreamRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_sync_stream_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateConfigRequest {
    pub body: AdminConfigDto,
}
impl UpdateConfigRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_admin_config_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateAdminOnboardingRequest {
    pub body: AdminOnboardingUpdateDto,
}
impl UpdateAdminOnboardingRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_admin_onboarding_update_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct CreateTagRequest {
    pub body: TagCreateDto,
}
impl CreateTagRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_tag_create_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpsertTagsRequest {
    pub body: TagUpsertDto,
}
impl UpsertTagsRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_tag_upsert_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct BulkUntagAssetsRequest {
    pub body: TagBulkAssetsDto,
}
impl BulkUntagAssetsRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_tag_bulk_assets_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct BulkTagAssetsRequest {
    pub body: TagBulkAssetsDto,
}
impl BulkTagAssetsRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_tag_bulk_assets_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct QueryTagsForAssetsRequest {
    pub body: TagsForAssetsDto,
}
impl QueryTagsForAssetsRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_tags_for_assets_dto(body)?;
        Ok(Self { body })
    }
}
static DELETE_TAG_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "deleteTag.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static DELETE_TAG_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&DELETE_TAG_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DeleteTagParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl DeleteTagParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&DELETE_TAG_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_TAG_BY_ID_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getTagById.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_TAG_BY_ID_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_TAG_BY_ID_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetTagByIdParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetTagByIdParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_TAG_BY_ID_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static UPDATE_TAG_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "updateTag.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static UPDATE_TAG_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&UPDATE_TAG_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UpdateTagParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl UpdateTagParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&UPDATE_TAG_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateTagRequest {
    pub params: UpdateTagParams,
    pub body: TagUpdateDto,
}
impl UpdateTagRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_tag_update_dto(body)?;
        let params = UpdateTagParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static UNTAG_ASSETS_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "untagAssets.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static UNTAG_ASSETS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&UNTAG_ASSETS_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UntagAssetsParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl UntagAssetsParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&UNTAG_ASSETS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UntagAssetsRequest {
    pub params: UntagAssetsParams,
    pub body: BulkIdsDto,
}
impl UntagAssetsRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let params = UntagAssetsParams::parse(path, query)?;
        let body = super::bodies::parse_bulk_ids_dto(body)?;
        Ok(Self { params, body })
    }
}
static TAG_ASSETS_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "tagAssets.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static TAG_ASSETS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&TAG_ASSETS_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct TagAssetsParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl TagAssetsParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&TAG_ASSETS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct TagAssetsRequest {
    pub params: TagAssetsParams,
    pub body: BulkIdsDto,
}
impl TagAssetsRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_bulk_ids_dto(body)?;
        let params = TagAssetsParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static GET_TIME_BUCKET_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getTimeBucket.query",
    fields: &[
        crate::zod::Field {
            name: "userId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "albumId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "personId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "tagId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isFavorite",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isTrashed",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "withStacked",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "withPartners",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "order",
            node: crate::zod::Node::Ref(&super::bodies::ASSET_ORDER),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "orderBy",
            node: crate::zod::Node::Ref(&super::bodies::ASSET_ORDER_BY),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "visibility",
            node: crate::zod::Node::Ref(&super::bodies::ASSET_VISIBILITY),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "withCoordinates",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "hasCoordinates",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "bbox",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "timeBucket",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: false,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_TIME_BUCKET_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&GET_TIME_BUCKET_QUERY),
    headers: None,
    passthrough: &["key", "slug"],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetTimeBucketParams {
    #[serde(rename = "userId", default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<::uuid::Uuid>,
    #[serde(rename = "albumId", default, skip_serializing_if = "Option::is_none")]
    pub album_id: Option<::uuid::Uuid>,
    #[serde(rename = "personId", default, skip_serializing_if = "Option::is_none")]
    pub person_id: Option<::uuid::Uuid>,
    #[serde(rename = "tagId", default, skip_serializing_if = "Option::is_none")]
    pub tag_id: Option<::uuid::Uuid>,
    #[serde(
        rename = "isFavorite",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_favorite: Option<bool>,
    #[serde(rename = "isTrashed", default, skip_serializing_if = "Option::is_none")]
    pub is_trashed: Option<bool>,
    #[serde(
        rename = "withStacked",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub with_stacked: Option<bool>,
    #[serde(
        rename = "withPartners",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub with_partners: Option<bool>,
    #[serde(rename = "order", default, skip_serializing_if = "Option::is_none")]
    pub order: Option<AssetOrder>,
    #[serde(rename = "orderBy", default, skip_serializing_if = "Option::is_none")]
    pub order_by: Option<AssetOrderBy>,
    #[serde(
        rename = "visibility",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub visibility: Option<AssetVisibility>,
    #[serde(
        rename = "withCoordinates",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub with_coordinates: Option<bool>,
    #[serde(
        rename = "hasCoordinates",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub has_coordinates: Option<bool>,
    #[serde(rename = "bbox", default, skip_serializing_if = "Option::is_none")]
    pub bbox: Option<String>,
    #[serde(rename = "timeBucket")]
    pub time_bucket: String,
    #[serde(rename = "key", default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(rename = "slug", default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}
impl GetTimeBucketParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_TIME_BUCKET_PARAMS, path, query)?;
        let mut parsed: Self = crate::zod::deserialize(value)?;
        let mut issues = Vec::new();
        crate::refine::params::get_time_bucket(&mut parsed, &mut issues);
        if !issues.is_empty() {
            return Err(issues);
        }
        Ok(parsed)
    }
}
static GET_TIME_BUCKETS_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getTimeBuckets.query",
    fields: &[
        crate::zod::Field {
            name: "userId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "albumId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "personId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "tagId",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isFavorite",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "isTrashed",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "withStacked",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "withPartners",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "order",
            node: crate::zod::Node::Ref(&super::bodies::ASSET_ORDER),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "orderBy",
            node: crate::zod::Node::Ref(&super::bodies::ASSET_ORDER_BY),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "visibility",
            node: crate::zod::Node::Ref(&super::bodies::ASSET_VISIBILITY),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "withCoordinates",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "hasCoordinates",
            node: crate::zod::Node::StringBool,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "bbox",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_TIME_BUCKETS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&GET_TIME_BUCKETS_QUERY),
    headers: None,
    passthrough: &["key", "slug"],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetTimeBucketsParams {
    #[serde(rename = "userId", default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<::uuid::Uuid>,
    #[serde(rename = "albumId", default, skip_serializing_if = "Option::is_none")]
    pub album_id: Option<::uuid::Uuid>,
    #[serde(rename = "personId", default, skip_serializing_if = "Option::is_none")]
    pub person_id: Option<::uuid::Uuid>,
    #[serde(rename = "tagId", default, skip_serializing_if = "Option::is_none")]
    pub tag_id: Option<::uuid::Uuid>,
    #[serde(
        rename = "isFavorite",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_favorite: Option<bool>,
    #[serde(rename = "isTrashed", default, skip_serializing_if = "Option::is_none")]
    pub is_trashed: Option<bool>,
    #[serde(
        rename = "withStacked",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub with_stacked: Option<bool>,
    #[serde(
        rename = "withPartners",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub with_partners: Option<bool>,
    #[serde(rename = "order", default, skip_serializing_if = "Option::is_none")]
    pub order: Option<AssetOrder>,
    #[serde(rename = "orderBy", default, skip_serializing_if = "Option::is_none")]
    pub order_by: Option<AssetOrderBy>,
    #[serde(
        rename = "visibility",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub visibility: Option<AssetVisibility>,
    #[serde(
        rename = "withCoordinates",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub with_coordinates: Option<bool>,
    #[serde(
        rename = "hasCoordinates",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub has_coordinates: Option<bool>,
    #[serde(rename = "bbox", default, skip_serializing_if = "Option::is_none")]
    pub bbox: Option<String>,
    #[serde(rename = "key", default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(rename = "slug", default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}
impl GetTimeBucketsParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_TIME_BUCKETS_PARAMS, path, query)?;
        let mut parsed: Self = crate::zod::deserialize(value)?;
        let mut issues = Vec::new();
        crate::refine::params::get_time_buckets(&mut parsed, &mut issues);
        if !issues.is_empty() {
            return Err(issues);
        }
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct RestoreAssetsRequest {
    pub body: BulkIdsDto,
}
impl RestoreAssetsRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_bulk_ids_dto(body)?;
        Ok(Self { body })
    }
}
static START_UPLOAD_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: None,
    headers: None,
    passthrough: &["key", "slug"],
    order: &[],
};
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct StartUploadParams {
    #[serde(rename = "key", default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(rename = "slug", default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}
impl StartUploadParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&START_UPLOAD_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static CANCEL_UPLOAD_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "cancelUpload.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static CANCEL_UPLOAD_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&CANCEL_UPLOAD_PATH),
    query: None,
    headers: None,
    passthrough: &["key", "slug"],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct CancelUploadParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
    #[serde(rename = "key", default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(rename = "slug", default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}
impl CancelUploadParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&CANCEL_UPLOAD_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_UPLOAD_STATUS_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getUploadStatus.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_UPLOAD_STATUS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_UPLOAD_STATUS_PATH),
    query: None,
    headers: None,
    passthrough: &["key", "slug"],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetUploadStatusParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
    #[serde(rename = "key", default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(rename = "slug", default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}
impl GetUploadStatusParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_UPLOAD_STATUS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static RESUME_UPLOAD_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "resumeUpload.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static RESUME_UPLOAD_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&RESUME_UPLOAD_PATH),
    query: None,
    headers: None,
    passthrough: &["key", "slug"],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct ResumeUploadParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
    #[serde(rename = "key", default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(rename = "slug", default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}
impl ResumeUploadParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&RESUME_UPLOAD_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static UPLOAD_SIDECAR_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "uploadSidecar.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static UPLOAD_SIDECAR_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&UPLOAD_SIDECAR_PATH),
    query: None,
    headers: None,
    passthrough: &["key", "slug"],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UploadSidecarParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
    #[serde(rename = "key", default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(rename = "slug", default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}
impl UploadSidecarParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&UPLOAD_SIDECAR_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateMyUserRequest {
    pub body: UserUpdateMeDto,
}
impl UpdateMyUserRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_user_update_me_dto(body)?;
        Ok(Self { body })
    }
}
static GET_MY_CALENDAR_HEATMAP_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getMyCalendarHeatmap.query",
    fields: &[
        crate::zod::Field {
            name: "from",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Date,
                pattern: Some(&PATTERN_3),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO date string (YYYY-MM-DD), received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO date string (YYYY-MM-DD), received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "to",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Date,
                pattern: Some(&PATTERN_3),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO date string (YYYY-MM-DD), received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO date string (YYYY-MM-DD), received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "type",
            node: crate::zod::Node::Ref(&super::bodies::CALENDAR_HEATMAP_TYPE),
            optional: true,
            default: Some("\"Upload\""),
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_MY_CALENDAR_HEATMAP_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&GET_MY_CALENDAR_HEATMAP_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetMyCalendarHeatmapParams {
    #[serde(rename = "from", default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(rename = "to", default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    #[serde(rename = "type")]
    pub r#type: CalendarHeatmapType,
}
impl GetMyCalendarHeatmapParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_MY_CALENDAR_HEATMAP_PARAMS, path, query)?;
        let mut parsed: Self = crate::zod::deserialize(value)?;
        let mut issues = Vec::new();
        crate::refine::params::get_my_calendar_heatmap(&mut parsed, &mut issues);
        if !issues.is_empty() {
            return Err(issues);
        }
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct SetUserLicenseRequest {
    pub body: LicenseKeyDto,
}
impl SetUserLicenseRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_license_key_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct SetUserOnboardingRequest {
    pub body: OnboardingDto,
}
impl SetUserOnboardingRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_onboarding_dto(body)?;
        Ok(Self { body })
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateMyPreferencesRequest {
    pub body: UserPreferencesUpdateDto,
}
impl UpdateMyPreferencesRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_user_preferences_update_dto(body)?;
        Ok(Self { body })
    }
}
static GET_USER_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getUser.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_USER_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_USER_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetUserParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetUserParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_USER_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_PROFILE_IMAGE_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getProfileImage.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_PROFILE_IMAGE_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_PROFILE_IMAGE_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetProfileImageParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetProfileImageParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_PROFILE_IMAGE_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_ASSETS_BY_ORIGINAL_PATH_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getAssetsByOriginalPath.query",
    fields: &[crate::zod::Field {
        name: "path",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::None,
            pattern: None,
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: true,
        default: Some("\"\""),
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_ASSETS_BY_ORIGINAL_PATH_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&GET_ASSETS_BY_ORIGINAL_PATH_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetAssetsByOriginalPathParams {
    #[serde(rename = "path")]
    pub path: String,
}
impl GetAssetsByOriginalPathParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_ASSETS_BY_ORIGINAL_PATH_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static SEARCH_WORKFLOWS_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "searchWorkflows.query",
    fields: &[
        crate::zod::Field {
            name: "id",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::Uuid,
                pattern: Some(&PATTERN_0),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "trigger",
            node: crate::zod::Node::Ref(&super::bodies::WORKFLOW_TRIGGER),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "name",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "description",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::None,
                pattern: None,
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Default,
                format_message: crate::zod::Message::Default,
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "enabled",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "logging",
            node: crate::zod::Node::Boolean,
            optional: true,
            default: None,
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static SEARCH_WORKFLOWS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: None,
    query: Some(&SEARCH_WORKFLOWS_QUERY),
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Query],
};
#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct SearchWorkflowsParams {
    #[serde(rename = "id", default, skip_serializing_if = "Option::is_none")]
    pub id: Option<::uuid::Uuid>,
    #[serde(rename = "trigger", default, skip_serializing_if = "Option::is_none")]
    pub trigger: Option<WorkflowTrigger>,
    #[serde(rename = "name", default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(
        rename = "description",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<String>,
    #[serde(rename = "enabled", default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(rename = "logging", default, skip_serializing_if = "Option::is_none")]
    pub logging: Option<bool>,
}
impl SearchWorkflowsParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&SEARCH_WORKFLOWS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct CreateWorkflowRequest {
    pub body: WorkflowCreateDto,
}
impl CreateWorkflowRequest {
    pub fn parse(
        _path: &[(String, String)],
        _query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_workflow_create_dto(body)?;
        Ok(Self { body })
    }
}
static DELETE_WORKFLOW_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "deleteWorkflow.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static DELETE_WORKFLOW_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&DELETE_WORKFLOW_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct DeleteWorkflowParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl DeleteWorkflowParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&DELETE_WORKFLOW_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_WORKFLOW_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getWorkflow.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_WORKFLOW_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_WORKFLOW_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetWorkflowParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetWorkflowParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_WORKFLOW_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static UPDATE_WORKFLOW_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "updateWorkflow.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static UPDATE_WORKFLOW_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&UPDATE_WORKFLOW_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct UpdateWorkflowParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl UpdateWorkflowParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&UPDATE_WORKFLOW_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateWorkflowRequest {
    pub params: UpdateWorkflowParams,
    pub body: WorkflowUpdateDto,
}
impl UpdateWorkflowRequest {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
        body: Option<&::serde_json::Value>,
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let body = super::bodies::parse_workflow_update_dto(body)?;
        let params = UpdateWorkflowParams::parse(path, query)?;
        Ok(Self { params, body })
    }
}
static GET_WORKFLOW_LOGS_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getWorkflowLogs.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_WORKFLOW_LOGS_QUERY: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getWorkflowLogs.query",
    fields: &[
        crate::zod::Field {
            name: "result",
            node: crate::zod::Node::Ref(&super::bodies::WORKFLOW_RESULT),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "before",
            node: crate::zod::Node::String(&crate::zod::StringNode {
                format: crate::zod::StringFormat::DateTime,
                pattern: Some(&PATTERN_5),
                min_length: None,
                max_length: None,
                type_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
                format_message: crate::zod::Message::Typeof(
                    "Invalid input: expected ISO 8601 datetime string, received ",
                ),
            }),
            optional: true,
            default: None,
            check: None,
        },
        crate::zod::Field {
            name: "limit",
            node: crate::zod::Node::CoerceNumber(&crate::zod::NumberNode {
                integer: true,
                minimum: None,
                maximum: Some(9007199254740991f64),
                exclusive_minimum: Some(0f64),
                exclusive_maximum: None,
            }),
            optional: true,
            default: Some("50"),
            check: None,
        },
    ],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_WORKFLOW_LOGS_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_WORKFLOW_LOGS_PATH),
    query: Some(&GET_WORKFLOW_LOGS_QUERY),
    headers: None,
    passthrough: &[],
    order: &[
        crate::zod::ParamSource::Query,
        crate::zod::ParamSource::Path,
    ],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetWorkflowLogsParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
    #[serde(rename = "result", default, skip_serializing_if = "Option::is_none")]
    pub result: Option<WorkflowResult>,
    #[serde(rename = "before", default, skip_serializing_if = "Option::is_none")]
    pub before: Option<crate::js::JsDate>,
    #[serde(rename = "limit")]
    pub limit: i64,
}
impl GetWorkflowLogsParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_WORKFLOW_LOGS_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
static GET_WORKFLOW_FOR_SHARE_PATH: crate::zod::ObjectNode = crate::zod::ObjectNode {
    name: "getWorkflowForShare.path",
    fields: &[crate::zod::Field {
        name: "id",
        node: crate::zod::Node::String(&crate::zod::StringNode {
            format: crate::zod::StringFormat::Uuid,
            pattern: Some(&PATTERN_0),
            min_length: None,
            max_length: None,
            type_message: crate::zod::Message::Default,
            format_message: crate::zod::Message::Default,
        }),
        optional: false,
        default: None,
        check: None,
    }],
    unknown: crate::zod::Unknown::Strip,
    refine: None,
};
static GET_WORKFLOW_FOR_SHARE_PARAMS: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
    path: Some(&GET_WORKFLOW_FOR_SHARE_PATH),
    query: None,
    headers: None,
    passthrough: &[],
    order: &[crate::zod::ParamSource::Path],
};
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
pub struct GetWorkflowForShareParams {
    #[serde(rename = "id")]
    pub id: ::uuid::Uuid,
}
impl GetWorkflowForShareParams {
    pub fn parse(
        path: &[(String, String)],
        query: &[(String, String)],
    ) -> Result<Self, Vec<crate::ValidationIssue>> {
        let value = crate::zod::parse_params(&GET_WORKFLOW_FOR_SHARE_PARAMS, path, query)?;
        let parsed: Self = crate::zod::deserialize(value)?;
        Ok(parsed)
    }
}
pub fn validate_request(
    operation: crate::generated::ops::OperationId,
    path: &[(String, String)],
    query: &[(String, String)],
    body: Option<&::serde_json::Value>,
) -> Result<(), Vec<crate::ValidationIssue>> {
    let _ = (path, query, body);
    #[allow(unreachable_patterns)]
    match operation {
        crate::generated::ops::OperationId::GetActivities => {
            GetActivitiesParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::CreateActivity => {
            CreateActivityRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::GetActivityStatistics => {
            GetActivityStatisticsParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::DeleteActivity => {
            DeleteActivityParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdateAdminConfig => {
            UpdateAdminConfigRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::PreviewStorageTemplate => {
            PreviewStorageTemplateRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::DeleteDatabaseBackup => {
            DeleteDatabaseBackupRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::DownloadDatabaseBackup => {
            DownloadDatabaseBackupParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetIntegrityReport => {
            GetIntegrityReportParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::DeleteIntegrityReport => {
            DeleteIntegrityReportParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetIntegrityReportFile => {
            GetIntegrityReportFileParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetIntegrityReportCsv => {
            GetIntegrityReportCsvParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::SetMaintenanceMode => {
            SetMaintenanceModeRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::MaintenanceLogin => {
            MaintenanceLoginRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::CreateNotification => {
            CreateNotificationRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::GetNotificationTemplateAdmin => {
            GetNotificationTemplateAdminRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::PreviewNotificationTemplateAdmin => {
            PreviewNotificationTemplateAdminRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::SendTestAppriseAdmin => {
            SendTestAppriseAdminRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::SendTestEmailAdmin => {
            SendTestEmailAdminRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::SearchUsersAdmin => {
            SearchUsersAdminParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::CreateUserAdmin => {
            CreateUserAdminRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::DeleteUserAdmin => {
            DeleteUserAdminRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::GetUserAdmin => {
            GetUserAdminParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdateUserAdmin => {
            UpdateUserAdminRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::GetUserCalendarHeatmapAdmin => {
            GetUserCalendarHeatmapAdminParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetUserPreferencesAdmin => {
            GetUserPreferencesAdminParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdateUserPreferencesAdmin => {
            UpdateUserPreferencesAdminRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::RestoreUserAdmin => {
            RestoreUserAdminParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetUserSessionsAdmin => {
            GetUserSessionsAdminParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetUserStatisticsAdmin => {
            GetUserStatisticsAdminParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetAllAlbums => {
            GetAllAlbumsParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::CreateAlbum => {
            CreateAlbumRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::AddAssetsToAlbums => {
            AddAssetsToAlbumsRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::DeleteAlbum => {
            DeleteAlbumParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetAlbumInfo => {
            GetAlbumInfoParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdateAlbumInfo => {
            UpdateAlbumInfoRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::RemoveAssetFromAlbum => {
            RemoveAssetFromAlbumRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::AddAssetsToAlbum => {
            AddAssetsToAlbumRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::GetAlbumContributions => {
            GetAlbumContributionsParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetAlbumMapMarkers => {
            GetAlbumMapMarkersParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::RemoveUserFromAlbum => {
            RemoveUserFromAlbumParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdateAlbumUser => {
            UpdateAlbumUserRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::AddUsersToAlbum => {
            AddUsersToAlbumRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::CreateApiKey => {
            CreateApiKeyRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::DeleteApiKey => {
            DeleteApiKeyParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetApiKey => {
            GetApiKeyParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdateApiKey => {
            UpdateApiKeyRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::RotateApiKey => {
            RotateApiKeyParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::SearchAssetFiles => {
            SearchAssetFilesParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::DeleteAssetFile => {
            DeleteAssetFileParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetAssetFile => {
            GetAssetFileParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::DownloadAssetFile => {
            DownloadAssetFileParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::DeleteAssets => {
            DeleteAssetsRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdateAssets => {
            UpdateAssetsRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::UploadAsset => {
            UploadAssetParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::CheckBulkUpload => {
            CheckBulkUploadRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::CopyAsset => {
            CopyAssetRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::RunAssetJobs => {
            RunAssetJobsRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::DeleteBulkAssetMetadata => {
            DeleteBulkAssetMetadataRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdateBulkAssetMetadata => {
            UpdateBulkAssetMetadataRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::GetAssetStatistics => {
            GetAssetStatisticsParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetAssetInfo => {
            GetAssetInfoParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdateAsset => {
            UpdateAssetRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::RemoveAssetEdits => {
            RemoveAssetEditsParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetAssetEdits => {
            GetAssetEditsParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::EditAsset => {
            EditAssetRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::GetAssetMetadata => {
            GetAssetMetadataParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdateAssetMetadata => {
            UpdateAssetMetadataRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::DeleteAssetMetadata => {
            DeleteAssetMetadataParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetAssetMetadataByKey => {
            GetAssetMetadataByKeyParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetAssetOcr => {
            GetAssetOcrParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::DownloadAsset => {
            DownloadAssetParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::ViewAsset => {
            ViewAssetParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::PlayAssetVideo => {
            PlayAssetVideoParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetMainPlaylist => {
            GetMainPlaylistParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::EndSession => {
            EndSessionParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetMediaPlaylist => {
            GetMediaPlaylistParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetSegment => {
            GetSegmentParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::SignUpAdmin => {
            SignUpAdminRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::ChangePassword => {
            ChangePasswordRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::CreateAuthCode => {
            CreateAuthCodeRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::ExchangeAuthCode => {
            ExchangeAuthCodeRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::Login => {
            LoginRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::ResetPinCode => {
            ResetPinCodeRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::SetupPinCode => {
            SetupPinCodeRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::ChangePinCode => {
            ChangePinCodeRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::UnlockAuthSession => {
            UnlockAuthSessionRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::DeleteClusterGroupRequest => {
            DeleteClusterGroupRequestParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::AcceptClusterGroupRequest => {
            AcceptClusterGroupRequestParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::LeaveClusterGroup => {
            LeaveClusterGroupParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::ClusterGroupRegeneratePeople => {
            ClusterGroupRegeneratePeopleParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetClusterGroupRequestsForGroup => {
            GetClusterGroupRequestsForGroupParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::CreateClusterGroupRequest => {
            CreateClusterGroupRequestRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::GetClusterGroupUsers => {
            GetClusterGroupUsersParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::DownloadArchive => {
            DownloadArchiveRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::GetDownloadInfo => {
            GetDownloadInfoRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::DeleteDuplicates => {
            DeleteDuplicatesRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::ResolveDuplicates => {
            ResolveDuplicatesRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::DeleteDuplicate => {
            DeleteDuplicateParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetFaces => {
            GetFacesParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::CreateFace => {
            CreateFaceRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::DeleteFace => {
            DeleteFaceRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::ReassignFacesById => {
            ReassignFacesByIdRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::CreateJob => {
            CreateJobRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::RunQueueCommandLegacy => {
            RunQueueCommandLegacyRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::CreateLibrary => {
            CreateLibraryRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::DeleteLibrary => {
            DeleteLibraryParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetLibrary => {
            GetLibraryParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdateLibrary => {
            UpdateLibraryRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::ScanLibrary => {
            ScanLibraryParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetLibraryStatistics => {
            GetLibraryStatisticsParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::Validate => {
            ValidateRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::GetMapMarkers => {
            GetMapMarkersParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::ReverseGeocode => {
            ReverseGeocodeParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::SearchMemories => {
            SearchMemoriesParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::CreateMemory => {
            CreateMemoryRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::MemoriesStatistics => {
            MemoriesStatisticsParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::DeleteMemory => {
            DeleteMemoryParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetMemory => {
            GetMemoryParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdateMemory => {
            UpdateMemoryRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::RemoveMemoryAssets => {
            RemoveMemoryAssetsRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::AddMemoryAssets => {
            AddMemoryAssetsRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::DeleteNotifications => {
            DeleteNotificationsRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::GetNotifications => {
            GetNotificationsParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdateNotifications => {
            UpdateNotificationsRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::DeleteNotification => {
            DeleteNotificationParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetNotification => {
            GetNotificationParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdateNotification => {
            UpdateNotificationRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::StartOAuth => {
            StartOAuthRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::LogoutOAuth => {
            LogoutOAuthRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::FinishOAuth => {
            FinishOAuthRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::LinkOAuthAccount => {
            LinkOAuthAccountRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::GetPartners => {
            GetPartnersParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::CreatePartner => {
            CreatePartnerRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::RemovePartner => {
            RemovePartnerParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdatePartner => {
            UpdatePartnerRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::SearchPasskeys => {
            SearchPasskeysParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::FinishAuthentication => {
            FinishAuthenticationRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::FinishRegistration => {
            FinishRegistrationRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::DeletePasskey => {
            DeletePasskeyParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetPasskey => {
            GetPasskeyParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdatePasskey => {
            UpdatePasskeyRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::DeletePeople => {
            DeletePeopleRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::GetAllPeople => {
            GetAllPeopleParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::CreatePerson => {
            CreatePersonRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdatePeople => {
            UpdatePeopleRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::MergePeople => {
            MergePeopleRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::RemoveUsersFromPeople => {
            RemoveUsersFromPeopleRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::GetUsersForPeople => {
            GetUsersForPeopleParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::UpsertPeopleUsers => {
            UpsertPeopleUsersRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::DeletePerson => {
            DeletePersonRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::GetPerson => {
            GetPersonParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdatePerson => {
            UpdatePersonRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::MergePersonLegacy => {
            MergePersonLegacyRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::ReassignFaces => {
            ReassignFacesRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::GetPersonStatistics => {
            GetPersonStatisticsParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetPersonThumbnail => {
            GetPersonThumbnailParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::SearchPlugins => {
            SearchPluginsParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::SearchPluginMethods => {
            SearchPluginMethodsParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetPlugin => {
            GetPluginParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetQueue => {
            GetQueueParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdateQueue => {
            UpdateQueueRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::EmptyQueue => {
            EmptyQueueRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::GetQueueJobs => {
            GetQueueJobsParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::SearchLargeAssets => {
            SearchLargeAssetsParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::SearchAssets => {
            SearchAssetsRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::SearchPerson => {
            SearchPersonParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::SearchPlaces => {
            SearchPlacesParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::SearchRandom => {
            SearchRandomRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::SearchSmart => {
            SearchSmartRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::SearchAssetStatistics => {
            SearchAssetStatisticsRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::GetSearchSuggestions => {
            GetSearchSuggestionsParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::SetServerLicense => {
            SetServerLicenseRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::CreateSession => {
            CreateSessionRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::DeleteSession => {
            DeleteSessionParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdateSession => {
            UpdateSessionRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::LockSession => {
            LockSessionParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetAllSharedLinks => {
            GetAllSharedLinksParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::CreateSharedLink => {
            CreateSharedLinkRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::SharedLinkLogin => {
            SharedLinkLoginRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::GetMySharedLink => {
            GetMySharedLinkParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::RemoveSharedLink => {
            RemoveSharedLinkParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetSharedLinkById => {
            GetSharedLinkByIdParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdateSharedLink => {
            UpdateSharedLinkRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::RemoveSharedLinkAssets => {
            RemoveSharedLinkAssetsRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::AddSharedLinkAssets => {
            AddSharedLinkAssetsRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::DeleteStacks => {
            DeleteStacksRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::SearchStacks => {
            SearchStacksParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::CreateStack => {
            CreateStackRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::DeleteStack => {
            DeleteStackParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetStack => {
            GetStackParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdateStack => {
            UpdateStackRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::RemoveAssetFromStack => {
            RemoveAssetFromStackParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::DeleteSyncAck => {
            DeleteSyncAckRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::SendSyncAck => {
            SendSyncAckRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::GetSyncStream => {
            GetSyncStreamRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdateConfig => {
            UpdateConfigRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdateAdminOnboarding => {
            UpdateAdminOnboardingRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::CreateTag => {
            CreateTagRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::UpsertTags => {
            UpsertTagsRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::BulkUntagAssets => {
            BulkUntagAssetsRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::BulkTagAssets => {
            BulkTagAssetsRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::QueryTagsForAssets => {
            QueryTagsForAssetsRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::DeleteTag => {
            DeleteTagParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetTagById => {
            GetTagByIdParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdateTag => {
            UpdateTagRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::UntagAssets => {
            UntagAssetsRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::TagAssets => {
            TagAssetsRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::GetTimeBucket => {
            GetTimeBucketParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetTimeBuckets => {
            GetTimeBucketsParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::RestoreAssets => {
            RestoreAssetsRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::StartUpload => {
            StartUploadParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::CancelUpload => {
            CancelUploadParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetUploadStatus => {
            GetUploadStatusParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::ResumeUpload => {
            ResumeUploadParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::UploadSidecar => {
            UploadSidecarParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdateMyUser => {
            UpdateMyUserRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::GetMyCalendarHeatmap => {
            GetMyCalendarHeatmapParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::SetUserLicense => {
            SetUserLicenseRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::SetUserOnboarding => {
            SetUserOnboardingRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdateMyPreferences => {
            UpdateMyPreferencesRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::GetUser => {
            GetUserParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetProfileImage => {
            GetProfileImageParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetAssetsByOriginalPath => {
            GetAssetsByOriginalPathParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::SearchWorkflows => {
            SearchWorkflowsParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::CreateWorkflow => {
            CreateWorkflowRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::DeleteWorkflow => {
            DeleteWorkflowParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetWorkflow => {
            GetWorkflowParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::UpdateWorkflow => {
            UpdateWorkflowRequest::parse(path, query, body).map(|_| ())
        }
        crate::generated::ops::OperationId::GetWorkflowLogs => {
            GetWorkflowLogsParams::parse(path, query).map(|_| ())
        }
        crate::generated::ops::OperationId::GetWorkflowForShare => {
            GetWorkflowForShareParams::parse(path, query).map(|_| ())
        }
        _ => Ok(()),
    }
}
