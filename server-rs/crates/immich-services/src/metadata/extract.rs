use std::collections::HashMap;

use chrono::{DateTime, TimeZone, Utc};
use immich_core::mime_types;
use indexmap::IndexMap;

use super::probe::{AudioStream, VideoFormat, VideoInfo, VideoPacketInfo, VideoStream};
use super::vendored::datetime::ExifDateTime;
use super::vendored::js;
use super::vendored::luxon::{self, Zone};
use super::vendored::read_task::{TagValue, Tags};

const POSTGRES_INT_MAX: f64 = 2_147_483_647.0;
const POSTGRES_INT_MIN: f64 = -2_147_483_648.0;

pub const EXIF_DATE_TAGS: [&str; 11] = [
    "SubSecDateTimeOriginal",
    "SubSecCreateDate",
    "DateTimeOriginal",
    "CreationDate",
    "CreateDate",
    "MediaCreateDate",
    "DateTimeCreated",
    "GPSDateTime",
    "DateTimeUTC",
    "SonyDateTime2",
    "SourceImageCreateTime",
];

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct ExtractError(pub String);

#[derive(Debug, Clone, PartialEq)]
pub struct VideoTags {
    pub tags: Tags,
    pub audio: Option<AudioStream>,
    pub video: Option<VideoStream>,
    pub packets: Option<VideoPacketInfo>,
    pub format: VideoFormat,
}

pub fn video_tags(info: VideoInfo, packets: Option<VideoPacketInfo>) -> VideoTags {
    let video = info.video_streams.into_iter().next();
    let audio = info.audio_streams.into_iter().next();
    let mut tags = Tags::new();
    if let Some(video) = &video {
        if video.width != 0.0 && !video.width.is_nan() {
            tags.insert("ImageWidth".to_owned(), TagValue::Number(video.width));
        }
        if video.height != 0.0 && !video.height.is_nan() {
            tags.insert("ImageHeight".to_owned(), TagValue::Number(video.height));
        }
        let orientation = match video.rotation {
            -90.0 => Some(6.0),
            0.0 => Some(1.0),
            90.0 => Some(8.0),
            180.0 => Some(3.0),
            _ => None,
        };
        if let Some(orientation) = orientation {
            tags.insert("Orientation".to_owned(), TagValue::Number(orientation));
        }
    }
    if info.format.duration != 0.0 && !info.format.duration.is_nan() {
        tags.insert(
            "Duration".to_owned(),
            TagValue::Number(info.format.duration),
        );
    }
    VideoTags {
        tags,
        audio,
        video,
        packets,
        format: info.format,
    }
}

pub fn should_probe(asset_type_is_video: bool, original_path: &str) -> bool {
    asset_type_is_video || original_path.to_lowercase().ends_with(".gif")
}

fn heif_orientation(tags: &Tags) -> Option<f64> {
    match tags.get("Rotation") {
        Some(TagValue::Number(rotation)) if *rotation == 0.0 => Some(1.0),
        Some(TagValue::Number(rotation)) if *rotation == 1.0 => Some(8.0),
        Some(TagValue::Number(rotation)) if *rotation == 2.0 => Some(3.0),
        Some(TagValue::Number(rotation)) if *rotation == 3.0 => Some(6.0),
        _ => None,
    }
}

pub fn merge_tags(
    original_path: &str,
    mut media_tags: Tags,
    sidecar_tags: Option<Tags>,
    video_tags: Option<&Tags>,
) -> Tags {
    let mut sidecar_tags = sidecar_tags;
    if let Some(sidecar) = &sidecar_tags
        && first_date_time(sidecar).is_some()
    {
        for tag in EXIF_DATE_TAGS {
            media_tags.shift_remove(tag);
        }
        for tag in ["zone", "tz", "zoneSource"] {
            media_tags.shift_remove(tag);
        }
    }
    if video_tags.is_some() || !mime_types::is_possibly_animated_image(original_path) {
        media_tags.shift_remove("Duration");
    }
    if let Some(sidecar) = &mut sidecar_tags {
        sidecar.shift_remove("Duration");
    }
    if mime_types::is_heif_image(original_path) {
        match heif_orientation(&media_tags) {
            Some(orientation) => {
                media_tags.insert("Orientation".to_owned(), TagValue::Number(orientation));
            }
            None => {
                media_tags.shift_remove("Orientation");
            }
        }
    }
    let mut merged = media_tags;
    for source in [video_tags.cloned(), sidecar_tags].into_iter().flatten() {
        for (key, value) in source {
            merged.insert(key, value);
        }
    }
    merged
}

