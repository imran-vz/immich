use std::path::Path;
use std::sync::OnceLock;

use crate::config::Settings;
use crate::constants::OCR_RECOGNITION_WIDTHS;
use crate::geometry::{Canvas, RotatedRect, dilate_2x2, fill_poly, find_contours, min_area_rect};
use crate::image::{
    PilFilter, RgbImage, cv_resize_linear, pil_perspective_bicubic, pil_resize, pil_rotate_90,
};
use crate::json;
use crate::model::{ModelError, ModelResult};
use crate::numeric::{pairwise_sum, split_lines};
use crate::schemas::canvas_size;
use crate::session::{Input, OrtSession, Output, Shape, ShapePolicy, batches};

pub type Quad = [[f32; 2]; 4];

const THRESHOLD: f32 = 0.3;
const MAX_CANDIDATES: usize = 1000;
const UNCLIP_RATIO: f64 = 1.6;
const MIN_SIZE: f64 = 3.0;
const REC_HEIGHT: usize = 48;
const OCR_DETECTION_RATIOS: [f64; 4] = [1.0, 4.0 / 3.0, 3.0 / 2.0, 2.0];

#[derive(Debug, Clone, PartialEq, Default)]
pub struct TextDetectionOutput {
    pub boxes: Vec<Quad>,
    pub scores: Vec<f32>,
}

impl TextDetectionOutput {
    pub fn to_json(&self) -> String {
        let boxes: Vec<String> = self
            .boxes
            .iter()
            .map(|quad| {
                let rows: Vec<Vec<f32>> = quad.iter().map(|p| p.to_vec()).collect();
                json::nested(&rows)
            })
            .collect();
        json::object(&[
            ("boxes", format!("[{}]", boxes.join(","))),
            ("scores", json::floats(&self.scores)),
        ])
    }
}

pub fn ocr_canvases(size: usize) -> Vec<(usize, usize)> {
    let mut canvases: Vec<(usize, usize)> = Vec::new();
    for ratio in OCR_DETECTION_RATIOS {
        let long = ((ratio * size as f64 / 32.0).ceil() as usize) * 32;
        for canvas in [(long, size), (size, long)] {
            if !canvases.contains(&canvas) {
                canvases.push(canvas);
            }
        }
    }
    canvases
}

fn round32(value: f64) -> usize {
    ((value / 32.0).round_ties_even() * 32.0).max(0.0) as usize
}

fn span(values: &[f32], limit: usize) -> (usize, usize) {
    let low = values.iter().copied().fold(f32::INFINITY, f32::min).floor() as i64;
    let high = values
        .iter()
        .copied()
        .fold(f32::NEG_INFINITY, f32::max)
        .ceil() as i64;
    let last = limit as i64 - 1;
    (low.clamp(0, last) as usize, high.clamp(0, last) as usize)
}

pub fn box_score(probs: &[f32], width: usize, height: usize, quad: &Quad) -> f64 {
    let xs: Vec<f32> = quad.iter().map(|p| p[0]).collect();
    let ys: Vec<f32> = quad.iter().map(|p| p[1]).collect();
    let (x_min, x_max) = span(&xs, width);
    let (y_min, y_max) = span(&ys, height);
    let mut canvas = Canvas::new(x_max - x_min + 1, y_max - y_min + 1);
    let points: Vec<(i64, i64)> = quad
        .iter()
        .map(|p| (p[0] as i32 as i64, p[1] as i32 as i64))
        .collect();
    fill_poly(&mut canvas, &points, (-(x_min as i64), -(y_min as i64)));
    let mut sum = 0.0_f64;
    let mut count = 0_usize;
    for y in 0..canvas.height {
        for x in 0..canvas.width {
            if canvas.data[y * canvas.width + x] != 0 {
                sum += f64::from(probs[(y + y_min) * width + x + x_min]);
                count += 1;
            }
        }
    }
    if count == 0 { 0.0 } else { sum / count as f64 }
}

fn unclip(rect: &RotatedRect) -> (Quad, f64) {
    let (width, height) = (f64::from(rect.size.0 as f32), f64::from(rect.size.1 as f32));
    let grow = width * height * UNCLIP_RATIO / (width + height);
    (rect.grown(grow).points(), width.min(height) + grow)
}

