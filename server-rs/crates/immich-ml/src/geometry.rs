const DIRECTIONS: [(i64, i64); 8] = [
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
];

fn direction(from: (i64, i64), to: (i64, i64)) -> usize {
    let delta = (to.0 - from.0, to.1 - from.1);
    DIRECTIONS.iter().position(|d| *d == delta).unwrap_or(0)
}

pub fn find_contours(mask: &[u8], width: usize, height: usize) -> Vec<Vec<(i32, i32)>> {
    let padded_width = width + 2;
    let padded_height = height + 2;
    let mut grid = vec![0_i32; padded_width * padded_height];
    for y in 0..height {
        for x in 0..width {
            if mask[y * width + x] != 0 {
                grid[(y + 1) * padded_width + x + 1] = 1;
            }
        }
    }
    let at = |grid: &[i32], p: (i64, i64)| grid[p.0 as usize * padded_width + p.1 as usize];
    let mut contours = Vec::new();
    let mut nbd = 1;
    for i in 1..(padded_height - 1) as i64 {
        for j in 1..(padded_width - 1) as i64 {
            let value = at(&grid, (i, j));
            if value == 0 {
                continue;
            }
            let start = if value == 1 && at(&grid, (i, j - 1)) == 0 {
                Some((i, j - 1))
            } else if value >= 1 && at(&grid, (i, j + 1)) == 0 {
                Some((i, j + 1))
            } else {
                None
            };
            let Some(neighbour) = start else {
                continue;
            };
            nbd += 1;
            let origin = (i, j);
            let first = direction(origin, neighbour);
            let found = (0..8)
                .map(|k| (first + 8 - k) % 8)
                .map(|d| (origin.0 + DIRECTIONS[d].0, origin.1 + DIRECTIONS[d].1))
                .find(|p| at(&grid, *p) != 0);
            let mut points = Vec::new();
            let Some(p1) = found else {
                grid[i as usize * padded_width + j as usize] = -nbd;
                points.push(((j - 1) as i32, (i - 1) as i32));
                contours.push(points);
                continue;
            };
            let mut p2 = p1;
            let mut p3 = origin;
            loop {
                points.push(((p3.1 - 1) as i32, (p3.0 - 1) as i32));
                let back = direction(p3, p2);
                let mut east_examined_zero = false;
                let mut p4 = p3;
                for k in 1..=8 {
                    let d = (back + k) % 8;
                    let candidate = (p3.0 + DIRECTIONS[d].0, p3.1 + DIRECTIONS[d].1);
                    if at(&grid, candidate) != 0 {
                        p4 = candidate;
                        break;
                    }
                    if d == 0 {
                        east_examined_zero = true;
                    }
                }
                let index = p3.0 as usize * padded_width + p3.1 as usize;
                if east_examined_zero {
                    grid[index] = -nbd;
                } else if grid[index] == 1 {
                    grid[index] = nbd;
                }
                if p4 == origin && p3 == p1 {
                    break;
                }
                p2 = p3;
                p3 = p4;
            }
            contours.push(points);
        }
    }
    contours.reverse();
    contours
}

fn cross(o: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
}

