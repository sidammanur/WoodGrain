//! Comparison router 2: any-angle rubber bands.
//!
//! Once it is settled which wires pass above each obstacle, every wire can be found on its
//! own. Wire `k` is the shortest path that keeps clear of each obstacle by D plus one pitch
//! for every wire between them, and of each other pin by one pitch per wire. These are the
//! "thick paths" of Polishchuk and Mitchell; see docs/prior-art.md. The sides are chosen by
//! local search over single obstacles and pairs. It starts from the straight pin-to-pin lines
//! and from joint choices near them, and does not use WoodGrain's solved field.
//!
//! A path is first looked for from left to right, without turning back in x. Only if there is
//! none, though every gap has room, does `turn.rs` look for one that may turn back.
//!
//! Limit: curves are drawn as short straight sides just outside them, so a gap that is exactly
//! full is lost if it lies on a slant.

use crate::choose::{Allowed, Groups};
use crate::cut::{Cut, Room, find_cut};
use crate::geometry::{P, float, point_segment};
use crate::mesh::{Mesh, fits};
use crate::route::{Margin, length};
use crate::turn::{Course, Ray, Shape};
use std::collections::HashMap;
use std::f64::consts::PI;
use std::sync::atomic::{AtomicUsize, Ordering};
use woodgrain_check::{Layout, Obstacle, Point, Problem, check};

#[derive(Clone, Debug)]
pub struct RoutedRubber {
    pub layout: Layout,
    pub length: f64,
    /// Wires passing above each obstacle.
    pub above: Vec<i64>,
    pub tries: Tries,
}

/// How many choices of sides a search looked at, counting the places it starts from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tries {
    /// Every choice whose turn came, so what a search without pruning would draw.
    pub considered: usize,
    /// Those for which at least one wire was drawn. Several moves are tried at once, so this
    /// can differ a little from run to run.
    pub drawn: usize,
}

/// Round outlines become polygons drawn outside the circle, with this many sides while
/// searching. The result uses the finest that survives rounding: many short sides are
/// shorter in total but lose more spacing to it.
pub(crate) const ROUGH: usize = 64;
const FINENESS: [usize; 4] = [512, 256, 128, ROUGH];

/// The upper and lower outline of a convex shape, as functions of x.
struct Outline {
    top: Vec<P>,
    bottom: Vec<P>,
}

/// A segment (or a point, if `a == b`) grown by `r`, and by `extra` more where that does not
/// make it taller or wider. So rounding has room on the curves, and a gap that is exactly
/// full stays open.
fn outline(a: P, b: P, r: f64, extra: f64, sides: usize) -> Outline {
    let (a, b) = if a <= b { (a, b) } else { (b, a) };
    let reach = (r + extra) / (PI / sides as f64).cos();
    let mut points = Vec::with_capacity(2 * sides);
    for p in [a, b] {
        for i in 0..sides {
            // Half a step round, so that sides face straight up, down, left and right.
            let t = (i as f64 + 0.5) * 2.0 * PI / sides as f64;
            points.push((p.0 + reach * t.cos(), p.1 + reach * t.sin()));
        }
    }
    points.sort_by(|p, q| p.0.total_cmp(&q.0).then(p.1.total_cmp(&q.1)));
    // y grows downwards, so the top outline has the smallest y.
    let chain = |sign: f64| {
        let mut c: Vec<P> = Vec::new();
        for &p in &points {
            while c.len() >= 2 && sign * turn(c[c.len() - 2], c[c.len() - 1], p) <= 0.0 {
                c.pop();
            }
            c.push(p);
        }
        c
    };
    let mut top = chain(1.0);
    let mut bottom = chain(-1.0);
    // Drop vertical sides, which are not functions of x.
    let upright = |c: &mut Vec<P>, keep_low: bool| {
        while c.len() > 1 && (c[1].0 - c[0].0).abs() < 1e-6 {
            c.remove(if (c[0].1 < c[1].1) == keep_low { 1 } else { 0 });
        }
        while c.len() > 1 && (c[c.len() - 1].0 - c[c.len() - 2].0).abs() < 1e-6 {
            let (y, z) = (c[c.len() - 2].1, c[c.len() - 1].1);
            c.remove(if (y < z) == keep_low {
                c.len() - 1
            } else {
                c.len() - 2
            });
        }
    };
    upright(&mut top, true);
    upright(&mut bottom, false);
    let across = (a.0 - r, b.0 + r);
    Outline {
        top: clip(&top, across, |y| y.max(a.1.min(b.1) - r)),
        bottom: clip(&bottom, across, |y| y.min(a.1.max(b.1) + r)),
    }
}