pub fn order_points_clockwise(points: &Quad) -> Quad {
    let mut by_x = *points;
    by_x.sort_by(|a, b| a[0].partial_cmp(&b[0]).unwrap_or(std::cmp::Ordering::Equal));
    let order = |first: [f32; 2], second: [f32; 2]| {
        if first[1] > second[1] {
            (second, first)
        } else {
            (first, second)
        }
    };
    let (left_top, left_bottom) = order(by_x[0], by_x[1]);
    let (right_top, right_bottom) = order(by_x[2], by_x[3]);
    [left_top, right_top, right_bottom, left_bottom]
}

pub fn db_postprocess(
    probs: &[f32],
    width: usize,
    height: usize,
    original: (usize, usize),
    box_threshold: f64,
) -> TextDetectionOutput {
    let mask: Vec<u8> = probs.iter().map(|p| u8::from(*p > THRESHOLD)).collect();
    let mask = dilate_2x2(&mask, width, height);
    let (dest_height, dest_width) = original;
    let contours = find_contours(&mask, width, height);
    let mut boxes: Vec<Quad> = Vec::new();
    let mut scores: Vec<f32> = Vec::new();
    for contour in contours.iter().take(MAX_CANDIDATES) {
        let rect = min_area_rect(contour);
        let short = f64::from((rect.size.0 as f32).min(rect.size.1 as f32));
        if short < MIN_SIZE {
            continue;
        }
        let score = box_score(probs, width, height, &rect.points());
        if box_threshold > score {
            continue;
        }
        let (quad, side) = unclip(&rect);
        if side < MIN_SIZE + 2.0 {
            continue;
        }
        let scale_x = dest_width as f64 / width as f64;
        let scale_y = dest_height as f64 / height as f64;
        let scaled = quad.map(|[x, y]| {
            [
                ((f64::from(x) * scale_x) as f32)
                    .round_ties_even()
                    .clamp(0.0, dest_width as f32),
                ((f64::from(y) * scale_y) as f32)
                    .round_ties_even()
                    .clamp(0.0, dest_height as f32),
            ]
        });
        boxes.push(scaled);
        scores.push(score as f32);
    }
    let mut output = TextDetectionOutput::default();
    for (quad, score) in boxes.into_iter().zip(scores) {
        let ordered = order_points_clockwise(&quad).map(|[x, y]| {
            [
                x.clamp(0.0, dest_width as f32 - 1.0),
                y.clamp(0.0, dest_height as f32 - 1.0),
            ]
        });
        let side = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2);
        let shortest = side(ordered[1], ordered[0]).min(side(ordered[3], ordered[0]));
        if shortest >= 16.0 {
            output.boxes.push(ordered);
            output.scores.push(score);
        }
    }
    output
}

