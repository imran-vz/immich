pub mod editor;
pub mod exiftool;
mod fdlibm;
pub mod image;
pub mod thumbhash;

#[cfg(test)]
mod tests;

use anyhow::anyhow;
use immich_core::mime_types;
use immich_core::{ApiError, ApiResult};
use immich_db::repos::media::{
    self as repo, FaceVisibilityRow, FileUpsert, OcrVisibilityRow, ThumbnailAssetRow, ThumbnailFile,
};
use immich_db::repos::person::{self as person_repo, PersonUpdate};
use immich_db::repos::{face as face_repo, search::tokenize_for_search};
use immich_openapi::AssetFileType;
use native_core::image::Fit;
use native_core::io::Format;
use serde::Deserialize;
use uuid::Uuid;

use self::editor::BoundingBox;
use self::image::{Bitmap, DecodeOptions, Input, ThumbnailOptions};
use crate::asset::transform::{Dimensions, EditAction, get_dimensions};
use crate::ctx::Ctx;
use crate::face::transform::{get_output_dimensions, js_round};
use crate::jobs::{DeleteFilesJob, EntityJob, JobItem, JobResult, JobStatus, PersonJob};
use crate::storage::{ImagePathOptions, StorageCore};

const LOG_TARGET: &str = "MediaService";
const FACE_THUMBNAIL_SIZE: u32 = 250;
pub const THUMBNAIL_DECODING_TIER: u32 = 4;
const FULLSIZE_WEBP_LIMIT: u32 = 16_383;
const PAGINATION_SIZE: usize = 1000;
const EMBEDDED_IMAGE_TAGS: &[&str] = &["JpgFromRaw2", "JpgFromRaw", "PreviewJXL", "PreviewImage"];
const RAW_PHOTOMETRIC_INTERPRETATIONS: &[f64] = &[32_803.0, 34_892.0];

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputConfig {
    pub format: String,
    #[serde(default)]
    pub size: Option<u32>,
    pub quality: u32,
    #[serde(default)]
    pub progressive: Option<bool>,
    pub effort: String,
    #[serde(default)]
    pub enabled: bool,
}

impl OutputConfig {
    fn format(&self) -> Format {
        image::parse_format(&self.format)
    }

    fn progressive(&self) -> bool {
        self.progressive.unwrap_or(false)
    }

    fn is_progressive_jpeg(&self) -> bool {
        self.progressive() && self.format() == Format::Jpeg
    }

