//! Asks the Rust checker and the Lean checker about the same layouts.
//!
//! Only the Lean checker is proved. The two find their answers in different ways: Rust
//! measures distances, and Lean looks for a direction that separates two pieces. Neither checks a
//! wire's distance from itself.

use crate::bench::Stamp;
use crate::cases::{Random, all, small};
use serde::Serialize;
use std::collections::{BTreeMap, HashSet};
use std::io::Write;
use std::process::{Command, Stdio};
use woodgrain_check::{Layout, Obstacle, Point, Problem, check};
use woodgrain_core::{SidesOutcome, route_sides};

const LEAN: &str = "lean/.lake/build/bin/woodgrain-lean";
const RANDOM: u64 = 40_000;
const ROUTED: u64 = 2_000;

fn cross(o: Point, a: Point, b: Point) -> i64 {
    (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x)
}

/// Cuts a simple polygon into convex pieces that cover it exactly.
fn pieces(points: &[Point]) -> Result<Vec<Vec<Point>>, String> {
    let n = points.len();
    let turns: Vec<i64> = (0..n)
        .map(|i| cross(points[i], points[(i + 1) % n], points[(i + 2) % n]))
        .collect();
    if turns.iter().all(|&t| t >= 0) || turns.iter().all(|&t| t <= 0) {
        return Ok(vec![points.to_vec()]);
    }
    let area: i64 = (1..n - 1)
        .map(|i| cross(points[0], points[i], points[i + 1]))
        .sum();
    let mut left = points.to_vec();
    if area < 0 {
        left.reverse();
    }
    let mut out = Vec::new();
    while left.len() > 3 {
        let m = left.len();
        let corner = |i: usize| (left[(i + m - 1) % m], left[i], left[(i + 1) % m]);
        let ear = (0..m).find(|&i| {
            let (a, b, c) = corner(i);
            cross(a, b, c) > 0
                && left.iter().all(|&p| {
                    [a, b, c].contains(&p)
                        || cross(a, b, p) < 0
                        || cross(b, c, p) < 0
                        || cross(c, a, p) < 0
                })
        });
        let flat = (0..m).find(|&i| {
            let (a, b, c) = corner(i);
            cross(a, b, c) == 0
        });
        if let Some(i) = ear {
            let (a, b, c) = corner(i);
            out.push(vec![a, b, c]);
            left.remove(i);
        } else if let Some(i) = flat {
            left.remove(i);
        } else {
            return Err("could not cut a polygon into triangles".into());
        }
    }
    out.push(left);
    let covered: i64 = out.iter().map(|t| cross(t[0], t[1], t[2])).sum();
    if covered != area.abs() {
        return Err("the triangles do not cover the polygon".into());
    }
    Ok(out)
}

/// The numbers that `lean/Main.lean` reads.
fn line(q: &Problem, l: &Layout) -> Result<String, String> {
    fn list(out: &mut Vec<i64>, points: &[Point]) {
        out.push(points.len() as i64);
        out.extend(points.iter().flat_map(|p| [p.x, p.y]));
    }
    let mut out = vec![
        q.width,
        q.height,
        q.pitch,
        q.wire_width,
        q.obstacle_clearance,
        q.edge_clearance,
    ];
    for pins in [&q.left, &q.right] {
        out.push(pins.len() as i64);
        out.extend(pins);
    }
    let mut shapes = Vec::new();
    for o in &q.obstacles {
        match o {
            Obstacle::Circle { x, y, r } => shapes.push((*r, vec![Point { x: *x, y: *y }])),
            Obstacle::Polygon { points } => {
                shapes.extend(pieces(points)?.into_iter().map(|p| (0, p)))
            }
        }
    }
    out.push(shapes.len() as i64);
    for (radius, points) in &shapes {
        out.push(*radius);
        list(&mut out, points);
    }
    out.push(l.wires.len() as i64);
    for w in &l.wires {
        list(&mut out, w);
    }
    let text: Vec<String> = out.iter().map(i64::to_string).collect();
    Ok(text.join(" "))
}

/// One question for both checkers, with the Rust answer.
struct Question {
    line: String,
    /// "Legal", or the name of the first broken rule.
    rust: String,
}

type Rule = fn(&mut Problem) -> &mut i64;