pub fn convex_hull(points: &[(i32, i32)]) -> Vec<(f64, f64)> {
    let mut sorted: Vec<(f64, f64)> = points
        .iter()
        .map(|&(x, y)| (f64::from(x), f64::from(y)))
        .collect();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    sorted.dedup();
    if sorted.len() < 3 {
        return sorted;
    }
    let mut lower: Vec<(f64, f64)> = Vec::new();
    for &point in &sorted {
        while lower.len() >= 2
            && cross(lower[lower.len() - 2], lower[lower.len() - 1], point) <= 0.0
        {
            lower.pop();
        }
        lower.push(point);
    }
    let mut upper: Vec<(f64, f64)> = Vec::new();
    for &point in sorted.iter().rev() {
        while upper.len() >= 2
            && cross(upper[upper.len() - 2], upper[upper.len() - 1], point) <= 0.0
        {
            upper.pop();
        }
        upper.push(point);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RotatedRect {
    pub center: (f64, f64),
    pub size: (f64, f64),
    pub axis: (f64, f64),
}

impl RotatedRect {
    pub fn points(&self) -> [[f32; 2]; 4] {
        let (ux, uy) = self.axis;
        let (vx, vy) = (-uy, ux);
        let half_width = self.size.0 / 2.0;
        let half_height = self.size.1 / 2.0;
        let corner = |a: f64, b: f64| {
            [
                (self.center.0 + ux * a + vx * b) as f32,
                (self.center.1 + uy * a + vy * b) as f32,
            ]
        };
        [
            corner(-half_width, half_height),
            corner(-half_width, -half_height),
            corner(half_width, -half_height),
            corner(half_width, half_height),
        ]
    }

    pub fn grown(&self, by: f64) -> Self {
        Self {
            center: self.center,
            size: (self.size.0 + by, self.size.1 + by),
            axis: self.axis,
        }
    }
}

pub fn min_area_rect(points: &[(i32, i32)]) -> RotatedRect {
    let hull = convex_hull(points);
    match hull.len() {
        0 => RotatedRect {
            center: (0.0, 0.0),
            size: (0.0, 0.0),
            axis: (1.0, 0.0),
        },
        1 => RotatedRect {
            center: hull[0],
            size: (0.0, 0.0),
            axis: (1.0, 0.0),
        },
        2 => {
            let (a, b) = (hull[0], hull[1]);
            let length = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
            RotatedRect {
                center: ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0),
                size: (length, 0.0),
                axis: ((b.0 - a.0) / length, (b.1 - a.1) / length),
            }
        }
        count => {
            let mut best: Option<(f64, RotatedRect)> = None;
            for index in 0..count {
                let a = hull[index];
                let b = hull[(index + 1) % count];
                let length = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
                if length == 0.0 {
                    continue;
                }
                let u = ((b.0 - a.0) / length, (b.1 - a.1) / length);
                let v = (-u.1, u.0);
                let (mut min_u, mut max_u, mut min_v, mut max_v) = (
                    f64::INFINITY,
                    f64::NEG_INFINITY,
                    f64::INFINITY,
                    f64::NEG_INFINITY,
                );
                for point in &hull {
                    let pu = point.0 * u.0 + point.1 * u.1;
                    let pv = point.0 * v.0 + point.1 * v.1;
                    min_u = min_u.min(pu);
                    max_u = max_u.max(pu);
                    min_v = min_v.min(pv);
                    max_v = max_v.max(pv);
                }
                let area = (max_u - min_u) * (max_v - min_v);
                if best.as_ref().is_none_or(|(smallest, _)| area < *smallest) {
                    let cu = (min_u + max_u) / 2.0;
                    let cv = (min_v + max_v) / 2.0;
                    best = Some((
                        area,
                        RotatedRect {
                            center: (cu * u.0 + cv * v.0, cu * u.1 + cv * v.1),
                            size: (max_u - min_u, max_v - min_v),
                            axis: u,
                        },
                    ));
                }
            }
            best.map_or(
                RotatedRect {
                    center: hull[0],
                    size: (0.0, 0.0),
                    axis: (1.0, 0.0),
                },
                |(_, rect)| rect,
            )
        }
    }
}

pub struct Canvas {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

impl Canvas {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            data: vec![0; width * height],
        }
    }

    fn set(&mut self, x: i64, y: i64) {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            self.data[y as usize * self.width + x as usize] = 1;
        }
    }
}

fn clip_line(width: i64, height: i64, p1: &mut (i64, i64), p2: &mut (i64, i64)) -> bool {
    let right = width - 1;
    let bottom = height - 1;
    if width <= 0 || height <= 0 {
        return false;
    }
    let code = |p: (i64, i64)| {
        i32::from(p.0 < 0)
            + i32::from(p.0 > right) * 2
            + i32::from(p.1 < 0) * 4
            + i32::from(p.1 > bottom) * 8
    };
    let mut c1 = code(*p1);
    let mut c2 = code(*p2);
    if (c1 & c2) == 0 && (c1 | c2) != 0 {
        if c1 & 12 != 0 {
            let a = if c1 < 8 { 0 } else { bottom };
            p1.0 += ((a - p1.1) as f64 * (p2.0 - p1.0) as f64 / (p2.1 - p1.1) as f64) as i64;
            p1.1 = a;
            c1 = i32::from(p1.0 < 0) + i32::from(p1.0 > right) * 2;
        }
        if c2 & 12 != 0 {
            let a = if c2 < 8 { 0 } else { bottom };
            p2.0 += ((a - p2.1) as f64 * (p2.0 - p1.0) as f64 / (p2.1 - p1.1) as f64) as i64;
            p2.1 = a;
            c2 = i32::from(p2.0 < 0) + i32::from(p2.0 > right) * 2;
        }
        if (c1 & c2) == 0 && (c1 | c2) != 0 {
            if c1 != 0 {
                let a = if c1 == 1 { 0 } else { right };
                p1.1 += ((a - p1.0) as f64 * (p2.1 - p1.1) as f64 / (p2.0 - p1.0) as f64) as i64;
                p1.0 = a;
                c1 = 0;
            }
            if c2 != 0 {
                let a = if c2 == 1 { 0 } else { right };
                p2.1 += ((a - p2.0) as f64 * (p2.1 - p1.1) as f64 / (p2.0 - p1.0) as f64) as i64;
                p2.0 = a;
                c2 = 0;
            }
        }
    }
    (c1 | c2) == 0
}

