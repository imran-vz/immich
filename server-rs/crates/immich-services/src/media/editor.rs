use immich_db::repos::media::{FaceVisibilityRow, OcrVisibilityRow};

use crate::asset::transform::Dimensions;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoundingBox {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Visibility<T> {
    pub visible: Vec<T>,
    pub hidden: Vec<T>,
}

pub fn bounding_box_overlap(a: BoundingBox, b: BoundingBox) -> f64 {
    let overlap_x1 = a.x1.max(b.x1);
    let overlap_y1 = a.y1.max(b.y1);
    let overlap_x2 = a.x2.min(b.x2);
    let overlap_y2 = a.y2.min(b.y2);
    let overlap_area = (overlap_x2 - overlap_x1).max(0.0) * (overlap_y2 - overlap_y1).max(0.0);
    let face_area = (a.x2 - a.x1) * (a.y2 - a.y1);
    overlap_area / face_area
}

fn scale(value: BoundingBox, target: Dimensions, source: Option<Dimensions>) -> BoundingBox {
    let source = source.unwrap_or(Dimensions {
        width: 1.0,
        height: 1.0,
    });
    BoundingBox {
        x1: (value.x1 / source.width) * target.width,
        y1: (value.y1 / source.height) * target.height,
        x2: (value.x2 / source.width) * target.width,
        y2: (value.y2 / source.height) * target.height,
    }
}

fn js_number(value: f32) -> f64 {
    immich_db::float4::to_f64(value)
}

fn split<T: Clone>(items: &[T], is_visible: impl Fn(&T) -> bool) -> Visibility<T> {
    let (visible, hidden) = items.iter().cloned().partition(|item| is_visible(item));
    Visibility { visible, hidden }
}

pub fn check_face_visibility(
    faces: &[FaceVisibilityRow],
    original: Dimensions,
    crop: Option<BoundingBox>,
) -> Visibility<FaceVisibilityRow> {
    let Some(crop) = crop else {
        return Visibility {
            visible: faces
                .iter()
                .filter(|face| !face.is_visible)
                .cloned()
                .collect(),
            hidden: Vec::new(),
        };
    };
    split(faces, |face| {
        let scaled = scale(
            BoundingBox {
                x1: f64::from(face.bounding_box_x1),
                y1: f64::from(face.bounding_box_y1),
                x2: f64::from(face.bounding_box_x2),
                y2: f64::from(face.bounding_box_y2),
            },
            original,
            Some(Dimensions {
                width: f64::from(face.image_width),
                height: f64::from(face.image_height),
            }),
        );
        bounding_box_overlap(scaled, crop) >= 0.5
    })
}

pub fn check_ocr_visibility(
    ocrs: &[OcrVisibilityRow],
    original: Dimensions,
    crop: Option<BoundingBox>,
) -> Visibility<OcrVisibilityRow> {
    let Some(crop) = crop else {
        return Visibility {
            visible: ocrs.iter().filter(|ocr| !ocr.is_visible).cloned().collect(),
            hidden: Vec::new(),
        };
    };
    split(ocrs, |ocr| {
        let xs = [ocr.x1, ocr.x2, ocr.x3, ocr.x4].map(js_number);
        let ys = [ocr.y1, ocr.y2, ocr.y3, ocr.y4].map(js_number);
        let min = |values: [f64; 4]| values.into_iter().fold(f64::INFINITY, f64::min);
        let max = |values: [f64; 4]| values.into_iter().fold(f64::NEG_INFINITY, f64::max);
        let scaled = scale(
            BoundingBox {
                x1: min(xs),
                y1: min(ys),
                x2: max(xs),
                y2: max(ys),
            },
            original,
            None,
        );
        bounding_box_overlap(scaled, crop) >= 0.5
    })
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    fn face(x1: i32, y1: i32, x2: i32, y2: i32, is_visible: bool) -> FaceVisibilityRow {
        FaceVisibilityRow {
            id: Uuid::new_v4(),
            bounding_box_x1: x1,
            bounding_box_y1: y1,
            bounding_box_x2: x2,
            bounding_box_y2: y2,
            image_width: 100,
            image_height: 100,
            is_visible,
        }
    }

    const ORIGINAL: Dimensions = Dimensions {
        width: 1000.0,
        height: 1000.0,
    };

    #[test]
    fn without_crop_restores_hidden_faces() {
        let faces = [face(0, 0, 10, 10, true), face(0, 0, 10, 10, false)];
        let result = check_face_visibility(&faces, ORIGINAL, None);
        assert_eq!(result.visible, vec![faces[1].clone()]);
        assert!(result.hidden.is_empty());
    }

    #[test]
    fn crop_hides_faces_mostly_outside() {
        let faces = [face(0, 0, 10, 10, true), face(50, 50, 60, 60, true)];
        let crop = BoundingBox {
            x1: 0.0,
            y1: 0.0,
            x2: 300.0,
            y2: 300.0,
        };
        let result = check_face_visibility(&faces, ORIGINAL, Some(crop));
        assert_eq!(result.visible, vec![faces[0].clone()]);
        assert_eq!(result.hidden, vec![faces[1].clone()]);
    }

    #[test]
    fn ocr_boxes_are_normalized() {
        let ocr = OcrVisibilityRow {
            id: Uuid::new_v4(),
            x1: 0.1,
            y1: 0.1,
            x2: 0.2,
            y2: 0.1,
            x3: 0.2,
            y3: 0.2,
            x4: 0.1,
            y4: 0.2,
            text: "hello".into(),
            is_visible: true,
        };
        let crop = BoundingBox {
            x1: 500.0,
            y1: 500.0,
            x2: 1000.0,
            y2: 1000.0,
        };
        let result = check_ocr_visibility(std::slice::from_ref(&ocr), ORIGINAL, Some(crop));
        assert_eq!(result.hidden.len(), 1);
    }
}
