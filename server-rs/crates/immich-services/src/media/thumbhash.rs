use std::f64::consts::PI;

use crate::face::transform::js_round;

struct Encoded {
    dc: f64,
    ac: Vec<f64>,
    scale: f64,
}

fn encode_channel(channel: &[f64], w: usize, h: usize, nx: usize, ny: usize) -> Encoded {
    let mut dc = 0.0;
    let mut ac = Vec::new();
    let mut scale: f64 = 0.0;
    let mut fx = vec![0.0; w];
    for cy in 0..ny {
        let mut cx = 0;
        while cx * ny < nx * (ny - cy) {
            let mut f = 0.0;
            for (x, value) in fx.iter_mut().enumerate() {
                *value = super::fdlibm::cos(PI / w as f64 * cx as f64 * (x as f64 + 0.5));
            }
            for y in 0..h {
                let fy = super::fdlibm::cos(PI / h as f64 * cy as f64 * (y as f64 + 0.5));
                for x in 0..w {
                    f += channel[x + y * w] * fx[x] * fy;
                }
            }
            f /= (w * h) as f64;
            if cx > 0 || cy > 0 {
                ac.push(f);
                scale = scale.max(f.abs());
            } else {
                dc = f;
            }
            cx += 1;
        }
    }
    if scale != 0.0 {
        for value in &mut ac {
            *value = 0.5 + 0.5 / scale * *value;
        }
    }
    Encoded { dc, ac, scale }
}

fn round(value: f64) -> u32 {
    js_round(value) as u32
}

pub fn rgba_to_thumb_hash(w: usize, h: usize, rgba: &[u8]) -> Result<Vec<u8>, String> {
    if w > 100 || h > 100 {
        return Err(format!("{w}x{h} doesn't fit in 100x100"));
    }
    if rgba.len() < w * h * 4 {
        return Err(format!("{w}x{h} needs {} bytes of RGBA", w * h * 4));
    }
    let pixels = w * h;
    let (mut avg_r, mut avg_g, mut avg_b, mut avg_a) = (0.0, 0.0, 0.0, 0.0);
    for pixel in rgba.as_chunks::<4>().0.iter().take(pixels) {
        let alpha = f64::from(pixel[3]) / 255.0;
        avg_r += alpha / 255.0 * f64::from(pixel[0]);
        avg_g += alpha / 255.0 * f64::from(pixel[1]);
        avg_b += alpha / 255.0 * f64::from(pixel[2]);
        avg_a += alpha;
    }
    if avg_a != 0.0 {
        avg_r /= avg_a;
        avg_g /= avg_a;
        avg_b /= avg_a;
    }

    let has_alpha = avg_a < pixels as f64;
    let l_limit = if has_alpha { 5.0 } else { 7.0 };
    let longest = w.max(h) as f64;
    let lx = (round(l_limit * w as f64 / longest) as usize).max(1);
    let ly = (round(l_limit * h as f64 / longest) as usize).max(1);
    let mut l = Vec::with_capacity(pixels);
    let mut p = Vec::with_capacity(pixels);
    let mut q = Vec::with_capacity(pixels);
    let mut a = Vec::with_capacity(pixels);
    for pixel in rgba.as_chunks::<4>().0.iter().take(pixels) {
        let alpha = f64::from(pixel[3]) / 255.0;
        let r = avg_r * (1.0 - alpha) + alpha / 255.0 * f64::from(pixel[0]);
        let g = avg_g * (1.0 - alpha) + alpha / 255.0 * f64::from(pixel[1]);
        let b = avg_b * (1.0 - alpha) + alpha / 255.0 * f64::from(pixel[2]);
        l.push((r + g + b) / 3.0);
        p.push((r + g) / 2.0 - b);
        q.push(r - g);
        a.push(alpha);
    }

    let l_channel = encode_channel(&l, w, h, lx.max(3), ly.max(3));
    let p_channel = encode_channel(&p, w, h, 3, 3);
    let q_channel = encode_channel(&q, w, h, 3, 3);
    let a_channel = has_alpha.then(|| encode_channel(&a, w, h, 5, 5));

    let is_landscape = w > h;
    let header24 = round(63.0 * l_channel.dc)
        | (round(31.5 + 31.5 * p_channel.dc) << 6)
        | (round(31.5 + 31.5 * q_channel.dc) << 12)
        | (round(31.0 * l_channel.scale) << 18)
        | (u32::from(has_alpha) << 23);
    let header16 = (if is_landscape { ly } else { lx }) as u32
        | (round(63.0 * p_channel.scale) << 3)
        | (round(63.0 * q_channel.scale) << 9)
        | (u32::from(is_landscape) << 15);
    let mut hash: Vec<u32> = vec![
        header24 & 255,
        (header24 >> 8) & 255,
        header24 >> 16,
        header16 & 255,
        header16 >> 8,
    ];
    let ac_start = if has_alpha { 6 } else { 5 };
    if let Some(alpha) = &a_channel {
        hash.push(round(15.0 * alpha.dc) | (round(15.0 * alpha.scale) << 4));
    }

    let mut channels = vec![&l_channel.ac, &p_channel.ac, &q_channel.ac];
    if let Some(alpha) = &a_channel {
        channels.push(&alpha.ac);
    }
    let mut ac_index = 0usize;
    for ac in channels {
        for f in ac {
            let index = ac_start + (ac_index >> 1);
            if hash.len() <= index {
                hash.resize(index + 1, 0);
            }
            hash[index] |= round(15.0 * f) << ((ac_index & 1) << 2);
            ac_index += 1;
        }
    }
    Ok(hash.into_iter().map(|value| (value & 255) as u8).collect())
}

#[cfg(test)]
mod tests {
    use base64::Engine;
    use base64::engine::general_purpose::STANDARD;

    use super::*;

    #[test]
    fn matches_the_js_encoder() {
        let cases = [
            (1, 1, false, "Z9hOHzYI9wiIh4hwj3CI+AiIgIAICIgA"),
            (7, 3, false, "HQcGS4yFr1hkfEyZRrAJnXQ="),
            (100, 75, false, "HwgCBYCUZpqYNVTJLppvC9Gtf3Cu"),
            (60, 100, true, "HwiCAwAI+6OFnWunf4rW9vuKI5hEZYw="),
            (100, 100, true, "4PeBBQAImQZ3bHq4ZWpdcAWkqJeQqYWWZg=="),
            (32, 17, false, "4PcBDIJ0X1F1l5mra5X9dc31GQ=="),
            (3, 100, true, "YPiBCQIHwIbmmozoSI+HDLRIeotmB8U="),
        ];
        let mut seed: u64 = 12345;
        for (w, h, alpha, expected) in cases {
            let mut data = vec![0u8; w * h * 4];
            for value in &mut data {
                seed = (seed * 48271) % 2_147_483_647;
                *value = (seed % 256) as u8;
            }
            if !alpha {
                for pixel in data.as_chunks_mut::<4>().0 {
                    pixel[3] = 255;
                }
            }
            let hash = rgba_to_thumb_hash(w, h, &data).unwrap_or_default();
            assert_eq!(STANDARD.encode(hash), expected, "{w}x{h}");
        }
    }

    #[test]
    fn rejects_large_images() {
        assert!(rgba_to_thumb_hash(101, 1, &[0; 404]).is_err());
    }
}