fn draw_line(canvas: &mut Canvas, from: (i64, i64), to: (i64, i64)) {
    let (width, height) = (canvas.width as i64, canvas.height as i64);
    let mut p1 = from;
    let mut p2 = to;
    let outside = |p: (i64, i64)| p.0 < 0 || p.0 >= width || p.1 < 0 || p.1 >= height;
    if (outside(p1) || outside(p2)) && !clip_line(width, height, &mut p1, &mut p2) {
        return;
    }
    if p2.0 < p1.0 {
        std::mem::swap(&mut p1, &mut p2);
    }
    let mut dx = p2.0 - p1.0;
    let mut dy = p2.1 - p1.1;
    let y_step = if dy < 0 { -1 } else { 1 };
    dy = dy.abs();
    let (major, minor) = if dy > dx {
        std::mem::swap(&mut dx, &mut dy);
        ((0, y_step), (1, 0))
    } else {
        ((1, 0), (0, y_step))
    };
    let mut error = dx - (dy + dy);
    let plus = dx + dx;
    let minus = -(dy + dy);
    let mut position = p1;
    for _ in 0..=dx {
        canvas.set(position.0, position.1);
        let negative = error < 0;
        error += minus + if negative { plus } else { 0 };
        position.0 += major.0 + if negative { minor.0 } else { 0 };
        position.1 += major.1 + if negative { minor.1 } else { 0 };
    }
}

const XY_SHIFT: i64 = 16;
const XY_ONE: i64 = 1 << XY_SHIFT;

#[derive(Clone, Copy)]
struct Edge {
    y0: i64,
    y1: i64,
    x: i64,
    dx: i64,
}

pub fn fill_poly(canvas: &mut Canvas, points: &[(i64, i64)], offset: (i64, i64)) {
    let count = points.len();
    if count == 0 {
        return;
    }
    let (width, height) = (canvas.width as i64, canvas.height as i64);
    let shifted = |p: (i64, i64)| ((p.0 + offset.0) << XY_SHIFT, p.1 + offset.1);
    let mut edges: Vec<Edge> = Vec::with_capacity(count);
    let mut pt0 = shifted(points[count - 1]);
    for point in points {
        let pt1 = shifted(*point);
        let mut t0 = ((pt0.0 + (XY_ONE >> 1)) >> XY_SHIFT, pt0.1);
        let mut t1 = ((pt1.0 + (XY_ONE >> 1)) >> XY_SHIFT, pt1.1);
        draw_line(canvas, t0, t1);
        let (mut c0, mut c1) = (pt0, pt1);
        let out_of_bounds = |t: (i64, i64)| t.0 < 0 || t.0 >= width || t.1 < 0 || t.1 >= height;
        if out_of_bounds(t0) || out_of_bounds(t1) {
            clip_line(width, height, &mut t0, &mut t1);
            if t0.1 != t1.1 {
                c0 = (t0.0 << XY_SHIFT, t0.1);
                c1 = (t1.0 << XY_SHIFT, t1.1);
            }
        } else {
            c0.0 += XY_ONE >> 1;
            c1.0 += XY_ONE >> 1;
        }
        if pt0.1 != pt1.1 {
            let dx = (c1.0 - c0.0) / (c1.1 - c0.1);
            let edge = if pt0.1 < pt1.1 {
                Edge {
                    y0: pt0.1,
                    y1: pt1.1,
                    x: c0.0,
                    dx,
                }
            } else {
                Edge {
                    y0: pt1.1,
                    y1: pt0.1,
                    x: c1.0,
                    dx,
                }
            };
            edges.push(edge);
        }
        pt0 = pt1;
    }
    fill_edges(canvas, edges);
}

