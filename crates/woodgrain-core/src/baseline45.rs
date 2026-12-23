//! Comparison router 1: places wires sequentially on a grid at multiples of 45 degrees.
//!
//! Each wire is found with A*. Bends turn by at most 45 degrees. A wire that is blocked is
//! routed through the others at a cost, and the wires in its way are ripped up and tried
//! again. Several net orders are run and the best result is kept.

use crate::route::length;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, VecDeque};
use woodgrain_check::{
    Layout, Obstacle, Point, Problem, Violation, check, segment_clears, segments_apart,
};

#[derive(Clone, Debug)]
pub struct Routed45 {
    /// Wires finished by the best run.
    pub completed: usize,
    /// Total length of the finished wires, in nanometres.
    pub length: f64,
    /// Present only when every wire is finished and the layout passes the checker.
    pub layout: Option<Layout>,
    /// Fewest and most wires finished by any order before ripping anything up.
    pub first_pass: (usize, usize),
}

#[derive(Clone, Debug)]
pub enum Error45 {
    /// This router cannot take the problem.
    Unsupported(String),
    /// A bug: the router built a layout that the checker rejects.
    Illegal(Violation),
}

impl std::fmt::Display for Error45 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Error45::Unsupported(reason) => f.write_str(reason),
            Error45::Illegal(v) => {
                write!(f, "the 45-degree router produced an illegal layout: {v:?}")
            }
        }
    }
}

/// Eight directions, in turning order.
const DIRS: [(i64, i64); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];

struct Grid<'a> {
    q: &'a Problem,
    g: i64,
    cols: i64,
    rows: i64,
    /// Per node and direction 0..4: 0 free, `k + 1` open only to wire `k`, `CLOSED` to all.
    fixed: Vec<u16>,
    /// For a step in direction `d`: relative edges closer than one pitch.
    near: [Vec<(i64, i64, usize)>; 4],
}

const CLOSED: u16 = u16::MAX;

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

impl<'a> Grid<'a> {
    fn new(q: &'a Problem) -> Result<Self, String> {
        let common = q
            .left
            .iter()
            .chain(&q.right)
            .fold(q.width, |a, &b| gcd(a, b));
        let target = (q.pitch / 4).max(1);
        // The coarsest step that is at most a quarter of the pitch and lands on every pin.
        let parts = (common.max(1) / target).max(1)..=common.max(1);
        let g = parts
            .take(1000)
            .find(|k| common % k == 0 && common / k <= target)
            .map_or(0, |k| common / k);
        if g * 16 < q.pitch {
            return Err(format!(
                "the pins share no usable grid: their common step is {common} nm"
            ));
        }
        let (cols, rows) = (q.width / g + 1, q.height / g + 1);
        if cols * rows > crate::mesh::MAX_NODES {
            return Err("the chip is too large for this pitch".into());
        }
        let at = |x: i64, y: i64| Point { x: x * g, y: y * g };
        let reach = q.pitch / g + 2;
        let near = std::array::from_fn(|d| {
            let (dx, dy) = DIRS[d];
            let mut v = Vec::new();
            for x in -reach..=reach {
                for y in -reach..=reach {
                    for (e, &(ex, ey)) in DIRS.iter().enumerate().take(4) {
                        if !segments_apart(
                            at(0, 0),
                            at(dx, dy),
                            at(x, y),
                            at(x + ex, y + ey),
                            q.pitch,
                        ) {
                            v.push((x, y, e));
                        }
                    }
                }
            }
            v
        });
        let mut fixed = vec![CLOSED; (cols * rows * 4) as usize];
        let e = q.e();
        for y in 0..rows {
            for x in 0..cols {
                for (d, &(dx, dy)) in DIRS.iter().enumerate().take(4) {
                    let (a, b) = (at(x, y), at(x + dx, y + dy));
                    let inside =
                        |p: Point| p.x >= 0 && p.x <= q.width && p.y >= e && p.y <= q.height - e;
                    if !inside(a)
                        || !inside(b)
                        || !q.obstacles.iter().all(|o| segment_clears(a, b, o, q.d()))
                    {
                        continue;
                    }
                    let mut owner = 0;
                    for (k, (&l, &r)) in q.left.iter().zip(&q.right).enumerate() {
                        for (px, py) in [(0, l), (q.width, r)] {
                            if (a.x - px).abs() > q.pitch + g || (a.y - py).abs() > q.pitch + g {
                                continue;
                            }
                            let pin = Obstacle::Circle { x: px, y: py, r: 0 };
                            if !segment_clears(a, b, &pin, q.pitch) {
                                let me = k as u16 + 1;
                                owner = if owner == 0 || owner == me {
                                    me
                                } else {
                                    CLOSED
                                };
                            }
                        }
                    }
                    fixed[((y * cols + x) * 4) as usize + d] = owner;
                }
            }
        }
        Ok(Grid {
            q,
            g,
            cols,
            rows,
            fixed,
            near,
        })
    }

