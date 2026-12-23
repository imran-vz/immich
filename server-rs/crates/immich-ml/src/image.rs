use rs_vips::VipsImage;
use rs_vips::enums::{BandFormat, Intent, Interpretation};
use rs_vips::voption::{Setter, VOption};
use turbojpeg::{Colorspace, Decompressor, Image, PixelFormat};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbImage {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct ImageError(pub String);

impl From<native_core::vips::Error> for ImageError {
    fn from(error: native_core::vips::Error) -> Self {
        Self(error.to_string())
    }
}

impl From<rs_vips::error::Error> for ImageError {
    fn from(error: rs_vips::error::Error) -> Self {
        rs_vips::Vips::error_clear();
        Self(error.to_string())
    }
}

impl RgbImage {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            data: vec![0; width * height * 3],
        }
    }

    pub fn pixel(&self, x: usize, y: usize) -> [u8; 3] {
        let offset = (y * self.width + x) * 3;
        [
            self.data[offset],
            self.data[offset + 1],
            self.data[offset + 2],
        ]
    }
}

fn mul_div_255(a: i32, b: i32) -> i32 {
    let tmp = a * b + 128;
    ((tmp >> 8) + tmp) >> 8
}

const ICC_PROFILE: &str = "icc-profile-data";
const JPEG_ICC_MARKER: &[u8] = b"ICC_PROFILE\0";

fn jpeg_has_icc(bytes: &[u8]) -> bool {
    let mut offset = 2;
    while let [0xff, marker, high, low, ..] = bytes.get(offset..).unwrap_or_default() {
        let (marker, length) = (*marker, usize::from(*high) << 8 | usize::from(*low));
        if marker == 0xda || length < 2 {
            return false;
        }
        let payload = bytes
            .get(offset + 4..offset + 2 + length)
            .unwrap_or_default();
        if marker == 0xe2 && payload.starts_with(JPEG_ICC_MARKER) {
            return true;
        }
        offset += 2 + length;
    }
    false
}

fn decode_jpeg(bytes: &[u8]) -> Option<RgbImage> {
    if !bytes.starts_with(&[0xff, 0xd8, 0xff]) || jpeg_has_icc(bytes) {
        return None;
    }
    let mut decompressor = Decompressor::new().ok()?;
    let header = decompressor.read_header(bytes).ok()?;
    if matches!(header.colorspace, Colorspace::CMYK | Colorspace::YCCK) {
        return None;
    }
    let mut image = RgbImage::new(header.width, header.height);
    let target = Image {
        pixels: image.data.as_mut_slice(),
        width: header.width,
        pitch: header.width * 3,
        height: header.height,
        format: PixelFormat::RGB,
    };
    decompressor.decompress(bytes, target).ok()?;
    Some(image)
}

pub fn decode(bytes: &[u8]) -> Result<RgbImage, ImageError> {
    if let Some(image) = decode_jpeg(bytes) {
        return Ok(image);
    }
    native_core::vips::init()?;
    let image = VipsImage::new_from_buffer(bytes, "")?;
    let width = usize::try_from(image.get_width()).unwrap_or(0);
    let height = usize::try_from(image.get_height()).unwrap_or(0);
    let bands = usize::try_from(image.get_bands()).unwrap_or(0);
    let cmyk = image.get_interpretation()? == Interpretation::Cmyk && bands >= 4;
    let samples: Vec<u8> = match image.get_format()? {
        BandFormat::Uchar => native_core::vips::read::<u8>(&image)?,
        BandFormat::Ushort => {
            let wide = native_core::vips::read::<u16>(&image)?;
            if bands <= 2 {
                wide.into_iter().map(|value| value.min(255) as u8).collect()
            } else {
                wide.into_iter().map(|value| (value >> 8) as u8).collect()
            }
        }
        _ => native_core::vips::read::<u8>(&image.cast(BandFormat::Uchar)?)?,
    };
    if width == 0 || height == 0 || bands == 0 {
        return Ok(RgbImage {
            width,
            height,
            data: Vec::new(),
        });
    }
    let profile = rgb_profile(&image)?;
    let mut data = Vec::with_capacity(width * height * 3);
    for pixel in samples.chunks_exact(bands) {
        if cmyk {
            let nk = 255 - i32::from(pixel[3]);
            for &channel in &pixel[..3] {
                data.push((nk - mul_div_255(i32::from(channel), nk)).clamp(0, 255) as u8);
            }
        } else if bands >= 3 {
            data.extend_from_slice(&pixel[..3]);
        } else {
            data.extend_from_slice(&[pixel[0]; 3]);
        }
    }
    let image = RgbImage {
        width,
        height,
        data,
    };
    match profile {
        Some(profile) => to_srgb(&image, &profile),
        None => Ok(image),
    }
}

