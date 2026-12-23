//! Chooses the side of every obstacle first, with difference constraints, then draws.
//!
//! Let `c_i` be the number of wires above obstacle `i`. The exact gap limits of `cut.rs` say
//! how far two of these numbers may differ. Every legal layout obeys them, so if they
//! contradict each other no layout exists. The ramp adds limits that are enough for a field
//! to exist but that some legal layouts break, so it only suggests a second place to start.
//!
//! From the whole numbers nearest the straight pin-to-pin lines, the search moves one
//! obstacle by one wire, together with any that must follow, while that helps.

use crate::cut::{Cut, bounds, find_cut};
use crate::extract;
use crate::geometry::distance_to;
use crate::mesh::{Mesh, fits, rows};
use crate::route::{Margin, length};
use crate::rubber::{ROUGH, Trial, all_bands, changed_bands, finish, lines_above};
use woodgrain_check::{Layout, Problem, check};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drawn {
    /// Shortest paths, one wire at a time.
    Bands,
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

/// Also notes every choice it sees that gives all wires a path, with the total length.
/// Returns how many choices it drew.
fn improve(q: &Problem, b: &Bounds, mut c: Vec<i64>, seen: &mut Vec<(f64, Vec<i64>)>) -> usize {
    let mut tries = 1;
    let mut best = all_bands(q, &c, 0.0, ROUGH);
    if best.failed == 0 {
        seen.push((best.length, c.clone()));
    }
    let mut improving = true;
    while improving {
        improving = false;
        for i in 0..c.len() {
            for by in [1, -1] {
                // Keep going the same way for as long as it helps.
                while let Some(other) = moved(b, &c, i, by) {
                    tries += 1;
                    let trial = changed_bands(q, &other, &best, &c);
                    if trial.failed == 0 {
                        seen.push((trial.length, other.clone()));
                    }
                    if !better(&trial, &best) {
                        break;
                    }
                    (best, c, improving) = (trial, other, true);
                }
            }
        }
    }
    tries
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
    let mut seen = Vec::new();
    let mut tries = improve(q, &exact, first.clone(), &mut seen);
    if let Some(start) = second.clone().filter(|c| *c != first) {
        tries += improve(q, &exact, start, &mut seen);
    }
    seen.sort_by(|a, b| a.0.total_cmp(&b.0));
    seen.dedup_by(|a, b| a.1 == b.1);
    let found = seen
        .iter()
        .take(TRIES)
        .find_map(|(_, c)| Some((finish(q, c)?, c.clone(), Drawn::Bands)))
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