#[derive(Default)]
struct Questions {
    seen: HashSet<String>,
    list: Vec<Question>,
    /// Pairs that differ by one nanometre in one rule, where Rust says legal then illegal.
    pairs: usize,
}

impl Questions {
    fn ask(&mut self, q: &Problem, l: &Layout) -> Result<bool, String> {
        let line = line(q, l)?;
        let answer = check(q, l);
        if self.seen.insert(line.clone()) {
            let rust = match &answer {
                Ok(()) => "Legal".into(),
                Err(v) => format!("{v:?}").split(' ').next().unwrap().to_string(),
            };
            self.list.push(Question { line, rust });
        }
        Ok(answer.is_ok())
    }

    /// Raises one rule until the layout breaks. Asks at the last legal value and the next.
    fn ask_at_limit(
        &mut self,
        q: &Problem,
        l: &Layout,
        rule: Rule,
    ) -> Result<Option<Problem>, String> {
        let mut q = q.clone();
        let mut lo = *rule(&mut q);
        let mut hi = q.width + q.height;
        *rule(&mut q) = hi;
        if check(&q, l).is_ok() {
            return Ok(None);
        }
        while hi - lo > 1 {
            let mid = lo + (hi - lo) / 2;
            *rule(&mut q) = mid;
            if check(&q, l).is_ok() {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        *rule(&mut q) = hi;
        self.ask(&q, l)?;
        *rule(&mut q) = lo;
        self.ask(&q, l)?;
        self.pairs += 1;
        Ok(Some(q))
    }

    /// The limit of each rule for a legal layout, and one-nanometre damage at those limits.
    fn ask_around(&mut self, r: &mut Random, q: &Problem, l: &Layout) -> Result<(), String> {
        let rules: [Rule; 3] = [
            |q| &mut q.pitch,
            |q| &mut q.obstacle_clearance,
            |q| &mut q.edge_clearance,
        ];
        for rule in rules {
            let Some(tight) = self.ask_at_limit(q, l, rule)? else {
                continue;
            };
            for _ in 0..6 {
                let mut l = l.clone();
                let w = r.pick(0, l.wires.len() as i64 - 1) as usize;
                let i = r.pick(0, l.wires[w].len() as i64 - 1) as usize;
                let by = 2 * r.pick(0, 1) - 1;
                if r.pick(0, 1) == 0 {
                    l.wires[w][i].x += by;
                } else {
                    l.wires[w][i].y += by;
                }
                self.ask(&tight, &l)?;
            }
        }
        Ok(())
    }
}

/// A few wires with random corners among small shapes. Often illegal, often close.
fn scribble(r: &mut Random) -> (Problem, Layout) {
    let (w, h, n) = (r.pick(8, 60), r.pick(8, 60), r.pick(1, 3));
    let mut pins = || {
        let mut y: Vec<i64> = (0..n).map(|_| r.pick(1, h - 1)).collect();
        y.sort();
        y
    };
    let (left, right) = (pins(), pins());
    let mut obstacles = Vec::new();
    for _ in 0..r.pick(0, 2) {
        let (x, y, a) = (r.pick(0, w), r.pick(0, h), r.pick(2, 9));
        let shape: &[(i64, i64)] = match r.pick(0, 4) {
            0 => &[],
            1 => &[(0, 0), (a, 0), (a, a), (0, a)],
            2 => &[(0, 0), (a, 1), (3, a)],
            3 => &[(0, 0), (a, 0), (a, 1), (1, 1), (1, a), (0, a)],
            _ => &[(0, 0), (a, a), (2 * a, 0), (a, 3 * a)],
        };
        obstacles.push(if shape.is_empty() {
            Obstacle::Circle { x, y, r: a }
        } else {
            let points = shape.iter().map(|p| Point {
                x: x + p.0,
                y: y + p.1,
            });
            Obstacle::Polygon {
                points: points.collect(),
            }
        });
    }
    let mut wires = Vec::new();
    for k in 0..n as usize {
        let mut path = vec![Point { x: 0, y: left[k] }];
        for _ in 0..r.pick(0, 4) {
            let p = path[path.len() - 1];
            path.push(Point {
                x: p.x + r.pick(-1, w / 3),
                y: p.y + r.pick(-4, 4),
            });
        }
        path.push(Point { x: w, y: right[k] });
        wires.push(path);
    }
    let q = Problem {
        width: w,
        height: h,
        pitch: r.pick(1, 4),
        wire_width: 1,
        obstacle_clearance: r.pick(0, 2),
        edge_clearance: 0,
        left,
        right,
        obstacles,
    };
    (q, Layout { wires })
}

/// One wire that makes a full turn of gentle bends, so it has to cross or touch itself.
fn looped(r: &mut Random) -> (Problem, Layout) {
    let (a, up) = (r.pick(5, 30), r.pick(1, 8));
    let mut p = Point { x: a, y: 20 };
    let mut path = vec![Point { x: 0, y: 20 }, p];
    for (x, y) in [
        (2, 2),
        (0, 2),
        (-2, 2),
        (-2, 0),
        (-2, -2),
        (0, -up),
        (2, -2),
    ] {
        p = Point {
            x: p.x + x,
            y: p.y + y,
        };
        path.push(p);
    }
    path.push(Point { x: 40, y: p.y });
    let q = Problem {
        width: 40,
        height: 40,
        pitch: 1,
        wire_width: 1,
        obstacle_clearance: 0,
        edge_clearance: 0,
        left: vec![20],
        right: vec![p.y],
        obstacles: vec![],
    };
    (q, Layout { wires: vec![path] })
}

/// Damage that is not about distance.
fn damage(r: &mut Random, l: &Layout) -> Layout {
    let mut l = l.clone();
    let w = r.pick(0, l.wires.len() as i64 - 1) as usize;
    let i = r.pick(0, l.wires[w].len() as i64 - 1) as usize;
    let p = l.wires[w][i];
    match r.pick(0, 5) {
        0 => {
            l.wires.remove(w);
        }
        1 => l.wires[w].insert(i, p),
        2 => l.wires[w] = l.wires[w][..i].to_vec(),
        3 => l.wires[w].reverse(),
        4 => {
            let copy = l.wires[w].clone();
            l.wires.push(copy);
        }
        // Out and straight back.
        _ => {
            l.wires[w].insert(i + 1, Point { x: p.x + 3, y: p.y });
            l.wires[w].insert(i + 2, p);
        }
    }
    l
}

fn questions(random: u64, routed: u64, bench: bool) -> Result<Questions, String> {
    let mut out = Questions::default();
    for seed in 1..=random {
        let mut r = Random::new(2_000_000 + seed);
        let (q, l) = if seed % 20 == 0 {
            looped(&mut r)
        } else {
            scribble(&mut r)
        };
        if out.ask(&q, &l)? {
            out.ask_around(&mut r, &q, &l)?;
        }
    }
    let real = (1..=routed)
        .map(small)
        .chain(all().into_iter().filter(|_| bench).map(|c| c.problem));
    for (k, q) in real.enumerate() {
        let mut r = Random::new(3_000_000 + k as u64);
        if let SidesOutcome::Routed(done) = route_sides(&q)? {
            if !out.ask(&q, &done.layout)? {
                return Err("the router returned an illegal layout".into());
            }
            out.ask_around(&mut r, &q, &done.layout)?;
            for _ in 0..4 {
                out.ask(&q, &damage(&mut r, &done.layout))?;
            }
        }
    }
    Ok(out)
}

fn lean(list: &[Question]) -> Result<Vec<bool>, String> {
    let mut child = Command::new(LEAN)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{LEAN}: {e}. Build it first: cd lean && lake build"))?;
    let mut input = child.stdin.take().unwrap();
    let output = std::thread::scope(|scope| {
        scope.spawn(move || {
            for q in list {
                // If Lean stops early, the count below is wrong and is reported.
                if writeln!(input, "{}", q.line).is_err() {
                    break;
                }
            }
        });
        child.wait_with_output()
    })
    .map_err(|e| e.to_string())?;
    let answers: Vec<bool> = output
        .stdout
        .split(|&b| b == b'\n')
        .filter(|l| !l.is_empty())
        .map(|l| l == b"1")
        .collect();
    if !output.status.success() || answers.len() != list.len() {
        return Err(format!(
            "Lean gave {} answers to {} questions",
            answers.len(),
            list.len()
        ));
    }
    Ok(answers)
}

#[derive(Serialize)]
struct Report {
    #[serde(flatten)]
    stamp: Stamp,
    /// Different layouts asked about.
    layouts: usize,
    /// How many layouts got each Rust answer.
    rust_answers: BTreeMap<String, usize>,
    lean_legal: usize,
    /// Pairs of questions one nanometre apart, legal then illegal.
    one_nanometre_pairs: usize,
    disagreements: usize,
}

pub fn run() -> Result<(), String> {
    let asked = questions(RANDOM, ROUTED, true)?;
    let threads = std::thread::available_parallelism().map_or(1, |t| t.get());
    // Large and small layouts are spread evenly.
    let mut parts: Vec<Vec<Question>> = (0..threads).map(|_| Vec::new()).collect();
    let mut rust_answers = BTreeMap::new();
    let layouts = asked.list.len();
    for (i, q) in asked.list.into_iter().enumerate() {
        *rust_answers.entry(q.rust.clone()).or_default() += 1;
        parts[i % threads].push(q);
    }
    let answers: Vec<Result<Vec<bool>, String>> = std::thread::scope(|scope| {
        let jobs: Vec<_> = parts.iter().map(|p| scope.spawn(|| lean(p))).collect();
        jobs.into_iter().map(|j| j.join().unwrap()).collect()
    });
    let (mut lean_legal, mut wrong) = (0, Vec::new());
    for (part, answers) in parts.iter().zip(answers) {
        for (q, yes) in part.iter().zip(answers?) {
            lean_legal += yes as usize;
            if yes != (q.rust == "Legal") {
                wrong.push(q);
            }
        }
    }
    let report = Report {
        stamp: Stamp::now(),
        layouts,
        rust_answers,
        lean_legal,
        one_nanometre_pairs: asked.pairs,
        disagreements: wrong.len(),
    };
    let text = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())? + "\n";
    std::fs::create_dir_all("bench/results").map_err(|e| e.to_string())?;
    std::fs::write("bench/results/compare.json", &text).map_err(|e| e.to_string())?;
    print!("{text}");
    match wrong.iter().min_by_key(|q| q.line.len()) {
        None => Ok(()),
        Some(q) => Err(format!(
            "the checkers disagree. Rust says {}: {}",
            q.rust, q.line
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(p: &[(i64, i64)]) -> Vec<Point> {
        p.iter().map(|&(x, y)| Point { x, y }).collect()
    }

    #[test]
    fn convex_polygons_stay_whole() {
        let square = points(&[(0, 0), (4, 0), (4, 4), (0, 4)]);
        assert_eq!(pieces(&square).unwrap(), vec![square]);
    }

    #[test]
    fn other_polygons_become_triangles_either_way_round() {
        let mut l = points(&[(0, 0), (5, 0), (5, 1), (1, 1), (1, 5), (0, 5)]);
        for _ in 0..2 {
            let cut = pieces(&l).unwrap();
            assert_eq!(cut.len(), 4);
            assert!(cut.iter().all(|t| t.len() == 3));
            l.reverse();
        }
    }

    #[test]
    fn line_lists_every_number_in_order() {
        let q = Problem {
            width: 10,
            height: 9,
            pitch: 2,
            wire_width: 1,
            obstacle_clearance: 3,
            edge_clearance: 4,
            left: vec![5],
            right: vec![6],
            obstacles: vec![Obstacle::Circle { x: 7, y: 8, r: 1 }],
        };
        let l = Layout {
            wires: vec![points(&[(0, 5), (10, 6)])],
        };
        assert_eq!(
            line(&q, &l).unwrap(),
            "10 9 2 1 3 4 1 5 1 6 1 1 1 7 8 1 2 0 5 10 6"
        );
    }

    #[test]
    fn questions_cover_every_rule() {
        let q = questions(3_000, 60, false).unwrap();
        let kinds: HashSet<&str> = q.list.iter().map(|q| q.rust.as_str()).collect();
        for kind in [
            "Legal",
            "WireCount",
            "TooShort",
            "EdgeClearance",
            "WrongPin",
            "RepeatedPoint",
            "SharpBend",
            "SelfCrossing",
            "ObstacleClearance",
            "WireSpacing",
        ] {
            assert!(kinds.contains(kind), "no layout breaks {kind}");
        }
        assert!(q.pairs > 100);
    }
}