pub fn first_date_time(tags: &Tags) -> Option<(&'static str, ExifDateTime)> {
    for tag in EXIF_DATE_TAGS {
        match tags.get(tag) {
            Some(TagValue::DateTime(value)) => return Some((tag, value.clone())),
            Some(TagValue::String(text)) => {
                if let Some(value) = ExifDateTime::from_exif(text, None) {
                    return Some((tag, value));
                }
            }
            _ => {}
        }
    }
    None
}

#[derive(Debug, Clone, PartialEq)]
pub struct Dates {
    pub time_zone: Option<String>,
    pub date_time_original: DateTime<Utc>,
    pub local_date_time: DateTime<Utc>,
}

pub fn ms_to_utc(ms: i64) -> Result<DateTime<Utc>, ExtractError> {
    Utc.timestamp_millis_opt(ms)
        .single()
        .ok_or_else(|| ExtractError("Invalid time value".to_owned()))
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FileStats {
    pub size: f64,
    pub mtime_ms: f64,
    pub birthtime_ms: f64,
}

impl FileStats {
    pub fn mtime(&self) -> Result<DateTime<Utc>, ExtractError> {
        ms_to_utc(js::round(self.mtime_ms) as i64)
    }
}

pub fn get_dates(
    file_created_at: DateTime<Utc>,
    tags: &Tags,
    stats: &FileStats,
) -> Result<Dates, ExtractError> {
    let date_time = first_date_time(tags).map(|(_, value)| value);
    let mut time_zone = match tags.get("zone") {
        Some(TagValue::String(zone)) => Some(zone.clone()),
        Some(TagValue::Undefined) | None => None,
        Some(other) => Some(other.to_js_string()),
    };
    if time_zone.is_none()
        && let Some(raw) = date_time
            .as_ref()
            .and_then(|value| value.raw_value.as_deref())
        && (raw.ends_with('Z') || raw.ends_with("+00:00"))
    {
        time_zone = Some("UTC+0".to_owned());
    }

    if let Some(date_time) = &date_time {
        let mut dto = date_time
            .to_date_time(None)
            .ok_or_else(|| ExtractError("Invalid time value".to_owned()))?;
        if !date_time.has_zone() {
            dto = dto.set_zone(&Zone::UTC, true);
        }
        let target = luxon::normalize_zone_str(time_zone.as_deref().unwrap_or("UTC"))
            .ok_or_else(|| ExtractError("Invalid time value".to_owned()))?;
        let dto = dto.set_zone(&target, false);
        let local = dto.set_zone(&Zone::UTC, true);
        return Ok(Dates {
            time_zone,
            date_time_original: ms_to_utc(dto.ts)?,
            local_date_time: ms_to_utc(local.ts)?,
        });
    }

    let file_time = if stats.birthtime_ms != 0.0 && !stats.birthtime_ms.is_nan() {
        stats.mtime_ms.min(stats.birthtime_ms)
    } else {
        stats.mtime()?.timestamp_millis() as f64
    };
    let earliest = (file_created_at.timestamp_millis() as f64).min(file_time);
    let earliest = ms_to_utc(earliest.trunc() as i64)?;
    Ok(Dates {
        time_zone,
        date_time_original: earliest,
        local_date_time: earliest,
    })
}

fn first_of_array(value: &TagValue) -> &TagValue {
    match value {
        TagValue::Array(values) => values.first().unwrap_or(&TagValue::Undefined),
        other => other,
    }
}

pub fn validate_number(value: Option<&TagValue>) -> Option<f64> {
    let value = first_of_array(value?);
    match value {
        TagValue::Number(number) => {
            if number.is_nan()
                || !number.is_finite()
                || *number < POSTGRES_INT_MIN
                || *number > POSTGRES_INT_MAX
            {
                None
            } else {
                Some(*number)
            }
        }
        _ => None,
    }
}

fn validate_f64(value: f64) -> Option<f64> {
    validate_number(Some(&TagValue::Number(value)))
}

fn validate_range(value: Option<&TagValue>, min: f64, max: f64) -> Option<f64> {
    let value = validate_number(value)?;
    if value < min || value > max {
        return None;
    }
    Some(js::round(value))
}

fn tag<'a>(tags: &'a Tags, name: &str) -> Option<&'a TagValue> {
    tags.get(name).filter(|value| !value.is_nullish())
}