fn rgb_profile(image: &VipsImage) -> Result<Option<Vec<u8>>, ImageError> {
    if image.get_typeof(ICC_PROFILE)? == 0 {
        return Ok(None);
    }
    let profile = image.get_blob(ICC_PROFILE)?;
    let is_rgb = profile.get(16..20) == Some(b"RGB ".as_slice());
    Ok(is_rgb.then_some(profile))
}

fn to_srgb(image: &RgbImage, profile: &[u8]) -> Result<RgbImage, ImageError> {
    let dimension = |value: usize| {
        i32::try_from(value)
            .map_err(|_| ImageError(format!("image dimension {value} is too large")))
    };
    let mut tagged = VipsImage::new_from_memory_copy(
        &image.data,
        dimension(image.width)?,
        dimension(image.height)?,
        3,
        BandFormat::Uchar,
    )?;
    tagged.set_blob_copy(ICC_PROFILE, profile)?;
    let converted = tagged.icc_transform_with_opts(
        "srgb",
        VOption::new()
            .set("embedded", true)
            .set("intent", Intent::Perceptual as i32),
    )?;
    Ok(RgbImage {
        width: image.width,
        height: image.height,
        data: native_core::vips::read::<u8>(&converted)?,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PilFilter {
    Nearest,
    Box,
    Bilinear,
    Hamming,
    Bicubic,
    Lanczos,
}

impl PilFilter {
    pub fn from_name(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "nearest" => Some(Self::Nearest),
            "box" => Some(Self::Box),
            "bilinear" => Some(Self::Bilinear),
            "hamming" => Some(Self::Hamming),
            "bicubic" => Some(Self::Bicubic),
            "lanczos" => Some(Self::Lanczos),
            _ => None,
        }
    }

    fn support(self) -> f64 {
        match self {
            Self::Nearest | Self::Box => 0.5,
            Self::Bilinear | Self::Hamming => 1.0,
            Self::Bicubic => 2.0,
            Self::Lanczos => 3.0,
        }
    }

    fn weight(self, x: f64) -> f64 {
        match self {
            Self::Nearest | Self::Box => {
                if x > -0.5 && x <= 0.5 {
                    1.0
                } else {
                    0.0
                }
            }
            Self::Bilinear => {
                let x = x.abs();
                if x < 1.0 { 1.0 - x } else { 0.0 }
            }
            Self::Hamming => {
                let x = x.abs();
                if x == 0.0 {
                    1.0
                } else if x >= 1.0 {
                    0.0
                } else {
                    let scaled = x * std::f64::consts::PI;
                    (scaled.sin() / scaled) * (0.54 + 0.46 * scaled.cos())
                }
            }
            Self::Bicubic => {
                let a = -0.5;
                let x = x.abs();
                if x < 1.0 {
                    ((a + 2.0) * x - (a + 3.0)) * x * x + 1.0
                } else if x < 2.0 {
                    (((x - 5.0) * x + 8.0) * x - 4.0) * a
                } else {
                    0.0
                }
            }
            Self::Lanczos => {
                if (-3.0..3.0).contains(&x) {
                    sinc(x) * sinc(x / 3.0)
                } else {
                    0.0
                }
            }
        }
    }
}

fn sinc(x: f64) -> f64 {
    if x == 0.0 {
        return 1.0;
    }
    let scaled = x * std::f64::consts::PI;
    scaled.sin() / scaled
}

const PRECISION_BITS: u32 = 32 - 8 - 2;

struct Coefficients {
    size: usize,
    bounds: Vec<(usize, usize)>,
    weights: Vec<i32>,
}

impl Coefficients {
    fn new(input: usize, output: usize, filter: PilFilter) -> Self {
        let scale = input as f32 as f64 / output as f64;
        let filter_scale = scale.max(1.0);
        let support = filter.support() * filter_scale;
        let size = support.ceil() as usize * 2 + 1;
        let mut bounds = Vec::with_capacity(output);
        let mut weights = vec![0_i32; output * size];
        let mut row = vec![0.0_f64; size];
        for (index, chunk) in weights.chunks_exact_mut(size).enumerate() {
            let center = (index as f64 + 0.5) * scale;
            let inverse = 1.0 / filter_scale;
            let min = ((center - support + 0.5) as i64).max(0) as usize;
            let max = ((center + support + 0.5) as i64).min(input as i64) as usize;
            let count = max.saturating_sub(min);
            let mut total = 0.0;
            for (offset, slot) in row.iter_mut().enumerate().take(count) {
                let weight = filter.weight(((offset + min) as f64 - center + 0.5) * inverse);
                *slot = weight;
                total += weight;
            }
            for (slot, weight) in chunk.iter_mut().zip(row.iter()).take(count) {
                let normalized = if total == 0.0 {
                    *weight
                } else {
                    weight / total
                };
                let fixed = normalized * f64::from(1_u32 << PRECISION_BITS);
                *slot = if normalized < 0.0 {
                    (fixed - 0.5) as i32
                } else {
                    (fixed + 0.5) as i32
                };
            }
            bounds.push((min, count));
        }
        Self {
            size,
            bounds,
            weights,
        }
    }

    fn apply(&self, index: usize, sample: impl Fn(usize) -> u8) -> u8 {
        let (min, count) = self.bounds[index];
        let weights = &self.weights[index * self.size..index * self.size + count];
        let mut sum: i32 = 1 << (PRECISION_BITS - 1);
        for (offset, weight) in weights.iter().enumerate() {
            sum = sum.wrapping_add(i32::from(sample(min + offset)).wrapping_mul(*weight));
        }
        (sum >> PRECISION_BITS).clamp(0, 255) as u8
    }
}

fn resize_nearest(image: &RgbImage, width: usize, height: usize) -> RgbImage {
    let mut out = RgbImage::new(width, height);
    let scale_x = image.width as f64 / width as f64;
    let scale_y = image.height as f64 / height as f64;
    for y in 0..height {
        let source_y = ((scale_y * (y as f64 + 0.5)) as usize).min(image.height - 1);
        for x in 0..width {
            let source_x = ((scale_x * (x as f64 + 0.5)) as usize).min(image.width - 1);
            let from = (source_y * image.width + source_x) * 3;
            let to = (y * width + x) * 3;
            out.data[to..to + 3].copy_from_slice(&image.data[from..from + 3]);
        }
    }
    out
}

pub fn pil_resize(
    image: &RgbImage,
    width: usize,
    height: usize,
    filter: PilFilter,
) -> Result<RgbImage, ImageError> {
    if width == 0 || height == 0 || image.width == 0 || image.height == 0 {
        return Err(ImageError("height and width must be > 0".to_owned()));
    }
    if width == image.width && height == image.height {
        return Ok(image.clone());
    }
    if filter == PilFilter::Nearest {
        return Ok(resize_nearest(image, width, height));
    }
    let horizontal = Coefficients::new(image.width, width, filter);
    let vertical = Coefficients::new(image.height, height, filter);
    let first_row = vertical.bounds[0].0;
    let last_row = vertical.bounds[height - 1].0 + vertical.bounds[height - 1].1;
    let source = if width != image.width {
        let rows = last_row - first_row;
        let mut temp = RgbImage::new(width, rows);
        for row in 0..rows {
            let input = &image.data
                [(row + first_row) * image.width * 3..(row + first_row + 1) * image.width * 3];
            let output = &mut temp.data[row * width * 3..(row + 1) * width * 3];
            for x in 0..width {
                for channel in 0..3 {
                    output[x * 3 + channel] =
                        horizontal.apply(x, |column| input[column * 3 + channel]);
                }
            }
        }
        temp
    } else {
        image.clone()
    };
    let offset = if width != image.width { first_row } else { 0 };
    if height == image.height {
        return Ok(source);
    }
    let mut out = RgbImage::new(width, height);
    let stride = width * 3;
    for y in 0..height {
        for x in 0..stride {
            out.data[y * stride + x] =
                vertical.apply(y, |row| source.data[(row - offset) * stride + x]);
        }
    }
    Ok(out)
}

pub fn pil_crop(image: &RgbImage, left: i64, upper: i64, right: i64, lower: i64) -> RgbImage {
    let width = usize::try_from(right - left).unwrap_or(0);
    let height = usize::try_from(lower - upper).unwrap_or(0);
    let mut out = RgbImage::new(width, height);
    for y in 0..height {
        let source_y = upper + y as i64;
        if source_y < 0 || source_y >= image.height as i64 {
            continue;
        }
        for x in 0..width {
            let source_x = left + x as i64;
            if source_x < 0 || source_x >= image.width as i64 {
                continue;
            }
            let from = (source_y as usize * image.width + source_x as usize) * 3;
            let to = (y * width + x) * 3;
            out.data[to..to + 3].copy_from_slice(&image.data[from..from + 3]);
        }
    }
    out
}

pub fn pil_rotate_90(image: &RgbImage) -> RgbImage {
    let mut out = RgbImage::new(image.height, image.width);
    for y in 0..image.height {
        for x in 0..image.width {
            let from = (y * image.width + x) * 3;
            let to = ((image.width - 1 - x) * image.height + y) * 3;
            out.data[to..to + 3].copy_from_slice(&image.data[from..from + 3]);
        }
    }
    out
}

const COEF_BITS: i32 = 11;
const COEF_SCALE: f32 = (1 << COEF_BITS) as f32;
const SIMD_U8_LANES: usize = 16;
const SIMD_I16_LANES: usize = 8;

fn round_short(value: f32) -> i32 {
    value.round_ties_even() as i32
}

struct Taps {
    index: Vec<usize>,
    next: Vec<usize>,
    weights: Vec<(i32, i32)>,
}

fn linear_taps(source: usize, target: usize, clamp_weights: bool) -> Taps {
    let scale = 1.0 / (target as f64 / source as f64);
    let last = source as i64 - 1;
    let mut taps = Taps {
        index: Vec::with_capacity(target),
        next: Vec::with_capacity(target),
        weights: Vec::with_capacity(target),
    };
    for position in 0..target {
        let mut fraction = ((position as f64 + 0.5) * scale - 0.5) as f32;
        let mut start = fraction.floor() as i64;
        fraction -= start as f32;
        if clamp_weights {
            if start < 0 {
                fraction = 0.0;
                start = 0;
            }
            if start >= last {
                fraction = 0.0;
                start = last;
            }
        }
        taps.index.push(start.clamp(0, last) as usize);
        taps.next.push((start + 1).clamp(0, last) as usize);
        taps.weights.push((
            round_short((1.0 - fraction) * COEF_SCALE),
            round_short(fraction * COEF_SCALE),
        ));
    }
    taps
}

fn area_fast_half(image: &RgbImage, width: usize, height: usize) -> RgbImage {
    let mut out = RgbImage::new(width, height);
    let stride = image.width * 3;
    for y in 0..height {
        let top = &image.data[2 * y * stride..(2 * y + 1) * stride];
        let bottom = &image.data[(2 * y + 1) * stride..(2 * y + 2) * stride];
        for x in 0..width {
            for channel in 0..3 {
                let left = 2 * x * 3 + channel;
                let sum = u32::from(top[left])
                    + u32::from(top[left + 3])
                    + u32::from(bottom[left])
                    + u32::from(bottom[left + 3]);
                out.data[(y * width + x) * 3 + channel] = ((sum + 2) >> 2) as u8;
            }
        }
    }
    out
}

pub fn cv_resize_linear(image: &RgbImage, width: usize, height: usize) -> RgbImage {
    if width == image.width && height == image.height {
        return image.clone();
    }
    let scale_x = 1.0 / (width as f64 / image.width as f64);
    let scale_y = 1.0 / (height as f64 / image.height as f64);
    let exact = |scale: f64| (scale - scale.round_ties_even()).abs() < f64::EPSILON;
    if exact(scale_x)
        && exact(scale_y)
        && scale_x.round_ties_even() == 2.0
        && scale_y.round_ties_even() == 2.0
    {
        return area_fast_half(image, width, height);
    }
    let columns = linear_taps(image.width, width, true);
    let rows = linear_taps(image.height, height, false);
    let row_length = width * 3;
    let mut cache: Vec<Option<(usize, Vec<i32>)>> = vec![None, None];
    let mut horizontal = |row: usize, slot: usize| -> Vec<i32> {
        if let Some((cached, values)) = &cache[slot]
            && *cached == row
        {
            return values.clone();
        }
        let source = &image.data[row * image.width * 3..(row + 1) * image.width * 3];
        let mut values = vec![0_i32; row_length];
        for x in 0..width {
            let (a0, a1) = columns.weights[x];
            let first = columns.index[x] * 3;
            let second = columns.next[x] * 3;
            for channel in 0..3 {
                values[x * 3 + channel] = i32::from(source[first + channel]) * a0
                    + i32::from(source[second + channel]) * a1;
            }
        }
        cache[slot] = Some((row, values.clone()));
        values
    };
    let mut simd_end = 0;
    while simd_end + SIMD_U8_LANES <= row_length {
        simd_end += SIMD_U8_LANES;
    }
    while row_length > SIMD_I16_LANES && simd_end < row_length - SIMD_I16_LANES {
        simd_end += SIMD_I16_LANES;
    }
    let mut out = RgbImage::new(width, height);
    for y in 0..height {
        let top = horizontal(rows.index[y], 0);
        let bottom = horizontal(rows.next[y], 1);
        let (b0, b1) = rows.weights[y];
        let target = &mut out.data[y * row_length..(y + 1) * row_length];
        for x in 0..row_length {
            let value = if x < simd_end {
                let high = |value: i32, weight: i32| ((value >> 4) * weight) >> 16;
                (high(top[x], b0) + high(bottom[x], b1) + 2) >> 2
            } else {
                (top[x] * b0 + bottom[x] * b1 + (1 << 21)) >> 22
            };
            target[x] = value.clamp(0, 255) as u8;
        }
    }
    out
}

pub fn letterbox(image: &RgbImage, size: usize) -> (RgbImage, f64) {
    let (height, width) = (image.height, image.width);
    let (new_height, new_width) = if height > width {
        (size, (size as f64 * width as f64 / height as f64) as usize)
    } else {
        ((size as f64 * height as f64 / width as f64) as usize, size)
    };
    let resized = cv_resize_linear(image, new_width.max(1), new_height.max(1));
    let mut canvas = RgbImage::new(size, size);
    for y in 0..new_height.min(size) {
        let from = y * resized.width * 3;
        let to = y * size * 3;
        let length = new_width.min(size) * 3;
        canvas.data[to..to + length].copy_from_slice(&resized.data[from..from + length]);
    }
    (canvas, new_height as f64 / height as f64)
}

const INTER_BITS: i32 = 5;
const INTER_TAB_SIZE: i32 = 1 << INTER_BITS;
const AB_BITS: i32 = 10;
const AB_SCALE: f64 = (1 << AB_BITS) as f64;
const REMAP_COEF_BITS: i32 = 15;
const REMAP_COEF_SCALE: i32 = 1 << REMAP_COEF_BITS;

fn saturate_int(value: f64) -> i32 {
    value
        .round_ties_even()
        .clamp(i32::MIN as f64, i32::MAX as f64) as i32
}

fn bilinear_table() -> Vec<[i32; 4]> {
    let mut table = Vec::with_capacity((INTER_TAB_SIZE * INTER_TAB_SIZE) as usize);
    let coefficients = |step: i32| -> [f32; 2] {
        let fraction = step as f32 / INTER_TAB_SIZE as f32;
        [1.0 - fraction, fraction]
    };
    for i in 0..INTER_TAB_SIZE {
        let vertical = coefficients(i);
        for j in 0..INTER_TAB_SIZE {
            let horizontal = coefficients(j);
            let mut weights = [0_i32; 4];
            let mut sum = 0;
            for k1 in 0..2 {
                for k2 in 0..2 {
                    let value = vertical[k1] * horizontal[k2];
                    let fixed = (value * REMAP_COEF_SCALE as f32).round_ties_even() as i32;
                    weights[k1 * 2 + k2] = fixed;
                    sum += fixed;
                }
            }
            if sum != REMAP_COEF_SCALE {
                let diff = sum - REMAP_COEF_SCALE;
                let (mut min_index, mut max_index) = (0, 0);
                for index in 1..4 {
                    if weights[index] < weights[min_index] {
                        min_index = index;
                    }
                    if weights[index] > weights[max_index] {
                        max_index = index;
                    }
                }
                if diff < 0 {
                    weights[max_index] -= diff;
                } else {
                    weights[min_index] -= diff;
                }
            }
            table.push(weights);
        }
    }
    table
}

pub fn cv_warp_affine(image: &RgbImage, matrix: [f32; 6], width: usize, height: usize) -> RgbImage {
    let mut m: [f64; 6] = matrix.map(f64::from);
    let det = m[0] * m[4] - m[1] * m[3];
    let det = if det != 0.0 { 1.0 / det } else { 0.0 };
    let (a11, a22) = (m[4] * det, m[0] * det);
    m[0] = a11;
    m[1] *= -det;
    m[3] *= -det;
    m[4] = a22;
    let b1 = -m[0] * m[2] - m[1] * m[5];
    let b2 = -m[3] * m[2] - m[4] * m[5];
    m[2] = b1;
    m[5] = b2;

    let table = bilinear_table();
    let round_delta = (AB_SCALE as i32) / INTER_TAB_SIZE / 2;
    let a_delta: Vec<i32> = (0..width)
        .map(|x| saturate_int(m[0] * x as f64 * AB_SCALE))
        .collect();
    let b_delta: Vec<i32> = (0..width)
        .map(|x| saturate_int(m[3] * x as f64 * AB_SCALE))
        .collect();
    let (source_width, source_height) = (image.width as i32, image.height as i32);
    let fetch = |x: i32, y: i32, channel: usize| -> i32 {
        if x >= 0 && y >= 0 && x < source_width && y < source_height {
            i32::from(image.data[((y * source_width + x) * 3) as usize + channel])
        } else {
            0
        }
    };
    let mut out = RgbImage::new(width, height);
    for y in 0..height {
        let x0 = saturate_int((m[1] * y as f64 + m[2]) * AB_SCALE) + round_delta;
        let y0 = saturate_int((m[4] * y as f64 + m[5]) * AB_SCALE) + round_delta;
        for x in 0..width {
            let fixed_x = (x0 + a_delta[x]) >> (AB_BITS - INTER_BITS);
            let fixed_y = (y0 + b_delta[x]) >> (AB_BITS - INTER_BITS);
            let source_x = (fixed_x >> INTER_BITS).clamp(i16::MIN as i32, i16::MAX as i32);
            let source_y = (fixed_y >> INTER_BITS).clamp(i16::MIN as i32, i16::MAX as i32);
            let weights = table[((fixed_y & (INTER_TAB_SIZE - 1)) * INTER_TAB_SIZE
                + (fixed_x & (INTER_TAB_SIZE - 1))) as usize];
            if source_x >= source_width
                || source_x + 1 < 0
                || source_y >= source_height
                || source_y + 1 < 0
            {
                continue;
            }
            for channel in 0..3 {
                let sum = fetch(source_x, source_y, channel) * weights[0]
                    + fetch(source_x + 1, source_y, channel) * weights[1]
                    + fetch(source_x, source_y + 1, channel) * weights[2]
                    + fetch(source_x + 1, source_y + 1, channel) * weights[3];
                let value = (sum + (1 << (REMAP_COEF_BITS - 1))) >> REMAP_COEF_BITS;
                out.data[(y * width + x) * 3 + channel] = value.clamp(0, 255) as u8;
            }
        }
    }
    out
}

fn bicubic(v1: f64, v2: f64, v3: f64, v4: f64, d: f64) -> f64 {
    let p1 = v2;
    let p2 = -v1 + v3;
    let p3 = 2.0 * (v1 - v2) + v3 - v4;
    let p4 = -v1 + v2 - v3 + v4;
    p1 + d * (p2 + d * (p3 + d * p4))
}

fn pil_bicubic_sample(image: &RgbImage, x_in: f64, y_in: f64, out: &mut [u8]) -> bool {
    let (width, height) = (image.width as i64, image.height as i64);
    if x_in < 0.0 || x_in >= width as f64 || y_in < 0.0 || y_in >= height as f64 {
        return false;
    }
    let x_in = x_in - 0.5;
    let y_in = y_in - 0.5;
    let x = x_in.floor() as i64;
    let y = y_in.floor() as i64;
    let dx = x_in - x as f64;
    let dy = y_in - y as f64;
    let (x, y) = (x - 1, y - 1);
    let clip_x = |value: i64| value.clamp(0, width - 1) as usize;
    let columns = [clip_x(x), clip_x(x + 1), clip_x(x + 2), clip_x(x + 3)];
    for (channel, target) in out.iter_mut().enumerate() {
        let row = |row: usize| -> f64 {
            let base = row * image.width;
            let value = |column: usize| f64::from(image.data[(base + column) * 3 + channel]);
            bicubic(
                value(columns[0]),
                value(columns[1]),
                value(columns[2]),
                value(columns[3]),
                dx,
            )
        };
        let v1 = row(y.clamp(0, height - 1) as usize);
        let v2 = if y + 1 >= 0 && y + 1 < height {
            row((y + 1) as usize)
        } else {
            v1
        };
        let v3 = if y + 2 >= 0 && y + 2 < height {
            row((y + 2) as usize)
        } else {
            v2
        };
        let v4 = if y + 3 >= 0 && y + 3 < height {
            row((y + 3) as usize)
        } else {
            v3
        };
        let value = bicubic(v1, v2, v3, v4, dy);
        *target = if value <= 0.0 {
            0
        } else if value >= 255.0 {
            255
        } else {
            value as u8
        };
    }
    true
}

pub fn pil_perspective_bicubic(
    image: &RgbImage,
    width: usize,
    height: usize,
    coefficients: [f64; 8],
) -> RgbImage {
    let [a0, a1, a2, a3, a4, a5, a6, a7] = coefficients;
    let mut out = RgbImage::new(width, height);
    for y in 0..height {
        for x in 0..width {
            let x_in = x as f64 + 0.5;
            let y_in = y as f64 + 0.5;
            let denominator = a6 * x_in + a7 * y_in + 1.0;
            let source_x = (a0 * x_in + a1 * y_in + a2) / denominator;
            let source_y = (a3 * x_in + a4 * y_in + a5) / denominator;
            let offset = (y * width + x) * 3;
            pil_bicubic_sample(image, source_x, source_y, &mut out.data[offset..offset + 3]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(value: &str) -> Vec<u8> {
        (0..value.len())
            .step_by(2)
            .map(|index| u8::from_str_radix(&value[index..index + 2], 16).expect("hex"))
            .collect()
    }

    #[test]
    fn converts_to_srgb() {
        for (name, jxl, pixel) in [
            (
                "srgb",
                "ff0a4140240800010048004b188b1558bd86abff00a2f9e304806e5701",
                [200, 100, 100],
            ),
            (
                "p3",
                "ff0a4140402637020800010048004b188b1558bd86abff00a2f9e304806e5701",
                [215, 93, 97],
            ),
            (
                "pq",
                "ff0a41041090478f381c0000000002080001003c004b188b15805dd6ff0028529e9aa000",
                [187, 187, 187],
            ),
            (
                "hlg",
                "ff0a410410906720d0630000000008080001003c004b188b15805dd6ff0028529e9aa000",
                [115, 115, 115],
            ),
        ] {
            let image = decode(&hex(jxl)).expect("decodes");
            assert_eq!(image.pixel(0, 0), pixel, "{name}");
        }
    }

    #[test]
    fn converts_jpegs_with_an_icc_profile_to_srgb() {
        let p3 = hex("ff0a4140402637020800010048004b188b1558bd86abff00a2f9e304806e5701");
        native_core::vips::init().expect("vips");
        let jpeg = VipsImage::new_from_buffer(&p3, "")
            .and_then(|image| image.jpegsave_buffer_with_opts(VOption::new().set("Q", 100)))
            .expect("encodes");
        assert!(jpeg_has_icc(&jpeg));
        let pixel = decode(&jpeg).expect("decodes").pixel(0, 0);
        for (actual, expected) in pixel.into_iter().zip([215_u8, 93, 97]) {
            assert!(actual.abs_diff(expected) <= 2, "{pixel:?}");
        }
    }

    #[test]
    fn detects_icc_profiles_in_jpeg_headers() {
        let mut icc = vec![
            0xff, 0xd8, 0xff, 0xe0, 0x00, 0x04, 0x00, 0x00, 0xff, 0xe2, 0x00, 0x10,
        ];
        icc.extend_from_slice(b"ICC_PROFILE\0\x01\x01");
        icc.extend_from_slice(&[0xff, 0xda, 0x00, 0x02]);
        assert!(jpeg_has_icc(&icc));
        let plain = [
            0xff, 0xd8, 0xff, 0xe0, 0x00, 0x04, 0x00, 0x00, 0xff, 0xda, 0x00, 0x02,
        ];
        assert!(!jpeg_has_icc(&plain));
        assert!(!jpeg_has_icc(&[0xff, 0xd8, 0xff, 0xe2, 0x00]));
    }

    fn gradient(width: usize, height: usize) -> RgbImage {
        let mut image = RgbImage::new(width, height);
        for y in 0..height {
            for x in 0..width {
                let offset = (y * width + x) * 3;
                image.data[offset] = ((x * 7 + y * 3) % 256) as u8;
                image.data[offset + 1] = ((x * 13) % 256) as u8;
                image.data[offset + 2] = ((y * 11) % 256) as u8;
            }
        }
        image
    }

    #[test]
    fn rotates_counter_clockwise_like_pil() {
        let image = gradient(3, 2);
        let rotated = pil_rotate_90(&image);
        assert_eq!((rotated.width, rotated.height), (2, 3));
        assert_eq!(rotated.pixel(0, 2), image.pixel(0, 0));
        assert_eq!(rotated.pixel(1, 0), image.pixel(2, 1));
    }

    #[test]
    fn halves_by_averaging_blocks() {
        let image = gradient(8, 6);
        let half = cv_resize_linear(&image, 4, 3);
        let expected = (u32::from(image.pixel(0, 0)[0])
            + u32::from(image.pixel(1, 0)[0])
            + u32::from(image.pixel(0, 1)[0])
            + u32::from(image.pixel(1, 1)[0])
            + 2)
            >> 2;
        assert_eq!(u32::from(half.pixel(0, 0)[0]), expected);
    }

    #[test]
    fn letterboxes_onto_a_square() {
        let image = gradient(40, 20);
        let (canvas, scale) = letterbox(&image, 64);
        assert_eq!((canvas.width, canvas.height), (64, 64));
        assert!((scale - 32.0 / 20.0).abs() < 1e-12);
        assert_eq!(canvas.pixel(10, 40), [0, 0, 0]);
    }

    #[test]
    fn identity_warp_copies() {
        let image = gradient(16, 16);
        let warped = cv_warp_affine(&image, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0], 16, 16);
        assert_eq!(warped, image);
    }

    #[test]
    fn crop_pads_outside_with_black() {
        let image = gradient(4, 4);
        let crop = pil_crop(&image, -1, -1, 2, 2);
        assert_eq!(crop.pixel(0, 0), [0, 0, 0]);
        assert_eq!(crop.pixel(1, 1), image.pixel(0, 0));
    }
}
