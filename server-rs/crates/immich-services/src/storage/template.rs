use chrono::{DateTime, NaiveDate, TimeZone, Utc};
mod helpers;

use handlebars::{Handlebars, JsonValue, RenderError};
use immich_openapi::refine::sanitize_filename;
use serde_json::Map;

use super::luxon::{self, all_tokens};
use super::{StorageCore, node_path};

const TEMPLATE_NAME: &str = "storage";

pub const STORAGE_PRESETS: &[&str] = &[
    "{{y}}/{{y}}-{{MM}}-{{dd}}/{{filename}}",
    "{{y}}/{{MM}}-{{dd}}/{{filename}}",
    "{{y}}/{{MMMM}}-{{dd}}/{{filename}}",
    "{{y}}/{{MM}}/{{filename}}",
    "{{y}}/{{#if album}}{{album}}{{else}}Other/{{MM}}{{/if}}/{{filename}}",
    "{{#if album}}{{album-startDate-y}}/{{album}}{{else}}{{y}}/Other/{{MM}}{{/if}}/{{filename}}",
    "{{y}}/{{MMM}}/{{filename}}",
    "{{y}}/{{MMMM}}/{{filename}}",
    "{{y}}/{{MM}}/{{dd}}/{{filename}}",
    "{{y}}/{{MMMM}}/{{dd}}/{{filename}}",
    "{{y}}/{{y}}-{{MM}}/{{y}}-{{MM}}-{{dd}}/{{filename}}",
    "{{y}}-{{MM}}-{{dd}}/{{filename}}",
    "{{y}}-{{MMM}}-{{dd}}/{{filename}}",
    "{{y}}-{{MMMM}}-{{dd}}/{{filename}}",
    "{{y}}/{{y}}-{{MM}}/{{filename}}",
    "{{y}}/{{y}}-{{WW}}/{{filename}}",
    "{{y}}/{{y}}-{{MM}}-{{dd}}/{{assetId}}",
    "{{y}}/{{y}}-{{MM}}/{{assetId}}",
    "{{y}}/{{y}}-{{WW}}/{{assetId}}",
    "{{album}}/{{filename}}",
    "{{make}}/{{model}}/{{lensModel}}/{{filename}}",
];

const NON_JS_HELPERS: &[&str] = &[
    "eq", "ne", "gt", "gte", "lt", "lte", "and", "or", "not", "len", "raw",
];

pub fn escape_expression(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            '`' => out.push_str("&#x60;"),
            '=' => out.push_str("&#x3D;"),
            other => out.push(other),
        }
    }
    out
}

#[derive(Debug)]
pub struct StorageTemplate {
    raw: String,
    registry: Result<Handlebars<'static>, String>,
    pub needs_album: bool,
    pub needs_album_metadata: bool,
}

impl StorageTemplate {
    pub fn compile(template: &str) -> Self {
        let mut registry = Handlebars::new();
        registry.set_strict_mode(true);
        registry.register_escape_fn(escape_expression);
        for name in NON_JS_HELPERS {
            registry.unregister_helper(name);
        }
        registry.register_helper("blockHelperMissing", Box::new(helpers::BlockHelperMissing));
        registry.register_helper("with", Box::new(helpers::JsWith));
        registry.register_helper("each", Box::new(helpers::JsEach));
        registry.register_helper("lookup", Box::new(helpers::JsLookup));
        let registry = registry
            .register_template_string(TEMPLATE_NAME, template)
            .map(|()| registry)
            .map_err(|error| error.to_string());
        Self {
            raw: template.to_owned(),
            registry,
            needs_album: template.contains("album"),
            needs_album_metadata: template.contains("album-startDate")
                || template.contains("album-endDate"),
        }
    }

    pub fn raw(&self) -> &str {
        &self.raw
    }

    pub fn render<Tz: TimeZone>(
        &self,
        metadata: &RenderMetadata<'_, Tz>,
    ) -> Result<String, String> {
        let registry = self.registry.as_ref().map_err(Clone::clone)?;
        let substitutions = substitutions(metadata);
        let rendered = registry
            .render(TEMPLATE_NAME, &JsonValue::Object(substitutions))
            .map_err(|error: RenderError| error.to_string())?;
        Ok(collapse_slashes(&rendered))
    }
}

fn collapse_slashes(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut previous_slash = false;
    for character in value.chars() {
        if character == '/' {
            if !previous_slash {
                out.push('/');
            }
            previous_slash = true;
        } else {
            out.push(character);
            previous_slash = false;
        }
    }
    out
}

