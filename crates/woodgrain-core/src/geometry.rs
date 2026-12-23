//! Floating-point distances for the solver. The checker never uses these.

use woodgrain_check::{Obstacle, Point};

pub type P = (f64, f64);

pub fn float(p: &Point) -> P {
    (p.x as f64, p.y as f64)
}

pub fn point_segment(p: P, a: P, b: P) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    let t = if len2 > 0.0 {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

fn edges(points: &[Point]) -> impl Iterator<Item = (P, P)> + '_ {
    (0..points.len()).map(|i| (float(&points[i]), float(&points[(i + 1) % points.len()])))
}

/// Distance from a point to an obstacle, 0 inside it.
pub fn distance_to(o: &Obstacle, p: P) -> f64 {
    match o {
        Obstacle::Circle { x, y, r } => {
            ((p.0 - *x as f64).hypot(p.1 - *y as f64) - *r as f64).max(0.0)
        }
        Obstacle::Polygon { points } => {
            let mut inside = false;
            let mut best = f64::INFINITY;
            for (a, b) in edges(points) {
                best = best.min(point_segment(p, a, b));
                if (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (p.1 - a.1) / (b.1 - a.1) * (b.0 - a.0)
                {
                    inside = !inside;
                }
            }
            if inside { 0.0 } else { best }
        }
    }
}

/// Distance between two obstacles, 0 if they overlap.
pub fn distance_between(a: &Obstacle, b: &Obstacle) -> f64 {
    match (a, b) {
        (Obstacle::Circle { x, y, r }, o) | (o, Obstacle::Circle { x, y, r }) => {
            (distance_to(o, (*x as f64, *y as f64)) - *r as f64).max(0.0)
        }
        (Obstacle::Polygon { points }, Obstacle::Polygon { points: other }) => {
            if !woodgrain_check::gap_at_least(a, b, 1) {
                return 0.0;
            }
            let near = |o: &Obstacle, ps: &[Point]| {
                ps.iter()
                    .map(|p| distance_to(o, float(p)))
                    .fold(f64::INFINITY, f64::min)
            };
            near(b, points).min(near(a, other))
        }
    }
}
