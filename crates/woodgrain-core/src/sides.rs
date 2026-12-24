//! Chooses the side of every obstacle first, with difference constraints, then draws.
//!
//! Let `c_i` be the number of wires above obstacle `i`. The exact gap limits of `cut.rs` say
//! how far two of these numbers may differ. Every legal layout obeys them, so if they
//! contradict each other no layout exists. The ramp adds limits that are enough for a field
//! to exist but that some legal layouts break, so it only suggests a second place to start.
//!
//! From the whole numbers nearest the straight pin-to-pin lines, the search moves one
//! obstacle by one wire, together with any that must follow, while that helps.

use crate::cut::{Cut, Room, bounds, find_cut};
use crate::extract;
use crate::geometry::distance_to;
use crate::mesh::{Mesh, fits, rows};
use crate::route::{Margin, length};
use crate::rubber::{ROUGH, Trial, all_bands, changed_bands, finish_with, lines_above, shorter};
use std::collections::HashMap;
use woodgrain_check::{Layout, Point, Problem, check};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drawn {
    /// Shortest paths, one wire at a time.
    Bands,
    /// The same, but at least one wire turns back in x.
    Turning,
    /// Contours of the direct formula. Used only if the bands fail.
    Contours,
}

#[derive(Clone, Debug)]
pub struct RoutedSides {
    pub layout: Layout,
    pub length: f64,
    /// Wires passing above each obstacle.
    pub above: Vec<i64>,
    /// Choices of sides the search drew, counting the places it starts from.
    pub tries: usize,
    pub drawn: Drawn,
}

#[derive(Clone, Debug)]
pub enum SidesOutcome {
    Routed(RoutedSides),
    /// Nothing was found. That does not mean no layout exists.
    NoLayout,
    /// An exact proof that no layout exists.
    Unroutable(Cut),
}

type Bounds = Vec<Vec<i64>>;

/// How many choices of sides to draw in full before giving up.
const TRIES: usize = 24;

/// Makes every bound as tight as the others imply. `None` if they contradict each other.
fn close(mut b: Bounds) -> Option<Bounds> {
    let n = b.len();
    for k in 0..n {
        for i in 0..n {
            for j in 0..n {
                b[i][j] = b[i][j].min(b[i][k] + b[k][j]);
            }
        }
    }
    (0..n).all(|i| b[i][i] >= 0).then_some(b)
}

/// Adds the limits that a straight ramp between neighbouring pins would impose.
fn add_ramp(q: &Problem, mut b: Bounds) -> Bounds {
    let s = q.pitch as f64;
    let grow = (q.d() as f64 - s / 2.0).max(0.0);
    let edge = rows(q, s / 8.0);
    for (i, o) in q.obstacles.iter().enumerate() {
        for &(left, right, height) in &edge {
            for p in [(0.0, left), (q.width as f64, right)] {
                let room = (distance_to(o, p) - grow).max(0.0) / s;
                let (hi, lo) = (height + room + 1e-9, height - room - 1e-9);
                b[0][i + 1] = b[0][i + 1].min(hi.floor() as i64);
                b[i + 1][0] = b[i + 1][0].min(-lo.ceil() as i64);
            }
        }
    }
    b
}

/// Whether any whole numbers obey the gap limits and the ramp.
pub fn ramp_allows_some_sides(q: &Problem) -> bool {
    close(add_ramp(q, bounds(q))).is_some()
}

/// Whole numbers that obey closed bounds, each as near its target as the earlier ones allow.
fn nearest(b: &Bounds, target: &[i64]) -> Vec<i64> {
    let mut c: Vec<i64> = Vec::new();
    for (i, &t) in target.iter().enumerate() {
        let (mut lo, mut hi) = (-b[i + 1][0], b[0][i + 1]);
        for (j, m) in c.iter().enumerate() {
            lo = lo.max(m - b[i + 1][j + 1]);
            hi = hi.min(m + b[j + 1][i + 1]);
        }
        c.push(t.clamp(lo, hi));
    }
    c
}

