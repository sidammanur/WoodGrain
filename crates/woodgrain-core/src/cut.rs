//! Exact geometric proof that no legal layout exists.
//!
//! Let `m` be the number of wires that pass above an obstacle. Between two obstacles at
//! least `|m_i - m_j|` wires must cross the shortest line joining them, and a gap of width
//! L has room for `n` wires only if `L >= 2D + (n - 1)s`. Edges, pins and the parts of the
//! chip edge between pins give similar limits. If these limits contradict each other, no
//! layout exists. We believe the reverse holds too when lengths are not rounded, but only the
//! forward direction is relied on here.

use std::fmt;
use woodgrain_check::{Obstacle, Point, Problem, gap_at_least};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    TopEdge,
    BottomEdge,
    LeftPin(usize),
    RightPin(usize),
    /// The part of a chip edge with this many pins above it.
    LeftEdge(usize),
    RightEdge(usize),
    Obstacle(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gap {
    pub from: Place,
    pub to: Place,
    pub fits: i64,
}

/// Gaps that together have room for fewer wires than must pass through them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cut {
    pub gaps: Vec<Gap>,
    pub fits: i64,
    pub needs: i64,
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Place::TopEdge => write!(f, "top edge"),
            Place::BottomEdge => write!(f, "bottom edge"),
            Place::LeftPin(k) => write!(f, "left pin {k}"),
            Place::RightPin(k) => write!(f, "right pin {k}"),
            Place::LeftEdge(0) => write!(f, "left edge above pin 0"),
            Place::LeftEdge(k) => write!(f, "left edge below pin {}", k - 1),
            Place::RightEdge(0) => write!(f, "right edge above pin 0"),
            Place::RightEdge(k) => write!(f, "right edge below pin {}", k - 1),
            Place::Obstacle(i) => write!(f, "obstacle {i}"),
        }
    }
}

impl fmt::Display for Cut {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let open: Vec<&Gap> = self.gaps.iter().filter(|g| g.fits > 0).collect();
        if let [gap] = open[..] {
            return write!(
                f,
                "this gap fits {} wires and needs {}: {} to {}",
                self.fits, self.needs, gap.from, gap.to
            );
        }
        write!(
            f,
            "these gaps fit {} wires and need {}: ",
            self.fits, self.needs
        )?;
        for (i, g) in self.gaps.iter().enumerate() {
            let comma = if i > 0 { ", " } else { "" };
            write!(f, "{comma}{} to {} fits {}", g.from, g.to, g.fits)?;
        }
        Ok(())
    }
}

/// `height(to) <= height(from) + limit`. Node 0 has height 0, node `i + 1` is obstacle `i`.
struct Limit {
    from: usize,
    to: usize,
    limit: i64,
    gap: Gap,
}

/// The largest `n` in `0..=max` for which `fits(n)` holds, given that it is monotone.
fn largest(max: i64, fits: impl Fn(i64) -> bool) -> i64 {
    let (mut lo, mut hi) = (0, max);
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        if fits(mid) { lo = mid } else { hi = mid - 1 }
    }
    lo
}

/// Looks for a contradiction. The problem must already be valid.
pub fn find_cut(q: &Problem) -> Option<Cut> {
    pins_too_close(q)
        .or_else(|| edges_too_close(q))
        .or_else(|| negative_cycle(q.obstacles.len() + 1, limits(q)))
}

/// `bound[i][j]` is the most that height `j` may exceed height `i`. Same node numbers as
/// `Limit`.
pub fn bounds(q: &Problem) -> Vec<Vec<i64>> {
    let nodes = q.obstacles.len() + 1;
    let mut bound = vec![vec![q.left.len() as i64; nodes]; nodes];
    for l in limits(q) {
        let b = &mut bound[l.from][l.to];
        *b = l.limit.min(*b);
    }
    (0..nodes).for_each(|i| bound[i][i] = 0);
    bound
}

