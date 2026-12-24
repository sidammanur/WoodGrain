//! Shortest path for one wire when it has to turn back in x.
//!
//! `rubber.rs` draws a wire from left to right, one height for each x. That is quick, but some
//! solvable cases need a wire to turn back. This is the slower way, used only then: a
//! shortest-path search over the corners of the outlines the wire must stay out of.
//!
//! To keep the wire on its chosen side of every obstacle, each obstacle has a ray to the chip
//! edge on the side the wire must not take. A path is right if it crosses each ray as often
//! one way as the other. That allows a wire to loop, but the exact checker rejects a layout
//! in which one does.

use crate::geometry::P;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

/// Paths may cut this deep into an outline, in nanometres. It absorbs rounding.
const TOUCH: f64 = 1e-5;
/// Gives up after this many steps.
const STEPS: usize = 20_000;

/// A convex outline that the wire may touch but not enter.
pub(crate) struct Shape {
    corners: Vec<P>,
    /// `(a, b, c)`: the inside is where `a x + b y < c`, for every side.
    sides: Vec<(f64, f64, f64)>,
    middle: P,
    reach: f64,
}

impl Shape {
    /// From the upper and lower outline, both with x increasing.
    pub(crate) fn new(top: &[P], bottom: &[P]) -> Self {
        let mut corners: Vec<P> = top.to_vec();
        corners.extend(bottom.iter().rev());
        let same = |a: &P, b: &P| (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9;
        corners.dedup_by(|a, b| same(a, b));
        while corners.len() > 1 && same(&corners[0], &corners[corners.len() - 1]) {
            corners.pop();
        }
        let n = corners.len();
        let sides = (0..n)
            .filter_map(|i| {
                // y grows downwards, so this goes clockwise on screen: the inside is to the
                // right, and (dy, -dx) points out.
                let (p, q) = (corners[i], corners[(i + 1) % n]);
                let (dx, dy) = (q.0 - p.0, q.1 - p.1);
                let len = dx.hypot(dy);
                let (a, b) = (dy / len, -dx / len);
                (len > 1e-9).then_some((a, b, a * p.0 + b * p.1))
            })
            .collect();
        let count = n as f64;
        let sum = corners
            .iter()
            .fold((0.0, 0.0), |s, p| (s.0 + p.0, s.1 + p.1));
        let middle = (sum.0 / count, sum.1 / count);
        let reach = corners
            .iter()
            .map(|p| (p.0 - middle.0).hypot(p.1 - middle.1))
            .fold(0.0, f64::max);
        Shape {
            corners,
            sides,
            middle,
            reach,
        }
    }

    /// Whether the straight line from `p` to `r` goes inside.
    fn entered_by(&self, p: P, r: P) -> bool {
        if crate::geometry::point_segment(self.middle, p, r) >= self.reach {
            return false;
        }
        let (dx, dy) = (r.0 - p.0, r.1 - p.1);
        let (mut from, mut to) = (0.0f64, 1.0f64);
        for &(a, b, c) in &self.sides {
            let start = a * p.0 + b * p.1 - c + TOUCH;
            let change = a * dx + b * dy;
            if change.abs() < 1e-12 {
                if start >= 0.0 {
                    return false;
                }
            } else if change > 0.0 {
                to = to.min(-start / change);
            } else {
                from = from.max(-start / change);
            }
            if from >= to {
                return false;
            }
        }
        true
    }

    /// The corners where a line from `p` can touch without entering.
    fn tangents(&self, p: P) -> impl Iterator<Item = usize> + '_ {
        let n = self.corners.len();
        let turn = move |i: usize, j: usize| {
            let (c, d) = (self.corners[i], self.corners[j]);
            (c.0 - p.0) * (d.1 - p.1) - (c.1 - p.1) * (d.0 - p.0)
        };
        (0..n).filter(move |&i| {
            let (a, b) = (turn(i, (i + n - 1) % n), turn(i, (i + 1) % n));
            (a >= -1e-3 && b >= -1e-3) || (a <= 1e-3 && b <= 1e-3)
        })
    }
}

/// A ray straight up (or down) from a point of an obstacle to the edge of the chip.
pub(crate) struct Ray {
    pub from: P,
    pub up: bool,
}

/// What one wire has to deal with.
pub(crate) struct Course {
    pub start: P,
    pub goal: P,
    pub shapes: Vec<Shape>,
    pub rays: Vec<Ray>,
    /// The wire's centre stays within these.
    pub x: (f64, f64),
    pub y: (f64, f64),
}

