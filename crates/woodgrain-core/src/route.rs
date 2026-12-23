//! Puts the pieces together: cut test, joint choice of heights, solve, extract, check.

use crate::choose::{Allowed, Groups};
use crate::cut::{Cut, find_cut};
use crate::extract;
use crate::field::{Limits, SolveReport, Solver, State, Stop};
use crate::geometry::P;
use crate::mesh::Mesh;
use woodgrain_check::{Layout, Point, Problem, check};

#[derive(Clone, Debug)]
pub struct Options {
    /// Largest mesh step, as a fraction of the pitch.
    pub step: f64,
    /// Stop once the measured duality gap is this small, relative to the total slope.
    pub gap_tolerance: f64,
    /// Give up on a solve after this many iterations. The result is still checked.
    pub max_iterations: usize,
    /// How many joint choices of obstacle heights to solve.
    pub choices: usize,
    /// Extra pitch to try, smallest first, as fractions.
    pub tightenings: Vec<f64>,
    /// Return straight pin-to-pin lines when they are legal. Nothing can be shorter.
    pub try_straight: bool,
    /// Balance between the primal and dual step sizes.
    pub balance: f64,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            step: 0.5,
            gap_tolerance: 1e-3,
            max_iterations: 20_000,
            choices: 4,
            tightenings: vec![0.0, 0.001, 0.002, 0.005, 0.01, 0.02, 0.04, 0.08],
            balance: 16.0,
            try_straight: true,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Routed {
    pub layout: Layout,
    /// Total length in nanometres.
    pub length: f64,
    /// Extra pitch that was needed to pass the checker.
    pub tightening: f64,
    /// Wires passing above each obstacle. Empty when no solve was needed.
    pub flat: Vec<i64>,
    /// `None` when straight lines were legal and no solve was needed.
    pub solve: Option<SolveReport>,
}

#[derive(Clone, Debug)]
pub enum Outcome {
    /// A layout that passed the exact checker.
    Routed(Routed),
    /// Nothing legal was found. This does not mean that nothing legal exists.
    NoLayout { reason: String },
    /// An exact geometric cut shows that no legal layout exists.
    Unroutable(Cut),
}

/// Total length of all wires in nanometres.
pub fn length(layout: &Layout) -> f64 {
    let leg =
        |w: &[woodgrain_check::Point]| ((w[1].x - w[0].x) as f64).hypot((w[1].y - w[0].y) as f64);
    layout
        .wires
        .iter()
        .flat_map(|w| w.windows(2))
        .map(leg)
        .sum()
}

pub fn route(q: &Problem, options: &Options) -> Result<Outcome, String> {
    q.validate()?;
    if let Some(cut) = find_cut(q) {
        return Ok(Outcome::Unroutable(cut));
    }
    if options.try_straight {
        let layout = straight(q);
        if check(q, &layout).is_ok() {
            let length = length(&layout);
            return Ok(Outcome::Routed(Routed {
                layout,
                length,
                tightening: 0.0,
                flat: vec![],
                solve: None,
            }));
        }
    }
    let mesh = Mesh::new(q, options.step * q.pitch as f64);
    let groups = Groups::new(q);
    let target = relaxed_heights(q, &mesh, &groups, options);
    let border: Vec<_> = (0..mesh.nodes.len())
        .filter_map(|i| mesh.border(i).map(|h| (mesh.nodes[i], h)))
        .collect();
    let choices = choices(q, &groups, &border, &target, options);
    if choices.is_empty() {
        return Ok(Outcome::NoLayout {
            reason: "no choice of whole-number obstacle heights obeys the slope limit".into(),
        });
    }
    let tried = choices.len();
    let rooms = Rooms::new(q, &mesh, &groups);
    let results: Vec<Option<Routed>> = std::thread::scope(|scope| {
        let runs: Vec<_> = choices
            .iter()
            .map(|c| scope.spawn(|| repair(q, &mesh, &groups, &rooms, &border, c, options)))
            .collect();
        runs.into_iter()
            .map(|r| r.join().expect("solver thread panicked"))
            .collect()
    });
    let best = results
        .into_iter()
        .flatten()
        .min_by(|a, b| a.length.total_cmp(&b.length));
    Ok(match best {
        Some(r) => Outcome::Routed(r),
        None => Outcome::NoLayout {
            reason: format!(
                "none of the {tried} height choices tried gave a layout that passes the checker"
            ),
        },
    })
}

/// Joint height choices near the relaxed solution. Ones that leave room for some margin come
/// first; ones that only fit with none fill the remaining places.
fn choices(
    q: &Problem,
    groups: &Groups,
    border: &[(P, f64)],
    target: &[f64],
    options: &Options,
) -> Vec<Vec<i64>> {
    let near = |extra| {
        Allowed::new(q, groups, Margin::new(q, extra), border).nearest(target, options.choices)
    };
    let mut out = near(options.tightenings[options.tightenings.len() / 2]);
    for c in near(0.0) {
        if out.len() < options.choices && !out.contains(&c) {
            out.push(c);
        }
    }
    out
}

fn straight(q: &Problem) -> Layout {
    let line = |(&l, &r): (&i64, &i64)| vec![Point { x: 0, y: l }, Point { x: q.width, y: r }];
    Layout {
        wires: q.left.iter().zip(&q.right).map(line).collect(),
    }
}

/// A rough solve in which each group's height is free, to see which whole numbers are near.
fn relaxed_heights(q: &Problem, mesh: &Mesh, groups: &Groups, options: &Options) -> Vec<f64> {
    if groups.members.is_empty() {
        return Vec::new();
    }
    let mut names: Vec<u32> = (0..mesh.nodes.len() as u32).collect();
    let mut leaders = Vec::new();
    for g in 0..groups.members.len() {
        let away: Vec<f64> = mesh
            .nodes
            .iter()
            .map(|p| groups.distance(&q.obstacles, g, *p))
            .collect();
        let nearest = (0..away.len())
            .min_by(|a, b| away[*a].total_cmp(&away[*b]))
            .unwrap();
        // Prefer a border node, whose height is fixed.
        let leader = (0..away.len())
            .find(|i| away[*i] == 0.0 && mesh.border(*i).is_some())
            .unwrap_or(nearest);
        for (i, a) in away.iter().enumerate() {
            if *a == 0.0 && mesh.border(i).is_none() {
                names[i] = leader as u32;
            }
        }
        leaders.push(leader);
    }
    let n = q.left.len() as f64;
    let free = |other: f64| -> Vec<f64> {
        (0..mesh.nodes.len())
            .map(|i| mesh.border(i).unwrap_or(other))
            .collect()
    };
    let limits = Limits {
        lo: free(0.0),
        hi: free(n),
    };
    let solver = Solver::new(mesh, q.pitch as f64, Some(&names));
    let mut state = solver.start(ramp(mesh));
    let stop = Stop {
        gap: 0.01,
        slope: 0.05,
        max_iterations: options.max_iterations / 10,
    };
    solver.solve(&mut state, &limits, &stop, options.balance);
    leaders.iter().map(|l| state.u[*l]).collect()
}

fn ramp(mesh: &Mesh) -> Vec<f64> {
    (0..mesh.nodes.len())
        .map(|i| mesh.ramp[i / mesh.cols])
        .collect()
}

/// Searches the tightenings for the smallest one whose layout passes the checker. Starts in
/// the middle, because the smallest ones need the most iterations.
fn repair(
    q: &Problem,
    mesh: &Mesh,
    groups: &Groups,
    rooms: &Rooms,
    border: &[(P, f64)],
    choice: &[i64],
    options: &Options,
) -> Option<Routed> {
    let mut state: Option<State> = None;
    let mut attempt = |extra: f64| -> Attempt {
        let margin = Margin::new(q, extra);
        let Some(limits) = limits(q, mesh, groups, rooms, margin, border, choice) else {
            return Attempt::NoRoom;
        };
        let solver = Solver::new(mesh, margin.unit, None);
        let mut now = state.take().unwrap_or_else(|| solver.start(ramp(mesh)));
        let stop = Stop {
            gap: options.gap_tolerance,
            slope: (extra / 2.0).max(1e-5),
            max_iterations: options.max_iterations,
        };
        let solve = solver.solve(&mut now, &limits, &stop, options.balance);
        let layout = extract::wires(q, mesh, &now.u, q.pitch as f64 / 2000.0);
        // A solve that never settled is a poor place to start the next one.
        state = solve.converged.then_some(now);
        let Some(layout) = layout.filter(|l| check(q, l).is_ok()) else {
            return if solve.converged {
                Attempt::Illegal
            } else {
                Attempt::NoRoom
            };
        };
        let mut flat = vec![0; q.obstacles.len()];
        for (members, m) in groups.members.iter().zip(choice) {
            members.iter().for_each(|i| flat[*i] = *m);
        }
        let length = length(&layout);
        Attempt::Passed(Routed {
            layout,
            length,
            tightening: extra,
            flat,
            solve: Some(solve),
        })
    };

    let ladder = &options.tightenings;
    let middle = ladder.len() / 2;
    let mut best = None;
    let mut down = true;
    match attempt(ladder[middle]) {
        Attempt::Passed(r) => best = Some(r),
        Attempt::NoRoom => {}
        Attempt::Illegal => {
            down = false;
            for &extra in &ladder[middle + 1..] {
                match attempt(extra) {
                    Attempt::Passed(r) => return Some(r),
                    Attempt::Illegal => {}
                    Attempt::NoRoom => break,
                }
            }
        }
    }
    if down {
        for &extra in ladder[..middle].iter().rev() {
            // Without any margin, rounding alone usually breaks the spacing. It is only worth
            // trying when nothing else fits.
            if extra == 0.0 && best.is_some() {
                break;
            }
            match attempt(extra) {
                Attempt::Passed(r) => best = Some(r),
                Attempt::Illegal => break,
                Attempt::NoRoom => {}
            }
        }
    }
    best
}

enum Attempt {
    Passed(Routed),
    /// Solved, but the checker rejected the layout. More margin may help.
    Illegal,
    /// The heights contradict the slope limit, or the solver could not meet it. Less margin
    /// may help.
    NoRoom,
}

/// Extra room that absorbs solver, mesh and rounding error.
#[derive(Clone, Copy)]
pub(crate) struct Margin {
    /// The pitch the solver aims for.
    pub unit: f64,
    /// Extra growth of every obstacle, for rounding.
    pub grow: f64,
}

impl Margin {
    pub(crate) fn new(q: &Problem, extra: f64) -> Self {
        let s = q.pitch as f64;
        Margin {
            unit: s * (1.0 + extra),
            grow: 0.5 * extra * s,
        }
    }
}

/// How far each node may be from every fixed height, given the slope limit. `None` if the
/// fixed heights contradict each other.
fn limits(
    q: &Problem,
    mesh: &Mesh,
    groups: &Groups,
    rooms: &Rooms,
    margin: Margin,
    border: &[(P, f64)],
    choice: &[i64],
) -> Option<Limits> {
    if ramp_is_too_steep(q, margin.unit) {
        return None;
    }
    let allowed = Allowed::new(q, groups, margin, border);
    for (g, m) in choice.iter().enumerate() {
        let (lo, hi) = allowed.range[g];
        if *m < lo
            || *m > hi
            || choice
                .iter()
                .enumerate()
                .any(|(h, o)| (m - o).abs() > allowed.apart[g][h] && g != h)
        {
            return None;
        }
    }
    let n = q.left.len() as f64;
    let mut out = Limits {
        lo: vec![0.0; mesh.nodes.len()],
        hi: vec![n; mesh.nodes.len()],
    };
    for (i, p) in mesh.nodes.iter().enumerate() {
        if let Some(h) = mesh.border(i) {
            (out.lo[i], out.hi[i]) = (h, h);
            continue;
        }
        for (g, m) in choice.iter().enumerate() {
            let room = (rooms.0[g][i] - margin.grow).max(0.0) / margin.unit;
            out.lo[i] = out.lo[i].max(*m as f64 - room);
            out.hi[i] = out.hi[i].min(*m as f64 + room);
        }
        if out.lo[i] > out.hi[i] {
            // Rounding error only: the heights were already checked against each other.
            let mid = (out.lo[i] + out.hi[i]) / 2.0;
            (out.lo[i], out.hi[i]) = (mid, mid);
        }
    }
    Some(out)
}

/// Pins closer than `unit`, or an edge line closer than half of it, force too steep a ramp.
fn ramp_is_too_steep(q: &Problem, unit: f64) -> bool {
    let shift = q.e() as f64 - q.pitch as f64 / 2.0;
    [&q.left, &q.right].into_iter().any(|pins| {
        let ends =
            (pins[0] as f64 - shift).min(q.height as f64 - shift - pins[pins.len() - 1] as f64);
        ends * 2.0 < unit || pins.windows(2).any(|w| ((w[1] - w[0]) as f64) < unit)
    })
}

/// For every group and node: distance to the grown obstacles, less the mesh error nearby.
///
/// Around a corner or a circle the distance is not linear on a triangle, so the contour next
/// to the obstacle would cut in slightly. Nodes near such a contour are held back by the
/// amount it would cut.
struct Rooms(Vec<Vec<f64>>);

impl Rooms {
    fn new(q: &Problem, mesh: &Mesh, groups: &Groups) -> Self {
        let level = q.pitch as f64 / 2.0;
        let one = |g: usize| {
            let away = |p: P| groups.distance(&q.obstacles, g, p);
            let mut room: Vec<f64> = mesh.nodes.iter().map(|p| away(*p)).collect();
            for _ in 0..2 {
                let mut cut = vec![0.0f64; room.len()];
                for t in &mesh.triangles {
                    let mut ends = Vec::with_capacity(2);
                    for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                        let (a, b) = (a as usize, b as usize);
                        if (room[a] >= level) != (room[b] >= level) {
                            let f = (level - room[a]) / (room[b] - room[a]);
                            let (p, q) = (mesh.nodes[a], mesh.nodes[b]);
                            ends.push((p.0 + f * (q.0 - p.0), p.1 + f * (q.1 - p.1)));
                        }
                    }
                    let [a, b] = ends[..] else { continue };
                    let middle = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
                    let short = [a, middle, b]
                        .map(|p| level - away(p))
                        .into_iter()
                        .fold(0.0, f64::max);
                    for i in t {
                        cut[*i as usize] = cut[*i as usize].max(short);
                    }
                }
                room.iter_mut()
                    .zip(&cut)
                    .for_each(|(r, c)| *r = (*r - c).max(0.0));
            }
            room
        };
        Rooms((0..groups.members.len()).map(one).collect())
    }
}