/// How many wires fit between obstacles, and between each obstacle and the edges and pins. Each length is taken 1 nm longer than it is, so a gap that is only just too small,
/// or lost to rounding, still counts as open.
pub(crate) struct Room {
    between: Vec<Vec<i64>>,
    top: Vec<i64>,
    bottom: Vec<i64>,
    /// For each obstacle, `(k, most)`: a wire that passes between it and pin `k`, or the part of
    /// the chip edge with `k` pins above it, may have at most this many wires on the obstacle's
    /// side of it, or of the pin.
    pins: Vec<Vec<(i64, i64)>>,
    parts: Vec<Vec<(i64, i64)>>,
}

impl Room {
    pub(crate) fn new(q: &Problem) -> Self {
        let n = q.left.len() as i64;
        let (s, d, e) = (q.pitch, q.d(), q.e());
        let (y0, y1) = (0, q.height);
        let edge = |y| Obstacle::Polygon {
            points: vec![Point { x: 0, y }, Point { x: q.width, y }],
        };
        let fits = |a: &Obstacle, b: &Obstacle, ends: i64| {
            largest(n, |c| {
                c == 0 || gap_at_least(a, b, (ends + (c - 1) * s - 1).max(0))
            })
        };
        let each = |f: &dyn Fn(&Obstacle) -> i64| q.obstacles.iter().map(f).collect();
        let near = |things: &dyn Fn(i64, &[i64]) -> Vec<Obstacle>| -> Vec<Vec<(i64, i64)>> {
            let sides = [things(0, &q.left), things(q.width, &q.right)];
            let one = |o: &Obstacle| {
                let numbered = sides.iter().flat_map(|s| s.iter().enumerate());
                numbered
                    .map(|(k, it)| {
                        let most = |c: i64| gap_at_least(it, o, (d + c * s - 1).max(0));
                        // -1 when not even one wire fits.
                        (k as i64, if most(0) { largest(n, most) } else { -1 })
                    })
                    .collect()
            };
            q.obstacles.iter().map(one).collect()
        };
        Room {
            between: q
                .obstacles
                .iter()
                .map(|a| each(&|b| fits(a, b, 2 * d)))
                .collect(),
            top: each(&|o| fits(&edge(y0), o, e + d)),
            bottom: each(&|o| fits(o, &edge(y1), e + d)),
            pins: near(&|x, pins| {
                let pin = |&y: &i64| Obstacle::Circle { x, y, r: 0 };
                pins.iter().map(pin).collect()
            }),
            parts: near(&|x, pins| edge_parts(q, x, pins)),
        }
    }

    /// Which wires certainly have no path, with `above[i]` wires above obstacle `i`. If more
    /// wires must pass between two things than fit there, none of those wires has a path.
    pub(crate) fn blocked(&self, above: &[i64], n: usize) -> Vec<bool> {
        let mut out = vec![false; n];
        let mut shut = |from: i64, to: i64, fits: i64| {
            // Counts just outside 0..=n can come up. `fits` stops at n, so it says nothing there.
            if to - from > fits && fits < n as i64 {
                let inside = |k: i64| k.clamp(0, n as i64) as usize;
                out[inside(from)..inside(to)].fill(true);
            }
        };
        for (i, &m) in above.iter().enumerate() {
            shut(0, m, self.top[i]);
            shut(m, n as i64, self.bottom[i]);
            for (j, &other) in above.iter().enumerate() {
                shut(m, other, self.between[i][j]);
            }
        }
        for (i, &m) in above.iter().enumerate() {
            let mut fill = |from: i64, to: i64| {
                let inside = |k: i64| k.clamp(0, n as i64) as usize;
                if inside(from) < inside(to) {
                    out[inside(from)..inside(to)].fill(true);
                }
            };
            // Wires on the pin's side of the obstacle keep a pitch each from both, so if they do
            // not fit, none of them has a path. The pin's own wire starts at the pin.
            for &(k, most) in &self.pins[i] {
                if m > k && m - 1 - k > most {
                    fill(k, m);
                } else if m <= k && k - m > most {
                    fill(m, k + 1);
                }
            }
            // The chip edge takes no space, so here each wire fails or not on its own.
            for &(k, most) in &self.parts[i] {
                if m > k {
                    fill(k, m - 1 - most);
                } else {
                    fill(m + most + 1, k);
                }
            }
        }
        out
    }
}

