use std::path::Path;

use crate::config::Settings;
use crate::constants::FACE_DETECTION_SIZE;
use crate::image::{RgbImage, cv_warp_affine, letterbox};
use crate::json;
use crate::model::{ModelError, ModelResult};
use crate::numeric::pairwise_sum;
use crate::session::{Input, OrtSession, Shape, ShapePolicy, batches, runs};

pub const ALIGNED_SIZE: usize = 112;
const STRIDES: [usize; 3] = [8, 16, 32];
const ANCHORS_PER_CELL: usize = 2;
const NMS_THRESHOLD: f32 = 0.4;

pub const ARCFACE_DST: [[f32; 2]; 5] = [
    [38.2946, 51.6963],
    [73.5318, 51.5014],
    [56.0252, 71.7366],
    [41.5493, 92.3655],
    [70.7299, 92.2041],
];

#[derive(Debug, Clone, PartialEq, Default)]
pub struct FaceDetectionOutput {
    pub boxes: Vec<[f32; 4]>,
    pub scores: Vec<f32>,
    pub landmarks: Vec<[[f32; 2]; 5]>,
}

impl FaceDetectionOutput {
    pub fn to_json(&self) -> String {
        let boxes: Vec<Vec<f32>> = self.boxes.iter().map(|b| b.to_vec()).collect();
        let landmarks: Vec<String> = self
            .landmarks
            .iter()
            .map(|points| {
                let rows: Vec<Vec<f32>> = points.iter().map(|p| p.to_vec()).collect();
                json::nested(&rows)
            })
            .collect();
        json::object(&[
            ("boxes", json::nested(&boxes)),
            ("scores", json::floats(&self.scores)),
            ("landmarks", format!("[{}]", landmarks.join(","))),
        ])
    }
}

pub struct Decoded {
    pub scores: Vec<f32>,
    pub boxes: Vec<[f32; 4]>,
    pub landmarks: Vec<[f32; 10]>,
}

pub fn decode_scrfd(heads: &[&[f32]], size: usize) -> Decoded {
    let mut decoded = Decoded {
        scores: Vec::new(),
        boxes: Vec::new(),
        landmarks: Vec::new(),
    };
    for (level, stride) in STRIDES.iter().copied().enumerate() {
        let grid = size / stride;
        let count = grid * grid * ANCHORS_PER_CELL;
        let scores = heads[level];
        let distances = heads[level + STRIDES.len()];
        let offsets = heads[level + 2 * STRIDES.len()];
        let stride_f = stride as f32;
        for anchor in 0..count.min(scores.len()) {
            let cell = anchor / ANCHORS_PER_CELL;
            let cx = ((cell % grid) * stride) as f32;
            let cy = ((cell / grid) * stride) as f32;
            let d = &distances[anchor * 4..anchor * 4 + 4];
            decoded.scores.push(scores[anchor]);
            decoded.boxes.push([
                cx - d[0] * stride_f,
                cy - d[1] * stride_f,
                cx + d[2] * stride_f,
                cy + d[3] * stride_f,
            ]);
            let o = &offsets[anchor * 10..anchor * 10 + 10];
            let mut points = [0.0_f32; 10];
            for (index, point) in points.iter_mut().enumerate() {
                let center = if index % 2 == 0 { cx } else { cy };
                *point = center + o[index] * stride_f;
            }
            decoded.landmarks.push(points);
        }
    }
    decoded
}

fn rect_area(rect: [f64; 4]) -> f64 {
    rect[2] * rect[3]
}

fn rect_intersection(a: [f64; 4], b: [f64; 4]) -> f64 {
    if a[2] <= 0.0 || a[3] <= 0.0 || b[2] <= 0.0 || b[3] <= 0.0 {
        return 0.0;
    }
    let x1 = a[0].max(b[0]);
    let y1 = a[1].max(b[1]);
    let width = (a[0] + a[2]).min(b[0] + b[2]) - x1;
    let height = (a[1] + a[3]).min(b[1] + b[3]) - y1;
    if width <= 0.0 || height <= 0.0 {
        0.0
    } else {
        width * height
    }
}

fn rect_overlap(a: [f64; 4], b: [f64; 4]) -> f32 {
    let area_a = rect_area(a);
    let area_b = rect_area(b);
    let jaccard = if area_a + area_b <= f64::EPSILON {
        0.0
    } else {
        let intersection = rect_intersection(a, b);
        1.0 - intersection / (area_a + area_b - intersection)
    };
    1.0 - jaccard as f32
}