/// Cuts a chain to a range of x and to one side of a horizontal line.
fn clip(chain: &[P], across: (f64, f64), level: impl Fn(f64) -> f64) -> Vec<P> {
    let (from, to) = across;
    let mut out: Vec<P> = Vec::with_capacity(chain.len() + 2);
    let mut add = |p: P| {
        if out.last().is_none_or(|q| p.0 > q.0) {
            out.push((p.0, level(p.1)));
        }
    };
    let end = |x: f64| (x, value(chain, x).unwrap_or(chain[0].1));
    let start = from.max(chain[0].0);
    let stop = to.min(chain[chain.len() - 1].0);
    add(end(start));
    for w in chain.windows(2) {
        let (p, q) = (w[0], w[1]);
        // Where the chain crosses the line.
        let mut inner = Vec::new();
        let (cut_p, cut_q) = (level(p.1), level(q.1));
        if (cut_p != p.1) != (cut_q != q.1) {
            let line = if cut_p != p.1 { cut_p } else { cut_q };
            inner.push((p.0 + (line - p.1) / (q.1 - p.1) * (q.0 - p.0), line));
        }
        inner.push(q);
        inner
            .into_iter()
            .filter(|p| p.0 > start && p.0 < stop)
            .for_each(&mut add);
    }
    add(end(stop));
    out
}

/// Positive when `a`, `b`, `c` turns clockwise on screen (y down).
fn turn(a: P, b: P, c: P) -> f64 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}