/// Limits that every legal layout obeys, in exact integers.
fn limits(q: &Problem) -> Vec<Limit> {
    let n = q.left.len() as i64;
    let (s, d, e) = (q.pitch, q.d(), q.e());
    let mut limits = Vec::new();
    for (i, o) in q.obstacles.iter().enumerate() {
        let me = Place::Obstacle(i);
        let (top, bottom) = match o {
            Obstacle::Circle { y, r, .. } => (y - r, q.height - y - r),
            Obstacle::Polygon { points } => (
                points.iter().map(|p| p.y).min().unwrap(),
                q.height - points.iter().map(|p| p.y).max().unwrap(),
            ),
        };
        let edge = |room: i64| largest(n, |c| c == 0 || room >= e + d + (c - 1) * s);
        let above = edge(top);
        limits.push(Limit {
            from: 0,
            to: i + 1,
            limit: above,
            gap: Gap {
                from: Place::TopEdge,
                to: me,
                fits: above,
            },
        });
        let below = edge(bottom);
        limits.push(Limit {
            from: i + 1,
            to: 0,
            limit: below - n,
            gap: Gap {
                from: me,
                to: Place::BottomEdge,
                fits: below,
            },
        });

        for (x, pins, place) in [
            (0, &q.left, Place::LeftPin as fn(usize) -> Place),
            (q.width, &q.right, Place::RightPin as fn(usize) -> Place),
        ] {
            for (k, &y) in pins.iter().enumerate() {
                let pin = Obstacle::Circle { x, y, r: 0 };
                let fits = largest(n, |c| gap_at_least(&pin, o, d + c * s));
                let k_ = k as i64;
                limits.push(Limit {
                    from: 0,
                    to: i + 1,
                    limit: k_ + 1 + fits,
                    gap: Gap {
                        from: place(k),
                        to: me,
                        fits,
                    },
                });
                limits.push(Limit {
                    from: i + 1,
                    to: 0,
                    limit: fits - k_,
                    gap: Gap {
                        from: me,
                        to: place(k),
                        fits,
                    },
                });
            }
        }
        for (x, pins, place) in [
            (0, &q.left, Place::LeftEdge as fn(usize) -> Place),
            (q.width, &q.right, Place::RightEdge as fn(usize) -> Place),
        ] {
            for (k, part) in edge_parts(q, x, pins).iter().enumerate() {
                let fits = largest(n, |c| c == 0 || gap_at_least(part, o, d + (c - 1) * s));
                let gap = |from, to| Gap { from, to, fits };
                limits.push(Limit {
                    from: 0,
                    to: i + 1,
                    limit: k as i64 + fits,
                    gap: gap(place(k), me),
                });
                limits.push(Limit {
                    from: i + 1,
                    to: 0,
                    limit: fits - k as i64,
                    gap: gap(me, place(k)),
                });
            }
        }
        for (j, other) in q.obstacles.iter().enumerate().skip(i + 1) {
            let fits = largest(n, |c| c == 0 || gap_at_least(o, other, 2 * d + (c - 1) * s));
            let it = Place::Obstacle(j);
            limits.push(Limit {
                from: i + 1,
                to: j + 1,
                limit: fits,
                gap: Gap {
                    from: me,
                    to: it,
                    fits,
                },
            });
            limits.push(Limit {
                from: j + 1,
                to: i + 1,
                limit: fits,
                gap: Gap {
                    from: it,
                    to: me,
                    fits,
                },
            });
        }
    }
    limits
}