    fn node(&self, x: i64, y: i64) -> usize {
        (y * self.cols + x) as usize
    }

    /// Every edge has one name, whichever way it is walked.
    fn edge(&self, node: usize, dir: usize) -> usize {
        if dir < 4 {
            node * 4 + dir
        } else {
            let (dx, dy) = DIRS[dir];
            (node as i64 + dy * self.cols + dx) as usize * 4 + dir - 4
        }
    }
}

struct Item {
    cost: f64,
    state: usize,
}

impl PartialEq for Item {
    fn eq(&self, o: &Self) -> bool {
        self.cmp(o) == Ordering::Equal
    }
}
impl Eq for Item {}
impl PartialOrd for Item {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Item {
    fn cmp(&self, o: &Self) -> Ordering {
        o.cost.total_cmp(&self.cost).then(o.state.cmp(&self.state))
    }
}

/// One attempt with one net order.
struct Run<'a> {
    grid: &'a Grid<'a>,
    /// How many steps of placed wires are too close to each edge.
    used: Vec<u16>,
    history: Vec<f32>,
    wires: Vec<Option<Vec<usize>>>,
    best: Vec<f64>,
    from: Vec<u32>,
}

impl<'a> Run<'a> {
    fn new(grid: &'a Grid<'a>) -> Self {
        let nodes = (grid.cols * grid.rows) as usize;
        Run {
            grid,
            used: vec![0; nodes * 4],
            history: vec![0.0; nodes * 4],
            wires: vec![None; grid.q.left.len()],
            best: vec![f64::INFINITY; nodes * 8],
            from: vec![u32::MAX; nodes * 8],
        }
    }

    /// Shortest path as a list of `node * 8 + direction taken from it`. With `push`, edges
    /// near other wires are allowed at a cost.
    fn search(&mut self, wire: usize, push: bool) -> Option<Vec<usize>> {
        let g = self.grid;
        let (start, goal_y) = (g.node(0, g.q.left[wire] / g.g), g.q.right[wire] / g.g);
        let goal = g.node(g.cols - 1, goal_y);
        let diagonal = 2f64.sqrt() - 1.0;
        let ahead = |node: usize| {
            let (x, y) = (node as i64 % g.cols, node as i64 / g.cols);
            let (a, b) = ((g.cols - 1 - x) as f64, (goal_y - y).abs() as f64);
            a.max(b) + diagonal * a.min(b)
        };
        self.best.fill(f64::INFINITY);
        let mut open = BinaryHeap::new();
        // A state is a node and the direction used to arrive there.
        for d in [0, 1, 7, 2, 6] {
            self.best[start * 8 + d] = 0.0;
            self.from[start * 8 + d] = u32::MAX;
            open.push(Item {
                cost: ahead(start),
                state: start * 8 + d,
            });
        }
        while let Some(Item { cost, state }) = open.pop() {
            let (node, dir) = (state / 8, state % 8);
            let so_far = self.best[state];
            if cost > so_far + ahead(node) + 1e-9 {
                continue;
            }
            if node == goal {
                let mut path = Vec::new();
                let mut at = state;
                while self.from[at] != u32::MAX {
                    let before = self.from[at] as usize;
                    path.push(before / 8 * 8 + at % 8);
                    at = before;
                }
                path.reverse();
                return Some(path);
            }
            let (x, y) = (node as i64 % g.cols, node as i64 / g.cols);
            for turn in [0, 1, 7] {
                let d = (dir + turn) % 8;
                let (nx, ny) = (x + DIRS[d].0, y + DIRS[d].1);
                if nx < 0 || ny < 0 || nx >= g.cols || ny >= g.rows {
                    continue;
                }
                let edge = g.edge(node, d);
                let owner = g.fixed[edge];
                if owner != 0 && owner != wire as u16 + 1 {
                    continue;
                }
                let busy = self.used[edge] > 0;
                if busy && !push {
                    continue;
                }
                let mut step = if d % 2 == 0 { 1.0 } else { 1.0 + diagonal };
                if push {
                    step += self.history[edge] as f64 + if busy { 4.0 } else { 0.0 };
                }
                let next = g.node(nx, ny) * 8 + d;
                if so_far + step < self.best[next] - 1e-9 {
                    self.best[next] = so_far + step;
                    self.from[next] = state as u32;
                    open.push(Item {
                        cost: so_far + step + ahead(next / 8),
                        state: next,
                    });
                }
            }
        }
        None
    }