fn value(chain: &[P], x: f64) -> Option<f64> {
    if x < chain[0].0 || x > chain[chain.len() - 1].0 {
        return None;
    }
    let i = chain.partition_point(|p| p.0 < x).clamp(1, chain.len() - 1);
    let (a, b) = (chain[i - 1], chain[i]);
    let t = ((x - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
    Some(a.1 + t * (b.1 - a.1))
}

/// The straight pieces that make up an obstacle, and its own radius.
fn pieces(o: &Obstacle) -> (Vec<(P, P)>, f64) {
    match o {
        Obstacle::Circle { x, y, r } => {
            let c = (*x as f64, *y as f64);
            (vec![(c, c)], *r as f64)
        }
        Obstacle::Polygon { points } => {
            let n = points.len();
            (
                (0..n)
                    .map(|i| (float(&points[i]), float(&points[(i + 1) % n])))
                    .collect(),
                0.0,
            )
        }
    }
}

/// The shortest path for one wire, or `None` if its corridor is closed.
fn band(q: &Problem, k: i64, above: &[i64], margin: f64, sides: usize) -> Option<Vec<P>> {
    let (s, d) = (q.pitch as f64, q.d() as f64);
    let (w, h, n) = (q.width as f64, q.height as f64, q.left.len() as i64);
    let mut ceilings: Vec<Vec<P>> = Vec::new(); // the wire stays below these
    let mut floors: Vec<Vec<P>> = Vec::new(); // the wire stays above these
    for (o, &m) in q.obstacles.iter().zip(above) {
        let (parts, r) = pieces(o);
        let between = if k < m { m - 1 - k } else { k - m };
        for (a, b) in parts {
            let between = between as f64;
            let shape = outline(a, b, r + d + between * s, (1.0 + between) * margin, sides);
            if k < m {
                floors.push(shape.top)
            } else {
                ceilings.push(shape.bottom)
            }
        }
    }
    for (x, pins) in [(0.0, &q.left), (w, &q.right)] {
        for (j, &y) in pins.iter().enumerate() {
            let j = j as i64;
            if j != k {
                let c = (x, y as f64);
                let wires = (j - k).abs() as f64;
                let shape = outline(c, c, wires * s, wires * margin, sides);
                if k < j {
                    floors.push(shape.top)
                } else {
                    ceilings.push(shape.bottom)
                }
            }
        }
    }
    let highest = q.e() as f64 + k as f64 * s;
    let lowest = h - q.e() as f64 - (n - 1 - k) as f64 * s;

    let mut xs: Vec<f64> = ceilings
        .iter()
        .chain(&floors)
        .flatten()
        .map(|p| p.0)
        .filter(|x| *x > 0.0 && *x < w)
        .collect();
    xs.sort_by(f64::total_cmp);
    xs.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    let start = (0.0, q.left[k as usize] as f64);
    let goal = (w, q.right[k as usize] as f64);
    const SLACK: f64 = 1e-6;
    // An outline limits the wire only strictly between its two ends. Where one ends, the
    // opening just before x differs from the opening just after it, and the wire may run
    // straight up or down from one to the other: it touches the outline but does not enter.
    let gate = |x: f64, after: bool| {
        let limits = |c: &&Vec<P>| {
            let (from, to) = (c[0].0, c[c.len() - 1].0);
            if after {
                from <= x + 1e-9 && x + 1e-9 < to
            } else {
                from < x - 1e-9 && x - 1e-9 <= to
            }
        };
        // Clamped, because x may be a rounding error past the end.
        let at = |c: &Vec<P>| value(c, x.clamp(c[0].0, c[c.len() - 1].0));
        let hi = ceilings
            .iter()
            .filter(limits)
            .filter_map(at)
            .fold(highest, f64::max);
        let lo = floors
            .iter()
            .filter(limits)
            .filter_map(at)
            .fold(lowest, f64::min);
        (hi <= lo + SLACK).then_some((x, hi.min(lo), lo))
    };
    let mut ends: Vec<f64> = ceilings
        .iter()
        .chain(&floors)
        .flat_map(|c| [c[0].0, c[c.len() - 1].0])
        .collect();
    ends.sort_by(f64::total_cmp);
    let is_end = |x: f64| {
        let i = ends.partition_point(|e| *e < x - 1e-8);
        i < ends.len() && ends[i] < x + 1e-8
    };
    for (p, after) in [(start, false), (goal, true)] {
        let (_, hi, lo) = gate(p.0, after)?;
        if p.1 < hi - SLACK || p.1 > lo + SLACK {
            return None;
        }
    }
    let mut gates = vec![(0.0, start.1, start.1), gate(0.0, true)?];
    for x in xs {
        gates.push(gate(x, false)?);
        if is_end(x) {
            gates.push(gate(x, true)?);
        }
    }
    gates.extend([gate(w, false)?, (w, goal.1, goal.1)]);
    Some(pull_tight(&gates))
}

/// The shortest path for one wire that may turn back in x. Slower than `band`, and meant for
/// when that finds none.
fn winding_band(q: &Problem, k: i64, above: &[i64], margin: f64, sides: usize) -> Option<Vec<P>> {
    let (s, d, e) = (q.pitch as f64, q.d() as f64, q.e() as f64);
    let (w, n) = (q.width as f64, q.left.len() as i64);
    let mut shapes = Vec::new();
    let mut rays = Vec::new();
    for (o, &m) in q.obstacles.iter().zip(above) {
        let (parts, r) = pieces(o);
        let between = if k < m { m - 1 - k } else { k - m } as f64;
        let height = |p: &P| p.1;
        let ends = parts.iter().map(|part| part.0);
        // A wire that passes below must not cross the ray going up, and the other way round.
        let up = k >= m;
        let from = if up {
            ends.min_by(|a, b| height(a).total_cmp(&height(b)))
        } else {
            ends.max_by(|a, b| height(a).total_cmp(&height(b)))
        };
        rays.push(Ray { from: from?, up });
        for (a, b) in parts {
            let shape = outline(a, b, r + d + between * s, (1.0 + between) * margin, sides);
            shapes.push(Shape::new(&shape.top, &shape.bottom));
        }
    }
    for (x, pins) in [(0.0, &q.left), (w, &q.right)] {
        for (j, &y) in pins.iter().enumerate().filter(|p| p.0 as i64 != k) {
            let wires = (j as i64 - k).abs() as f64;
            let c = (x, y as f64);
            let shape = outline(c, c, wires * s, wires * margin, sides);
            shapes.push(Shape::new(&shape.top, &shape.bottom));
        }
    }
    let course = Course {
        start: (0.0, q.left[k as usize] as f64),
        goal: (w, q.right[k as usize] as f64),
        shapes,
        rays,
        x: (0.0, w),
        y: (
            e + k as f64 * s,
            q.height as f64 - e - (n - 1 - k) as f64 * s,
        ),
    };
    course.shortest()
}

/// Shortest path through a row of vertical gates `(x, highest y, lowest y)`. Neighbouring
/// gates may share an x.
fn pull_tight(gates: &[(f64, f64, f64)]) -> Vec<P> {
    let mut path = vec![(gates[0].0, gates[0].1)];
    let mut apex = 0;
    let mut at = path[0];
    while apex < gates.len() - 1 {
        // The range of slopes that passes every gate so far, and the gate that sets each end.
        let (mut up, mut down) = (f64::NEG_INFINITY, f64::INFINITY);
        let (mut up_at, mut down_at) = (apex, apex);
        let mut bend = None;
        for (i, &(x, hi, lo)) in gates.iter().enumerate().skip(apex + 1) {
            if x <= at.0 {
                // Straight up or down, if this opening does not already hold the wire.
                let y = at.1.clamp(hi, lo);
                if y != at.1 {
                    bend = Some((i, y));
                    break;
                }
                continue;
            }
            let (a, b) = ((hi - at.1) / (x - at.0), (lo - at.1) / (x - at.0));
            if a > down {
                bend = Some((down_at, gates[down_at].2));
                break;
            }
            if b < up {
                bend = Some((up_at, gates[up_at].1));
                break;
            }
            if a >= up {
                (up, up_at) = (a, i);
            }
            if b <= down {
                (down, down_at) = (b, i);
            }
        }
        let (i, y) = bend.unwrap_or((gates.len() - 1, gates[gates.len() - 1].1));
        at = (gates[i].0, y);
        apex = i;
        path.push(at);
    }
    path
}

pub(crate) struct Trial {
    pub failed: usize,
    pub length: f64,
    wires: Vec<Option<Vec<P>>>,
}

/// With `turn`, wires that find no path from left to right may turn back, if the gaps have room.
pub(crate) fn all_bands(
    q: &Problem,
    above: &[i64],
    margin: f64,
    sides: usize,
    turn: Option<&Room>,
) -> Trial {
    bands(q, above, margin, sides, None, turn)
}

/// The same result as `all_bands(q, above, 0.0, ROUGH, turn)`, given the bands for other sides.
/// Only wires that the change can affect are found again.
pub(crate) fn changed_bands(
    q: &Problem,
    above: &[i64],
    old: &Trial,
    before: &[i64],
    turn: Option<&Room>,
) -> Trial {
    bands(q, above, 0.0, ROUGH, Some((old, before)), turn)
}

/// Whether wire `k` stays the shortest path. True when it touches none of the outlines that
/// change, before or after.
fn unaffected(q: &Problem, k: i64, path: &[P], above: &[i64], before: &[i64]) -> bool {
    q.obstacles
        .iter()
        .zip(above.iter().zip(before))
        .all(|(o, (&m, &old))| {
            if m == old {
                return true;
            }
            if (k < m) != (k < old) {
                return false;
            }
            let between = |m: i64| if k < m { m - 1 - k } else { k - m };
            let (parts, r) = pieces(o);
            let far = r + q.d() as f64 + (between(m).max(between(old)) * q.pitch) as f64;
            let far = far / (PI / ROUGH as f64).cos() + 1.0;
            path.windows(2)
                .all(|w| parts.iter().all(|&(a, b)| farther(w[0], w[1], a, b, far)))
        })
}

/// Whether two segments that do not cross are more than `far` apart.
fn farther(a: P, b: P, c: P, d: P, far: f64) -> bool {
    let apart =
        |a: f64, b: f64, c: f64, d: f64| a.min(b) - c.max(d) > far || c.min(d) - a.max(b) > far;
    apart(a.0, b.0, c.0, d.0)
        || apart(a.1, b.1, c.1, d.1)
        || (point_segment(a, c, d) > far
            && point_segment(b, c, d) > far
            && point_segment(c, a, b) > far
            && point_segment(d, a, b) > far)
}

fn bands(
    q: &Problem,
    above: &[i64],
    margin: f64,
    sides: usize,
    old: Option<(&Trial, &[i64])>,
    turn: Option<&Room>,
) -> Trial {
    let n = q.left.len();
    let blocked = turn.map(|room| room.blocked(above, n));
    let find = |k: usize| {
        if let Some((trial, before)) = old
            && let Some(path) = &trial.wires[k]
            && unaffected(q, k as i64, path, above, before)
        {
            return Some(path.clone());
        }
        let path = band(q, k as i64, above, margin, sides);
        match &blocked {
            Some(blocked) if path.is_none() && !blocked[k] => {
                winding_band(q, k as i64, above, margin, sides)
            }
            _ => path,
        }
    };
    let threads = std::thread::available_parallelism()
        .map_or(1, |t| t.get())
        .min(n.div_ceil(4));
    let mut wires: Vec<Option<Vec<P>>> = vec![None; n];
    let share = n.div_ceil(threads);
    std::thread::scope(|scope| {
        for (c, part) in wires.chunks_mut(share).enumerate() {
            let find = &find;
            scope.spawn(move || {
                for (i, w) in part.iter_mut().enumerate() {
                    *w = find(c * share + i);
                }
            });
        }
    });
    let leg = |w: &[P]| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
    Trial {
        failed: wires.iter().filter(|w| w.is_none()).count(),
        length: wires
            .iter()
            .flatten()
            .flat_map(|w| w.windows(2))
            .map(leg)
            .sum(),
        wires,
    }
}

/// How many straight pin-to-pin lines pass above the middle of an obstacle.
pub(crate) fn lines_above(q: &Problem, o: &Obstacle) -> i64 {
    let (x, y) = match o {
        Obstacle::Circle { x, y, .. } => (*x as f64, *y as f64),
        Obstacle::Polygon { points } => {
            let n = points.len() as f64;
            let sum = points
                .iter()
                .map(float)
                .fold((0.0, 0.0), |a, p| (a.0 + p.0, a.1 + p.1));
            (sum.0 / n, sum.1 / n)
        }
    };
    let t = x / q.width as f64;
    let line = |(&l, &r): (&i64, &i64)| l as f64 + t * (r - l) as f64;
    q.left.iter().zip(&q.right).filter(|p| line(*p) < y).count() as i64
}

/// `route_rubber` behind the same impossibility test that `route_sides` starts with.
pub fn route_rubber_after_cut(q: &Problem) -> Result<Option<RoutedRubber>, Cut> {
    match q.validate().ok().and_then(|_| find_cut(q)) {
        Some(cut) => Err(cut),
        None => Ok(route_rubber(q)),
    }
}

/// Returns `None` if no layout was found. That does not mean none exists.
pub fn route_rubber(q: &Problem) -> Option<RoutedRubber> {
    q.validate().ok()?;
    let room = Room::new(q);
    let mut seen = HashMap::new();
    let mut turning = false;
    search(q, &room, |start, spread, turn, tries| {
        if turn && !turning {
            // A choice that failed may be possible now. The rest still holds.
            seen.retain(|_, known| match known {
                Known::Exactly { failed, .. } => *failed == 0,
                Known::FailsMoreThan(_) => false,
                Known::FailsOrAtLeast(_) => true,
            });
            turning = true;
        }
        improve_pruned(q, &room, turn, start, spread, &mut seen, tries)
    })
}

/// The same search with every trial drawn in full. Slow; it is here to check `route_rubber`.
pub fn route_rubber_in_full(q: &Problem) -> Option<RoutedRubber> {
    q.validate().ok()?;
    let room = Room::new(q);
    search(q, &room, |start, spread, turn, tries| {
        improve(q, start, spread, turn.then_some(&room), tries)
    })
}

type Spread<'a> = &'a (dyn Fn(&[i64]) -> Vec<i64> + Sync);

/// Searches twice. The first time no wire may turn back. The second goes on from where the
/// first ended, lets wires turn back, and counts only if it ends up shorter.
fn search(
    q: &Problem,
    room: &Room,
    mut improve: impl FnMut(Vec<i64>, Spread, bool, &mut Tries) -> (Trial, Vec<i64>),
) -> Option<RoutedRubber> {
    let groups = Groups::new(q);
    let spread = |heights: &[i64]| -> Vec<i64> {
        let mut above = vec![0; q.obstacles.len()];
        for (members, m) in groups.members.iter().zip(heights) {
            members.iter().for_each(|i| above[*i] = *m);
        }
        above
    };
    let lines: Vec<i64> = groups
        .members
        .iter()
        .map(|g| lines_above(q, &q.obstacles[g[0]]))
        .collect();
    let mut starts = joint_starts(q, &groups, &lines);
    starts.insert(0, lines);
    let mut tries = Tries::default();
    let mut all_ends = |starts: Vec<Vec<i64>>, turn: bool| {
        let mut ends: Vec<(Trial, Vec<i64>)> = Vec::new();
        for start in starts {
            let end = improve(start, &spread, turn, &mut tries);
            if !ends.iter().any(|e| e.1 == end.1) {
                ends.push(end);
            }
        }
        ends.sort_by(|a, b| {
            let (a, b) = (&a.0, &b.0);
            a.failed.cmp(&b.failed).then(a.length.total_cmp(&b.length))
        });
        ends
    };
    // Rounding to whole nanometres can cost a little spacing, so add some if needed.
    let first_drawn = |ends: &[(Trial, Vec<i64>)], turn: Option<&Room>| {
        ends.iter().filter(|e| e.0.failed == 0).find_map(|e| {
            let above = spread(&e.1);
            Some((finish_with(q, &above, turn)?, above))
        })
    };
    let ends = all_ends(starts, false);
    let straight = first_drawn(&ends, None);
    let before = ends.first().map(|e| (e.0.failed, e.0.length));
    let ends = all_ends(ends.into_iter().map(|e| e.1).collect(), true);
    let helps = ends.first().is_some_and(|e| {
        before.is_none_or(|(failed, length)| {
            e.0.failed < failed || (e.0.failed == failed && e.0.length < length - GAIN)
        })
    });
    let turned = (helps || straight.is_none())
        .then(|| first_drawn(&ends, Some(room)))
        .flatten();
    let (layout, above) = shorter(straight, turned)?;
    Some(RoutedRubber {
        length: length(&layout),
        layout,
        above,
        tries,
    })
}

/// The shorter of two layouts, and the first if they are equal.
pub(crate) fn shorter<T>(a: Option<(Layout, T)>, b: Option<(Layout, T)>) -> Option<(Layout, T)> {
    match (a, b) {
        (Some(a), Some(b)) if length(&b.0) < length(&a.0) => Some(b),
        (a, b) => a.or(b),
    }
}

/// The tightest legal layout with the given number of wires above each obstacle.
pub fn finish(q: &Problem, above: &[i64]) -> Option<Layout> {
    finish_with(q, above, None).or_else(|| finish_with(q, above, Some(&Room::new(q))))
}

/// `finish`, with or without wires that turn back.
pub(crate) fn finish_with(q: &Problem, above: &[i64], turn: Option<&Room>) -> Option<Layout> {
    for sides in FINENESS {
        for margin in [0.0, 0.5, 1.0, 2.0, 4.0, 8.0] {
            let trial = all_bands(q, above, margin, sides, turn);
            if trial.failed > 0 {
                break;
            }
            let layout = Layout {
                wires: trial.wires.iter().flatten().map(|w| rounded(w)).collect(),
            };
            if check(q, &layout).is_ok() {
                return Some(layout);
            }
        }
    }
    None
}

/// Joint choices of sides near the straight lines.
fn joint_starts(q: &Problem, groups: &Groups, lines: &[i64]) -> Vec<Vec<i64>> {
    let step = q.pitch as f64;
    if lines.len() < 2 || !fits(q, step) {
        return vec![];
    }
    let mesh = Mesh::new(q, step);
    let border: Vec<_> = (0..mesh.nodes.len())
        .filter_map(|i| mesh.border(i).map(|h| (mesh.nodes[i], h)))
        .collect();
    let target: Vec<f64> = lines.iter().map(|m| *m as f64).collect();
    Allowed::new(q, groups, Margin::new(q, 0.0), &border).nearest(&target, 4)
}

/// Every change of one obstacle, and of two at once.
fn every_move(k: usize) -> Vec<Vec<(usize, i64)>> {
    let mut moves: Vec<Vec<(usize, i64)>> = Vec::new();
    for g in 0..k {
        moves.extend([1, -1, 2, -2, 4, -4, 8, -8].map(|a| vec![(g, a)]));
        for h in 0..g {
            for a in [1, -1, 2, -2] {
                moves.extend([1, -1, 2, -2].map(|b| vec![(g, a), (h, b)]));
            }
        }
    }
    moves
}

fn after(heights: &[i64], change: &[(usize, i64)], n: i64) -> Vec<i64> {
    let mut other = heights.to_vec();
    for &(g, a) in change {
        other[g] = (other[g] + a).clamp(0, n);
    }
    other
}

/// Lengths must fall by at least this much, in nanometres, to count as better.
const GAIN: f64 = 1e-3;

/// Changes one or two obstacles at a time for as long as that helps.
fn improve(
    q: &Problem,
    mut heights: Vec<i64>,
    spread: Spread,
    turn: Option<&Room>,
    tries: &mut Tries,
) -> (Trial, Vec<i64>) {
    tries.considered += 1;
    tries.drawn += 1;
    let n = q.left.len() as i64;
    let moves = every_move(heights.len());
    let mut best = all_bands(q, &spread(&heights), 0.0, ROUGH, turn);
    let mut improving = true;
    while improving {
        improving = false;
        for change in &moves {
            let other = after(&heights, change, n);
            if other == heights {
                continue;
            }
            tries.considered += 1;
            tries.drawn += 1;
            let trial = changed_bands(q, &spread(&other), &best, &spread(&heights), turn);
            if trial.failed < best.failed
                || (trial.failed == best.failed && trial.length < best.length - GAIN)
            {
                (best, heights, improving) = (trial, other, true);
            }
        }
    }
    (best, heights)
}

/// What is known about a choice of sides without drawing it again.
#[derive(Clone, Copy)]
enum Known {
    Exactly {
        failed: usize,
        length: f64,
    },
    /// More wires than this have no path.
    FailsMoreThan(usize),
    /// Some wire has no path, or the total is at least this long.
    FailsOrAtLeast(f64),
}

impl Known {
    fn cannot_beat(self, best: &Trial) -> bool {
        match self {
            Known::Exactly { failed, length } => {
                failed > best.failed || (failed == best.failed && length >= best.length - GAIN)
            }
            Known::FailsMoreThan(f) => f >= best.failed,
            Known::FailsOrAtLeast(l) => best.failed == 0 && l >= best.length - GAIN,
        }
    }
}

/// `improve` with the same moves in the same order, but:
///
/// - a choice of sides that was tried before is not drawn again;
/// - wires sent through a gap that is too small for them count as failed without being drawn;
/// - a trial stops as soon as too many wires have no path, or its length cannot be better;
/// - several moves are tried at once, and the first that helps, in order, is taken.
fn improve_pruned(
    q: &Problem,
    room: &Room,
    turn: bool,
    mut heights: Vec<i64>,
    spread: Spread,
    seen: &mut HashMap<Vec<i64>, Known>,
    tries: &mut Tries,
) -> (Trial, Vec<i64>) {
    tries.considered += 1;
    tries.drawn += 1;
    let n = q.left.len() as i64;
    let moves = every_move(heights.len());
    let threads = std::thread::available_parallelism().map_or(1, |t| t.get());
    let mut best = all_bands(q, &spread(&heights), 0.0, ROUGH, turn.then_some(room));
    let mut improving = true;
    while improving {
        improving = false;
        let mut next = 0;
        while next < moves.len() {
            // For each choice in the batch, how many had their turn by then, itself included.
            let mut nth: Vec<usize> = Vec::new();
            let mut turns = 0;
            let mut batch: Vec<(usize, Vec<i64>)> = Vec::new();
            while next < moves.len() && batch.len() < 4 * threads {
                let other = after(&heights, &moves[next], n);
                next += 1;
                let known = seen.get(&other).is_some_and(|k| k.cannot_beat(&best));
                turns += (other != heights) as usize;
                if other != heights && !known {
                    nth.push(turns);
                    batch.push((next, other));
                }
            }
            let before = spread(&heights);
            let tried = try_all(q, room, turn, &batch, spread, &best, &before);
            let mut better = None;
            for (((after, other), result), nth) in batch.into_iter().zip(tried).zip(nth) {
                let Some((result, drew)) = result else {
                    continue;
                };
                tries.drawn += drew as usize;
                let known = match &result {
                    Ok(t) => Known::Exactly {
                        failed: t.failed,
                        length: t.length,
                    },
                    Err(known) => *known,
                };
                if better.is_none()
                    && !known.cannot_beat(&best)
                    && let Ok(trial) = result
                {
                    better = Some((after, other.clone(), trial));
                    turns = nth;
                }
                seen.insert(other, known);
            }
            tries.considered += turns;
            if let Some((after, other, trial)) = better {
                (best, heights, improving) = (trial, other, true);
                next = after;
            }
        }
    }
    (best, heights)
}

/// The result, and whether any wire was drawn to get it.
type Tried = (Result<Trial, Known>, bool);

/// Tries each choice on its own thread. Choices after one that helps may be left out.
fn try_all(
    q: &Problem,
    room: &Room,
    turn: bool,
    batch: &[(usize, Vec<i64>)],
    spread: Spread,
    best: &Trial,
    before: &[i64],
) -> Vec<Option<Tried>> {
    let threads = std::thread::available_parallelism().map_or(1, |t| t.get());
    let (next, helps) = (AtomicUsize::new(0), AtomicUsize::new(usize::MAX));
    let work = || {
        let mut out: Vec<(usize, Tried)> = Vec::new();
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            if i >= batch.len() || i > helps.load(Ordering::Relaxed) {
                return out;
            }
            let result = attempt(q, room, turn, &spread(&batch[i].1), best, before);
            if let Ok(t) = &result.0
                && (t.failed < best.failed || t.length < best.length - GAIN)
            {
                helps.fetch_min(i, Ordering::Relaxed);
            }
            out.push((i, result));
        }
    };
    let mut all: Vec<Option<Tried>> = batch.iter().map(|_| None).collect();
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads.min(batch.len()))
            .map(|_| scope.spawn(work))
            .collect();
        for w in workers {
            for (i, r) in w.join().expect("a search thread panicked") {
                all[i] = Some(r);
            }
        }
    });
    all
}