fn truthy<'a>(tags: &'a Tags, name: &str) -> Option<&'a TagValue> {
    tags.get(name).filter(|value| value.truthy())
}

fn pg_escape_element(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

pub fn pg_array_literal(values: &[TagValue]) -> String {
    let mut out = String::from("{");
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        match value {
            TagValue::Undefined => out.push_str("NULL"),
            TagValue::Array(values) => out.push_str(&pg_array_literal(values)),
            other => out.push_str(&pg_escape_element(&pg_text_value(other))),
        }
    }
    out.push('}');
    out
}

fn json_value(value: &TagValue) -> serde_json::Value {
    match value {
        TagValue::Undefined => serde_json::Value::Null,
        TagValue::Bool(value) => serde_json::Value::Bool(*value),
        TagValue::Number(number) => serde_json::Number::from_f64(*number)
            .map_or(serde_json::Value::Null, serde_json::Value::Number),
        TagValue::String(text) => serde_json::Value::String(text.clone()),
        TagValue::Array(values) => {
            serde_json::Value::Array(values.iter().map(json_value).collect())
        }
        TagValue::Object(map) => serde_json::Value::Object(
            map.iter()
                .filter(|(_, value)| !value.is_nullish())
                .map(|(key, value)| (key.clone(), json_value(value)))
                .collect(),
        ),
        other => serde_json::Value::String(other.to_js_string()),
    }
}

fn pg_text_value(value: &TagValue) -> String {
    match value {
        TagValue::Array(values) => pg_array_literal(values),
        TagValue::Object(_) => json_value(value).to_string(),
        other => other.to_js_string(),
    }
}

pub fn pg_text(value: Option<&TagValue>) -> Option<String> {
    match value {
        None | Some(TagValue::Undefined) => None,
        Some(value) => Some(pg_text_value(value)),
    }
}

pub fn lens_model(tags: &Tags) -> Option<String> {
    let value = ["LensID", "LensType", "LensSpec", "LensModel"]
        .iter()
        .find_map(|name| tag(tags, name))
        .map_or_else(String::new, TagValue::to_js_string);
    let value = js::trim(&value);
    if value == "----" || value.starts_with("Unknown") || value.is_empty() {
        return None;
    }
    Some(value.to_owned())
}

pub fn bits_per_sample(tags: &Tags) -> Option<f64> {
    let found = [
        "BitsPerSample",
        "ComponentBitDepth",
        "ImagePixelDepth",
        "BitDepth",
        "ColorBitDepth",
    ]
    .iter()
    .filter_map(|name| match tags.get(*name) {
        Some(TagValue::String(text)) => Some(js::parse_int(text)),
        Some(TagValue::Number(number)) => Some(*number),
        _ => None,
    })
    .find(|number| !number.is_nan())?;
    if found != 0.0 && found >= 24.0 && found % 3.0 == 0.0 {
        return Some(found / 3.0);
    }
    Some(found)
}

pub fn duration_ms(tags: &Tags) -> Option<f64> {
    let seconds = match tags.get("Duration") {
        Some(TagValue::Number(number)) => *number,
        Some(TagValue::Undefined) | None => f64::NAN,
        Some(other) => js::parse_float(&other.to_js_string()),
    };
    if seconds.is_finite() {
        Some(js::round(seconds * 1000.0))
    } else {
        None
    }
}