/// Moves obstacle `i` by one wire, up or down, and any others that must follow.
fn moved(b: &Bounds, c: &[i64], i: usize, by: i64) -> Option<Vec<i64>> {
    let to = c[i] + by;
    if to > b[0][i + 1] || -to > b[i + 1][0] {
        return None;
    }
    let follow = |(j, &m): (usize, &i64)| match j == i {
        true => to,
        false => m.clamp(to - b[j + 1][i + 1], to + b[i + 1][j + 1]),
    };
    Some(c.iter().enumerate().map(follow).collect())
}

fn better(a: &Trial, b: &Trial) -> bool {
    a.failed < b.failed || (a.failed == b.failed && a.length < b.length - 1e-3)
}

/// Choices of sides that give every wire a path, with the total length.
type Seen = HashMap<Vec<i64>, f64>;

struct Search<'a> {
    q: &'a Problem,
    b: &'a Bounds,
    /// Choices drawn, counting the places it starts from.
    tries: usize,
}

impl Search<'_> {
    /// Moves one obstacle at a time for as long as that helps. `start` comes with its bands if
    /// they are known. With `turn`, wires may turn back
    /// in x, and choices in `known` are not drawn again.
    fn improve(
        &mut self,
        start: (Vec<i64>, Option<Trial>),
        turn: Option<&Room>,
        known: &Seen,
        seen: &mut Seen,
    ) -> (Vec<i64>, Option<Trial>) {
        let mut c = start.0;
        let mut best = start.1.unwrap_or_else(|| {
            self.tries += 1;
            all_bands(self.q, &c, 0.0, ROUGH, turn)
        });
        if best.failed == 0 {
            seen.insert(c.clone(), best.length);
        }
        let mut improving = true;
        while improving {
            improving = false;
            for i in 0..c.len() {
                for by in [1, -1] {
                    // Keep going the same way for as long as it helps.
                    while let Some(other) = moved(self.b, &c, i, by) {
                        let no_better = |l: &f64| best.failed == 0 && *l >= best.length - 1e-3;
                        if known.get(&other).is_some_and(no_better) {
                            break;
                        }
                        self.tries += 1;
                        let trial = changed_bands(self.q, &other, &best, &c, turn);
                        if trial.failed == 0 {
                            seen.insert(other.clone(), trial.length);
                        }
                        if !better(&trial, &best) {
                            break;
                        }
                        (best, c, improving) = (trial, other, true);
                    }
                }
            }
        }
        (c, Some(best))
    }
}

/// The first of the shortest choices that survives being drawn in full.
fn draw(q: &Problem, seen: Seen, turn: Option<&Room>) -> Option<(Layout, Vec<i64>)> {
    let mut seen: Vec<(Vec<i64>, f64)> = seen.into_iter().collect();
    seen.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
    seen.into_iter()
        .take(TRIES)
        .find_map(|(c, _)| Some((finish_with(q, &c, turn)?, c)))
}

fn turns_back(layout: &Layout) -> bool {
    let turns = |w: &Vec<Point>| w.windows(2).any(|p| p[1].x < p[0].x);
    layout.wires.iter().any(turns)
}