/// Draws the wires for `above`, one after another, and stops once it cannot beat `old`.
fn attempt(
    q: &Problem,
    room: &Room,
    turn: bool,
    above: &[i64],
    old: &Trial,
    before: &[i64],
) -> Tried {
    let blocked = room.blocked(above, q.left.len());
    let mut failed = blocked.iter().filter(|b| **b).count();
    if failed > old.failed {
        return (Err(Known::FailsMoreThan(failed - 1)), false);
    }
    let span = |p: &[P]| -> f64 {
        p.windows(2)
            .map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1))
            .sum()
    };
    let mut wires: Vec<Option<Vec<P>>> = vec![None; q.left.len()];
    // Wires to draw, each with a length it cannot go below. Where outlines only grow, that is
    // its present length. Those that may get shorter come first.
    let mut shorter = Vec::new();
    let mut longer = Vec::new();
    let mut least = 0.0;
    for (k, path) in old.wires.iter().enumerate() {
        let w = k as i64;
        if blocked[k] {
            continue;
        }
        if let Some(p) = path
            && unaffected(q, w, p, above, before)
        {
            least += span(p);
            wires[k] = path.clone();
            continue;
        }
        let grows = above.iter().zip(before).all(|(&m, &was)| {
            let between = |m: i64| if w < m { m - 1 - w } else { w - m };
            (w < m) == (w < was) && between(m) >= between(was)
        });
        match path {
            Some(p) if grows => longer.push((k, span(p))),
            _ => {
                let rise = (q.right[k] - q.left[k]) as f64;
                shorter.push((k, (q.width as f64).hypot(rise)));
            }
        }
    }
    shorter.append(&mut longer);
    let drew = !shorter.is_empty();
    least += shorter.iter().map(|w| w.1).sum::<f64>();
    for (k, bound) in shorter {
        // Wires the gaps have no room for were set aside above, so this one may turn back.
        wires[k] = band(q, k as i64, above, 0.0, ROUGH).or_else(|| {
            let find = || winding_band(q, k as i64, above, 0.0, ROUGH);
            turn.then(find).flatten()
        });
        match &wires[k] {
            Some(p) => least += span(p) - bound,
            None => failed += 1,
        }
        if failed > old.failed {
            return (Err(Known::FailsMoreThan(old.failed)), true);
        }
        // A hundredth of a nanometre covers the rounding in these sums.
        if old.failed == 0 && least - 0.01 >= old.length {
            return (Err(Known::FailsOrAtLeast(least - 0.01)), true);
        }
    }
    let trial = Trial {
        failed,
        length: wires.iter().flatten().map(|w| span(w)).sum(),
        wires,
    };
    (Ok(trial), drew)
}

