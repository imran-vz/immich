use crate::asset::transform::{Dimensions, EditAction, Point, transform_points};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FaceBoundingBox {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
    pub image_width: f64,
    pub image_height: f64,
}

pub fn js_round(value: f64) -> f64 {
    let floor = value.floor();
    if value - floor >= 0.5 {
        floor + 1.0
    } else {
        floor
    }
}

pub fn get_output_dimensions(edits: &[EditAction], starting: Dimensions) -> Dimensions {
    let mut width = starting.width;
    let mut height = starting.height;
    if let Some(EditAction::Crop {
        width: crop_width,
        height: crop_height,
        ..
    }) = edits
        .iter()
        .find(|edit| matches!(edit, EditAction::Crop { .. }))
    {
        width = *crop_width;
        height = *crop_height;
    }
    for edit in edits {
        if let EditAction::Rotate { angle } = edit
            && (*angle == 90.0 || *angle == 270.0)
        {
            std::mem::swap(&mut width, &mut height);
        }
    }
    Dimensions { width, height }
}

pub fn transform_face_bounding_box(
    face: FaceBoundingBox,
    edits: &[EditAction],
    dimensions: Dimensions,
) -> FaceBoundingBox {
    if edits.is_empty() {
        return face;
    }
    let scale_x = dimensions.width / face.image_width;
    let scale_y = dimensions.height / face.image_height;
    let points = [
        Point {
            x: face.x1 * scale_x,
            y: face.y1 * scale_y,
        },
        Point {
            x: face.x2 * scale_x,
            y: face.y2 * scale_y,
        },
    ];
    let state = transform_points(&points, edits, dimensions, false);
    let (p1, p2) = corners(&state.points);
    FaceBoundingBox {
        x1: p1.x.min(p2.x).trunc(),
        y1: p1.y.min(p2.y).trunc(),
        x2: p1.x.max(p2.x).trunc(),
        y2: p1.y.max(p2.y).trunc(),
        image_width: state.current_width,
        image_height: state.current_height,
    }
}

pub fn inverse_transform_face_bounding_box(
    face: FaceBoundingBox,
    edits: &[EditAction],
    edited: Dimensions,
    original: Dimensions,
) -> FaceBoundingBox {
    if edits.is_empty() {
        return face;
    }
    let scale = edited.width / face.image_width;
    let points = [
        Point {
            x: face.x1 * scale,
            y: face.y1 * scale,
        },
        Point {
            x: face.x2 * scale,
            y: face.y2 * scale,
        },
    ];
    let state = transform_points(&points, edits, edited, true);
    let (p1, p2) = corners(&state.points);
    FaceBoundingBox {
        x1: js_round(p1.x.min(p2.x)),
        y1: js_round(p1.y.min(p2.y)),
        x2: js_round(p1.x.max(p2.x)),
        y2: js_round(p1.y.max(p2.y)),
        image_width: original.width,
        image_height: original.height,
    }
}

fn corners(points: &[Point]) -> (Point, Point) {
    let origin = Point { x: 0.0, y: 0.0 };
    (
        points.first().copied().unwrap_or(origin),
        points.get(1).copied().unwrap_or(origin),
    )
}

pub fn iou(face: &FaceBoundingBox, other: &FaceBoundingBox) -> f64 {
    let normalize = |b: &FaceBoundingBox| {
        (
            b.x1 / b.image_width,
            b.y1 / b.image_height,
            b.x2 / b.image_width,
            b.y2 / b.image_height,
        )
    };
    let (ax1, ay1, ax2, ay2) = normalize(face);
    let (bx1, by1, bx2, by2) = normalize(other);
    let x1 = ax1.max(bx1);
    let y1 = ay1.max(by1);
    let x2 = ax2.min(bx2);
    let y2 = ay2.min(by2);
    let intersection = (x2 - x1).max(0.0) * (y2 - y1).max(0.0);
    let area1 = (ax2 - ax1) * (ay2 - ay1);
    let area2 = (bx2 - bx1) * (by2 - by1);
    intersection / (area1 + area2 - intersection)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn face(x1: f64, y1: f64, x2: f64, y2: f64, w: f64, h: f64) -> FaceBoundingBox {
        FaceBoundingBox {
            x1,
            y1,
            x2,
            y2,
            image_width: w,
            image_height: h,
        }
    }

    #[test]
    fn js_round_matches_javascript() {
        assert_eq!(js_round(2.5), 3.0);
        assert_eq!(js_round(-2.5), -2.0);
        assert_eq!(js_round(-2.6), -3.0);
        assert_eq!(js_round(1.4), 1.0);
    }

    #[test]
    fn no_edits_returns_box_unchanged() {
        let input = face(10.0, 20.0, 30.0, 40.0, 100.0, 200.0);
        let dims = Dimensions {
            width: 1000.0,
            height: 2000.0,
        };
        assert_eq!(transform_face_bounding_box(input, &[], dims), input);
        assert_eq!(
            inverse_transform_face_bounding_box(input, &[], dims, dims),
            input
        );
    }

    #[test]
    fn crop_shifts_and_resizes() {
        let edits = [EditAction::Crop {
            x: 100.0,
            y: 50.0,
            width: 400.0,
            height: 300.0,
        }];
        let dims = Dimensions {
            width: 1000.0,
            height: 800.0,
        };
        let out = transform_face_bounding_box(
            face(150.0, 100.0, 250.0, 200.0, 1000.0, 800.0),
            &edits,
            dims,
        );
        assert_eq!(out, face(50.0, 50.0, 150.0, 150.0, 400.0, 300.0));
        let back = inverse_transform_face_bounding_box(
            out,
            &edits,
            Dimensions {
                width: 400.0,
                height: 300.0,
            },
            dims,
        );
        assert_eq!(back, face(150.0, 100.0, 250.0, 200.0, 1000.0, 800.0));
    }

    #[test]
    fn rotate_90_swaps_output_dimensions() {
        let edits = [EditAction::Rotate { angle: 90.0 }];
        let dims = Dimensions {
            width: 400.0,
            height: 200.0,
        };
        assert_eq!(
            get_output_dimensions(&edits, dims),
            Dimensions {
                width: 200.0,
                height: 400.0
            }
        );
        let out =
            transform_face_bounding_box(face(0.0, 0.0, 100.0, 50.0, 400.0, 200.0), &edits, dims);
        assert_eq!(out.image_width, 200.0);
        assert_eq!(out.image_height, 400.0);
        assert_eq!((out.x1, out.y1, out.x2, out.y2), (150.0, 0.0, 200.0, 100.0));
    }

    #[test]
    fn iou_of_identical_boxes_is_one() {
        let a = face(0.0, 0.0, 10.0, 10.0, 100.0, 100.0);
        assert!((iou(&a, &a) - 1.0).abs() < 1e-12);
        let b = face(20.0, 20.0, 30.0, 30.0, 100.0, 100.0);
        assert_eq!(iou(&a, &b), 0.0);
    }
}