    pub fn options(&self, decoding_tier: u32, edits: Vec<EditAction>) -> ThumbnailOptions {
        ThumbnailOptions {
            format: self.format(),
            quality: self.quality,
            progressive: self.progressive(),
            effort: image::parse_effort(&self.effort),
            decoding_tier,
            size: self.size,
            fit: Fit::Outside,
            edits,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageConfig {
    pub thumbnail: OutputConfig,
    pub preview: OutputConfig,
    pub colorspace: String,
    pub extract_embedded: bool,
    pub fullsize: OutputConfig,
}

pub async fn image_config(ctx: &Ctx) -> ApiResult<ImageConfig> {
    let config = ctx.config.get().await;
    let image = config.get("image").cloned().unwrap_or_default();
    serde_json::from_value(image).map_err(ApiError::internal)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExtractedFormat {
    Jpeg,
    Jxl,
}

impl ExtractedFormat {
    fn for_tag(tag: &str) -> Self {
        if tag == "PreviewJXL" {
            Self::Jxl
        } else {
            Self::Jpeg
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Jpeg => "jpeg",
            Self::Jxl => "jxl",
        }
    }
}

#[derive(Debug, Clone)]
struct Extracted {
    buffer: Vec<u8>,
    format: ExtractedFormat,
}

struct Original {
    extracted: Option<Extracted>,
    bitmap: Bitmap,
    convert_fullsize: bool,
    generate_fullsize: bool,
    is_transparent: bool,
}

#[derive(Debug, Clone, PartialEq)]
struct Generated {
    files: Vec<FileUpsert>,
    thumbhash: Vec<u8>,
    fullsize_dimensions: (i32, i32),
}

fn parse_edits(edits: &[repo::EditRow]) -> Vec<EditAction> {
    edits
        .iter()
        .map(|edit| EditAction::parse(&edit.action, &edit.parameters))
        .collect()
}

fn js_int(value: &str) -> Option<i32> {
    if value.is_empty() {
        return None;
    }
    let number = immich_openapi::js::string_to_number(value);
    number.is_finite().then_some(number.trunc() as i32)
}

pub fn is_srgb(
    colorspace: Option<&str>,
    profile_description: Option<&str>,
    bits_per_sample: Option<i32>,
) -> bool {
    let colorspace = colorspace.filter(|value| !value.is_empty());
    let profile_description = profile_description.filter(|value| !value.is_empty());
    if colorspace.is_some() || profile_description.is_some() {
        return [colorspace, profile_description]
            .into_iter()
            .flatten()
            .any(|value| value.to_lowercase().contains("srgb"));
    }
    match bits_per_sample.filter(|bits| *bits != 0) {
        Some(bits) => bits == 8,
        None => true,
    }
}

fn clamp(value: f64, min: f64, max: f64) -> f64 {
    min.max(value.min(max))
}

pub fn get_crop(
    old: (f64, f64),
    new: (f64, f64),
    (x1, y1, x2, y2): (f64, f64, f64, f64),
) -> EditAction {
    let (old_width, old_height) = old;
    let (new_width, new_height) = new;
    let clamped_x1 = clamp(x1, 0.0, old_width);
    let clamped_y1 = clamp(y1, 0.0, old_height);
    let clamped_x2 = clamp(x2, 0.0, old_width);
    let clamped_y2 = clamp(y2, 0.0, old_height);

    let width_scale = new_width / old_width;
    let height_scale = new_height / old_height;

    let half_width = (width_scale * (clamped_x2 - clamped_x1)) / 2.0;
    let half_height = (height_scale * (clamped_y2 - clamped_y1)) / 2.0;

    let middle_x = js_round(width_scale * clamped_x1 + half_width);
    let middle_y = js_round(height_scale * clamped_y1 + half_height);

    let target_half_size = (half_width.max(half_height) * 1.1).floor();

    let new_half_size = [
        middle_x - 0f64.max(middle_x - target_half_size),
        middle_y - 0f64.max(middle_y - target_half_size),
        (new_width - 1.0).min(middle_x + target_half_size) - middle_x,
        (new_height - 1.0).min(middle_y + target_half_size) - middle_y,
    ]
    .into_iter()
    .fold(f64::INFINITY, f64::min);

    EditAction::Crop {
        x: middle_x - new_half_size,
        y: middle_y - new_half_size,
        width: new_half_size * 2.0,
        height: new_half_size * 2.0,
    }
}

fn warn_on_transparency_loss(is_transparent: bool, format: Format, asset_id: Uuid) {
    if is_transparent && format == Format::Jpeg {
        tracing::warn!(
            target: LOG_TARGET,
            "Asset {asset_id} has transparency but the configured format is jpeg which does not support it, consider using a format that does, such as webp"
        );
    }
}

struct ImageFile<'a> {
    file_type: AssetFileType,
    format: &'a str,
    is_edited: bool,
    is_progressive: bool,
    is_transparent: bool,
}

fn get_image_file(
    storage: &StorageCore,
    asset: &ThumbnailAssetRow,
    file: ImageFile<'_>,
) -> FileUpsert {
    let path = storage.get_image_path(
        asset.owner_id,
        asset.id,
        ImagePathOptions {
            file_type: file.file_type,
            format: file.format,
            is_edited: file.is_edited,
        },
    );
    FileUpsert {
        asset_id: asset.id,
        file_type: file.file_type.as_str().to_owned(),
        path,
        is_edited: file.is_edited,
        is_progressive: file.is_progressive,
        is_transparent: file.is_transparent,
    }
}

async fn get_image_size(ctx: &Ctx, buffer: &[u8]) -> u32 {
    match image::get_image_dimensions(ctx, Input::Buffer(buffer.to_vec())).await {
        Ok((width, height)) => width.min(height),
        Err(error) => {
            tracing::debug!(target: LOG_TARGET, "Could not read embedded image dimensions: {error}");
            0
        }
    }
}

async fn extract_image(ctx: &Ctx, original_path: &str, min_size: u32) -> Option<Extracted> {
    let images = match exiftool::get_embedded_images(original_path, EMBEDDED_IMAGE_TAGS).await {
        Ok(images) => images,
        Err(error) => {
            tracing::debug!(target: LOG_TARGET, "Could not read embedded images from {original_path}: {error}");
            return None;
        }
    };
    let mut candidates = Vec::new();
    for embedded in images {
        if embedded
            .photometric_interpretation
            .is_some_and(|value| RAW_PHOTOMETRIC_INTERPRETATIONS.contains(&value))
        {
            continue;
        }
        let size = get_image_size(ctx, &embedded.buffer).await;
        candidates.push((size, embedded));
    }
    candidates.retain(|(size, _)| *size >= min_size);
    candidates.sort_by(|(a, _), (b, _)| b.cmp(a));
    candidates
        .into_iter()
        .next()
        .map(|(_, embedded)| Extracted {
            format: ExtractedFormat::for_tag(&embedded.tag),
            buffer: embedded.buffer,
        })
}

async fn extract_original_image(
    ctx: &Ctx,
    asset: &ThumbnailAssetRow,
    config: &ImageConfig,
    use_edits: bool,
) -> ApiResult<Original> {
    let is_extract_embedded =
        config.extract_embedded && mime_types::is_raw(&asset.original_file_name);
    let extracted = if is_extract_embedded {
        extract_image(ctx, &asset.original_path, config.preview.size.unwrap_or(0)).await
    } else {
        None
    };
    let is_equirectangular = asset.projection_type.as_deref() == Some("EQUIRECTANGULAR");
    let generate_fullsize = ((config.fullsize.enabled || is_equirectangular)
        && !mime_types::is_web_supported_image(&asset.original_path))
        || use_edits;
    let convert_fullsize = generate_fullsize
        && (use_edits
            || extracted.as_ref().is_none_or(|extracted| {
                !mime_types::is_web_supported_image(&format!(" .{}", extracted.format.as_str()))
            }));

    let profile = if is_srgb(
        asset.colorspace.as_deref(),
        asset.profile_description.as_deref(),
        asset.bits_per_sample,
    ) {
        native_core::colour::Profile::Srgb
    } else {
        image::parse_profile(&config.colorspace)
    };
    let orientation = match &extracted {
        Some(_) => asset.orientation.as_deref().and_then(js_int),
        None => None,
    };
    let input = match &extracted {
        Some(extracted) => Input::Buffer(extracted.buffer.clone()),
        None => Input::Path(asset.original_path.clone()),
    };
    let bitmap = image::decode_image(
        ctx,
        input,
        DecodeOptions {
            profile,
            strict: image::is_strict(),
            orientation,
            size: if convert_fullsize {
                None
            } else {
                config.preview.size
            },
        },
    )
    .await?;
    let is_transparent = bitmap.is_transparent();
    Ok(Original {
        extracted,
        bitmap,
        convert_fullsize,
        generate_fullsize,
        is_transparent,
    })
}

async fn generate_image_thumbnails(
    ctx: &Ctx,
    asset: &ThumbnailAssetRow,
    config: &ImageConfig,
    use_edits: bool,
) -> ApiResult<Generated> {
    let storage = StorageCore::from_ctx(ctx);
    let original = extract_original_image(ctx, asset, config, use_edits).await?;
    let bitmap = &original.bitmap;
    let is_transparent = original.is_transparent;

    let preview_format = config.preview.format();
    warn_on_transparency_loss(is_transparent, preview_format, asset.id);
    let thumbnail_format = config.thumbnail.format();
    warn_on_transparency_loss(is_transparent, thumbnail_format, asset.id);

    let preview_file = get_image_file(
        &storage,
        asset,
        ImageFile {
            file_type: AssetFileType::Preview,
            format: image::format_name(preview_format),
            is_edited: use_edits,
            is_progressive: config.preview.is_progressive_jpeg(),
            is_transparent,
        },
    );
    let thumbnail_file = get_image_file(
        &storage,
        asset,
        ImageFile {
            file_type: AssetFileType::Thumbnail,
            format: image::format_name(thumbnail_format),
            is_edited: use_edits,
            is_progressive: config.thumbnail.is_progressive_jpeg(),
            is_transparent,
        },
    );
    storage.ensure_folders(&preview_file.path)?;

    let edits = if use_edits {
        parse_edits(&asset.edits.0)
    } else {
        Vec::new()
    };
    let thumbnail_options = config
        .thumbnail
        .options(THUMBNAIL_DECODING_TIER, edits.clone());
    let preview_options = config.preview.options(0, edits.clone());

    let mut fullsize_file = None;
    let mut fullsize_options = None;
    if original.convert_fullsize {
        let fullsize_format = config.fullsize.format();
        warn_on_transparency_loss(is_transparent, fullsize_format, asset.id);
        fullsize_file = Some(get_image_file(
            &storage,
            asset,
            ImageFile {
                file_type: AssetFileType::Fullsize,
                format: image::format_name(fullsize_format),
                is_edited: use_edits,
                is_progressive: config.fullsize.is_progressive_jpeg(),
                is_transparent,
            },
        ));
        fullsize_options = Some(ThumbnailOptions {
            size: (fullsize_format == Format::Webp).then_some(FULLSIZE_WEBP_LIMIT),
            fit: Fit::Inside,
            ..config.fullsize.options(0, edits.clone())
        });
    } else if let Some(extracted) = original
        .extracted
        .as_ref()
        .filter(|extracted| original.generate_fullsize && extracted.format == ExtractedFormat::Jpeg)
    {
        let file = get_image_file(
            &storage,
            asset,
            ImageFile {
                file_type: AssetFileType::Fullsize,
                format: extracted.format.as_str(),
                is_edited: false,
                is_progressive: config.fullsize.is_progressive_jpeg(),
                is_transparent,
            },
        );
        storage.ensure_folders(&file.path)?;
        storage
            .create_or_overwrite_file(&file.path, &extracted.buffer)
            .await?;
        exiftool::write_exif(
            asset.orientation.as_deref(),
            asset.colorspace.as_deref(),
            &file.path,
        )
        .await;
        fullsize_file = Some(file);
    }

    let fullsize = async {
        match (&fullsize_file, &fullsize_options) {
            (Some(file), Some(options)) => {
                image::generate_thumbnail(ctx, bitmap, options, &file.path).await
            }
            _ => Ok(()),
        }
    };
    let (thumbhash, (), (), ()) = tokio::try_join!(
        image::generate_thumbhash(ctx, bitmap, &edits),
        image::generate_thumbnail(ctx, bitmap, &thumbnail_options, &thumbnail_file.path),
        image::generate_thumbnail(ctx, bitmap, &preview_options, &preview_file.path),
        fullsize,
    )?;

    if asset.projection_type.as_deref() == Some("EQUIRECTANGULAR") {
        let fullsize_copy = async {
            if let Some(file) = &fullsize_file {
                exiftool::copy_tag_group("XMP-GPano", &asset.original_path, &file.path).await;
            }
        };
        tokio::join!(
            exiftool::copy_tag_group("XMP-GPano", &asset.original_path, &preview_file.path),
            fullsize_copy,
        );
    }

    let decoded = Dimensions {
        width: f64::from(bitmap.width()),
        height: f64::from(bitmap.height()),
    };
    let fullsize = if use_edits {
        get_output_dimensions(&edits, decoded)
    } else {
        decoded
    };

    let mut files = vec![preview_file, thumbnail_file];
    files.extend(fullsize_file);
    Ok(Generated {
        files,
        thumbhash,
        fullsize_dimensions: (fullsize.width as i32, fullsize.height as i32),
    })
}

async fn generate_video_thumbnails(
    ctx: &Ctx,
    asset: &ThumbnailAssetRow,
    config: &ImageConfig,
) -> ApiResult<Generated> {
    let (Some(video_stream), Some(format)) = (&asset.video_stream, &asset.format) else {
        return Err(ApiError::internal(anyhow!(
            "Missing video metadata for asset {}",
            asset.id
        )));
    };
    let video_stream: crate::video::VideoStreamInfo =
        serde_json::from_value(video_stream.0.clone()).map_err(ApiError::internal)?;
    let format: crate::video::VideoFormat =
        serde_json::from_value(format.0.clone()).map_err(ApiError::internal)?;
    let storage = StorageCore::from_ctx(ctx);
    let preview_file = get_image_file(
        &storage,
        asset,
        ImageFile {
            file_type: AssetFileType::Preview,
            format: image::format_name(config.preview.format()),
            is_edited: false,
            is_progressive: config.preview.is_progressive_jpeg(),
            is_transparent: false,
        },
    );
    let thumbnail_file = get_image_file(
        &storage,
        asset,
        ImageFile {
            file_type: AssetFileType::Thumbnail,
            format: image::format_name(config.thumbnail.format()),
            is_edited: false,
            is_progressive: config.thumbnail.is_progressive_jpeg(),
            is_transparent: false,
        },
    );
    storage.ensure_folders(&preview_file.path)?;

    let ffmpeg = crate::video::get_ffmpeg_config(ctx).await?;
    let command = crate::video::CodecConfig::thumbnail(&ffmpeg)
        .get_command(
            crate::video::TranscodeTarget::Video,
            &video_stream,
            None,
            Some(&format),
        )
        .map_err(ApiError::internal)?;
    let frame = crate::video::get_video_frame(&asset.original_path, &command)
        .await
        .map_err(ApiError::internal)?;
    let bitmap = image::decode_image(
        ctx,
        Input::Buffer(frame),
        DecodeOptions {
            profile: image::parse_profile(&config.colorspace),
            strict: image::is_strict(),
            orientation: None,
            size: config.preview.size,
        },
    )
    .await?;

    let thumbnail_options = config
        .thumbnail
        .options(THUMBNAIL_DECODING_TIER, Vec::new());
    let preview_options = config.preview.options(0, Vec::new());
    let (thumbhash, (), ()) = tokio::try_join!(
        image::generate_thumbhash(ctx, &bitmap, &[]),
        image::generate_thumbnail(ctx, &bitmap, &thumbnail_options, &thumbnail_file.path),
        image::generate_thumbnail(ctx, &bitmap, &preview_options, &preview_file.path),
    )?;

    Ok(Generated {
        files: vec![preview_file, thumbnail_file],
        thumbhash,
        fullsize_dimensions: (
            i32::try_from(video_stream.width).unwrap_or(0),
            i32::try_from(video_stream.height).unwrap_or(0),
        ),
    })
}

async fn sync_files(
    ctx: &Ctx,
    old_files: &[&ThumbnailFile],
    new_files: &[FileUpsert],
) -> ApiResult<()> {
    let mut to_upsert = Vec::new();
    let mut paths_to_delete = Vec::new();
    let mut to_delete: Vec<&ThumbnailFile> = old_files.to_vec();

    for new_file in new_files {
        let existing = old_files.iter().find(|file| {
            file.file_type == new_file.file_type && file.is_edited == new_file.is_edited
        });
        if let Some(existing) = existing {
            to_delete.retain(|file| !std::ptr::eq(*file, *existing));
        }
        let changed = existing.is_none_or(|existing| {
            existing.path != new_file.path
                || existing.is_progressive != new_file.is_progressive
                || existing.is_transparent != new_file.is_transparent
        });
        if changed {
            to_upsert.push(new_file.clone());
            if let Some(existing) = existing.filter(|existing| existing.path != new_file.path) {
                tracing::debug!(
                    target: LOG_TARGET,
                    "Deleting old {} image for asset {} in favor of a replacement",
                    new_file.file_type,
                    new_file.asset_id
                );
                paths_to_delete.push(existing.path.clone());
            }
        }
    }

    if !to_upsert.is_empty() {
        repo::upsert_files(&ctx.db.jobs, &to_upsert).await?;
    }
    if !to_delete.is_empty() {
        paths_to_delete.extend(to_delete.iter().map(|file| file.path.clone()));
        let ids: Vec<Uuid> = to_delete.iter().map(|file| file.id).collect();
        repo::delete_files(&ctx.db.jobs, &ids).await?;
    }
    if !paths_to_delete.is_empty() {
        crate::jobs::queue_in(
            &ctx.db.jobs,
            [JobItem::FileDelete(DeleteFilesJob::new(paths_to_delete))],
        )
        .await?;
    }
    Ok(())
}

fn crop_box(edits: &[EditAction]) -> Option<BoundingBox> {
    edits.iter().find_map(|edit| match edit {
        EditAction::Crop {
            x,
            y,
            width,
            height,
        } => Some(BoundingBox {
            x1: *x,
            y1: *y,
            x2: x + width,
            y2: y + height,
        }),
        _ => None,
    })
}

async fn generate_edited_thumbnails(
    ctx: &Ctx,
    asset: &ThumbnailAssetRow,
    config: &ImageConfig,
) -> ApiResult<Option<Generated>> {
    if asset.asset_type != "IMAGE" || (asset.files.0.is_empty() && asset.edits.0.is_empty()) {
        return Ok(None);
    }
    let generated = if asset.edits.0.is_empty() {
        None
    } else {
        Some(generate_image_thumbnails(ctx, asset, config, true).await?)
    };

    let edits = parse_edits(&asset.edits.0);
    let crop = crop_box(&edits);
    let original = get_dimensions(
        asset.exif_image_width,
        asset.exif_image_height,
        asset.orientation.as_deref(),
    );

    let faces = repo::get_faces(&ctx.db.jobs, asset.id).await?;
    let ocr = repo::get_ocr_by_asset_id(&ctx.db.jobs, asset.id).await?;

    let face_statuses = editor::check_face_visibility(&faces, original, crop);
    let ids = |faces: &[FaceVisibilityRow]| faces.iter().map(|face| face.id).collect::<Vec<_>>();
    repo::update_face_visibility(
        &ctx.db.jobs,
        &ids(&face_statuses.visible),
        &ids(&face_statuses.hidden),
    )
    .await?;

    let ocr_statuses = editor::check_ocr_visibility(&ocr, original, crop);
    let searchable: &[OcrVisibilityRow] = if crop.is_some() {
        &ocr_statuses.visible
    } else {
        &ocr
    };
    let search_text = searchable
        .iter()
        .flat_map(|item| tokenize_for_search(&item.text))
        .collect::<Vec<_>>()
        .join(" ");
    let ocr_ids = |items: &[OcrVisibilityRow]| items.iter().map(|item| item.id).collect::<Vec<_>>();
    repo::update_ocr_visibilities(
        &ctx.db.jobs,
        asset.id,
        &ocr_ids(&ocr_statuses.visible),
        &ocr_ids(&ocr_statuses.hidden),
        &search_text,
    )
    .await?;

    Ok(generated)
}

async fn update_thumbhash(ctx: &Ctx, asset: &ThumbnailAssetRow, thumbhash: &[u8]) -> ApiResult<()> {
    if asset.thumbhash.as_deref() != Some(thumbhash) {
        repo::update_thumbhash(&ctx.db.jobs, asset.id, thumbhash).await?;
    }
    Ok(())
}

fn missing_asset(id: Uuid) -> JobResult {
    tracing::warn!(
        target: LOG_TARGET,
        "Thumbnail generation failed for asset {id}: not found in database or missing metadata"
    );
    Ok(JobStatus::Failed)
}

pub async fn handle_queue_generate_thumbnails(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::AssetGenerateThumbnailsQueueAll(job) = item else {
        return Ok(JobStatus::Skipped);
    };
    let force = job.force.unwrap_or(false);
    let config = image_config(&ctx).await?;

    let assets =
        repo::stream_for_thumbnail_job(&ctx.db.jobs, force, config.fullsize.enabled).await?;
    for batch in assets.chunks(PAGINATION_SIZE) {
        let mut jobs = Vec::new();
        for asset in batch {
            if force || !asset.is_edited {
                jobs.push(JobItem::AssetGenerateThumbnails(EntityJob::new(asset.id)));
            }
            if asset.is_edited {
                jobs.push(JobItem::AssetEditThumbnailGeneration(EntityJob::new(
                    asset.id,
                )));
            }
        }
        crate::jobs::queue_in(&ctx.db.jobs, jobs).await?;
    }

    let people = repo::get_people_for_thumbnails(&ctx.db.jobs, (!force).then_some("")).await?;
    for batch in people.chunks(PAGINATION_SIZE) {
        let mut jobs = Vec::new();
        for person in batch {
            if person.face_asset_id.is_none() {
                let Some(face) =
                    face_repo::get_random_face(&ctx.db.jobs, person.person_group_id).await?
                else {
                    continue;
                };
                person_repo::update(
                    &ctx.db.jobs,
                    &PersonUpdate {
                        face_asset_id: Some(face.id),
                        ..PersonUpdate::new(person.owner_id, person.person_group_id)
                    },
                )
                .await?;
            }
            jobs.push(JobItem::PersonGenerateThumbnail(PersonJob {
                owner_id: person.owner_id,
                person_group_id: person.person_group_id,
            }));
        }
        crate::jobs::queue_in(&ctx.db.jobs, jobs).await?;
    }

    Ok(JobStatus::Success)
}

pub async fn handle_generate_thumbnails(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::AssetGenerateThumbnails(job) = item else {
        return Ok(JobStatus::Skipped);
    };
    let id = job.id;
    let asset = repo::get_for_generate_thumbnail_job(&ctx.db.jobs, id).await?;
    let config = image_config(&ctx).await?;
    let Some(asset) = asset else {
        return missing_asset(id);
    };

    if asset.visibility == "hidden" {
        tracing::trace!(target: LOG_TARGET, "Thumbnail generation skipped for asset {id}: not visible");
        return Ok(JobStatus::Skipped);
    }

    let mut generated = if asset.asset_type == "VIDEO"
        || asset.original_file_name.to_lowercase().ends_with(".gif")
    {
        tracing::trace!(target: LOG_TARGET, "Thumbnail generation for video {id} {}", asset.original_path);
        generate_video_thumbnails(&ctx, &asset, &config).await?
    } else if asset.asset_type == "IMAGE" {
        tracing::trace!(target: LOG_TARGET, "Thumbnail generation for image {id} {}", asset.original_path);
        generate_image_thumbnails(&ctx, &asset, &config, false).await?
    } else {
        tracing::warn!(
            target: LOG_TARGET,
            "Skipping thumbnail generation for asset {id}: {} is not an image or video",
            asset.asset_type
        );
        return Ok(JobStatus::Skipped);
    };

    let edited = generate_edited_thumbnails(&ctx, &asset, &config).await?;
    if let Some(edited) = &edited {
        generated.files.extend(edited.files.iter().cloned());
    }

    let old_files: Vec<&ThumbnailFile> = asset.files.0.iter().collect();
    sync_files(&ctx, &old_files, &generated.files).await?;
    let thumbhash = edited
        .as_ref()
        .map_or(&generated.thumbhash, |edited| &edited.thumbhash);
    update_thumbhash(&ctx, &asset, thumbhash).await?;

    Ok(JobStatus::Success)
}

pub async fn handle_asset_edit_thumbnail_generation(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::AssetEditThumbnailGeneration(job) = item else {
        return Ok(JobStatus::Skipped);
    };
    let id = job.id;
    let asset = repo::get_for_generate_thumbnail_job(&ctx.db.jobs, id).await?;
    let config = image_config(&ctx).await?;
    let Some(asset) = asset else {
        return missing_asset(id);
    };

    let generated = generate_edited_thumbnails(&ctx, &asset, &config).await?;
    let old_files: Vec<&ThumbnailFile> =
        asset.files.0.iter().filter(|file| file.is_edited).collect();
    let new_files = generated
        .as_ref()
        .map(|generated| generated.files.as_slice())
        .unwrap_or_default();
    sync_files(&ctx, &old_files, new_files).await?;

    let thumbhash = match &generated {
        Some(generated) => generated.thumbhash.clone(),
        None => {
            let original = extract_original_image(&ctx, &asset, &config, false).await?;
            image::generate_thumbhash(&ctx, &original.bitmap, &[]).await?
        }
    };
    update_thumbhash(&ctx, &asset, &thumbhash).await?;

    let (width, height) = match &generated {
        Some(generated) => generated.fullsize_dimensions,
        None => {
            let dimensions = get_dimensions(
                asset.exif_image_width,
                asset.exif_image_height,
                asset.orientation.as_deref(),
            );
            (dimensions.width as i32, dimensions.height as i32)
        }
    };
    repo::update_dimensions(&ctx.db.jobs, asset.id, width, height).await?;

    Ok(JobStatus::Success)
}

pub async fn handle_generate_person_thumbnail(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::PersonGenerateThumbnail(PersonJob {
        owner_id,
        person_group_id,
    }) = item
    else {
        return Ok(JobStatus::Skipped);
    };
    let config = image_config(&ctx).await?;
    let Some(data) =
        repo::get_data_for_thumbnail_generation_job(&ctx.db.jobs, owner_id, person_group_id)
            .await?
    else {
        tracing::error!(target: LOG_TARGET, "Could not generate person thumbnail for {person_group_id}: missing data");
        return Ok(JobStatus::Failed);
    };

    let edits = parse_edits(&data.edits.0);
    let orientation_edits: Vec<EditAction> = edits
        .into_iter()
        .filter(|edit| !matches!(edit, EditAction::Crop { .. }))
        .collect();
    let input = if data.asset_type == "VIDEO" {
        let Some(preview_path) = data.preview_path.clone() else {
            tracing::error!(
                target: LOG_TARGET,
                "Could not generate person thumbnail for video {person_group_id}: missing preview path"
            );
            return Ok(JobStatus::Failed);
        };
        Input::Path(preview_path)
    } else if config.extract_embedded && mime_types::is_raw(&data.original_path) {
        match extract_image(&ctx, &data.original_path, config.preview.size.unwrap_or(0)).await {
            Some(extracted) => Input::Buffer(extracted.buffer),
            None => Input::Path(data.original_path.clone()),
        }
    } else {
        Input::Path(data.original_path.clone())
    };

    let orientation = if input.is_buffer() {
        data.exif_orientation.as_deref().and_then(js_int)
    } else {
        None
    };
    let decoded = image::decode_image(
        &ctx,
        input,
        DecodeOptions {
            profile: image::parse_profile(&config.colorspace),
            strict: image::is_strict(),
            orientation,
            size: None,
        },
    )
    .await?;

    let storage = StorageCore::from_ctx(&ctx);
    let thumbnail_path = storage.get_person_thumbnail_path(
        owner_id,
        person_group_id,
        image::format_name(config.thumbnail.format()),
    );
    storage.ensure_folders(&thumbnail_path)?;

    let crop = get_crop(
        (f64::from(data.old_width), f64::from(data.old_height)),
        (f64::from(decoded.width()), f64::from(decoded.height())),
        (
            f64::from(data.x1),
            f64::from(data.y1),
            f64::from(data.x2),
            f64::from(data.y2),
        ),
    );
    let mut thumbnail_edits = vec![crop];
    thumbnail_edits.extend(orientation_edits);
    let options = ThumbnailOptions {
        size: Some(FACE_THUMBNAIL_SIZE),
        ..config
            .thumbnail
            .options(THUMBNAIL_DECODING_TIER, thumbnail_edits)
    };
    image::generate_thumbnail(&ctx, &decoded, &options, &thumbnail_path).await?;

    person_repo::update(
        &ctx.db.jobs,
        &PersonUpdate {
            thumbnail_path: Some(thumbnail_path.clone()),
            ..PersonUpdate::new(owner_id, person_group_id)
        },
    )
    .await?;
    if !data.thumbnail_path.is_empty() && data.thumbnail_path != thumbnail_path {
        crate::jobs::queue_in(
            &ctx.db.jobs,
            [JobItem::FileDelete(DeleteFilesJob::new([
                data.thumbnail_path
            ]))],
        )
        .await?;
    }

    Ok(JobStatus::Success)
}