pub fn route_sides(q: &Problem) -> Result<SidesOutcome, String> {
    q.validate()?;
    if let Some(cut) = find_cut(q) {
        return Ok(SidesOutcome::Unroutable(cut));
    }
    let exact = bounds(q);
    let ramp = close(add_ramp(q, exact.clone()));
    let exact = close(exact).ok_or("the gap limits contradict each other without a cut")?;
    let target: Vec<i64> = q.obstacles.iter().map(|o| lines_above(q, o)).collect();
    let first = nearest(&exact, &target);
    let second = ramp.as_ref().map(|r| nearest(r, &target));
    let mut search = Search {
        q,
        b: &exact,
        tries: 0,
    };
    let none = Seen::new();
    let mut seen = Seen::new();
    let mut ends = vec![search.improve((first.clone(), None), None, &none, &mut seen)];
    if let Some(start) = second.clone().filter(|c| *c != first) {
        let end = search.improve((start, None), None, &none, &mut seen);
        if end.0 != ends[0].0 {
            ends.push(end);
        }
    }
    // Go on from there, now letting wires turn back. It counts only if it ends up shorter.
    let room = Room::new(q);
    let mut seen_turning = Seen::new();
    for (c, bands) in ends {
        // Bands with a wire missing are drawn again, as that wire may turn back.
        let bands = bands.filter(|b| b.failed == 0);
        search.improve((c, bands), Some(&room), &seen, &mut seen_turning);
    }
    let least = |s: &Seen| s.values().copied().fold(f64::INFINITY, f64::min);
    let helps = least(&seen_turning) < least(&seen) - 1e-3;
    let tries = search.tries;
    let straight = draw(q, seen, None);
    let turning = (helps || straight.is_none())
        .then(|| draw(q, seen_turning, Some(&room)))
        .flatten();
    let found = shorter(straight, turning)
        .map(|(layout, c)| match turns_back(&layout) {
            true => (layout, c, Drawn::Turning),
            false => (layout, c, Drawn::Bands),
        })
        .or_else(|| {
            let c = second?;
            Some((contours(q, &c)?, c, Drawn::Contours))
        });
    Ok(match found {
        Some((layout, above, drawn)) => SidesOutcome::Routed(RoutedSides {
            length: length(&layout),
            layout,
            above,
            tries,
            drawn,
        }),
        None => SidesOutcome::NoLayout,
    })
}

/// Contours of `min over sites of (value + distance / s)`, with no solver. The sites are the
/// obstacles and the ramp. The mesh and rounding cost a little spacing, so it aims wider.
fn contours(q: &Problem, above: &[i64]) -> Option<Layout> {
    let s = q.pitch as f64;
    if !fits(q, s / 4.0) {
        return None;
    }
    let mesh = Mesh::new(q, s / 4.0);
    let grow = (q.d() as f64 - s / 2.0).max(0.0);
    let edge = rows(q, s / 2.0);
    let w = q.width as f64;
    [0.002, 0.005, 0.01, 0.02, 0.04, 0.08]
        .iter()
        .find_map(|&extra| {
            let m = Margin::new(q, extra);
            let height = |i: usize| {
                if let Some(h) = mesh.border(i) {
                    return h;
                }
                let p = mesh.nodes[i];
                let ramp = edge.iter().map(|&(l, r, h)| {
                    h + p.0.hypot(p.1 - l).min((w - p.0).hypot(p.1 - r)) / m.unit
                });
                let sites = q.obstacles.iter().zip(above).map(|(o, c)| {
                    *c as f64 + (distance_to(o, p) - grow - m.grow).max(0.0) / m.unit
                });
                ramp.chain(sites).fold(q.left.len() as f64, f64::min)
            };
            let field: Vec<f64> = (0..mesh.nodes.len()).map(height).collect();
            extract::wires(q, &mesh, &field, s / 2000.0).filter(|l| check(q, l).is_ok())
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_move_stays_within_the_limits() {
        // Four nodes: the chip and three obstacles, 10 wires.
        let raw = vec![
            vec![0, 7, 9, 8],
            vec![-1, 0, 3, 10],
            vec![-2, 2, 0, 1],
            vec![0, 10, 4, 0],
        ];
        let b = close(raw).unwrap();
        let obeys = |c: &[i64]| {
            let h: Vec<i64> = std::iter::once(0).chain(c.iter().copied()).collect();
            (0..4).all(|i| (0..4).all(|j| h[j] <= h[i] + b[i][j]))
        };
        let mut seen = 0;
        for x in 0..=10 {
            for y in 0..=10 {
                for z in 0..=10 {
                    let c = nearest(&b, &[x, y, z]);
                    assert!(obeys(&c), "start {c:?}");
                    for i in 0..3 {
                        for other in [1, -1].iter().filter_map(|by| moved(&b, &c, i, *by)) {
                            assert!(obeys(&other), "{c:?} to {other:?}");
                            seen += 1;
                        }
                    }
                }
            }
        }
        assert!(seen > 1000);
    }
}