#[derive(Debug, Clone)]
pub struct RenderMetadata<'a, Tz: TimeZone> {
    pub asset_id: &'a str,
    pub is_image: bool,
    pub file_created_at: DateTime<Tz>,
    pub filename: &'a str,
    pub extension: &'a str,
    pub album_name: Option<&'a str>,
    pub album_start_date: Option<DateTime<Tz>>,
    pub album_end_date: Option<DateTime<Tz>>,
    pub make: Option<&'a str>,
    pub model: Option<&'a str>,
    pub lens_model: Option<&'a str>,
}

fn album_value(album_name: Option<&str>) -> String {
    match album_name.filter(|name| !name.is_empty()) {
        Some(name) => sanitize_filename(&name.replace('.', "")),
        None => String::new(),
    }
}

fn substitutions<Tz: TimeZone>(metadata: &RenderMetadata<'_, Tz>) -> Map<String, JsonValue> {
    let mut map = Map::new();
    let mut insert = |key: String, value: String| {
        map.insert(key, JsonValue::String(value));
    };
    insert("filename".into(), metadata.filename.to_owned());
    insert("ext".into(), metadata.extension.to_owned());
    insert(
        "filetype".into(),
        if metadata.is_image { "IMG" } else { "VID" }.to_owned(),
    );
    insert(
        "filetypefull".into(),
        if metadata.is_image { "IMAGE" } else { "VIDEO" }.to_owned(),
    );
    insert("assetId".into(), metadata.asset_id.to_owned());
    insert(
        "assetIdShort".into(),
        js_slice_from_end(metadata.asset_id, 12),
    );
    insert("album".into(), album_value(metadata.album_name));
    insert(
        "make".into(),
        sanitize_filename(metadata.make.unwrap_or_default()),
    );
    insert(
        "model".into(),
        sanitize_filename(metadata.model.unwrap_or_default()),
    );
    insert(
        "lensModel".into(),
        sanitize_filename(metadata.lens_model.unwrap_or_default()),
    );
    let has_album = metadata.album_name.is_some_and(|name| !name.is_empty());
    for token in all_tokens() {
        insert(
            token.to_owned(),
            luxon::format_token(&metadata.file_created_at, token).unwrap_or_default(),
        );
        if !has_album {
            continue;
        }
        let format = |date: &Option<DateTime<Tz>>| {
            date.as_ref()
                .and_then(|date| luxon::format_token(date, token))
                .unwrap_or_default()
        };
        insert(
            format!("album-startDate-{token}"),
            format(&metadata.album_start_date),
        );
        insert(
            format!("album-endDate-{token}"),
            format(&metadata.album_end_date),
        );
    }
    map
}

fn js_slice_from_end(value: &str, count: usize) -> String {
    let units: Vec<u16> = value.encode_utf16().collect();
    let start = units.len().saturating_sub(count);
    String::from_utf16_lossy(&units[start..])
}

fn local_example<Tz: TimeZone>(zone: &Tz, value: &str) -> Option<DateTime<Tz>> {
    let naive = chrono::NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M:%S%.f").ok()?;
    zone.from_local_datetime(&naive).earliest()
}

pub fn render_example_in<Tz: TimeZone>(template: &str, zone: &Tz) -> Result<String, String> {
    let compiled = StorageTemplate::compile(template);
    let file_created_at =
        local_example(zone, "2022-02-03T04:56:05.250").ok_or("Invalid example date")?;
    compiled.render(&RenderMetadata {
        asset_id: "a8312960-e277-447d-b4ea-56717ccba856",
        is_image: true,
        file_created_at,
        filename: "IMAGE_56437",
        extension: "jpg",
        album_name: Some("Album Name"),
        album_start_date: local_example(zone, "2021-12-31T05:32:41.750"),
        album_end_date: local_example(zone, "2023-05-06T09:15:17.100"),
        make: Some("FUJIFILM"),
        model: Some("X-T50"),
        lens_model: Some("XF27mm F2.8 R WR"),
    })
}

pub fn render_example(template: &str) -> Result<String, String> {
    render_example_in(template, &chrono::Local)
}

pub fn date_only_to_utc(date: NaiveDate) -> Option<DateTime<Utc>> {
    date.and_hms_opt(0, 0, 0).map(|naive| naive.and_utc())
}