pub fn tag_list(tags: &Tags) -> Result<Vec<String>, ExtractError> {
    if let Some(list) = truthy(tags, "TagsList") {
        let TagValue::Array(values) = list else {
            return Err(ExtractError(
                "exifTags.TagsList.map is not a function".to_owned(),
            ));
        };
        return Ok(values.iter().map(TagValue::to_js_string).collect());
    }
    if let Some(list) = truthy(tags, "HierarchicalSubject") {
        let TagValue::Array(values) = list else {
            return Err(ExtractError(
                "exifTags.HierarchicalSubject.map is not a function".to_owned(),
            ));
        };
        return values
            .iter()
            .map(|value| match value {
                TagValue::Number(number) => Ok(js::number_to_string(*number)),
                TagValue::String(text) => Ok(text
                    .split('|')
                    .map(|part| part.replace('/', "|"))
                    .collect::<Vec<_>>()
                    .join("/")),
                _ => Err(ExtractError("tag.split is not a function".to_owned())),
            })
            .collect();
    }
    if let Some(keywords) = truthy(tags, "Keywords") {
        return Ok(match keywords {
            TagValue::Array(values) => values.iter().map(TagValue::to_js_string).collect(),
            other => vec![other.to_js_string()],
        });
    }
    Ok(Vec::new())
}

pub fn has_geo(tags: &Tags) -> Option<(f64, f64)> {
    let lat = tags
        .get("GPSLatitude")
        .map_or(f64::NAN, TagValue::to_js_number);
    let lng = tags
        .get("GPSLongitude")
        .map_or(f64::NAN, TagValue::to_js_number);
    if !lat.is_nan() && !lng.is_nan() && (lat != 0.0 || lng != 0.0) {
        Some((lat, lng))
    } else {
        None
    }
}