/// Wire `i` starts at left pin `i` and wire `j` ends at right pin `j`, and every wire
/// between them crosses the straight line joining those pins.
fn pins_too_close(q: &Problem) -> Option<Cut> {
    for (i, &a) in q.left.iter().enumerate() {
        for (j, &b) in q.right.iter().enumerate() {
            let pin = |x, y| Obstacle::Circle { x, y, r: 0 };
            let roomy = |c: i64| gap_at_least(&pin(0, a), &pin(q.width, b), c * q.pitch);
            let steps = i.abs_diff(j) as i64;
            if !roomy(steps) {
                let fits = largest(steps, roomy) + 1;
                let gap = Gap {
                    from: Place::LeftPin(i),
                    to: Place::RightPin(j),
                    fits,
                };
                return Some(Cut {
                    gaps: vec![gap],
                    fits,
                    needs: steps + 1,
                });
            }
        }
    }
    None
}

/// The parts of the chip edge at `x` with 0, 1, ... pins above them, as flat polygons.
fn edge_parts(q: &Problem, x: i64, pins: &[i64]) -> Vec<Obstacle> {
    let mut ends = vec![0];
    ends.extend(pins);
    ends.push(q.height);
    let part = |w: &[i64]| Obstacle::Polygon {
        points: vec![Point { x, y: w[0] }, Point { x, y: w[1] }],
    };
    ends.windows(2).map(part).collect()
}

/// A line from a left part with `i` pins above it to a right part with `j` pins above it is
/// crossed by at least `|i - j|` wires.
fn edges_too_close(q: &Problem) -> Option<Cut> {
    let left = edge_parts(q, 0, &q.left);
    let right = edge_parts(q, q.width, &q.right);
    for (i, a) in left.iter().enumerate() {
        for (j, b) in right.iter().enumerate() {
            let needs = i.abs_diff(j) as i64;
            let roomy = |c: i64| c == 0 || gap_at_least(a, b, (c - 1) * q.pitch);
            if !roomy(needs) {
                let fits = largest(needs, roomy);
                let gap = Gap {
                    from: Place::LeftEdge(i),
                    to: Place::RightEdge(j),
                    fits,
                };
                return Some(Cut {
                    gaps: vec![gap],
                    fits,
                    needs,
                });
            }
        }
    }
    None
}

/// Bellman-Ford. A cycle of negative total weight is a contradiction.
fn negative_cycle(nodes: usize, limits: Vec<Limit>) -> Option<Cut> {
    let mut height = vec![0i64; nodes];
    let mut via: Vec<Option<usize>> = vec![None; nodes];
    let mut last = None;
    for _ in 0..=nodes {
        last = None;
        for (e, l) in limits.iter().enumerate() {
            if height[l.from] + l.limit < height[l.to] {
                height[l.to] = height[l.from] + l.limit;
                via[l.to] = Some(e);
                last = Some(l.to);
            }
        }
        last?;
    }
    // Walking back `nodes` steps is certain to land on the cycle.
    let mut at = last?;
    for _ in 0..nodes {
        at = limits[via[at]?].from;
    }
    let start = at;
    let mut cycle = Vec::new();
    loop {
        let l = &limits[via[at]?];
        cycle.push(l);
        at = l.from;
        if at == start {
            break;
        }
    }
    cycle.reverse();
    if let Some(i) = cycle.iter().position(|l| l.from == 0) {
        cycle.rotate_left(i);
    }
    let fits: i64 = cycle.iter().map(|l| l.gap.fits).sum();
    let short: i64 = cycle.iter().map(|l| l.limit).sum();
    Some(Cut {
        gaps: cycle.iter().map(|l| l.gap.clone()).collect(),
        fits,
        needs: fits - short,
    })
}
