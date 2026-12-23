use crate::{Obstacle, Point};

/// Distances are never tested above this, so their squares always fit.
const MAX_DISTANCE: i64 = 1 << 32;

fn sq(v: i64) -> i128 {
    v as i128 * v as i128
}

fn cross(o: Point, a: Point, b: Point) -> i128 {
    (a.x - o.x) as i128 * (b.y - o.y) as i128 - (a.y - o.y) as i128 * (b.x - o.x) as i128
}

fn dot(o: Point, a: Point, b: Point) -> i128 {
    (a.x - o.x) as i128 * (b.x - o.x) as i128 + (a.y - o.y) as i128 * (b.y - o.y) as i128
}

/// The bend at `b` turns by less than 90 degrees.
pub(crate) fn obtuse(a: Point, b: Point, c: Point) -> bool {
    dot(b, a, c) < 0
}

/// The path `a`, `b`, `c` turns straight back at `b`.
pub(crate) fn folds_back(a: Point, b: Point, c: Point) -> bool {
    cross(b, a, c) == 0 && dot(b, a, c) > 0
}

/// Is `p` at least `r` from every point of segment `ab`?
pub(crate) fn point_apart(p: Point, a: Point, b: Point, r: i64) -> bool {
    if r <= 0 {
        return true;
    }
    if r > MAX_DISTANCE {
        return false;
    }
    let len2 = sq(b.x - a.x) + sq(b.y - a.y);
    let along = dot(a, b, p);
    if along <= 0 {
        sq(p.x - a.x) + sq(p.y - a.y) >= sq(r)
    } else if along >= len2 {
        sq(p.x - b.x) + sq(p.y - b.y) >= sq(r)
    } else {
        let c = cross(a, b, p);
        c * c >= sq(r) * len2
    }
}

fn on_segment(a: Point, b: Point, p: Point) -> bool {
    cross(a, b, p) == 0
        && (a.x.min(b.x)..=a.x.max(b.x)).contains(&p.x)
        && (a.y.min(b.y)..=a.y.max(b.y)).contains(&p.y)
}

/// Do two closed segments share a point?
pub(crate) fn intersect(a: Point, b: Point, c: Point, d: Point) -> bool {
    let side = |o, a, b| cross(o, a, b).signum();
    (side(a, b, c) * side(a, b, d) < 0 && side(c, d, a) * side(c, d, b) < 0)
        || on_segment(a, b, c)
        || on_segment(a, b, d)
        || on_segment(c, d, a)
        || on_segment(c, d, b)
}

/// Is every point of `ab` at least `r` from every point of `cd`?
pub fn segments_apart(a: Point, b: Point, c: Point, d: Point, r: i64) -> bool {
    r <= 0
        || (!intersect(a, b, c, d)
            && point_apart(a, c, d, r)
            && point_apart(b, c, d, r)
            && point_apart(c, a, b, r)
            && point_apart(d, a, b, r))
}

pub(crate) fn edges(points: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    (0..points.len()).map(|i| (points[i], points[(i + 1) % points.len()]))
}

/// Inside or on the boundary.
pub(crate) fn polygon_contains(points: &[Point], p: Point) -> bool {
    let mut inside = false;
    for (a, b) in edges(points) {
        if on_segment(a, b, p) {
            return true;
        }
        if (a.y > p.y) != (b.y > p.y) {
            let (lo, hi) = if a.y < b.y { (a, b) } else { (b, a) };
            if cross(lo, hi, p) > 0 {
                inside = !inside;
            }
        }
    }
    inside
}

/// Is every point of segment `ab` at least `r` from the obstacle, inside included?
pub fn segment_clears(a: Point, b: Point, obstacle: &Obstacle, r: i64) -> bool {
    if r <= 0 {
        return true;
    }
    match obstacle {
        Obstacle::Circle { x, y, r: radius } => {
            point_apart(Point { x: *x, y: *y }, a, b, radius + r)
        }
        Obstacle::Polygon { points } => {
            edges(points).all(|(c, d)| segments_apart(a, b, c, d, r))
                && !polygon_contains(points, a)
        }
    }
}

/// Is the gap between two obstacles at least `t` wide? Overlapping obstacles have no gap.
pub fn gap_at_least(a: &Obstacle, b: &Obstacle, t: i64) -> bool {
    if t <= 0 {
        return true;
    }
    match (a, b) {
        (
            Obstacle::Circle { x, y, r },
            Obstacle::Circle {
                x: x2,
                y: y2,
                r: r2,
            },
        ) => {
            let need = r + r2 + t;
            need <= MAX_DISTANCE && sq(x2 - x) + sq(y2 - y) >= sq(need)
        }
        (Obstacle::Circle { x, y, r }, Obstacle::Polygon { points })
        | (Obstacle::Polygon { points }, Obstacle::Circle { x, y, r }) => {
            let c = Point { x: *x, y: *y };
            !polygon_contains(points, c) && edges(points).all(|(u, v)| point_apart(c, u, v, r + t))
        }
        (Obstacle::Polygon { points }, Obstacle::Polygon { points: other }) => {
            edges(points).all(|(u, v)| edges(other).all(|(p, q)| segments_apart(u, v, p, q, t)))
                && !polygon_contains(points, other[0])
                && !polygon_contains(other, points[0])
        }
    }
}
