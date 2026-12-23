//! Exact integer checks for WoodGrain layouts. No floating point.
//!
//! Units are nanometres. Coordinates are limited to [`MAX_COORD`], which keeps every
//! product below inside an `i128`: cross products stay under 2^63 and their squares
//! under 2^126. This crate is tested, not proved.
//!
//! A wire's distance from itself is not checked. A wire may not cross itself or bend sharply,
//! but two parts of the same wire may come closer than one pitch.

mod exact;
mod problem;

pub use exact::{gap_at_least, segment_clears, segments_apart};
pub use problem::{Layout, MAX_COORD, Obstacle, Point, Problem};

/// The first rule a layout breaks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Violation {
    WireCount {
        expected: usize,
        found: usize,
    },
    TooShort {
        wire: usize,
    },
    /// Outside the domain, or too close to the top or bottom edge.
    EdgeClearance {
        wire: usize,
    },
    WrongPin {
        wire: usize,
    },
    RepeatedPoint {
        wire: usize,
        vertex: usize,
    },
    SharpBend {
        wire: usize,
        vertex: usize,
    },
    SelfCrossing {
        wire: usize,
    },
    ObstacleClearance {
        wire: usize,
        obstacle: usize,
    },
    WireSpacing {
        a: usize,
        b: usize,
        near: Point,
    },
}

/// Checks every rule for every wire and every pair of different wires, but not how close a
/// wire comes to itself.
///
/// The problem must already have passed [`Problem::validate`].
pub fn check(problem: &Problem, layout: &Layout) -> Result<(), Violation> {
    let wires = &layout.wires;
    if wires.len() != problem.left.len() {
        return Err(Violation::WireCount {
            expected: problem.left.len(),
            found: wires.len(),
        });
    }
    for (wire, path) in wires.iter().enumerate() {
        check_wire(problem, wire, path)?;
    }
    let chunks: Vec<Vec<Chunk>> = wires.iter().map(|w| chunk(w)).collect();
    for a in 0..wires.len() {
        for b in a + 1..wires.len() {
            check_pair(problem.pitch, a, &chunks[a], b, &chunks[b])?;
        }
    }
    Ok(())
}

fn check_wire(problem: &Problem, wire: usize, path: &[Point]) -> Result<(), Violation> {
    let (Some(first), Some(last)) = (path.first(), path.last()) else {
        return Err(Violation::TooShort { wire });
    };
    if path.len() < 2 {
        return Err(Violation::TooShort { wire });
    }
    let e = problem.e();
    // Straight edges, so checking the vertices covers the segments between them.
    let inside =
        |p: &Point| (0..=problem.width).contains(&p.x) && (e..=problem.height - e).contains(&p.y);
    if !path.iter().all(inside) {
        return Err(Violation::EdgeClearance { wire });
    }
    let start = Point {
        x: 0,
        y: problem.left[wire],
    };
    let end = Point {
        x: problem.width,
        y: problem.right[wire],
    };
    if *first != start || *last != end {
        return Err(Violation::WrongPin { wire });
    }
    if let Some(i) = path.windows(2).position(|w| w[0] == w[1]) {
        return Err(Violation::RepeatedPoint {
            wire,
            vertex: i + 1,
        });
    }
    if let Some(i) = path
        .windows(3)
        .position(|w| !exact::obtuse(w[0], w[1], w[2]))
    {
        return Err(Violation::SharpBend {
            wire,
            vertex: i + 1,
        });
    }
    let segments: Vec<_> = path.windows(2).map(|w| (w[0], w[1])).collect();
    for (i, s) in segments.iter().enumerate() {
        for t in segments.iter().skip(i + 2) {
            if exact::intersect(s.0, s.1, t.0, t.1) {
                return Err(Violation::SelfCrossing { wire });
            }
        }
    }
    for (obstacle, shape) in problem.obstacles.iter().enumerate() {
        if !segments
            .iter()
            .all(|s| segment_clears(s.0, s.1, shape, problem.d()))
        {
            return Err(Violation::ObstacleClearance { wire, obstacle });
        }
    }
    Ok(())
}

struct Bounds {
    lo: Point,
    hi: Point,
}

impl Bounds {
    fn of(points: &[Point]) -> Self {
        let mut b = Bounds {
            lo: points[0],
            hi: points[0],
        };
        for p in points {
            b.lo = Point {
                x: b.lo.x.min(p.x),
                y: b.lo.y.min(p.y),
            };
            b.hi = Point {
                x: b.hi.x.max(p.x),
                y: b.hi.y.max(p.y),
            };
        }
        b
    }

    /// True when every point of one box is at least `r` from every point of the other.
    fn apart(&self, o: &Bounds, r: i64) -> bool {
        let dx = (self.lo.x - o.hi.x).max(o.lo.x - self.hi.x).max(0) as i128;
        let dy = (self.lo.y - o.hi.y).max(o.lo.y - self.hi.y).max(0) as i128;
        dx * dx + dy * dy >= (r as i128) * (r as i128)
    }
}

struct Chunk<'a> {
    bounds: Bounds,
    points: &'a [Point],
}

/// Splits a path into runs of up to 16 segments. Neighbouring runs share a vertex.
fn chunk(path: &[Point]) -> Vec<Chunk<'_>> {
    (0..path.len() - 1)
        .step_by(16)
        .map(|i| {
            let points = &path[i..(i + 17).min(path.len())];
            Chunk {
                bounds: Bounds::of(points),
                points,
            }
        })
        .collect()
}

fn check_pair(s: i64, a: usize, wa: &[Chunk], b: usize, wb: &[Chunk]) -> Result<(), Violation> {
    for ca in wa {
        for cb in wb {
            // A pair is only skipped when its bounding boxes are already far enough apart.
            if ca.bounds.apart(&cb.bounds, s) {
                continue;
            }
            for u in ca.points.windows(2) {
                for v in cb.points.windows(2) {
                    if !segments_apart(u[0], u[1], v[0], v[1], s) {
                        return Err(Violation::WireSpacing { a, b, near: u[0] });
                    }
                }
            }
        }
    }
    Ok(())
}
