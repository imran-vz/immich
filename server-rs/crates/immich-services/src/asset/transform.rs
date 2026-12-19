use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dimensions {
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum EditAction {
    Crop {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    },
    Rotate {
        angle: f64,
    },
    Mirror {
        horizontal: bool,
    },
    Other,
}

fn number(parameters: &Value, key: &str) -> f64 {
    parameters.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}

impl EditAction {
    pub fn parse(action: &str, parameters: &Value) -> Self {
        match action {
            "crop" => Self::Crop {
                x: number(parameters, "x"),
                y: number(parameters, "y"),
                width: number(parameters, "width"),
                height: number(parameters, "height"),
            },
            "rotate" => Self::Rotate {
                angle: number(parameters, "angle"),
            },
            "mirror" => Self::Mirror {
                horizontal: parameters.get("axis").and_then(Value::as_str) == Some("horizontal"),
            },
            _ => Self::Other,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Matrix {
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    e: f64,
    f: f64,
}

impl Matrix {
    const IDENTITY: Self = Self {
        a: 1.0,
        b: 0.0,
        c: 0.0,
        d: 1.0,
        e: 0.0,
        f: 0.0,
    };

    fn translate(tx: f64, ty: f64) -> Self {
        Self {
            e: tx,
            f: ty,
            ..Self::IDENTITY
        }
    }

    fn rotate(angle: f64) -> Self {
        let cos = angle.cos();
        let sin = angle.sin();
        Self {
            a: cos,
            c: -sin,
            e: 0.0,
            b: sin,
            d: cos,
            f: 0.0,
        }
    }

    fn flip_x() -> Self {
        Self {
            d: -1.0,
            ..Self::IDENTITY
        }
    }

    fn flip_y() -> Self {
        Self {
            a: -1.0,
            ..Self::IDENTITY
        }
    }

    fn multiply(self, other: Self) -> Self {
        Self {
            a: self.a * other.a + self.c * other.b,
            c: self.a * other.c + self.c * other.d,
            e: self.a * other.e + self.c * other.f + self.e,
            b: self.b * other.a + self.d * other.b,
            d: self.b * other.c + self.d * other.d,
            f: self.b * other.e + self.d * other.f + self.f,
        }
    }

    fn compose(m1: Self, m2: Self, m3: Self) -> Self {
        m1.multiply(m2).multiply(m3)
    }

    fn apply(self, point: Point) -> Point {
        Point {
            x: self.a * point.x + self.c * point.y + self.e,
            y: self.b * point.x + self.d * point.y + self.f,
        }
    }
}

pub struct TransformState {
    pub points: Vec<Point>,
    pub current_width: f64,
    pub current_height: f64,
}

pub fn transform_points(
    points: &[Point],
    edits: &[EditAction],
    starting: Dimensions,
    inverse: bool,
) -> TransformState {
    let mut current_width = starting.width;
    let mut current_height = starting.height;
    let mut transformed: Vec<Point> = points.to_vec();
    let crop = edits.iter().find_map(|edit| match edit {
        EditAction::Crop {
            x,
            y,
            width,
            height,
        } => Some((*x, *y, *width, *height)),
        _ => None,
    });

    if !inverse && let Some((crop_x, crop_y, crop_width, crop_height)) = crop {
        transformed = transformed
            .iter()
            .map(|p| Point {
                x: p.x - crop_x,
                y: p.y - crop_y,
            })
            .collect();
        current_width = crop_width;
        current_height = crop_height;
    }

    let sequence: Vec<&EditAction> = if inverse {
        edits.iter().rev().collect()
    } else {
        edits.iter().collect()
    };
    for edit in sequence {
        let matrix = match edit {
            EditAction::Rotate { angle } => {
                let radians = (angle * std::f64::consts::PI) / 180.0;
                let swap = *angle == 90.0 || *angle == 270.0;
                let new_width = if swap { current_height } else { current_width };
                let new_height = if swap { current_width } else { current_height };
                let matrix = Matrix::compose(
                    Matrix::translate(new_width / 2.0, new_height / 2.0),
                    Matrix::rotate(if inverse { -radians } else { radians }),
                    Matrix::translate(-current_width / 2.0, -current_height / 2.0),
                );
                current_width = new_width;
                current_height = new_height;
                matrix
            }
            EditAction::Mirror { horizontal } => Matrix::compose(
                Matrix::translate(current_width / 2.0, current_height / 2.0),
                if *horizontal {
                    Matrix::flip_y()
                } else {
                    Matrix::flip_x()
                },
                Matrix::translate(-current_width / 2.0, -current_height / 2.0),
            ),
            EditAction::Crop { .. } | EditAction::Other => continue,
        };
        transformed = transformed.iter().map(|p| matrix.apply(*p)).collect();
    }

    if inverse && let Some((crop_x, crop_y, _, _)) = crop {
        transformed = transformed
            .iter()
            .map(|p| Point {
                x: p.x + crop_x,
                y: p.y + crop_y,
            })
            .collect();
    }

    TransformState {
        points: transformed,
        current_width,
        current_height,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quad {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
    pub x3: f64,
    pub y3: f64,
    pub x4: f64,
    pub y4: f64,
}

fn reorder_for_rotation(points: Vec<Point>, rotation: f64) -> Vec<Point> {
    let order: [usize; 4] = if rotation == 90.0 {
        [3, 0, 1, 2]
    } else if rotation == 180.0 {
        [2, 3, 0, 1]
    } else if rotation == 270.0 {
        [1, 2, 3, 0]
    } else {
        return points;
    };
    order
        .iter()
        .filter_map(|index| points.get(*index).copied())
        .collect()
}

pub fn transform_ocr_bounding_box(
    box_: Quad,
    edits: &[EditAction],
    dimensions: Dimensions,
) -> Quad {
    if edits.is_empty() {
        return box_;
    }
    let points = [
        Point {
            x: box_.x1 * dimensions.width,
            y: box_.y1 * dimensions.height,
        },
        Point {
            x: box_.x2 * dimensions.width,
            y: box_.y2 * dimensions.height,
        },
        Point {
            x: box_.x3 * dimensions.width,
            y: box_.y3 * dimensions.height,
        },
        Point {
            x: box_.x4 * dimensions.width,
            y: box_.y4 * dimensions.height,
        },
    ];
    let state = transform_points(&points, edits, dimensions, false);
    let rotation = edits
        .iter()
        .find_map(|edit| match edit {
            EditAction::Rotate { angle } => Some(*angle),
            _ => None,
        })
        .unwrap_or(0.0);
    let reordered = reorder_for_rotation(state.points, rotation);
    let point = |index: usize| {
        reordered
            .get(index)
            .copied()
            .unwrap_or(Point { x: 0.0, y: 0.0 })
    };
    let (p1, p2, p3, p4) = (point(0), point(1), point(2), point(3));
    Quad {
        x1: p1.x / state.current_width,
        y1: p1.y / state.current_height,
        x2: p2.x / state.current_width,
        y2: p2.y / state.current_height,
        x3: p3.x / state.current_width,
        y3: p3.y / state.current_height,
        x4: p4.x / state.current_width,
        y4: p4.y / state.current_height,
    }
}

pub fn get_dimensions(
    exif_image_width: Option<i32>,
    exif_image_height: Option<i32>,
    orientation: Option<&str>,
) -> Dimensions {
    let width = exif_image_width.unwrap_or(0);
    let height = exif_image_height.unwrap_or(0);
    if width == 0 || height == 0 {
        return Dimensions {
            width: 0.0,
            height: 0.0,
        };
    }
    let flipped = orientation.is_some_and(|value| {
        let number = immich_openapi::js::string_to_number(value);
        number != 0.0 && [5.0, 6.0, 7.0, 8.0, -90.0, 90.0].contains(&number)
    });
    if flipped {
        Dimensions {
            width: f64::from(height),
            height: f64::from(width),
        }
    } else {
        Dimensions {
            width: f64::from(width),
            height: f64::from(height),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotate_90_swaps_dimensions_and_reorders() {
        let quad = Quad {
            x1: 0.1,
            y1: 0.2,
            x2: 0.3,
            y2: 0.2,
            x3: 0.3,
            y3: 0.4,
            x4: 0.1,
            y4: 0.4,
        };
        let edits = [EditAction::Rotate { angle: 90.0 }];
        let result = transform_ocr_bounding_box(
            quad,
            &edits,
            Dimensions {
                width: 100.0,
                height: 50.0,
            },
        );
        assert!((result.x1 - 0.6).abs() < 1e-9);
        assert!((result.y1 - 0.1).abs() < 1e-9);
    }

    #[test]
    fn crop_translates() {
        let state = transform_points(
            &[Point { x: 50.0, y: 50.0 }],
            &[EditAction::Crop {
                x: 10.0,
                y: 20.0,
                width: 40.0,
                height: 40.0,
            }],
            Dimensions {
                width: 100.0,
                height: 100.0,
            },
            false,
        );
        assert_eq!(state.points[0], Point { x: 40.0, y: 30.0 });
        assert_eq!(state.current_width, 40.0);
    }

    #[test]
    fn dimensions_flip_on_orientation() {
        let dims = get_dimensions(Some(100), Some(50), Some("6"));
        assert_eq!(dims.width, 50.0);
        assert_eq!(dims.height, 100.0);
        let dims = get_dimensions(Some(100), None, Some("6"));
        assert_eq!(dims.width, 0.0);
    }
}