    fn mark(&mut self, path: &[usize], add: bool) {
        let g = self.grid;
        for step in path {
            let (mut node, mut d) = (step / 8, step % 8);
            if d >= 4 {
                node = g.edge(node, d) / 4;
                d -= 4;
            }
            let (x, y) = (node as i64 % g.cols, node as i64 / g.cols);
            for &(dx, dy, e) in &g.near[d] {
                let (nx, ny) = (x + dx, y + dy);
                if nx >= 0 && ny >= 0 && nx < g.cols && ny < g.rows {
                    let slot = &mut self.used[g.node(nx, ny) * 4 + e];
                    *slot = if add { *slot + 1 } else { *slot - 1 };
                }
            }
        }
    }

    fn place(&mut self, wire: usize, path: Vec<usize>) {
        self.mark(&path, true);
        self.wires[wire] = Some(path);
    }

    fn done(&self) -> usize {
        self.wires.iter().flatten().count()
    }

    fn points(&self, wire: usize, path: &[usize]) -> Vec<Point> {
        let g = self.grid;
        let mut out: Vec<Point> = Vec::new();
        let mut last = usize::MAX;
        for step in path {
            let (node, d) = ((step / 8) as i64, step % 8);
            if d != last {
                out.push(Point {
                    x: node % g.cols * g.g,
                    y: node / g.cols * g.g,
                });
                last = d;
            }
        }
        out.push(Point {
            x: g.q.width,
            y: g.q.right[wire],
        });
        out
    }

    fn layout(&self) -> Vec<Option<Vec<Point>>> {
        self.wires
            .iter()
            .enumerate()
            .map(|(k, w)| w.as_ref().map(|p| self.points(k, p)))
            .collect()
    }

    /// Returns the wires finished by the first pass, and the best state reached.
    fn go(mut self, order: &[usize]) -> (usize, Vec<Option<Vec<Point>>>) {
        let mut waiting = VecDeque::new();
        for &w in order {
            match self.search(w, false) {
                Some(p) => self.place(w, p),
                None => waiting.push_back(w),
            }
        }
        let first = self.done();
        let mut best = self.layout();
        let mut most = first;
        let mut budget = 4 * order.len();
        while let Some(w) = waiting.pop_front() {
            if budget == 0 {
                break;
            }
            budget -= 1;
            if let Some(p) = self.search(w, false) {
                self.place(w, p);
            } else if let Some(p) = self.search(w, true) {
                self.rip_conflicts(&p, &mut waiting);
                self.place(w, p);
            } else {
                continue; // blocked by obstacles or pins, whatever the other wires do
            }
            if self.done() > most {
                most = self.done();
                best = self.layout();
            }
        }
        (first, best)
    }