fn rounded(path: &[P]) -> Vec<Point> {
    let mut out: Vec<Point> = path
        .iter()
        .map(|p| Point {
            x: p.0.round() as i64,
            y: p.1.round() as i64,
        })
        .collect();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reusing_unaffected_wires_changes_nothing() {
        let pins: Vec<i64> = (0..12).map(|k| 40_000 + 6_000 * k).collect();
        let q = Problem {
            width: 200_000,
            height: 160_000,
            pitch: 4_000,
            wire_width: 2_000,
            obstacle_clearance: 1_000,
            edge_clearance: 1_000,
            left: pins.clone(),
            right: pins,
            obstacles: vec![
                Obstacle::Circle {
                    x: 60_000,
                    y: 60_000,
                    r: 12_000,
                },
                Obstacle::Polygon {
                    points: [(120_000, 80_000), (140_000, 85_000), (125_000, 110_000)]
                        .map(|(x, y)| Point { x, y })
                        .to_vec(),
                },
            ],
        };
        for before in [[2, 8], [4, 9], [3, 7]] {
            let old = all_bands(&q, &before, 0.0, ROUGH, None);
            for a in 0..=12 {
                for b in 0..=12 {
                    let full = all_bands(&q, &[a, b], 0.0, ROUGH, None);
                    let quick = changed_bands(&q, &[a, b], &old, &before, None);
                    assert_eq!(full.failed, quick.failed, "{before:?} to {a} {b}");
                    assert!(
                        (full.length - quick.length).abs() < 1e-2,
                        "{before:?} to {a} {b}"
                    );
                }
            }
        }
    }
}