pub fn is_orientation_sidewards(orientation: Option<&TagValue>) -> bool {
    matches!(orientation, Some(TagValue::Number(value)) if [5.0, 6.0, 7.0, 8.0].contains(value))
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Geo {
    pub country: Option<String>,
    pub state: Option<String>,
    pub city: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExifRow {
    pub date_time_original: DateTime<Utc>,
    pub modify_date: DateTime<Utc>,
    pub time_zone: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub country: Option<String>,
    pub state: Option<String>,
    pub city: Option<String>,
    pub file_size_in_byte: f64,
    pub exif_image_height: Option<f64>,
    pub exif_image_width: Option<f64>,
    pub orientation: Option<String>,
    pub projection_type: Option<String>,
    pub bits_per_sample: Option<f64>,
    pub colorspace: Option<String>,
    pub make: Option<String>,
    pub model: Option<String>,
    pub fps: Option<f64>,
    pub iso: Option<f64>,
    pub exposure_time: Option<String>,
    pub lens_model: Option<String>,
    pub f_number: Option<f64>,
    pub focal_length: Option<f64>,
    pub description: String,
    pub profile_description: Option<String>,
    pub rating: Option<f64>,
    pub live_photo_cid: Option<String>,
    pub auto_stack_id: Option<String>,
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AssetMetadataUpdate {
    pub duration: Option<f64>,
    pub local_date_time: DateTime<Utc>,
    pub file_created_at: DateTime<Utc>,
    pub file_modified_at: DateTime<Utc>,
    pub width: Option<Option<f64>>,
    pub height: Option<Option<f64>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExtractInput<'a> {
    pub file_created_at: DateTime<Utc>,
    pub is_edited: bool,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub stats: FileStats,
    pub dimensions: Option<(f64, f64)>,
    pub video: Option<&'a VideoStream>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Extracted {
    pub dates: Dates,
    pub exif: ExifRow,
    pub asset: AssetMetadataUpdate,
    pub geo_point: Option<(f64, f64)>,
}

fn make(tags: &Tags) -> Option<String> {
    let device = tags.get("Device");
    pg_text(
        tag(tags, "Make")
            .or_else(|| device.and_then(|device| device.get("Manufacturer")))
            .or_else(|| tag(tags, "AndroidMake"))
            .or_else(|| tag(tags, "DeviceManufacturer")),
    )
    .or_else(|| truthy(tags, "SamsungModel").map(|_| "Samsung".to_owned()))
}

fn model(tags: &Tags) -> Option<String> {
    let device = tags.get("Device");
    pg_text(
        tag(tags, "Model")
            .or_else(|| device.and_then(|device| device.get("ModelName")))
            .or_else(|| tag(tags, "AndroidModel"))
            .or_else(|| tag(tags, "DeviceModelName"))
            .or_else(|| tag(tags, "Author")),
    )
}

fn orientation_text(tags: &Tags) -> Option<String> {
    let value = first_of_array(tags.get("Orientation")?);
    match value {
        TagValue::Undefined | TagValue::String(_) => None,
        TagValue::Number(_) => validate_number(Some(value)).map(js::number_to_string),
        other => Some(other.to_js_string()),
    }
}

fn projection_type(tags: &Tags) -> Result<Option<String>, ExtractError> {
    match truthy(tags, "ProjectionType") {
        None => Ok(None),
        Some(TagValue::String(text)) => Ok(Some(text.to_uppercase())),
        Some(_) => Err(ExtractError(
            "exifTags.ProjectionType.toUpperCase is not a function".to_owned(),
        )),
    }
}

pub fn build(
    input: &ExtractInput<'_>,
    tags: &Tags,
    geo: Option<Geo>,
) -> Result<Extracted, ExtractError> {
    let dates = get_dates(input.file_created_at, tags, &input.stats)?;
    let mtime = input.stats.mtime()?;
    let (width, height) = match input.dimensions {
        Some((width, height)) => (
            Some(TagValue::Number(width)),
            Some(TagValue::Number(height)),
        ),
        None => (
            tags.get("ImageWidth").cloned(),
            tags.get("ImageHeight").cloned(),
        ),
    };
    let geo_point = has_geo(tags);
    let geo = geo.unwrap_or_default();
    let tag_values = tag_list(tags)?;
    let iso_source = truthy(tags, "RecommendedExposureIndex")
        .or_else(|| truthy(tags, "StandardOutputSensitivity"))
        .or_else(|| tags.get("ISO"));
    let rating = match tags.get("Rating") {
        Some(TagValue::Number(value)) if *value == 0.0 => None,
        other => validate_range(other, 1.0, 5.0),
    };
    let description = ["ImageDescription", "Description"]
        .iter()
        .find_map(|name| truthy(tags, name))
        .map_or_else(String::new, TagValue::to_js_string);
    let live_photo_cid =
        pg_text(truthy(tags, "ContentIdentifier").or_else(|| tag(tags, "MediaGroupUUID")));
    let auto_stack_id = pg_text(
        ["BurstID", "BurstUUID", "CameraBurstID", "MediaUniqueID"]
            .iter()
            .find_map(|name| tag(tags, name)),
    );
    let fps = match input.video.and_then(|video| video.frame_rate) {
        Some(frame_rate) => Some(frame_rate),
        None => validate_f64(
            tags.get("VideoFrameRate")
                .map_or(f64::NAN, TagValue::to_js_number),
        ),
    };

    let exif = ExifRow {
        date_time_original: dates.date_time_original,
        modify_date: mtime,
        time_zone: dates.time_zone.clone(),
        latitude: geo_point.map(|(lat, _)| lat),
        longitude: geo_point.map(|(_, lng)| lng),
        country: geo.country,
        state: geo.state,
        city: geo.city,
        file_size_in_byte: input.stats.size,
        exif_image_height: validate_number(height.as_ref()),
        exif_image_width: validate_number(width.as_ref()),
        orientation: orientation_text(tags),
        projection_type: projection_type(tags)?,
        bits_per_sample: bits_per_sample(tags),
        colorspace: tags.get("ColorSpace").map(pg_text_value),
        make: make(tags),
        model: model(tags),
        fps,
        iso: validate_number(iso_source),
        exposure_time: pg_text(tag(tags, "ExposureTime")),
        lens_model: lens_model(tags),
        f_number: validate_number(tags.get("FNumber")),
        focal_length: validate_number(tags.get("FocalLength")),
        description: js::trim(&description).to_owned(),
        profile_description: pg_text(truthy(tags, "ProfileDescription")),
        rating,
        live_photo_cid,
        auto_stack_id,
        tags: if tag_values.is_empty() {
            None
        } else {
            Some(tag_values)
        },
    };

    let sidewards = is_orientation_sidewards(tags.get("Orientation"));
    let asset_width = validate_number(if sidewards {
        height.as_ref()
    } else {
        width.as_ref()
    });
    let asset_height = validate_number(if sidewards {
        width.as_ref()
    } else {
        height.as_ref()
    });
    let asset = AssetMetadataUpdate {
        duration: duration_ms(tags),
        local_date_time: dates.local_date_time,
        file_created_at: dates.date_time_original,
        file_modified_at: mtime,
        width: (!input.is_edited || input.width.is_none()).then_some(asset_width),
        height: (!input.is_edited || input.height.is_none()).then_some(asset_height),
    };

    Ok(Extracted {
        dates,
        exif,
        asset,
        geo_point,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub enum MotionSource {
    BinaryTag(&'static str),
    Range { position: f64, length: f64 },
    OutsideFile,
}

pub fn is_motion_photo(is_image: bool, tags: &Tags) -> bool {
    is_image && (truthy(tags, "MotionPhoto").is_some() || truthy(tags, "MicroVideo").is_some())
}

pub fn motion_source(tags: &Tags, file_size: f64) -> Option<MotionSource> {
    let is_motion_photo = truthy(tags, "MotionPhoto").is_some();
    let is_micro_video = truthy(tags, "MicroVideo").is_some();
    let has_motion_photo_video = truthy(tags, "MotionPhotoVideo").is_some();
    let has_embedded_video_file = matches!(tags.get("EmbeddedVideoType"), Some(TagValue::String(kind)) if kind == "MotionPhoto_Data")
        && truthy(tags, "EmbeddedVideoFile").is_some();
    let mut length = 0.0;
    let mut padding = 0.0;
    if is_motion_photo && let Some(TagValue::Array(directory)) = tags.get("ContainerDirectory") {
        for entry in directory {
            let Some(item) = entry.get("Item") else {
                continue;
            };
            if matches!(item.get("Semantic"), Some(TagValue::String(semantic)) if semantic == "MotionPhoto")
            {
                length = item.get("Length").map_or(0.0, TagValue::to_js_number);
                padding = item.get("Padding").map_or(0.0, TagValue::to_js_number);
                break;
            }
        }
    }
    if is_micro_video && let Some(TagValue::Number(offset)) = tags.get("MicroVideoOffset") {
        length = *offset;
    }
    let has_length = length != 0.0 && !length.is_nan();
    if !has_length && !has_embedded_video_file && !has_motion_photo_video {
        return None;
    }
    if has_motion_photo_video {
        return Some(MotionSource::BinaryTag("MotionPhotoVideo"));
    }
    if has_embedded_video_file {
        return Some(MotionSource::BinaryTag("EmbeddedVideoFile"));
    }
    let position = file_size - length - padding;
    if length <= 0.0
        || padding < 0.0
        || position < 0.0
        || length.is_nan()
        || padding.is_nan()
        || position.is_nan()
    {
        return Some(MotionSource::OutsideFile);
    }
    Some(MotionSource::Range { position, length })
}

#[derive(Debug, Clone, PartialEq)]
pub struct Region {
    pub name: Option<String>,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RegionInfo {
    pub width: f64,
    pub height: f64,
    pub regions: Vec<Region>,
}

pub fn tagged_faces(tags: &Tags) -> Option<RegionInfo> {
    let info = tags.get("RegionInfo")?;
    let dimensions = info
        .get("AppliedToDimensions")
        .filter(|value| value.truthy())?;
    let TagValue::Array(list) = info.get("RegionList")? else {
        return None;
    };
    if list.is_empty() {
        return None;
    }
    let regions = list
        .iter()
        .map(|region| {
            let area = region.get("Area");
            let number = |key: &str| {
                area.and_then(|area| area.get(key))
                    .map_or(f64::NAN, TagValue::to_js_number)
            };
            Region {
                name: region
                    .get("Name")
                    .filter(|name| name.truthy())
                    .map(TagValue::to_js_string),
                x: number("X"),
                y: number("Y"),
                w: number("W"),
                h: number("H"),
            }
        })
        .collect();
    Some(RegionInfo {
        width: dimensions.get("W").map_or(f64::NAN, TagValue::to_js_number),
        height: dimensions.get("H").map_or(f64::NAN, TagValue::to_js_number),
        regions,
    })
}

pub fn orient_region_info(info: RegionInfo, orientation: Option<&TagValue>) -> RegionInfo {
    let orientation = match orientation {
        Some(TagValue::Number(value)) => *value,
        _ => return info,
    };
    if orientation == 1.0 {
        return info;
    }
    let sidewards = [5.0, 6.0, 7.0, 8.0].contains(&orientation);
    let (width, height) = if sidewards {
        (info.height, info.width)
    } else {
        (info.width, info.height)
    };
    let regions = info
        .regions
        .into_iter()
        .map(|region| {
            let (mut x, mut y, mut w, mut h) = (region.x, region.y, region.w, region.h);
            match orientation as i64 {
                2 if orientation == 2.0 => x = 1.0 - x,
                3 if orientation == 3.0 => (x, y) = (1.0 - x, 1.0 - y),
                4 if orientation == 4.0 => y = 1.0 - y,
                5 if orientation == 5.0 => (x, y) = (y, x),
                6 if orientation == 6.0 => (x, y) = (1.0 - y, x),
                7 if orientation == 7.0 => (x, y) = (1.0 - y, 1.0 - x),
                8 if orientation == 8.0 => (x, y) = (y, 1.0 - x),
                _ => {}
            }
            if sidewards {
                (w, h) = (h, w);
            }
            Region {
                x,
                y,
                w,
                h,
                ..region
            }
        })
        .collect();
    RegionInfo {
        width,
        height,
        regions,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FaceBox {
    pub name: String,
    pub image_width: f64,
    pub image_height: f64,
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
}

pub fn face_boxes(info: &RegionInfo) -> Vec<FaceBox> {
    info.regions
        .iter()
        .filter_map(|region| {
            let name = region.name.clone()?;
            Some(FaceBox {
                name,
                image_width: info.width,
                image_height: info.height,
                x1: ((region.x - region.w / 2.0) * info.width).floor(),
                y1: ((region.y - region.h / 2.0) * info.height).floor(),
                x2: ((region.x + region.w / 2.0) * info.width).floor(),
                y2: ((region.y + region.h / 2.0) * info.height).floor(),
            })
        })
        .collect()
}

pub fn sidecar_candidates(existing: Option<&str>, original_path: &str) -> Vec<String> {
    let mut candidates = Vec::new();
    if let Some(existing) = existing.filter(|path| !path.is_empty()) {
        candidates.push(existing.to_owned());
    }
    candidates.push(format!("{original_path}.xmp"));
    let (dir, name) = parse_path(original_path);
    let joined = if dir.is_empty() {
        name
    } else {
        format!("{dir}/{name}")
    };
    candidates.push(format!("{}.xmp", normalize_join(&joined)));
    candidates
}

fn normalize_join(path: &str) -> String {
    let absolute = path.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if parts.last().is_some_and(|last| *last != "..") {
                    parts.pop();
                } else if !absolute {
                    parts.push("..");
                }
            }
            other => parts.push(other),
        }
    }
    let joined = parts.join("/");
    if absolute {
        format!("/{joined}")
    } else if joined.is_empty() {
        ".".to_owned()
    } else {
        joined
    }
}

pub fn parse_path(path: &str) -> (String, String) {
    let trimmed = path.trim_end_matches('/');
    let (dir, base) = match trimmed.rfind('/') {
        Some(0) => ("/".to_owned(), &trimmed[1..]),
        Some(index) => (trimmed[..index].to_owned(), &trimmed[index + 1..]),
        None => (String::new(), trimmed),
    };
    let name = match base.rfind('.') {
        Some(index) if index > 0 => &base[..index],
        _ => base,
    };
    (dir, name.to_owned())
}

pub fn file_stem(file_name: &str) -> String {
    parse_path(file_name).1
}

pub fn distinct_tag_values(tags: &[String]) -> Vec<String> {
    let mut seen: HashMap<String, ()> = HashMap::new();
    let mut values = Vec::new();
    for tag in tags {
        if seen.insert(tag.clone(), ()).is_some() {
            continue;
        }
        let parts: Vec<&str> = tag.split('/').filter(|part| !part.is_empty()).collect();
        if !parts.is_empty() {
            values.push(parts.join("/"));
        }
    }
    values
}

pub fn object(entries: Vec<(&str, TagValue)>) -> TagValue {
    TagValue::Object(
        entries
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect::<IndexMap<_, _>>(),
    )
}