const START: usize = usize::MAX;
const GOAL: usize = usize::MAX - 1;
/// A corner: which shape, and which of its corners. Or `START` or `GOAL`.
type Node = (usize, usize);
type State = (Node, Vec<i8>);

struct Next {
    /// Length so far plus the straight line to the goal.
    least: f64,
    so_far: f64,
    state: State,
}
impl PartialEq for Next {
    fn eq(&self, o: &Self) -> bool {
        self.cmp(o) == Ordering::Equal
    }
}
impl Eq for Next {}
impl PartialOrd for Next {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Next {
    fn cmp(&self, o: &Self) -> Ordering {
        // The heap gives the largest first. The state settles ties, so runs repeat.
        o.least
            .total_cmp(&self.least)
            .then_with(|| o.state.cmp(&self.state))
    }
}

impl Course {
    fn at(&self, node: Node) -> P {
        match node.0 {
            START => self.start,
            GOAL => self.goal,
            s => self.shapes[s].corners[node.1],
        }
    }

    fn open(&self, p: P, r: P) -> bool {
        !self.shapes.iter().any(|s| s.entered_by(p, r))
    }

    fn within(&self, p: P) -> bool {
        const SLACK: f64 = 1e-6;
        p.0 >= self.x.0 - SLACK
            && p.0 <= self.x.1 + SLACK
            && p.1 >= self.y.0 - SLACK
            && p.1 <= self.y.1 + SLACK
    }

    /// The nodes a straight line can reach from `node`, with the distance.
    fn near(&self, node: Node) -> Vec<(Node, f64)> {
        let p = self.at(node);
        let mut out = Vec::new();
        let mut add = |to: Node| {
            let r = self.at(to);
            let d = (r.0 - p.0).hypot(r.1 - p.1);
            if d > 1e-9 && self.within(r) && self.open(p, r) {
                out.push((to, d));
            }
        };
        add((GOAL, 0));
        for (s, shape) in self.shapes.iter().enumerate() {
            if s == node.0 {
                let n = shape.corners.len();
                add((s, (node.1 + 1) % n));
                add((s, (node.1 + n - 1) % n));
            } else {
                shape.tangents(p).for_each(|i| add((s, i)));
            }
        }
        out
    }

    /// Adds the rays crossed between `p` and `r`. `None` if the path goes round more than once.
    fn crossed(&self, before: &[i8], p: P, r: P) -> Option<Vec<i8>> {
        let mut out = before.to_vec();
        for (count, ray) in out.iter_mut().zip(&self.rays) {
            let x = ray.from.0;
            if (p.0 < x) == (r.0 < x) {
                continue;
            }
            let y = p.1 + (x - p.0) / (r.0 - p.0) * (r.1 - p.1);
            if (y < ray.from.1) == ray.up {
                *count += if p.0 < x { 1 } else { -1 };
                if count.abs() > 1 {
                    return None;
                }
            }
        }
        Some(out)
    }

    pub(crate) fn shortest(&self) -> Option<Vec<P>> {
        if !self.open(self.start, self.start) || !self.open(self.goal, self.goal) {
            return None;
        }
        let left = |p: P| (self.goal.0 - p.0).hypot(self.goal.1 - p.1);
        let home: State = ((START, 0), vec![0; self.rays.len()]);
        let mut best: HashMap<State, (f64, Option<State>)> = HashMap::new();
        let mut near: HashMap<Node, Vec<(Node, f64)>> = HashMap::new();
        let mut heap = BinaryHeap::new();
        best.insert(home.clone(), (0.0, None));
        heap.push(Next {
            least: left(self.start),
            so_far: 0.0,
            state: home,
        });
        for _ in 0..STEPS {
            let Next { so_far, state, .. } = heap.pop()?;
            if so_far > best[&state].0 {
                continue;
            }
            let (node, count) = &state;
            if node.0 == GOAL {
                if count.iter().any(|c| *c != 0) {
                    continue;
                }
                let mut path = vec![self.goal];
                let mut at = &state;
                while let Some(before) = &best[at].1 {
                    path.push(self.at(before.0));
                    at = before;
                }
                path.reverse();
                return Some(path);
            }
            let p = self.at(*node);
            for &(to, d) in near.entry(*node).or_insert_with(|| self.near(*node)).iter() {
                let r = self.at(to);
                let Some(count) = self.crossed(count, p, r) else {
                    continue;
                };
                let next = (to, count);
                let so_far = so_far + d;
                if best.get(&next).is_none_or(|b| so_far < b.0) {
                    best.insert(next.clone(), (so_far, Some(state.clone())));
                    heap.push(Next {
                        least: so_far + left(r),
                        so_far,
                        state: next,
                    });
                }
            }
        }
        None
    }
}
