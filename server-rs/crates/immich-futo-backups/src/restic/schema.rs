use serde_json::{Map, Value};

use crate::js;

pub enum Kind {
    Any,
    Date,
    Bool,
    Obj(&'static [Field]),
    Arr(&'static Kind),
    Literal(&'static str),
}

pub struct Field {
    pub key: &'static str,
    pub kind: Kind,
    pub required: bool,
    pub default: Option<fn() -> Value>,
}

const fn opt(key: &'static str, kind: Kind) -> Field {
    Field {
        key,
        kind,
        required: false,
        default: None,
    }
}

const fn req(key: &'static str, kind: Kind) -> Field {
    Field {
        key,
        kind,
        required: true,
        default: None,
    }
}

fn default_false() -> Value {
    Value::Bool(false)
}

const fn defaulted(key: &'static str, kind: Kind, default: fn() -> Value) -> Field {
    Field {
        key,
        kind,
        required: false,
        default: Some(default),
    }
}

pub const BACKUP_STATUS: &[Field] = &[
    req("message_type", Kind::Literal("status")),
    opt("seconds_elapsed", Kind::Any),
    opt("seconds_remaining", Kind::Any),
    req("percent_done", Kind::Any),
    opt("total_files", Kind::Any),
    opt("total_bytes", Kind::Any),
    opt("files_done", Kind::Any),
    opt("bytes_done", Kind::Any),
    opt("error_count", Kind::Any),
    opt("current_files", Kind::Any),
];

pub const BACKUP_VERBOSE: &[Field] = &[
    req("message_type", Kind::Literal("verbose_status")),
    req("action", Kind::Any),
    req("item", Kind::Any),
    req("duration", Kind::Any),
    req("data_size", Kind::Any),
    req("data_size_in_repo", Kind::Any),
    req("metadata_size", Kind::Any),
    req("metadata_size_in_repo", Kind::Any),
    req("total_files", Kind::Any),
];

pub const BACKUP_SUMMARY: &[Field] = &[
    req("message_type", Kind::Literal("summary")),
    defaulted("dry_run", Kind::Bool, default_false),
    req("files_new", Kind::Any),
    req("files_changed", Kind::Any),
    req("files_unmodified", Kind::Any),
    req("dirs_new", Kind::Any),
    req("dirs_changed", Kind::Any),
    req("dirs_unmodified", Kind::Any),
    req("data_blobs", Kind::Any),
    req("tree_blobs", Kind::Any),
    req("data_added", Kind::Any),
    req("data_added_packed", Kind::Any),
    req("total_files_processed", Kind::Any),
    req("total_bytes_processed", Kind::Any),
    req("backup_start", Kind::Date),
    req("backup_end", Kind::Date),
    req("total_duration", Kind::Any),
    opt("snapshot_id", Kind::Any),
];

pub const BACKUP_MESSAGE: &[&[Field]] = &[BACKUP_STATUS, BACKUP_VERBOSE, BACKUP_SUMMARY];

pub const SNAPSHOT_SUMMARY: &[Field] = &[
    req("backup_start", Kind::Date),
    req("backup_end", Kind::Date),
    req("files_new", Kind::Any),
    req("files_changed", Kind::Any),
    req("files_unmodified", Kind::Any),
    req("dirs_new", Kind::Any),
    req("dirs_changed", Kind::Any),
    req("dirs_unmodified", Kind::Any),
    req("data_blobs", Kind::Any),
    req("tree_blobs", Kind::Any),
    req("data_added", Kind::Any),
    req("data_added_packed", Kind::Any),
    req("total_files_processed", Kind::Any),
    req("total_bytes_processed", Kind::Any),
];

pub const SNAPSHOT: &[Field] = &[
    req("time", Kind::Date),
    opt("parent", Kind::Any),
    req("tree", Kind::Any),
    req("paths", Kind::Any),
    opt("hostname", Kind::Any),
    opt("username", Kind::Any),
    opt("uid", Kind::Any),
    opt("gid", Kind::Any),
    opt("excludes", Kind::Any),
    opt("tags", Kind::Any),
    opt("program_version", Kind::Any),
    opt("summary", Kind::Obj(SNAPSHOT_SUMMARY)),
    req("id", Kind::Any),
    req("short_id", Kind::Any),
];

pub const LS_SNAPSHOT: &[Field] = &[
    req("message_type", Kind::Literal("snapshot")),
    req("struct_type", Kind::Literal("snapshot")),
    req("time", Kind::Date),
    opt("parent", Kind::Any),
    req("tree", Kind::Any),
    req("paths", Kind::Any),
    opt("hostname", Kind::Any),
    opt("username", Kind::Any),
    opt("uid", Kind::Any),
    opt("gid", Kind::Any),
    opt("excludes", Kind::Any),
    opt("tags", Kind::Any),
    opt("program_version", Kind::Any),
    opt("summary", Kind::Obj(SNAPSHOT_SUMMARY)),
    req("id", Kind::Any),
    req("short_id", Kind::Any),
];

pub const LS_NODE: &[Field] = &[
    req("message_type", Kind::Literal("node")),
    req("struct_type", Kind::Literal("node")),
    req("name", Kind::Any),
    req("type", Kind::Any),
    req("path", Kind::Any),
    req("uid", Kind::Any),
    req("gid", Kind::Any),
    opt("size", Kind::Any),
    opt("mode", Kind::Any),
    opt("permissions", Kind::Any),
    opt("atime", Kind::Date),
    opt("mtime", Kind::Date),
    opt("ctime", Kind::Date),
    opt("inode", Kind::Any),
];

pub const LS_MESSAGE: &[&[Field]] = &[LS_SNAPSHOT, LS_NODE];

pub const KEEP_REASON: &[Field] = &[req("snapshot", Kind::Obj(SNAPSHOT)), req("matches", Kind::Any)];

pub const FORGET_GROUP: &[Field] = &[
    req("tags", Kind::Any),
    req("host", Kind::Any),
    req("paths", Kind::Any),
    req("keep", Kind::Arr(&Kind::Obj(SNAPSHOT))),
    req("remove", Kind::Arr(&Kind::Obj(SNAPSHOT))),
    req("reasons", Kind::Arr(&Kind::Obj(KEEP_REASON))),
];

pub const INIT: &[Field] = &[
    req("message_type", Kind::Literal("initialized")),
    req("id", Kind::Any),
    req("repository", Kind::Any),
];

pub const KEY: &[Field] = &[
    req("current", Kind::Any),
    req("id", Kind::Any),
    req("userName", Kind::Any),
    req("hostName", Kind::Any),
    req("created", Kind::Date),
];

pub const RESTORE_STATUS: &[Field] = &[
    req("message_type", Kind::Literal("status")),
    opt("seconds_elapsed", Kind::Any),
    req("percent_done", Kind::Any),
    opt("total_files", Kind::Any),
    opt("files_restored", Kind::Any),
    opt("files_skipped", Kind::Any),
    opt("files_deleted", Kind::Any),
    opt("total_bytes", Kind::Any),
    opt("bytes_restored", Kind::Any),
    opt("bytes_skipped", Kind::Any),
];

pub const RESTORE_VERBOSE: &[Field] = &[
    req("message_type", Kind::Literal("verbose_status")),
    req("action", Kind::Any),
    req("item", Kind::Any),
    req("size", Kind::Any),
];

pub const RESTORE_SUMMARY: &[Field] = &[
    req("message_type", Kind::Literal("summary")),
    opt("seconds_elapsed", Kind::Any),
    opt("total_files", Kind::Any),
    opt("files_restored", Kind::Any),
    opt("files_skipped", Kind::Any),
    opt("files_deleted", Kind::Any),
    opt("total_bytes", Kind::Any),
    opt("bytes_restored", Kind::Any),
    opt("bytes_skipped", Kind::Any),
];

pub const RESTORE_MESSAGE: &[&[Field]] = &[RESTORE_STATUS, RESTORE_VERBOSE, RESTORE_SUMMARY];

pub const RAW_DATA: &[Field] = &[
    opt("compression_progress", Kind::Any),
    opt("compression_ratio", Kind::Any),
    opt("compression_space_saving", Kind::Any),
    req("snapshots_count", Kind::Any),
    opt("total_blob_count", Kind::Any),
    req("total_size", Kind::Any),
    opt("total_uncompressed_size", Kind::Any),
];

pub const VERSION: &[Field] = &[
    req("message_type", Kind::Literal("version")),
    req("version", Kind::Any),
    req("go_version", Kind::Any),
    req("go_os", Kind::Any),
    req("go_arch", Kind::Any),
];

#[derive(Debug)]
pub struct SchemaError(pub String);

pub fn parse_kind(kind: &Kind, value: &Value, path: &str) -> Result<Value, SchemaError> {
    match kind {
        Kind::Any => Ok(value.clone()),
        Kind::Bool => Ok(Value::Bool(js::truthy(value))),
        Kind::Literal(expected) => match value.as_str() {
            Some(actual) if actual == *expected => Ok(value.clone()),
            _ => Err(SchemaError(format!("Invalid input: expected \"{expected}\" at {path}"))),
        },
        Kind::Date => js::coerce_date(value)
            .map(|date| Value::String(js::iso(date)))
            .ok_or_else(|| SchemaError(format!("Invalid input: expected date, received Date at {path}"))),
        Kind::Obj(fields) => parse_object(fields, value, path),
        Kind::Arr(inner) => match value {
            Value::Null => Ok(Value::Null),
            Value::Array(items) => items
                .iter()
                .enumerate()
                .map(|(index, item)| parse_kind(inner, item, &format!("{path}.{index}")))
                .collect::<Result<Vec<_>, _>>()
                .map(Value::Array),
            _ => Err(SchemaError(format!("Invalid input: expected array at {path}"))),
        },
    }
}

pub fn parse_object(fields: &[Field], value: &Value, path: &str) -> Result<Value, SchemaError> {
    let Some(object) = value.as_object() else {
        return Err(SchemaError(format!("Invalid input: expected object at {path}")));
    };
    let mut output = Map::new();
    for field in fields {
        match object.get(field.key) {
            Some(value) => {
                let child = format!("{path}.{}", field.key);
                output.insert(field.key.to_owned(), parse_kind(&field.kind, value, &child)?);
            }
            None => {
                if let Some(default) = field.default {
                    output.insert(field.key.to_owned(), default());
                } else if field.required {
                    return Err(SchemaError(format!(
                        "Invalid input: expected value at {path}.{}",
                        field.key
                    )));
                }
            }
        }
    }
    Ok(Value::Object(output))
}

pub fn parse_union(options: &[&[Field]], value: &Value) -> Result<Value, SchemaError> {
    let mut last = SchemaError("Invalid input".to_owned());
    for fields in options {
        match parse_object(fields, value, "") {
            Ok(parsed) => return Ok(parsed),
            Err(error) => last = error,
        }
    }
    Err(last)
}

pub fn parse_array(fields: &'static [Field], value: &Value) -> Result<Value, SchemaError> {
    let Some(items) = value.as_array() else {
        return Err(SchemaError("Invalid input: expected array".to_owned()));
    };
    items
        .iter()
        .map(|item| parse_object(fields, item, ""))
        .collect::<Result<Vec<_>, _>>()
        .map(Value::Array)
}