    /// Takes out every wire that is too close to `path` and queues it again.
    fn rip_conflicts(&mut self, path: &[usize], waiting: &mut VecDeque<usize>) {
        let edges: Vec<usize> = path.iter().map(|s| self.grid.edge(s / 8, s % 8)).collect();
        for &e in &edges {
            if self.used[e] > 0 {
                self.history[e] += 1.0;
            }
        }
        for other in 0..self.wires.len() {
            let Some(old) = self.wires[other].take() else {
                continue;
            };
            let count = |run: &Self| edges.iter().map(|e| run.used[*e] as u64).sum::<u64>();
            let before = count(self);
            self.mark(&old, false);
            if count(self) < before {
                waiting.push_back(other);
            } else {
                self.place(other, old);
            }
        }
    }
}

/// Eight net orders: four that people use and four random ones from fixed seeds.
fn orders(n: usize) -> Vec<Vec<usize>> {
    let from_centre = |k: &usize| (2 * k + 1).abs_diff(n);
    let down: Vec<usize> = (0..n).collect();
    let mut out = vec![down.clone(), down.iter().rev().copied().collect()];
    let mut centre = down.clone();
    centre.sort_by_key(from_centre);
    out.push(centre.clone());
    out.push(centre.into_iter().rev().collect());
    out.extend((1..=4).map(|seed| shuffled(n, seed)));
    out
}

fn shuffled(n: usize, seed: u64) -> Vec<usize> {
    let mut v: Vec<usize> = (0..n).collect();
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    for i in (1..n).rev() {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        v.swap(i, (x % (i as u64 + 1)) as usize);
    }
    v
}

/// Wires finished in one pass, without ripping anything up, for each of `count` random orders.
pub fn first_passes_45(q: &Problem, count: u64) -> Result<Vec<usize>, Error45> {
    q.validate().map_err(Error45::Unsupported)?;
    let grid = Grid::new(q).map_err(Error45::Unsupported)?;
    let mut out = vec![0; count as usize];
    let threads = std::thread::available_parallelism().map_or(1, |t| t.get());
    let share = out.len().div_ceil(threads).max(1);
    std::thread::scope(|scope| {
        for (c, part) in out.chunks_mut(share).enumerate() {
            let grid = &grid;
            scope.spawn(move || {
                for (i, done) in part.iter_mut().enumerate() {
                    let mut run = Run::new(grid);
                    for w in shuffled(grid.q.left.len(), (c * share + i + 1) as u64) {
                        if let Some(p) = run.search(w, false) {
                            run.place(w, p);
                        }
                    }
                    *done = run.done();
                }
            });
        }
    });
    Ok(out)
}

pub fn route_45(q: &Problem) -> Result<Routed45, Error45> {
    q.validate().map_err(Error45::Unsupported)?;
    let grid = Grid::new(q).map_err(Error45::Unsupported)?;
    let runs: Vec<_> = std::thread::scope(|scope| {
        let handles: Vec<_> = orders(q.left.len())
            .into_iter()
            .map(|order| {
                let grid = &grid;
                scope.spawn(move || Run::new(grid).go(&order))
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("45-degree router panicked"))
            .collect()
    });
    let first = runs.iter().map(|r| r.0);
    let first_pass = (first.clone().min().unwrap(), first.max().unwrap());
    let score = |wires: &Vec<Option<Vec<Point>>>| {
        let done = Layout {
            wires: wires.iter().flatten().cloned().collect(),
        };
        (done.wires.len(), length(&done))
    };
    let best = runs
        .into_iter()
        .map(|r| r.1)
        .min_by(|a, b| {
            let (a, b) = (score(a), score(b));
            b.0.cmp(&a.0).then(a.1.total_cmp(&b.1))
        })
        .unwrap();
    let (completed, total) = score(&best);
    // Check what was finished, even when some wires are missing.
    let kept: Vec<usize> = (0..best.len()).filter(|k| best[*k].is_some()).collect();
    let part = Problem {
        left: kept.iter().map(|k| q.left[*k]).collect(),
        right: kept.iter().map(|k| q.right[*k]).collect(),
        ..q.clone()
    };
    let layout = Layout {
        wires: best.into_iter().flatten().collect(),
    };
    check(&part, &layout).map_err(Error45::Illegal)?;
    let all = completed == q.left.len();
    Ok(Routed45 {
        completed,
        length: total,
        layout: all.then_some(layout),
        first_pass,
    })
}