fn fill_edges(canvas: &mut Canvas, mut edges: Vec<Edge>) {
    if edges.len() < 2 {
        return;
    }
    let (width, height) = (canvas.width as i64, canvas.height as i64);
    let mut y_min = i64::MAX;
    let mut y_max = i64::MIN;
    let mut x_min = i64::MAX;
    let mut x_max = i64::MIN;
    for edge in &edges {
        let end = edge.x + (edge.y1 - edge.y0) * edge.dx;
        y_min = y_min.min(edge.y0);
        y_max = y_max.max(edge.y1);
        x_min = x_min.min(edge.x).min(end);
        x_max = x_max.max(edge.x).max(end);
    }
    if y_max < 0 || y_min >= height || x_max < 0 || x_min >= (width << XY_SHIFT) {
        return;
    }
    edges.sort_by(|a, b| a.y0.cmp(&b.y0).then(a.x.cmp(&b.x)).then(a.dx.cmp(&b.dx)));
    let y_max = y_max.min(height);
    let mut next = 0;
    let mut active: Vec<Edge> = Vec::new();
    let mut y = edges[0].y0;
    while y < y_max {
        active.retain(|edge| edge.y1 != y);
        while next < edges.len() && edges[next].y0 == y {
            let edge = edges[next];
            let position = active
                .iter()
                .position(|other| other.x >= edge.x)
                .unwrap_or(active.len());
            active.insert(position, edge);
            next += 1;
        }
        let mut index = 0;
        while index + 1 < active.len() {
            if y >= 0 {
                let (left, right) = (active[index].x, active[index + 1].x);
                let (x1, x2) = if left > right {
                    (right >> XY_SHIFT, left >> XY_SHIFT)
                } else {
                    (left >> XY_SHIFT, right >> XY_SHIFT)
                };
                if x1 < width && x2 >= 0 {
                    for x in x1.max(0)..=x2.min(width - 1) {
                        canvas.set(x, y);
                    }
                }
            }
            active[index].x += active[index].dx;
            active[index + 1].x += active[index + 1].dx;
            index += 2;
        }
        active.sort_by_key(|edge| edge.x);
        y += 1;
    }
}

pub fn dilate_2x2(mask: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut out = vec![0_u8; mask.len()];
    for y in 0..height {
        for x in 0..width {
            let mut value = mask[y * width + x];
            if x > 0 {
                value = value.max(mask[y * width + x - 1]);
            }
            if y > 0 {
                value = value.max(mask[(y - 1) * width + x]);
                if x > 0 {
                    value = value.max(mask[(y - 1) * width + x - 1]);
                }
            }
            out[y * width + x] = value;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn traces_a_square_and_its_hole() {
        let (width, height) = (7, 7);
        let mut mask = vec![0_u8; width * height];
        for y in 1..6 {
            for x in 1..6 {
                mask[y * width + x] = 1;
            }
        }
        mask[3 * width + 3] = 0;
        let contours = find_contours(&mask, width, height);
        assert_eq!(contours.len(), 2);
        let outer = contours
            .iter()
            .find(|c| c.contains(&(1, 1)))
            .expect("outer");
        assert_eq!(outer.len(), 16);
    }

    #[test]
    fn finds_the_rect_of_a_rotated_square() {
        let points = [(0, 5), (5, 0), (10, 5), (5, 10)];
        let rect = min_area_rect(&points);
        let side = 50.0_f64.sqrt();
        assert!((rect.size.0 - side).abs() < 1e-9 && (rect.size.1 - side).abs() < 1e-9);
        assert!((rect.center.0 - 5.0).abs() < 1e-6 && (rect.center.1 - 5.0).abs() < 1e-6);
    }

    #[test]
    fn fills_a_rectangle_inclusively() {
        let mut canvas = Canvas::new(10, 10);
        fill_poly(&mut canvas, &[(2, 2), (6, 2), (6, 5), (2, 5)], (0, 0));
        let filled: usize = canvas.data.iter().map(|v| usize::from(*v)).sum();
        assert_eq!(filled, 5 * 4);
    }

    #[test]
    fn dilates_down_and_right() {
        let mut mask = vec![0_u8; 9];
        mask[4] = 1;
        let dilated = dilate_2x2(&mask, 3, 3);
        assert_eq!(dilated, vec![0, 0, 0, 0, 1, 1, 0, 1, 1]);
    }
}
