use std::sync::{Arc, Mutex};

use anyhow::anyhow;
use immich_core::{ApiError, ApiResult};
use immich_openapi::QueueName;
use native_core::colour::Profile;
use native_core::image::{self as native, Crop, Decode, Fit, Step, Transform};
use native_core::io::{Effort, Encode, Format, Source};
use native_core::vips;
use rayon::{ThreadPool, ThreadPoolBuilder};

use crate::asset::transform::EditAction;
use crate::ctx::Ctx;

const STACK_SIZE: usize = 8 << 20;
const THUMBHASH_SIZE: u32 = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Input {
    Path(String),
    Buffer(Vec<u8>),
}

impl Input {
    fn source(&self) -> Source<'_> {
        match self {
            Input::Path(path) => Source::File(path),
            Input::Buffer(buffer) => Source::Buffer(buffer),
        }
    }

    pub fn is_buffer(&self) -> bool {
        matches!(self, Input::Buffer(_))
    }
}

#[derive(Clone)]
pub struct Bitmap(Arc<native::Bitmap>);

impl Bitmap {
    pub fn width(&self) -> u32 {
        self.0.width()
    }

    pub fn height(&self) -> u32 {
        self.0.height()
    }

    pub fn is_transparent(&self) -> bool {
        self.0.has_alpha()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DecodeOptions {
    pub profile: Profile,
    pub strict: bool,
    pub orientation: Option<i32>,
    pub size: Option<u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ThumbnailOptions {
    pub format: Format,
    pub quality: u32,
    pub progressive: bool,
    pub effort: Effort,
    pub decoding_tier: u32,
    pub size: Option<u32>,
    pub fit: Fit,
    pub edits: Vec<EditAction>,
}

pub fn parse_format(value: &str) -> Format {
    match value {
        "webp" => Format::Webp,
        "jxl" => Format::Jxl,
        _ => Format::Jpeg,
    }
}

pub fn format_name(format: Format) -> &'static str {
    match format {
        Format::Jpeg => "jpeg",
        Format::Jxl => "jxl",
        Format::Webp => "webp",
    }
}

pub fn parse_effort(value: &str) -> Effort {
    match value {
        "low" => Effort::Low,
        "high" => Effort::High,
        "max" => Effort::Max,
        _ => Effort::Medium,
    }
}

pub fn parse_profile(value: &str) -> Profile {
    match value {
        "srgb" => Profile::Srgb,
        _ => Profile::P3,
    }
}

pub fn is_strict() -> bool {
    std::env::var("IMMICH_PROCESS_INVALID_IMAGES").as_deref() != Ok("true")
}

fn step_for(edit: &EditAction) -> Option<Step> {
    match edit {
        EditAction::Rotate { angle } if *angle == 90.0 => Some(Step::Rotate90),
        EditAction::Rotate { angle } if *angle == 180.0 => Some(Step::Rotate180),
        EditAction::Rotate { angle } if *angle == 270.0 => Some(Step::Rotate270),
        EditAction::Mirror { horizontal: true } => Some(Step::MirrorHorizontal),
        EditAction::Mirror { horizontal: false } => Some(Step::MirrorVertical),
        _ => None,
    }
}

fn to_u32(value: f64) -> u32 {
    if value.is_finite() && value > 0.0 {
        value.min(f64::from(u32::MAX)) as u32
    } else {
        0
    }
}

pub fn transform(size: Option<u32>, fit: Fit, edits: &[EditAction]) -> Transform {
    let crop = edits.iter().find_map(|edit| match edit {
        EditAction::Crop {
            x,
            y,
            width,
            height,
        } => Some(Crop {
            left: to_u32(*x),
            top: to_u32(*y),
            width: to_u32(*width),
            height: to_u32(*height),
        }),
        _ => None,
    });
    Transform {
        crop,
        steps: edits.iter().filter_map(step_for).collect(),
        size,
        fit,
    }
}

struct MediaPool {
    threads: usize,
    pool: Arc<ThreadPool>,
}

static POOL: Mutex<Option<MediaPool>> = Mutex::new(None);

fn pool_with(threads: usize) -> ApiResult<Arc<ThreadPool>> {
    let threads = threads.max(1);
    let mut guard = POOL
        .lock()
        .map_err(|_| ApiError::internal(anyhow!("the media pool lock is poisoned")))?;
    if let Some(current) = guard.as_ref()
        && current.threads == threads
    {
        return Ok(current.pool.clone());
    }
    let pool = Arc::new(
        ThreadPoolBuilder::new()
            .num_threads(threads)
            .thread_name(|index| format!("immich-media-{index}"))
            .stack_size(STACK_SIZE)
            .panic_handler(|_| {})
            .build()
            .map_err(ApiError::internal)?,
    );
    *guard = Some(MediaPool {
        threads,
        pool: pool.clone(),
    });
    Ok(pool)
}

async fn pool(ctx: &Ctx) -> ApiResult<Arc<ThreadPool>> {
    let config = ctx.config.config().await;
    pool_with(crate::jobs::runtime::concurrency_for(
        &config,
        QueueName::ThumbnailGeneration,
    ))
}

pub async fn run<T, F>(ctx: &Ctx, work: F) -> ApiResult<T>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, vips::Error> + Send + 'static,
{
    let pool = pool(ctx).await?;
    let (sender, receiver) = tokio::sync::oneshot::channel();
    pool.spawn(move || {
        let _ = sender.send(work());
    });
    receiver
        .await
        .map_err(|_| ApiError::internal(anyhow!("the image task stopped unexpectedly")))?
        .map_err(|error| ApiError::internal(anyhow!("{error}")))
}

pub async fn decode_image(ctx: &Ctx, input: Input, options: DecodeOptions) -> ApiResult<Bitmap> {
    run(ctx, move || {
        let decode = Decode {
            profile: options.profile,
            strict: options.strict,
            orientation: options.orientation,
            size: options.size,
        };
        native::Bitmap::decode(input.source(), &decode).map(|bitmap| Bitmap(Arc::new(bitmap)))
    })
    .await
}

pub async fn generate_thumbnail(
    ctx: &Ctx,
    image: &Bitmap,
    options: &ThumbnailOptions,
    output: &str,
) -> ApiResult<()> {
    let bitmap = image.0.clone();
    let encode = Encode {
        format: options.format,
        quality: options.quality,
        progressive: options.progressive,
        effort: options.effort,
        decoding_tier: options.decoding_tier,
    };
    let transform = transform(options.size, options.fit, &options.edits);
    let output = output.to_owned();
    run(ctx, move || bitmap.save(&transform, encode, &output)).await
}

pub async fn generate_thumbhash(
    ctx: &Ctx,
    image: &Bitmap,
    edits: &[EditAction],
) -> ApiResult<Vec<u8>> {
    let bitmap = image.0.clone();
    let transform = transform(Some(THUMBHASH_SIZE), Fit::Inside, edits);
    let (data, width, height) = run(ctx, move || bitmap.rgba(&transform)).await?;
    super::thumbhash::rgba_to_thumb_hash(width as usize, height as usize, &data)
        .map_err(|error| ApiError::internal(anyhow!(error)))
}

pub async fn get_image_dimensions(ctx: &Ctx, input: Input) -> ApiResult<(u32, u32)> {
    run(ctx, move || {
        input
            .source()
            .dimensions()
            .map(|dimensions| (dimensions.width, dimensions.height))
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transform_maps_edits_in_order() {
        let edits = [
            EditAction::Rotate { angle: 90.0 },
            EditAction::Crop {
                x: 10.0,
                y: 20.0,
                width: 30.0,
                height: 40.0,
            },
            EditAction::Mirror { horizontal: true },
            EditAction::Rotate { angle: 45.0 },
            EditAction::Mirror { horizontal: false },
        ];
        let result = transform(Some(250), Fit::Outside, &edits);
        assert_eq!(
            result.crop,
            Some(Crop {
                left: 10,
                top: 20,
                width: 30,
                height: 40
            })
        );
        assert_eq!(
            result.steps,
            vec![Step::Rotate90, Step::MirrorHorizontal, Step::MirrorVertical]
        );
        assert_eq!(result.size, Some(250));
        assert_eq!(result.fit, Fit::Outside);
    }

    #[test]
    fn parses_config_values() {
        assert_eq!(parse_format("webp"), Format::Webp);
        assert_eq!(parse_format("jxl"), Format::Jxl);
        assert_eq!(parse_format("jpeg"), Format::Jpeg);
        assert_eq!(parse_effort("max"), Effort::Max);
        assert_eq!(parse_profile("srgb"), Profile::Srgb);
        assert_eq!(parse_profile("p3"), Profile::P3);
    }

    #[test]
    fn pool_is_rebuilt_when_the_size_changes() {
        let first = pool_with(2).ok();
        let same = pool_with(2).ok();
        let resized = pool_with(3).ok();
        assert!(matches!((&first, &same), (Some(a), Some(b)) if Arc::ptr_eq(a, b)));
        assert!(matches!((&first, &resized), (Some(a), Some(b)) if !Arc::ptr_eq(a, b)));
        assert_eq!(resized.map(|pool| pool.current_num_threads()), Some(3));
    }

    #[test]
    fn decodes_and_saves_through_native_core() {
        let mut png = Vec::new();
        ::image::DynamicImage::new_rgba8(800, 600)
            .write_to(
                &mut std::io::Cursor::new(&mut png),
                ::image::ImageFormat::Png,
            )
            .unwrap_or_default();
        let decode = Decode {
            profile: Profile::P3,
            strict: true,
            orientation: None,
            size: None,
        };
        let Ok(bitmap) = native::Bitmap::decode(Source::Buffer(&png), &decode) else {
            panic!("png does not decode");
        };
        assert_eq!((bitmap.width(), bitmap.height()), (800, 600));
        assert!(bitmap.has_alpha());

        let dir = std::env::temp_dir().join(format!("immich-media-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap_or_default();
        let output = dir.join("thumb.webp").to_string_lossy().into_owned();
        let encode = Encode {
            format: Format::Webp,
            quality: 80,
            progressive: false,
            effort: Effort::Medium,
            decoding_tier: 4,
        };
        let saved = bitmap.save(&transform(Some(360), Fit::Outside, &[]), encode, &output);
        assert!(saved.is_ok(), "{saved:?}");
        let dimensions = Source::File(&output).dimensions().ok();
        assert_eq!(dimensions.map(|d| (d.width, d.height)), Some((480, 360)));

        let pixels = bitmap.rgba(&transform(Some(THUMBHASH_SIZE), Fit::Inside, &[]));
        let Ok((data, width, height)) = pixels else {
            panic!("no pixels");
        };
        assert_eq!((width, height), (100, 75));
        assert!(
            crate::media::thumbhash::rgba_to_thumb_hash(width as usize, height as usize, &data)
                .is_ok()
        );
        std::fs::remove_dir_all(&dir).unwrap_or_default();
        assert!(native::Bitmap::decode(Source::Buffer(b"not an image"), &decode).is_err());
    }
}