pub fn nms(boxes: &[[f32; 4]], scores: &[f32], threshold: f32) -> Vec<usize> {
    let rects: Vec<[f64; 4]> = boxes
        .iter()
        .map(|b| {
            [
                f64::from(b[0]),
                f64::from(b[1]),
                f64::from(b[2] - b[0]),
                f64::from(b[3] - b[1]),
            ]
        })
        .collect();
    let mut order: Vec<usize> = (0..scores.len()).filter(|&i| scores[i] > 0.0).collect();
    order.sort_by(|&a, &b| {
        scores[b]
            .partial_cmp(&scores[a])
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut kept: Vec<usize> = Vec::new();
    for index in order {
        let keep = kept
            .iter()
            .all(|&other| rect_overlap(rects[index], rects[other]) <= threshold);
        if keep {
            kept.push(index);
        }
    }
    kept
}

fn sum_f32(values: impl Iterator<Item = f32>) -> f32 {
    values.fold(0.0, |sum, value| sum + value)
}

pub fn umeyama(src: &[[f32; 2]; 5], dst: &[[f32; 2]; 5]) -> [f32; 6] {
    let n = src.len() as f32;
    let mean = |points: &[[f32; 2]; 5], axis: usize| sum_f32(points.iter().map(|p| p[axis])) / n;
    let src_mean = [mean(src, 0), mean(src, 1)];
    let dst_mean = [mean(dst, 0), mean(dst, 1)];
    let src_c: Vec<[f32; 2]> = src
        .iter()
        .map(|p| [p[0] - src_mean[0], p[1] - src_mean[1]])
        .collect();
    let dst_c: Vec<[f32; 2]> = dst
        .iter()
        .map(|p| [p[0] - dst_mean[0], p[1] - dst_mean[1]])
        .collect();
    let mut cov = [[0.0_f64; 2]; 2];
    for row in 0..2 {
        for col in 0..2 {
            let dot = sum_f32(dst_c.iter().zip(&src_c).map(|(d, s)| d[row] * s[col]));
            cov[row][col] = f64::from(dot / n);
        }
    }
    let (u, s, vt) = svd2(cov);
    let det_u = u[0][0] * u[1][1] - u[0][1] * u[1][0];
    let det_vt = vt[0][0] * vt[1][1] - vt[0][1] * vt[1][0];
    let product = det_u * det_vt;
    let d = if product > 0.0 {
        1.0
    } else if product < 0.0 {
        -1.0
    } else {
        0.0
    };
    let diag = [1.0, d];
    let mut rotation = [[0.0_f64; 2]; 2];
    for row in 0..2 {
        for col in 0..2 {
            rotation[row][col] = (0..2).map(|k| u[row][k] * diag[k] * vt[k][col]).sum();
        }
    }
    let squares: Vec<f32> = src_c
        .iter()
        .flat_map(|p| [p[0] * p[0], p[1] * p[1]])
        .collect();
    let variance = f64::from(pairwise_sum(&squares));
    let scale = (s[0] * diag[0] + s[1] * diag[1]) / variance * f64::from(n);
    let src_mean64 = [f64::from(src_mean[0]), f64::from(src_mean[1])];
    let translation = [
        f64::from(dst_mean[0])
            - scale * (rotation[0][0] * src_mean64[0] + rotation[0][1] * src_mean64[1]),
        f64::from(dst_mean[1])
            - scale * (rotation[1][0] * src_mean64[0] + rotation[1][1] * src_mean64[1]),
    ];
    [
        (scale * rotation[0][0]) as f32,
        (scale * rotation[0][1]) as f32,
        translation[0] as f32,
        (scale * rotation[1][0]) as f32,
        (scale * rotation[1][1]) as f32,
        translation[1] as f32,
    ]
}

type Matrix2 = [[f64; 2]; 2];

fn svd2(a: Matrix2) -> (Matrix2, [f64; 2], Matrix2) {
    let ata = [
        [
            a[0][0] * a[0][0] + a[1][0] * a[1][0],
            a[0][0] * a[0][1] + a[1][0] * a[1][1],
        ],
        [
            a[0][1] * a[0][0] + a[1][1] * a[1][0],
            a[0][1] * a[0][1] + a[1][1] * a[1][1],
        ],
    ];
    let theta = 0.5 * (2.0 * ata[0][1]).atan2(ata[0][0] - ata[1][1]);
    let (sin, cos) = theta.sin_cos();
    let v = [[cos, -sin], [sin, cos]];
    let av = [
        [
            a[0][0] * v[0][0] + a[0][1] * v[1][0],
            a[0][0] * v[0][1] + a[0][1] * v[1][1],
        ],
        [
            a[1][0] * v[0][0] + a[1][1] * v[1][0],
            a[1][0] * v[0][1] + a[1][1] * v[1][1],
        ],
    ];
    let mut s = [
        (av[0][0] * av[0][0] + av[1][0] * av[1][0]).sqrt(),
        (av[0][1] * av[0][1] + av[1][1] * av[1][1]).sqrt(),
    ];
    let mut v = v;
    let mut av = av;
    if s[1] > s[0] {
        s.swap(0, 1);
        for row in 0..2 {
            v[row].swap(0, 1);
            av[row].swap(0, 1);
        }
    }
    let mut u = [[1.0, 0.0], [0.0, 1.0]];
    if s[0] > 0.0 {
        u[0][0] = av[0][0] / s[0];
        u[1][0] = av[1][0] / s[0];
    }
    if s[1] > 1e-300 {
        u[0][1] = av[0][1] / s[1];
        u[1][1] = av[1][1] / s[1];
    } else {
        u[0][1] = -u[1][0];
        u[1][1] = u[0][0];
    }
    let vt = [[v[0][0], v[1][0]], [v[0][1], v[1][1]]];
    (u, s, vt)
}

#[derive(Debug)]
pub struct FaceDetector {
    session: OrtSession,
}

impl FaceDetector {
    pub fn policy() -> ShapePolicy {
        ShapePolicy {
            dims: vec![Shape {
                batch: 1,
                height: Some(FACE_DETECTION_SIZE),
                width: Some(FACE_DETECTION_SIZE),
            }],
        }
    }

    pub fn load(model_dir: &Path, settings: &Settings, threads: usize) -> ModelResult<Self> {
        Ok(Self {
            session: OrtSession::open(
                &model_dir.join("model.onnx"),
                settings,
                threads,
                &Self::policy(),
            )?,
        })
    }

    pub fn session(&self) -> &OrtSession {
        &self.session
    }

    pub fn predict(&self, image: &RgbImage, min_score: f64) -> ModelResult<FaceDetectionOutput> {
        let size = FACE_DETECTION_SIZE;
        let (canvas, scale) = letterbox(image, size);
        let input = if self.session.normalizes_input() {
            Input::U8(vec![1, size, size, 3], canvas.data)
        } else {
            let mut planes = vec![0.0_f32; 3 * size * size];
            for (index, pixel) in canvas.data.as_chunks::<3>().0.iter().enumerate() {
                for channel in 0..3 {
                    planes[channel * size * size + index] =
                        f32::from(pixel[channel]) * (1.0 / 128.0) - 127.5 / 128.0;
                }
            }
            Input::F32(vec![1, 3, size, size], planes)
        };
        let outputs = self
            .session
            .run(vec![(self.session.input_name().to_owned(), input)])?;
        let heads: Vec<&[f32]> = outputs
            .iter()
            .map(|output| output.floats())
            .collect::<Result<_, _>>()?;
        if heads.len() < 9 {
            return Err(ModelError::Other(
                "face detector returned too few heads".to_owned(),
            ));
        }
        let decoded = decode_scrfd(&heads, size);
        let threshold = min_score as f32;
        let scale = scale as f32;
        let mut boxes = Vec::new();
        let mut scores = Vec::new();
        let mut landmarks = Vec::new();
        for index in 0..decoded.scores.len() {
            if decoded.scores[index] >= threshold {
                scores.push(decoded.scores[index]);
                boxes.push(decoded.boxes[index].map(|value| value / scale));
                landmarks.push(decoded.landmarks[index].map(|value| value / scale));
            }
        }
        let keep = nms(&boxes, &scores, NMS_THRESHOLD);
        let mut output = FaceDetectionOutput::default();
        for index in keep {
            output.boxes.push(boxes[index].map(f32::round_ties_even));
            output.scores.push(scores[index]);
            let points = landmarks[index];
            output.landmarks.push([
                [points[0], points[1]],
                [points[2], points[3]],
                [points[4], points[5]],
                [points[6], points[7]],
                [points[8], points[9]],
            ]);
        }
        Ok(output)
    }
}

#[derive(Debug)]
pub struct FaceRecognizer {
    session: OrtSession,
}

impl FaceRecognizer {
    pub fn policy(settings: &Settings) -> ShapePolicy {
        ShapePolicy {
            dims: batches(settings.max_batch_size.facial_recognition)
                .into_iter()
                .map(Shape::batch)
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
        })
    }

    pub fn session(&self) -> &OrtSession {
        &self.session
    }

    pub fn embed(
        &self,
        image: &RgbImage,
        faces: &FaceDetectionOutput,
    ) -> ModelResult<Vec<Vec<f32>>> {
        let mut embeddings = Vec::with_capacity(faces.landmarks.len());
        let size = ALIGNED_SIZE;
        let raw = self.session.normalizes_input();
        for count in runs(faces.landmarks.len(), &[1]) {
            let start = embeddings.len();
            let mut pixels = Vec::with_capacity(count * size * size * 3);
            for landmarks in &faces.landmarks[start..start + count] {
                let matrix = umeyama(landmarks, &ARCFACE_DST);
                pixels.extend_from_slice(&cv_warp_affine(image, matrix, size, size).data);
            }
            let input = if raw {
                Input::U8(vec![count, size, size, 3], pixels)
            } else {
                let mut planes = vec![0.0_f32; count * 3 * size * size];
                for face in 0..count {
                    for index in 0..size * size {
                        for channel in 0..3 {
                            let value =
                                f32::from(pixels[(face * size * size + index) * 3 + channel]);
                            planes[(face * 3 + channel) * size * size + index] =
                                value * (1.0 / 127.5) - 1.0;
                        }
                    }
                }
                Input::F32(vec![count, 3, size, size], planes)
            };
            let outputs = self
                .session
                .run(vec![(self.session.input_name().to_owned(), input)])?;
            let first = outputs
                .first()
                .ok_or_else(|| ModelError::Other("no output".to_owned()))?;
            let width = first.shape.last().copied().unwrap_or(0).max(1);
            embeddings.extend(first.floats()?.chunks(width).map(<[f32]>::to_vec));
        }
        Ok(embeddings)
    }

    pub fn predict(&self, image: &RgbImage, faces: &FaceDetectionOutput) -> ModelResult<String> {
        if faces.boxes.is_empty() {
            return Ok("[]".to_owned());
        }
        let embeddings = self.embed(image, faces)?;
        let items: Vec<String> = faces
            .boxes
            .iter()
            .zip(&embeddings)
            .zip(&faces.scores)
            .map(|((bounding, embedding), score)| {
                json::object(&[
                    (
                        "boundingBox",
                        json::object(&[
                            ("x1", json::float(bounding[0])),
                            ("y1", json::float(bounding[1])),
                            ("x2", json::float(bounding[2])),
                            ("y2", json::float(bounding[3])),
                        ]),
                    ),
                    ("embedding", json::string(&json::floats(embedding))),
                    ("score", json::float(*score)),
                ])
            })
            .collect();
        Ok(format!("[{}]", items.join(",")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn umeyama_recovers_a_similarity() {
        let scale = 1.7_f32;
        let angle = 0.3_f32;
        let (sin, cos) = angle.sin_cos();
        let src = ARCFACE_DST.map(|[x, y]| {
            [
                scale * (cos * x - sin * y) + 10.0,
                scale * (sin * x + cos * y) - 4.0,
            ]
        });
        let matrix = umeyama(&src, &ARCFACE_DST);
        for (point, expected) in src.iter().zip(ARCFACE_DST) {
            let x = matrix[0] * point[0] + matrix[1] * point[1] + matrix[2];
            let y = matrix[3] * point[0] + matrix[4] * point[1] + matrix[5];
            assert!((x - expected[0]).abs() < 1e-3, "{x} {}", expected[0]);
            assert!((y - expected[1]).abs() < 1e-3, "{y} {}", expected[1]);
        }
    }

    #[test]
    fn nms_keeps_the_best_of_overlapping_boxes() {
        let boxes = [
            [0.0, 0.0, 10.0, 10.0],
            [1.0, 1.0, 11.0, 11.0],
            [20.0, 20.0, 30.0, 30.0],
        ];
        let scores = [0.8, 0.9, 0.7];
        assert_eq!(nms(&boxes, &scores, 0.4), vec![1, 2]);
    }

    #[test]
    fn decodes_anchor_centres_row_major() {
        let size = 32;
        let counts: Vec<usize> = STRIDES
            .iter()
            .map(|s| (size / s) * (size / s) * 2)
            .collect();
        let scores: Vec<Vec<f32>> = counts.iter().map(|c| vec![0.5; *c]).collect();
        let boxes: Vec<Vec<f32>> = counts.iter().map(|c| vec![1.0; c * 4]).collect();
        let kps: Vec<Vec<f32>> = counts.iter().map(|c| vec![0.0; c * 10]).collect();
        let heads: Vec<&[f32]> = scores
            .iter()
            .chain(&boxes)
            .chain(&kps)
            .map(Vec::as_slice)
            .collect();
        let decoded = decode_scrfd(&heads, size);
        assert_eq!(decoded.boxes[2], [8.0 - 8.0, 0.0 - 8.0, 8.0 + 8.0, 8.0]);
        assert_eq!(decoded.landmarks[8][..2], [0.0, 8.0]);
    }
}