pub fn reading_order(boxes: &[Quad]) -> Vec<usize> {
    let mut y_order: Vec<usize> = (0..boxes.len()).collect();
    y_order.sort_by(|&a, &b| {
        boxes[a][0][1]
            .partial_cmp(&boxes[b][0][1])
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut lines = vec![0_i64; boxes.len()];
    for index in 1..y_order.len() {
        let step = boxes[y_order[index]][0][1] - boxes[y_order[index - 1]][0][1];
        lines[index] = lines[index - 1] + i64::from(step >= 10.0);
    }
    let keys: Vec<f64> = y_order
        .iter()
        .enumerate()
        .map(|(position, &index)| lines[position] as f64 * 1e6 + f64::from(boxes[index][0][0]))
        .collect();
    let mut positions: Vec<usize> = (0..y_order.len()).collect();
    positions.sort_by(|&a, &b| {
        keys[a]
            .partial_cmp(&keys[b])
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    positions
        .into_iter()
        .map(|position| y_order[position])
        .collect()
}

#[derive(Debug)]
pub struct TextDetector {
    session: OrtSession,
}

impl TextDetector {
    pub fn policy(max_resolution: i64) -> ShapePolicy {
        let size = canvas_size(max_resolution).max(32) as usize;
        ShapePolicy {
            dims: ocr_canvases(size)
                .into_iter()
                .map(|(height, width)| Shape {
                    batch: 1,
                    height: Some(height),
                    width: Some(width),
                })
                .collect(),
        }
    }

    pub fn load(
        model_dir: &Path,
        settings: &Settings,
        threads: usize,
        max_resolution: i64,
    ) -> ModelResult<Self> {
        Ok(Self {
            session: OrtSession::open(
                &model_dir.join("model.onnx"),
                settings,
                threads,
                &Self::policy(max_resolution),
            )?,
        })
    }

    pub fn session(&self) -> &OrtSession {
        &self.session
    }

    pub fn predict(
        &self,
        image: &RgbImage,
        max_resolution: i64,
        min_score: f64,
    ) -> ModelResult<TextDetectionOutput> {
        let (width, height) = (image.width, image.height);
        if width < 32 || height < 32 {
            return Ok(TextDetectionOutput::default());
        }
        let ratio = (max_resolution as f64 / width.min(height) as f64).min(1.0);
        let content_height = round32(height as f64 * ratio).max(32);
        let content_width = round32(width as f64 * ratio).max(32);
        let resized = pil_resize(image, content_width, content_height, PilFilter::Lanczos)?;
        let input = if self.session.normalizes_input() {
            Input::U8(vec![1, content_height, content_width, 3], resized.data)
        } else {
            let plane = content_height * content_width;
            let mut planes = vec![0.0_f32; 3 * plane];
            let scale = 1.0_f32 / 127.5;
            for (index, pixel) in resized.data.as_chunks::<3>().0.iter().enumerate() {
                for channel in 0..3 {
                    planes[(2 - channel) * plane + index] = f32::from(pixel[channel]) * scale - 1.0;
                }
            }
            Input::F32(vec![1, 3, content_height, content_width], planes)
        };
        let outputs = self
            .session
            .run(vec![(self.session.input_name().to_owned(), input)])?;
        let first = outputs
            .first()
            .ok_or_else(|| ModelError::Other("no output".to_owned()))?;
        let values = first.floats()?;
        let map_height = first
            .shape
            .get(first.shape.len().saturating_sub(2))
            .copied()
            .unwrap_or(0);
        let map_width = first.shape.last().copied().unwrap_or(0);
        if map_height < content_height
            || map_width < content_width
            || values.len() < map_height * map_width
        {
            return Err(ModelError::Other(
                "text detector returned an unexpected map".to_owned(),
            ));
        }
        let mut probs = Vec::with_capacity(content_height * content_width);
        for row in 0..content_height {
            probs.extend_from_slice(&values[row * map_width..row * map_width + content_width]);
        }
        let detected = db_postprocess(
            &probs,
            content_width,
            content_height,
            (height, width),
            min_score,
        );
        if detected.boxes.is_empty() {
            return Ok(TextDetectionOutput::default());
        }
        let order = reading_order(&detected.boxes);
        Ok(TextDetectionOutput {
            boxes: order.iter().map(|&index| detected.boxes[index]).collect(),
            scores: order.iter().map(|&index| detected.scores[index]).collect(),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Greedy {
    Picked,
    Logits,
    Probabilities,
}

pub struct CtcDecoder {
    charset: Vec<String>,
    greedy: Greedy,
}

impl std::fmt::Debug for CtcDecoder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CtcDecoder")
            .field("characters", &self.charset.len())
            .finish()
    }
}

pub fn kept(indices: &[i64]) -> Vec<bool> {
    indices
        .iter()
        .enumerate()
        .map(|(step, index)| *index != 0 && (step == 0 || indices[step - 1] != *index))
        .collect()
}

fn argmax(values: &[f32]) -> usize {
    let mut best = 0;
    for (index, value) in values.iter().enumerate() {
        if *value > values[best] || (values[best].is_nan() && !value.is_nan()) {
            best = index;
        }
    }
    best
}

impl CtcDecoder {
    pub fn new(characters: Vec<String>, first_output: &str) -> Self {
        let mut charset = Vec::with_capacity(characters.len() + 2);
        charset.push(String::new());
        charset.extend(characters);
        charset.push(" ".to_owned());
        let greedy = match first_output {
            "ctc_indices" => Greedy::Picked,
            "ctc_logits" => Greedy::Logits,
            _ => Greedy::Probabilities,
        };
        Self { charset, greedy }
    }

    fn greedy(&self, outputs: &[Output]) -> ModelResult<Vec<(Vec<i64>, Vec<f32>)>> {
        let first = outputs
            .first()
            .ok_or_else(|| ModelError::Other("no output".to_owned()))?;
        let rows = first.shape.first().copied().unwrap_or(1).max(1);
        match self.greedy {
            Greedy::Picked => {
                let indices = first.integers();
                let confidence = outputs
                    .get(1)
                    .ok_or_else(|| ModelError::Other("no confidence output".to_owned()))?
                    .floats()?;
                let steps = indices.len() / rows;
                Ok((0..rows)
                    .map(|row| {
                        (
                            indices[row * steps..(row + 1) * steps].to_vec(),
                            confidence[row * steps..(row + 1) * steps].to_vec(),
                        )
                    })
                    .collect())
            }
            Greedy::Probabilities | Greedy::Logits => {
                let values = first.floats()?;
                let classes = first.shape.last().copied().unwrap_or(1).max(1);
                let steps = values.len() / classes / rows;
                Ok((0..rows)
                    .map(|row| {
                        let mut indices = Vec::with_capacity(steps);
                        let mut scores = Vec::with_capacity(steps);
                        for step in 0..steps {
                            let start = (row * steps + step) * classes;
                            let slice = &values[start..start + classes];
                            let best = argmax(slice);
                            indices.push(best as i64);
                            scores.push(slice[best]);
                        }
                        if self.greedy == Greedy::Logits {
                            let keep = kept(&indices);
                            for step in 0..steps {
                                if !keep[step] {
                                    scores[step] = 0.0;
                                    continue;
                                }
                                let start = (row * steps + step) * classes;
                                let slice = &values[start..start + classes];
                                let best = scores[step];
                                let total: f32 = slice
                                    .iter()
                                    .filter(|value| **value > best - 16.0)
                                    .map(|value| (value - best).exp())
                                    .sum();
                                scores[step] = 1.0 / total;
                            }
                        }
                        (indices, scores)
                    })
                    .collect())
            }
        }
    }

    pub fn decode(&self, outputs: &[Output]) -> ModelResult<Vec<(String, f32)>> {
        Ok(self
            .greedy(outputs)?
            .into_iter()
            .map(|(indices, probs)| {
                let keep = kept(&indices);
                let masked: Vec<f32> = probs
                    .iter()
                    .zip(&keep)
                    .map(|(prob, keep)| if *keep { *prob } else { 0.0 })
                    .collect();
                let count = keep.iter().filter(|keep| **keep).count().max(1);
                let score = pairwise_sum(&masked) / count as f32;
                let text: String = indices
                    .iter()
                    .zip(&keep)
                    .filter(|(_, keep)| **keep)
                    .filter_map(|(index, _)| {
                        usize::try_from(*index)
                            .ok()
                            .and_then(|i| self.charset.get(i))
                    })
                    .map(String::as_str)
                    .collect();
                (text, score)
            })
            .collect())
    }
}

pub fn perspective_coefficients(width: usize, height: usize, quad: &Quad) -> [f64; 8] {
    let src = [
        [0.0_f32, 0.0],
        [width as f32, 0.0],
        [width as f32, height as f32],
        [0.0, height as f32],
    ];
    let mut a = [[0.0_f64; 9]; 8];
    for (index, (from, to)) in src.iter().zip(quad).enumerate() {
        let (x, y) = (from[0], from[1]);
        let (u, v) = (to[0], to[1]);
        a[2 * index] = [
            f64::from(x),
            f64::from(y),
            1.0,
            0.0,
            0.0,
            0.0,
            f64::from(-u * x),
            f64::from(-u * y),
            f64::from(u),
        ];
        a[2 * index + 1] = [
            0.0,
            0.0,
            0.0,
            f64::from(x),
            f64::from(y),
            1.0,
            f64::from(-v * x),
            f64::from(-v * y),
            f64::from(v),
        ];
    }
    for column in 0..8 {
        let pivot = (column..8)
            .max_by(|&p, &q| {
                a[p][column]
                    .abs()
                    .partial_cmp(&a[q][column].abs())
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap_or(column);
        a.swap(column, pivot);
        let divisor = a[column][column];
        if divisor == 0.0 {
            continue;
        }
        for row in 0..8 {
            if row == column {
                continue;
            }
            let factor = a[row][column] / divisor;
            if factor == 0.0 {
                continue;
            }
            for k in column..9 {
                a[row][k] -= factor * a[column][k];
            }
        }
    }
    let mut out = [0.0_f64; 8];
    for (index, slot) in out.iter_mut().enumerate() {
        let value = if a[index][index] == 0.0 {
            0.0
        } else {
            a[index][8] / a[index][index]
        };
        *slot = f64::from(value as f32);
    }
    out
}

fn norm(a: [f32; 2], b: [f32; 2]) -> f32 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    (dx * dx + dy * dy).sqrt()
}

#[derive(Debug)]
pub struct TextRecognizer {
    session: OrtSession,
    decoder: OnceLock<Result<CtcDecoder, String>>,
    charset_path: std::path::PathBuf,
}

impl TextRecognizer {
    pub fn policy(settings: &Settings) -> ShapePolicy {
        let sizes = batches(settings.max_batch_size.ocr);
        ShapePolicy {
            dims: OCR_RECOGNITION_WIDTHS
                .iter()
                .flat_map(|width| {
                    sizes.iter().map(move |batch| Shape {
                        batch: *batch,
                        height: None,
                        width: Some(*width),
                    })
                })
                .collect(),
        }
    }

    pub fn load(model_dir: &Path, settings: &Settings, threads: usize) -> ModelResult<Self> {
        Ok(Self {
            session: OrtSession::open(
                &model_dir.join("model.onnx"),
                settings,
                threads,
                &Self::policy(settings),
            )?,
            decoder: OnceLock::new(),
            charset_path: model_dir.join("charset.txt"),
        })
    }

    pub fn session(&self) -> &OrtSession {
        &self.session
    }

    fn decoder(&self) -> ModelResult<&CtcDecoder> {
        self.decoder
            .get_or_init(|| {
                let first = self
                    .session
                    .outputs
                    .first()
                    .map_or("", |node| node.name.as_str());
                let characters = match self.session.metadata("character") {
                    Some(text) => split_lines(text),
                    None => {
                        let text = std::fs::read_to_string(&self.charset_path).map_err(|_| {
                            format!(
                                "Recognition charset not found: {}",
                                self.charset_path.display()
                            )
                        })?;
                        split_lines(&text)
                    }
                };
                Ok(CtcDecoder::new(characters, first))
            })
            .as_ref()
            .map_err(|error| ModelError::Io(error.clone()))
    }

    fn batch_width(width: usize) -> usize {
        let first = OCR_RECOGNITION_WIDTHS[0];
        let last = OCR_RECOGNITION_WIDTHS[OCR_RECOGNITION_WIDTHS.len() - 1];
        ((width as f64 * 1.25).ceil() as usize).max(first).min(last)
    }

    fn crop(image: &RgbImage, quad: &Quad, width: usize, height: usize, upright: bool) -> RgbImage {
        let coefficients = perspective_coefficients(width, height, quad);
        let crop = pil_perspective_bicubic(image, width, height, coefficients);
        if upright { pil_rotate_90(&crop) } else { crop }
    }

    pub fn predict(
        &self,
        image: &RgbImage,
        texts: &TextDetectionOutput,
        min_score: f64,
    ) -> ModelResult<String> {
        if texts.boxes.is_empty() {
            return Ok(json::object(&[
                ("box", "[]".to_owned()),
                ("boxScore", "[]".to_owned()),
                ("text", "[]".to_owned()),
                ("textScore", "[]".to_owned()),
            ]));
        }
        let raw = self.session.normalizes_input();
        let mut results: Vec<(String, f32)> = Vec::with_capacity(texts.boxes.len());
        for quad in &texts.boxes {
            let width = norm(quad[1], quad[0]).max(norm(quad[2], quad[3])) as i32;
            let height = norm(quad[0], quad[3]).max(norm(quad[1], quad[2])) as i32;
            let (width, height) = (width.max(1) as usize, height.max(1) as usize);
            let upright = height * 2 >= width * 3;
            let ratio = if upright {
                height as f64 / width as f64
            } else {
                width as f64 / height as f64
            };
            let batch_width = Self::batch_width((REC_HEIGHT as f64 * ratio) as usize);
            let crop = Self::crop(image, quad, width, height, upright);
            let resized_width = ((REC_HEIGHT as f64 * ratio).ceil() as usize)
                .min(batch_width)
                .max(1);
            let resized = cv_resize_linear(&crop, resized_width, REC_HEIGHT);
            let input = if raw {
                let mut pixels = vec![127_u8; REC_HEIGHT * batch_width * 3];
                for row in 0..REC_HEIGHT {
                    let from = row * resized_width * 3;
                    let to = row * batch_width * 3;
                    pixels[to..to + resized_width * 3]
                        .copy_from_slice(&resized.data[from..from + resized_width * 3]);
                }
                Input::U8(vec![1, REC_HEIGHT, batch_width, 3], pixels)
            } else {
                let plane = REC_HEIGHT * batch_width;
                let mut planes = vec![0.0_f32; 3 * plane];
                let scale = 1.0_f32 / 127.5;
                for row in 0..REC_HEIGHT {
                    for column in 0..resized_width {
                        for channel in 0..3 {
                            let value = resized.data[(row * resized_width + column) * 3 + channel];
                            planes[(2 - channel) * plane + row * batch_width + column] =
                                f32::from(value) * scale - 1.0;
                        }
                    }
                }
                Input::F32(vec![1, 3, REC_HEIGHT, batch_width], planes)
            };
            let outputs = self
                .session
                .run(vec![(self.session.input_name().to_owned(), input)])?;
            let decoded = self.decoder()?.decode(&outputs)?;
            results.push(decoded.into_iter().next().unwrap_or_default());
        }
        let threshold = min_score as f32;
        let mut boxes = Vec::new();
        let mut text = Vec::new();
        let mut box_scores = Vec::new();
        let mut text_scores = Vec::new();
        let (image_width, image_height) = (image.width as f32, image.height as f32);
        for ((quad, box_score), (line, score)) in texts.boxes.iter().zip(&texts.scores).zip(results)
        {
            if score > threshold {
                for point in quad {
                    boxes.push(point[0] / image_width);
                    boxes.push(point[1] / image_height);
                }
                text.push(line);
                box_scores.push(*box_score);
                text_scores.push(score);
            }
        }
        Ok(json::object(&[
            ("box", json::floats(&boxes)),
            ("text", json::strings(&text)),
            ("boxScore", json::floats(&box_scores)),
            ("textScore", json::floats(&text_scores)),
        ]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canvases_round_up_to_32() {
        assert_eq!(
            ocr_canvases(736),
            vec![
                (736, 736),
                (992, 736),
                (736, 992),
                (1120, 736),
                (736, 1120),
                (1472, 736),
                (736, 1472)
            ]
        );
    }

    #[test]
    fn orders_points_clockwise_from_top_left() {
        let quad = [[10.0, 0.0], [0.0, 1.0], [11.0, 5.0], [1.0, 6.0]];
        assert_eq!(
            order_points_clockwise(&quad),
            [[0.0, 1.0], [10.0, 0.0], [11.0, 5.0], [1.0, 6.0]]
        );
    }

    #[test]
    fn reads_lines_top_to_bottom_then_left_to_right() {
        let quad = |x: f32, y: f32| [[x, y], [x + 5.0, y], [x + 5.0, y + 5.0], [x, y + 5.0]];
        let boxes = [quad(50.0, 3.0), quad(0.0, 0.0), quad(0.0, 40.0)];
        assert_eq!(reading_order(&boxes), vec![1, 0, 2]);
    }

    #[test]
    fn decodes_greedy_ctc() {
        let decoder = CtcDecoder::new(vec!["a".to_owned(), "b".to_owned()], "ctc_indices");
        let outputs = vec![
            Output {
                name: "ctc_indices".to_owned(),
                shape: vec![1, 6],
                data: crate::session::OutputData::I32(vec![1, 1, 0, 2, 3, 0]),
            },
            Output {
                name: "ctc_confidence".to_owned(),
                shape: vec![1, 6],
                data: crate::session::OutputData::F32(vec![0.9, 0.1, 0.5, 0.8, 1.0, 0.2]),
            },
        ];
        let decoded = decoder.decode(&outputs).expect("decode");
        assert_eq!(decoded[0].0, "ab ");
        assert!((decoded[0].1 - (0.9 + 0.8 + 1.0) / 3.0).abs() < 1e-6);
    }

    #[test]
    fn all_blank_rows_score_zero() {
        let decoder = CtcDecoder::new(vec!["a".to_owned()], "logits_softmax");
        let outputs = vec![Output {
            name: "logits_softmax".to_owned(),
            shape: vec![1, 2, 3],
            data: crate::session::OutputData::F32(vec![0.9, 0.05, 0.05, 0.8, 0.1, 0.1]),
        }];
        assert_eq!(
            decoder.decode(&outputs).expect("decode")[0],
            (String::new(), 0.0)
        );
    }

    #[test]
    fn solves_the_identity_perspective() {
        let quad = [[0.0, 0.0], [10.0, 0.0], [10.0, 4.0], [0.0, 4.0]];
        let coefficients = perspective_coefficients(10, 4, &quad);
        let expected = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0];
        for (got, want) in coefficients.iter().zip(expected) {
            assert!((got - want).abs() < 1e-9);
        }
    }
}