pub fn truncate_to_millis(value: DateTime<Utc>) -> DateTime<Utc> {
    DateTime::from_timestamp_millis(value.timestamp_millis()).unwrap_or(value)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateAsset<'a> {
    pub id: &'a str,
    pub owner_id: &'a str,
    pub asset_type: &'a str,
    pub original_path: &'a str,
    pub file_created_at: DateTime<Utc>,
    pub make: Option<&'a str>,
    pub model: Option<&'a str>,
    pub lens_model: Option<&'a str>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AlbumInfo {
    pub name: Option<String>,
    pub start_date: Option<DateTime<Utc>>,
    pub end_date: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TemplateTarget {
    Keep,
    Candidate {
        full_path: String,
        extension: String,
    },
}

pub fn get_filename_extension(path: &str) -> &str {
    let extension = node_path::extname(path);
    if extension.is_empty() && path.starts_with('.') && !path[1..].contains('.') {
        return path;
    }
    extension
}

pub fn get_file_name_without_extension(path: &str) -> String {
    node_path::basename_without(path, get_filename_extension(path))
}

pub fn get_live_photo_motion_filename(still_name: &str, motion_name: &str) -> String {
    format!(
        "{}{}",
        get_file_name_without_extension(still_name),
        get_filename_extension(motion_name)
    )
}

fn normalize_extension(extension: &str) -> String {
    let lower = extension.to_lowercase();
    match lower.as_str() {
        "jpeg" | "jpe" => "jpg".to_owned(),
        "tif" => "tiff".to_owned(),
        "3gpp" => "3gp".to_owned(),
        "mpeg" | "mpe" => "mpg".to_owned(),
        "m2ts" | "m2t" => "mts".to_owned(),
        _ => lower,
    }
}

pub struct TemplateInput<'a, 'b> {
    pub asset: &'b TemplateAsset<'a>,
    pub still_photo: &'b TemplateAsset<'a>,
    pub storage_label: Option<&'b str>,
    pub filename: &'b str,
    pub album: &'b AlbumInfo,
}

pub fn plan_template_path<Tz: TimeZone>(
    core: &StorageCore,
    template: &StorageTemplate,
    input: &TemplateInput<'_, '_>,
    zone: &Tz,
) -> Result<TemplateTarget, String> {
    let filename_without_extension =
        node_path::basename_without(input.filename, get_filename_extension(input.filename));
    let source = input.asset.original_path;
    let raw_extension = get_filename_extension(source)
        .rsplit('.')
        .next()
        .unwrap_or_default()
        .to_owned();
    let sanitized = sanitize_filename(&node_path::basename_without(
        &filename_without_extension,
        &format!(".{raw_extension}"),
    ));
    let extension = normalize_extension(&raw_extension);
    let root_path = core.get_library_folder(input.storage_label, input.asset.owner_id);
    let metadata_asset = input.still_photo;
    let album_name = input.album.name.as_deref().filter(|name| !name.is_empty());
    let to_zone = |date: &DateTime<Utc>| date.with_timezone(zone);
    let storage_path = template.render(&RenderMetadata {
        asset_id: metadata_asset.id,
        is_image: metadata_asset.asset_type == "IMAGE",
        file_created_at: to_zone(&truncate_to_millis(metadata_asset.file_created_at)),
        filename: &sanitized,
        extension: &extension,
        album_name,
        album_start_date: input.album.start_date.as_ref().map(to_zone),
        album_end_date: input.album.end_date.as_ref().map(to_zone),
        make: metadata_asset.make,
        model: metadata_asset.model,
        lens_model: metadata_asset.lens_model,
    })?;
    let full_path = node_path::normalize(&node_path::join([root_path.as_str(), &storage_path]));
    let relative = node_path::relative(&root_path, &full_path);
    if relative.is_empty()
        || relative == ".."
        || relative.starts_with("../")
        || relative.starts_with('/')
    {
        tracing::warn!(
            target: "StorageTemplateService",
            "Skipped attempt to access an invalid path: {full_path}. Path should be inside {root_path}"
        );
        return Ok(TemplateTarget::Keep);
    }
    let destination = format!("{full_path}.{extension}");
    if source == destination {
        return Ok(TemplateTarget::Keep);
    }
    let dotted = format!(".{extension}");
    if source.starts_with(&full_path) && source.ends_with(&dotted) {
        let diff = source.replacen(&full_path, "", 1).replacen(&dotted, "", 1);
        if is_duplicate_annotation(&diff) {
            return Ok(TemplateTarget::Keep);
        }
    }
    Ok(TemplateTarget::Candidate {
        full_path,
        extension,
    })
}

fn is_duplicate_annotation(diff: &str) -> bool {
    diff.strip_prefix('+').is_some_and(|digits| {
        !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
    })
}

pub async fn resolve_destination<F, Fut>(full_path: &str, extension: &str, mut exists: F) -> String
where
    F: FnMut(String) -> Fut,
    Fut: Future<Output = bool>,
{
    let mut destination = format!("{full_path}.{extension}");
    let mut duplicate_count = 0u64;
    while exists(destination.clone()).await {
        duplicate_count += 1;
        destination = format!("{full_path}+{duplicate_count}.{extension}");
    }
    destination
}

#[cfg(test)]
mod tests;
