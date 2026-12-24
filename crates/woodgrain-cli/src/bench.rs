//! Runs every router on every case and writes the numbers, the table and the chart.

use crate::cases::{self, Case};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;
use woodgrain_check::{Layout, Point, check};
use woodgrain_core::{
    Error45, Options, Outcome, SidesOutcome, find_cut, first_passes_45, route, route_45,
    route_rubber, route_sides,
};

/// The field and 45-degree routers run on this many cases at once, so their times are rough.
const AT_ONCE: usize = 3;
/// The sides-first router is quick, so its time is the median of this many runs.
const REPEATS: usize = 5;
const ORDERS: u64 = 100;
/// The cases `bench check` runs, with 0, 2, 3, 4 and 5 obstacles.
const SMALL: [&str; 5] = ["offset-36", "slot-exact", "column", "touching", "random-05"];
/// How far a length may be from the saved one, as a share of it. Other machines round differently.
const ROUNDING: f64 = 1e-6;
const FOLDER: &str = "bench/results";
/// Where answers wait until a run is complete, so that one that is stopped can go on.
const UNFINISHED: &str = "target/bench-unfinished";

/// When, where and from which commit a result came.
#[derive(Serialize, Deserialize, Clone)]
pub struct Stamp {
    commit: String,
    machine: String,
    date: String,
    /// Mains or battery, when the run started.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    power: Option<String>,
}

impl Stamp {
    pub fn now() -> Self {
        let changed = shell("git", &["status", "--porcelain", "crates", "Cargo.toml"]);
        let dirty = if changed.is_empty() { "" } else { "-dirty" };
        let chip = shell("sysctl", &["-n", "machdep.cpu.brand_string"]);
        let os = shell("sw_vers", &["-productVersion"]);
        Stamp {
            commit: shell("git", &["rev-parse", "--short", "HEAD"]) + dirty,
            machine: format!("{chip}, macOS {os}"),
            date: shell("date", &["+%Y-%m-%d"]),
            power: Some(power().into()),
        }
    }
}

fn power() -> &'static str {
    match shell("pmset", &["-g", "batt"]) {
        s if s.contains("'AC Power'") => "mains",
        s if s.contains("'Battery Power'") => "battery",
        _ => "unknown",
    }
}

fn shell(program: &str, args: &[&str]) -> String {
    Command::new(program)
        .args(args)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

#[derive(Serialize, Deserialize, Default, Clone)]
struct Answer {
    /// routed, partial, none, unroutable or not-run
    outcome: String,
    completed: usize,
    length_um: Option<f64>,
    /// Between the centre lines of neighbouring wires.
    min_spacing_um: Option<f64>,
    detail: String,
    seconds: f64,
    /// Choices of sides drawn, for the two routers that search over them.
    #[serde(default)]
    tries: Option<usize>,
    /// What the rubber band would have drawn without pruning.
    #[serde(default)]
    considered: Option<usize>,
    /// Peak memory of the whole process.
    memory_mb: Option<f64>,
}

impl Answer {
    fn new(outcome: &str, detail: String) -> Self {
        Answer {
            outcome: outcome.into(),
            detail,
            ..Answer::default()
        }
    }

    fn full(layout: &Layout, nm: f64) -> Self {
        Answer {
            completed: layout.wires.len(),
            length_um: Some(nm / 1000.0),
            min_spacing_um: min_spacing(layout).map(|d| d / 1000.0),
            ..Answer::new("routed", String::new())
        }
    }

    fn routed(&self) -> bool {
        self.outcome == "routed"
    }
}

/// Smallest distance between neighbouring wires, in floating point. Wires do not cross, so
/// two that are not neighbours are never the closest pair.
fn min_spacing(l: &Layout) -> Option<f64> {
    let f = |p: &Point| (p.x as f64, p.y as f64);
    let to_segment = |p: (f64, f64), a: (f64, f64), b: (f64, f64)| {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let t = ((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy);
        let t = t.clamp(0.0, 1.0);
        (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
    };
    let mut least = f64::INFINITY;
    for pair in l.wires.windows(2) {
        for (from, to) in [(&pair[0], &pair[1]), (&pair[1], &pair[0])] {
            for p in from {
                for s in to.windows(2) {
                    least = least.min(to_segment(f(p), f(&s[0]), f(&s[1])));
                }
            }
        }
    }
    least.is_finite().then_some(least)
}

fn find(name: &str) -> Result<Case, String> {
    cases::every()
        .into_iter()
        .find(|c| c.name == name)
        .ok_or_else(|| format!("there is no case called {name}"))
}

/// Runs one router on one case and prints the answer as JSON.
pub fn one(router: &str, name: &str) -> Result<(), String> {
    let answer = answer(router, name)?;
    println!(
        "{}",
        serde_json::to_string(&answer).map_err(|e| e.to_string())?
    );
    Ok(())
}

/// Runs the small cases again and compares them with the saved results. It ignores the times.
pub fn check_small() -> Result<(), String> {
    let saved = last(FOLDER)?;
    let mut wrong = 0;
    for name in SMALL {
        let row = saved.cases.iter().find(|c| c.name == name);
        let row = row.ok_or_else(|| format!("{name} has no saved result"))?;
        for (router, old) in [("sides", &row.sides), ("rubber", &row.rubber)] {
            let new = answer(router, name)?;
            match difference(old, &new) {
                None => println!(
                    "{name}, {router}: {:.6} um, saved {:.6}",
                    new.length_um.unwrap_or_default(),
                    old.length_um.unwrap_or_default()
                ),
                Some(d) => {
                    wrong += 1;
                    println!("{name}, {router}: FAILED, {d}");
                }
            }
        }
    }
    match wrong {
        0 => Ok(()),
        n => Err(format!("{n} answers differ from {FOLDER}/bench.json")),
    }
}

/// What is wrong with a new answer, if both should have finished with the same length.
fn difference(saved: &Answer, new: &Answer) -> Option<String> {
    if !(saved.routed() && new.routed()) {
        return Some(format!("it was {} and is {}", saved.outcome, new.outcome));
    }
    match (saved.length_um, new.length_um) {
        (Some(a), Some(b)) if (a - b).abs() <= a * ROUNDING => None,
        (a, b) => Some(format!("the length was {a:?} um and is {b:?}")),
    }
}

fn answer(router: &str, name: &str) -> Result<Answer, String> {
    let case = find(name)?;
    let q = &case.problem;
    q.validate().map_err(|e| format!("{name}: {e}"))?;
    let legal = |l: &Layout| {
        check(q, l).map_err(|v| format!("{name}: {router} returned an illegal layout: {v:?}"))
    };
    let mut times = Vec::new();
    let mut timed = |f: &dyn Fn() -> Result<Answer, String>| {
        let start = Instant::now();
        let a = f();
        times.push(start.elapsed().as_secs_f64());
        a
    };
    let mut answer = match router {
        "sides" => {
            let mut a = Ok(Answer::default());
            for _ in 0..REPEATS {
                let mut found = None;
                let start = Instant::now();
                let r = route_sides(q)?;
                times.push(start.elapsed().as_secs_f64());
                a = Ok(match r {
                    SidesOutcome::Routed(r) => {
                        found = Some(r.layout.clone());
                        Answer {
                            tries: Some(r.tries),
                            ..Answer::full(&r.layout, r.length)
                        }
                    }
                    SidesOutcome::NoLayout => Answer::new("none", String::new()),
                    SidesOutcome::Unroutable(cut) => Answer::new("unroutable", cut.to_string()),
                });
                found.iter().try_for_each(legal)?;
            }
            a
        }
        "rubber" => {
            let mut layout = None;
            let start = Instant::now();
            let r = route_rubber(q);
            times.push(start.elapsed().as_secs_f64());
            let a = match r {
                Some(r) => {
                    let a = Answer {
                        tries: Some(r.tries.drawn),
                        considered: Some(r.tries.considered),
                        ..Answer::full(&r.layout, r.length)
                    };
                    layout = Some(r.layout);
                    a
                }
                None => Answer::new("none", String::new()),
            };
            layout.iter().try_for_each(legal)?;
            Ok(a)
        }
        "field" => timed(&|| {
            Ok(match route(q, &Options::default())? {
                Outcome::Routed(r) => {
                    legal(&r.layout)?;
                    Answer::full(&r.layout, r.length)
                }
                Outcome::NoLayout { reason } => Answer::new("none", reason),
                Outcome::Unroutable(cut) => Answer::new("unroutable", cut.to_string()),
            })
        }),
        "a45" => timed(&|| match route_45(q) {
            Ok(r) => Ok(match &r.layout {
                Some(l) => {
                    legal(l)?;
                    Answer::full(l, r.length)
                }
                None => Answer {
                    completed: r.completed,
                    ..Answer::new("partial", String::new())
                },
            }),
            Err(Error45::Unsupported(e)) => Ok(Answer::new("not-run", e)),
            Err(e) => Err(format!("{name}: {e}")),
        }),
        _ => Err(format!("there is no router called {router}")),
    }?;
    times.sort_by(f64::total_cmp);
    answer.seconds = times[times.len() / 2];
    Ok(answer)
}

/// Runs `one` in its own process, so that its peak memory can be read.
fn apart(router: &str, name: &str) -> Result<Answer, String> {
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let out = Command::new("/usr/bin/time")
        .arg("-l")
        .arg(me)
        .args(["run", router, name])
        .output()
        .map_err(|e| format!("/usr/bin/time: {e}"))?;
    let err = String::from_utf8_lossy(&out.stderr);
    if !out.status.success() {
        return Err(err.into_owned());
    }
    let mut a: Answer = serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
    a.memory_mb = err
        .lines()
        .find(|l| l.contains("maximum resident set size"))
        .and_then(|l| l.split_whitespace().next()?.parse::<f64>().ok())
        .map(|bytes| bytes / 1e6);
    Ok(a)
}

#[derive(Serialize, Deserialize)]
struct Row {
    name: String,
    set: String,
    wires: usize,
    obstacles: usize,
    /// The sum of straight pin-to-pin distances. No layout is shorter. It ignores obstacles
    /// and spacing.
    lower_bound_um: f64,
    /// The contradiction among the gap limits, if there is one.
    cut: Option<String>,
    cut_seconds: f64,
    sides: Answer,
    rubber: Answer,
    /// `cut_seconds`, plus the rubber band's own time if there is no cut.
    rubber_after_cut_seconds: f64,
    field: Answer,
    a45: Answer,
    /// Wires the 45-degree router finishes in one pass, for each random order. Only for
    /// cases that some router finishes.
    random_orders: Vec<usize>,
}

impl Row {
    fn others(&self) -> [(&'static str, &Answer); 3] {
        [
            ("rubber band", &self.rubber),
            ("field", &self.field),
            ("45 degrees", &self.a45),
        ]
    }

    /// How sides first loses to another router on this case, if it does.
    fn losses(&self) -> Vec<String> {
        let mine = self.sides.length_um.filter(|_| self.sides.routed());
        let mut out = Vec::new();
        for (name, a) in self.others().into_iter().filter(|x| x.1.routed()) {
            match (mine, a.length_um) {
                (None, _) => out.push(format!("only the {name} router finishes")),
                (Some(m), Some(l)) if m > l * 1.00001 => {
                    out.push(format!("{:.3}% longer than {name}", 100.0 * (m / l - 1.0)))
                }
                _ => {}
            }
        }
        if self.rubber.routed() && self.sides.seconds > self.rubber.seconds {
            out.push("slower than rubber band".into());
        }
        out
    }
}

type Keep<'a> = &'a dyn Fn(&Row) -> bool;

#[derive(Serialize, Deserialize)]
struct Report {
    /// For sides first and the rubber band.
    #[serde(flatten)]
    stamp: Stamp,
    /// For the field router, the 45-degree router and the random orders, if they were kept
    /// from another run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    kept: Option<Stamp>,
    cases: Vec<Row>,
}

/// Answers saved one case at a time.
struct Saved {
    folder: PathBuf,
}

impl Saved {
    /// Opens what an earlier run of `kind` left at the same commit and on the same machine and
    /// power, or starts afresh.
    fn open(root: &Path, kind: &str, stamp: &Stamp) -> Result<Self, String> {
        let folder = root.join(kind);
        let label = folder.join("run.txt");
        let run = [
            &stamp.commit,
            &stamp.machine,
            stamp.power.as_deref().unwrap_or(""),
        ]
        .join("\n");
        let whole = !stamp.commit.ends_with("-dirty");
        let same = std::fs::read_to_string(&label).is_ok_and(|old| old == run);
        if !(whole && same) {
            if folder.exists() {
                std::fs::remove_dir_all(&folder).map_err(|e| e.to_string())?;
            }
            std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
            std::fs::write(&label, run).map_err(|e| e.to_string())?;
        }
        Ok(Saved { folder })
    }

    fn file(&self, part: &str, case: &str) -> PathBuf {
        self.folder.join(format!("{part}-{case}.json"))
    }

    fn get<T: DeserializeOwned>(&self, part: &str, case: &str) -> Option<T> {
        serde_json::from_slice(&std::fs::read(self.file(part, case)).ok()?).ok()
    }

    /// Writes beside the file and then renames, so a run stopped here leaves no half file.
    fn put<T: Serialize>(&self, part: &str, case: &str, answer: &T) -> Result<(), String> {
        let (to, new) = (
            self.file(part, case),
            self.file(part, &format!("{case}.new")),
        );
        let text = serde_json::to_vec(answer).map_err(|e| e.to_string())?;
        std::fs::write(&new, text).map_err(|e| e.to_string())?;
        std::fs::rename(&new, &to).map_err(|e| e.to_string())
    }

    fn done(self) -> Result<(), String> {
        std::fs::remove_dir_all(&self.folder).map_err(|e| e.to_string())
    }
}

/// Calls `f` for every case, `at_once` at a time, and keeps the order. Each answer is saved
/// at once, and answers already saved are not worked out again.
fn each<T: Send + Serialize + DeserializeOwned>(
    cases: &[Case],
    saved: &Saved,
    part: &str,
    at_once: usize,
    f: impl Fn(&Case) -> Result<T, String> + Sync,
) -> Result<Vec<T>, String> {
    let next = AtomicUsize::new(0);
    let out: Mutex<Vec<(usize, Result<T, String>)>> = Mutex::new(Vec::new());
    let answer = |case: &Case| {
        if let Some(old) = saved.get(part, &case.name) {
            return Ok(old);
        }
        let new = f(case)?;
        saved.put(part, &case.name, &new)?;
        Ok(new)
    };
    std::thread::scope(|scope| {
        for _ in 0..at_once {
            scope.spawn(|| {
                while let Some((i, case)) = {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    cases.get(i).map(|c| (i, c))
                } {
                    let r = answer(case);
                    eprintln!("{part}: {} of {}: {}", i + 1, cases.len(), case.name);
                    out.lock().unwrap().push((i, r));
                }
            });
        }
    });
    let mut out = out.into_inner().unwrap();
    out.sort_by_key(|r| r.0);
    out.into_iter().map(|r| r.1).collect()
}

type Quick = (Option<String>, f64, Answer, Answer);

/// Sides first and the rubber band, one at a time.
fn quick(cases: &[Case], saved: &Saved) -> Result<Vec<Quick>, String> {
    each(cases, saved, "quick", 1, |c| {
        let start = Instant::now();
        let cut = find_cut(&c.problem).map(|c| c.to_string());
        let cut_seconds = start.elapsed().as_secs_f64();
        let sides = apart("sides", &c.name)?;
        Ok((cut, cut_seconds, sides, apart("rubber", &c.name)?))
    })
}

pub fn run() -> Result<(), String> {
    let stamp = Stamp::now();
    let cases = cases::every();
    let saved = Saved::open(Path::new(UNFINISHED), "all", &stamp)?;
    let fast = quick(&cases, &saved)?;
    let slow = each(&cases, &saved, "slow", AT_ONCE, |c| {
        Ok((apart("field", &c.name)?, apart("a45", &c.name)?))
    })?;
    let orders: Vec<Vec<usize>> = each(&cases, &saved, "orders", 1, |c| {
        if find_cut(&c.problem).is_some() {
            return Ok(vec![]);
        }
        Ok(first_passes_45(&c.problem, ORDERS).unwrap_or_default())
    })?;
    let rest = slow.into_iter().zip(orders);
    let rest = rest.map(|((field, a45), orders)| (field, a45, orders));
    write_all(stamp, None, &cases, fast, rest.collect())?;
    saved.done()
}

fn last(folder: &str) -> Result<Report, String> {
    let text = std::fs::read_to_string(format!("{folder}/bench.json"));
    serde_json::from_str(&text.map_err(|e| format!("no last results: {e}"))?)
        .map_err(|e| e.to_string())
}

/// Writes `bench.md` again from the last results, without running any router.
pub fn report() -> Result<(), String> {
    let r = last(FOLDER)?;
    let text = summary(&r, &small_cases(FOLDER)?) + &table(&r);
    std::fs::write(format!("{FOLDER}/bench.md"), text).map_err(|e| e.to_string())
}

/// Runs sides first and the rubber band again, and keeps the rest of the last results.
pub fn run_quick() -> Result<(), String> {
    let stamp = Stamp::now();
    let cases = cases::every();
    let old = last(FOLDER)?;
    if !old
        .cases
        .iter()
        .map(|c| &c.name)
        .eq(cases.iter().map(|c| &c.name))
    {
        return Err("the last results are for other cases".into());
    }
    let saved = Saved::open(Path::new(UNFINISHED), "quick", &stamp)?;
    let fast = quick(&cases, &saved)?;
    let kept = old.kept.unwrap_or(old.stamp);
    let rest = old.cases.into_iter();
    let rest = rest.map(|c| (c.field, c.a45, c.random_orders));
    write_all(stamp, Some(kept), &cases, fast, rest.collect())?;
    saved.done()
}

fn write_all(
    stamp: Stamp,
    kept: Option<Stamp>,
    cases: &[Case],
    fast: Vec<Quick>,
    rest: Vec<(Answer, Answer, Vec<usize>)>,
) -> Result<(), String> {
    let mut rows = Vec::new();
    for ((c, fast), (field, a45, random_orders)) in cases.iter().zip(fast).zip(rest) {
        let q = &c.problem;
        let (cut, cut_seconds, sides, rubber) = fast;
        let across = q.width as f64;
        let straight = |(l, r): (&i64, &i64)| across.hypot((r - l) as f64);
        let row = Row {
            name: c.name.clone(),
            set: set_of(&c.name).into(),
            wires: q.left.len(),
            obstacles: q.obstacles.len(),
            lower_bound_um: q.left.iter().zip(&q.right).map(straight).sum::<f64>() / 1000.0,
            rubber_after_cut_seconds: cut_seconds
                + if cut.is_some() { 0.0 } else { rubber.seconds },
            cut,
            cut_seconds,
            sides,
            rubber,
            field,
            a45,
            random_orders,
        };
        if row.cut.is_some() && (row.sides.routed() || row.others().iter().any(|a| a.1.routed())) {
            return Err(format!("{}: ruled out, but a router finished it", c.name));
        }
        rows.push(row);
    }
    let report = Report {
        stamp,
        kept,
        cases: rows,
    };
    let write = |name: &str, text: String| {
        std::fs::write(format!("{FOLDER}/{name}"), text).map_err(|e| e.to_string())
    };
    std::fs::create_dir_all(FOLDER).map_err(|e| e.to_string())?;
    let json = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
    write("bench.json", json + "\n")?;
    write("orders.svg", chart(&report))?;
    write("tries.json", tries(&report)?)?;
    let short = summary(&report, &small_cases(FOLDER)?);
    let text = short.clone() + &table(&report);
    print!("{short}");
    write("bench.md", text)
}

#[derive(Serialize)]
struct TriesRow {
    name: String,
    set: &'static str,
    /// Choices of sides that sides first drew.
    sides: usize,
    /// What the rubber band would draw without pruning.
    rubber_considered: usize,
    /// What it draws with pruning. It can differ a little from run to run.
    rubber_drawn: usize,
}

#[derive(Serialize)]
struct TriesReport {
    #[serde(flatten)]
    stamp: Stamp,
    /// Only cases that both routers finish.
    cases: Vec<TriesRow>,
}

/// The choices of sides each search tried, on the cases both finish.
fn tries(r: &Report) -> Result<String, String> {
    let row = |c: &Row| {
        let both = c.sides.routed() && c.rubber.routed();
        both.then_some(TriesRow {
            name: c.name.clone(),
            set: set_of(&c.name),
            sides: c.sides.tries?,
            rubber_considered: c.rubber.considered?,
            rubber_drawn: c.rubber.tries?,
        })
    };
    let report = TriesReport {
        stamp: r.stamp.clone(),
        cases: r.cases.iter().filter_map(row).collect(),
    };
    let json = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
    Ok(json + "\n")
}

/// Which part of the benchmark a case belongs to.
fn set_of(name: &str) -> &'static str {
    ["discs", "dense", "planted"]
        .into_iter()
        .find(|s| name.starts_with(s))
        .unwrap_or("first")
}

/// How many of the small cases that are not ruled out can't be drawn.
fn small_cases(folder: &str) -> Result<String, String> {
    let text = std::fs::read_to_string(format!("{folder}/brute.json"));
    let r: serde_json::Value =
        serde_json::from_str(&text.map_err(|e| format!("run `woodgrain brute` first: {e}"))?)
            .map_err(|e| e.to_string())?;
    let open = r["open"].as_array().map_or(0, Vec::len) as u64;
    let left = r["legal"].as_u64().ok_or("brute.json has no count")? + open;
    let (whole, rest) = (left / 1000, left % 1000);
    Ok(format!(
        "Of {whole},{rest:03} small test cases it didn't rule out, there is {open} it can't draw."
    ))
}

/// The speed ratio for cases with few and with many obstacles.
fn by_obstacles(r: &Report) -> String {
    let mut t = String::from(
        "\nThe ratio grows with the number of obstacles:\n\n| Obstacles | Cases both finish | Rubber band time / sides first time, median | Range |\n|---|---|---|---|\n",
    );
    for (from, to) in [(0, 1), (2, 5), (6, 10), (11, 20)] {
        let both: Vec<&Row> = r
            .cases
            .iter()
            .filter(|c| (from..=to).contains(&c.obstacles) && c.sides.routed() && c.rubber.routed())
            .collect();
        // Named by the numbers of obstacles really in the group.
        let counts = || both.iter().map(|c| c.obstacles);
        let (Some(least), Some(most)) = (counts().min(), counts().max()) else {
            continue;
        };
        let name = if least == most {
            least.to_string()
        } else {
            format!("{least} to {most}")
        };
        let mut ratios: Vec<f64> = both
            .iter()
            .map(|c| c.rubber.seconds / c.sides.seconds)
            .collect();
        ratios.sort_by(f64::total_cmp);
        let n = ratios.len();
        let median = (ratios[(n - 1) / 2] + ratios[n / 2]) / 2.0;
        let _ = writeln!(
            t,
            "| {name} | {n} | {median:.1} | {:.1} to {:.1} |",
            ratios[0],
            ratios[n - 1]
        );
    }
    t
}

fn summary(r: &Report, small: &str) -> String {
    let mut t = format!(
        "# Benchmark\n\nSides first and the rubber band: commit {}, {}, {}, on {} power, one at a time.\n\n",
        r.stamp.commit,
        r.stamp.machine,
        r.stamp.date,
        r.stamp.power.as_deref().unwrap_or("unknown")
    );
    let _ = match &r.kept {
        Some(k) => writeln!(
            t,
            "The field router, the 45-degree router and the random net orders come from an earlier run: commit {}, {}, {}. Three cases ran at once, so their times are rough and should not be set against the others.\n",
            k.commit, k.machine, k.date
        ),
        None => writeln!(
            t,
            "The field and 45-degree routers come from the same run, three cases at once, so their times are rough.\n"
        ),
    };
    t += "`woodgrain bench` regenerates everything here. `woodgrain bench quick` runs only sides first and the rubber band and keeps the rest.\n\n";
    let both: Vec<&Row> = r
        .cases
        .iter()
        .filter(|c| c.sides.routed() && c.rubber.routed())
        .collect();
    let mut ratios: Vec<f64> = both
        .iter()
        .map(|c| c.rubber.seconds / c.sides.seconds)
        .collect();
    ratios.sort_by(f64::total_cmp);
    let drawn =
        |f: &dyn Fn(&Row) -> &Answer| -> usize { both.iter().filter_map(|c| f(c).tries).sum() };
    if !ratios.is_empty() {
        let _ = writeln!(
            t,
            "**Against our own rubber-band implementation, sides first is about {:.0}x faster at the median**, over the {} cases both finish. It draws {} choices of sides on them, and the rubber band {}.\n",
            ratios[ratios.len() / 2],
            both.len(),
            drawn(&|c| &c.sides),
            drawn(&|c| &c.rubber),
        );
    }
    let done = |set: &str, f: &dyn Fn(&Row) -> &Answer| {
        let in_set = |c: &&Row| set.is_empty() || c.set == set;
        let rows = r.cases.iter().filter(in_set);
        rows.filter(|c| f(c).routed()).count()
    };
    let open = r.cases.iter().filter(|c| c.cut.is_none()).count();
    let planted = r.cases.iter().filter(|c| c.set == "planted").count();
    let (sides, rubber) = (done("", &|c| &c.sides), done("", &|c| &c.rubber));
    let both_planted = (
        done("planted", &|c| &c.sides),
        done("planted", &|c| &c.rubber),
    );
    let share = match sides == open {
        true => format!("all {open} cases it didn't rule out"),
        false => format!("{sides} of the {open} cases it didn't rule out"),
    };
    let independent = match both_planted == (planted, planted) {
        true => format!("Both finish all {planted} independently built cases."),
        false => format!(
            "Of the {planted} independently built cases they finish {} and {}.",
            both_planted.0, both_planted.1
        ),
    };
    let _ = writeln!(
        t,
        "Sides first finished {share} in this {}-case benchmark; the rubber band finished {rubber}. {independent} Our own gap limits chose the other dense set, where they finish {} and {}. {small}\n",
        r.cases.len(),
        done("dense", &|c| &c.sides),
        done("dense", &|c| &c.rubber),
    );
    t += "Every finished layout passed the exact Rust checker, which is tested, not proved, and does not check a wire's distance from itself. Lengths are in micrometres.\n\n## Finished\n\n| Cases | Count | Impossible | Sides first | Rubber band | Field | 45 degrees |\n|---|---|---|---|---|---|---|\n";
    let sets = [
        ("first", "First 37"),
        ("discs", "30 with 5, 10 or 20 discs"),
        ("dense", "20 dense, kept by the gap limits"),
        ("planted", "20 dense, planted around a known layout"),
        ("", "All"),
    ];
    for (key, label) in sets {
        let rows: Vec<&Row> = r
            .cases
            .iter()
            .filter(|c| key.is_empty() || c.set == key)
            .collect();
        let count = |f: &dyn Fn(&Row) -> bool| rows.iter().filter(|c| f(c)).count();
        let _ = writeln!(
            t,
            "| {label} | {} | {} | {} | {} | {} | {} |",
            rows.len(),
            count(&|c| c.cut.is_some()),
            count(&|c| c.sides.routed()),
            count(&|c| c.rubber.routed()),
            count(&|c| c.field.routed()),
            count(&|c| c.a45.routed()),
        );
    }
    t += "\n## Time against our own rubber-band implementation\n\n| Cases | Count | Sides first, s | Rubber band, s | Rubber band after the impossibility test, s |\n|---|---|---|---|---|\n";
    let groups: [(&str, Keep); 5] = [
        ("Both finish, first 67", &|c| {
            c.set != "dense" && c.set != "planted" && c.sides.routed() && c.rubber.routed()
        }),
        ("Both finish, dense", &|c| {
            c.set == "dense" && c.sides.routed() && c.rubber.routed()
        }),
        ("Both finish, planted", &|c| {
            c.set == "planted" && c.sides.routed() && c.rubber.routed()
        }),
        ("Not ruled out, not finished by both", &|c| {
            c.cut.is_none() && !(c.sides.routed() && c.rubber.routed())
        }),
        ("Impossible", &|c| c.cut.is_some()),
    ];
    for (label, keep) in groups {
        let rows: Vec<&Row> = r.cases.iter().filter(|c| keep(c)).collect();
        let sum = |f: &dyn Fn(&Row) -> f64| rows.iter().map(|c| f(c)).sum::<f64>();
        let _ = writeln!(
            t,
            "| {label} | {} | {:.3} | {:.1} | {:.3} |",
            rows.len(),
            sum(&|c| c.sides.seconds),
            sum(&|c| c.rubber.seconds),
            sum(&|c| c.rubber_after_cut_seconds),
        );
    }
    if let (Some(least), Some(most)) = (ratios.first(), ratios.last()) {
        let _ = writeln!(
            t,
            "\nPer case, over the {} that both finish, the rubber band takes {least:.1} to {most:.0} times as long, {:.1} at the median.",
            ratios.len(),
            ratios[ratios.len() / 2]
        );
    }
    t += &by_obstacles(r);
    t += "\nHow optimised each router is:\n\n- **Shared.** Sides first and rubber band draw wires with the same code: one thread per few wires, and only the wires that a change can affect are drawn again. A profile of both routers puts nearly all their time here. It has not been tuned. If a router finds no layout, it searches again and lets wires turn back in x.\n- **Sides first** tests for impossibility, then moves one obstacle by one wire at a time inside limits worked out in advance. It starts from at most two places.\n- **Rubber band** moves single obstacles and pairs of obstacles, by up to 8 wires for one and 2 for a pair, from up to 5 starts, and keeps the first that helps. It skips choices it has tried before, sides that send too many wires through a gap, and trials that can no longer win, and it tries several moves at once. None of that changes its results. A better search could still close some of the gap, so the ratio is about these two programs, not about rubber-band routing.\n- **Field and 45 degrees** are plain versions with several threads. Three cases ran at once, so their times in the table are rough. The 45-degree router tries 8 net orders, with rip-up and retry.\n\n## Length\n\n";
    let sum = |f: &dyn Fn(&Row) -> f64| both.iter().map(|c| f(c)).sum::<f64>();
    let length = |a: &Answer| a.length_um.unwrap_or(0.0);
    let (s, b) = (sum(&|c| length(&c.sides)), sum(&|c| length(&c.rubber)));
    let count = |f: &dyn Fn(f64) -> bool| {
        let ratio = |c: &&&Row| length(&c.sides) / length(&c.rubber);
        both.iter().filter(|c| f(ratio(c))).count()
    };
    let _ = writeln!(
        t,
        "On the {} cases both finish, sides first totals {s:.0} and rubber band {b:.0} ({:+.4}%). Sides first is shorter on {}, longer on {} and within 0.001% on the rest.",
        both.len(),
        100.0 * (s / b - 1.0),
        count(&|x| x < 0.99999),
        count(&|x| x > 1.00001),
    );
    let mut over: Vec<f64> = r
        .cases
        .iter()
        .filter(|c| c.sides.routed())
        .map(|c| 100.0 * (length(&c.sides) / c.lower_bound_um - 1.0))
        .collect();
    over.sort_by(f64::total_cmp);
    if let Some(most) = over.last() {
        let _ = writeln!(
            t,
            "\nNo layout can be shorter than straight lines from pin to pin. Sides first is {:.2}% above that at the median and {most:.2}% at worst. The bound ignores obstacles and spacing, so the shortest legal layout may be well above it.",
            over[over.len() / 2]
        );
    }
    t += "\n## Where sides first loses\n\n";
    let losing: Vec<_> = r.cases.iter().map(|c| (c, c.losses())).collect();
    for (c, how) in losing.iter().filter(|x| !x.1.is_empty()) {
        let _ = writeln!(t, "- `{}`: {}.", c.name, how.join("; "));
    }
    for c in r
        .cases
        .iter()
        .filter(|c| c.cut.is_none() && !c.sides.routed())
    {
        let _ = writeln!(
            t,
            "- `{}`: not ruled out, and sides first finds no layout.",
            c.name
        );
    }
    let tried: Vec<&Row> = r
        .cases
        .iter()
        .filter(|c| !c.random_orders.is_empty())
        .collect();
    let runs = tried.len() * ORDERS as usize;
    let full: usize = tried
        .iter()
        .map(|c| c.random_orders.iter().filter(|d| **d == c.wires).count())
        .sum();
    let depends = tried
        .iter()
        .filter(|c| c.random_orders.iter().min() != c.random_orders.iter().max())
        .count();
    let _ = writeln!(
        t,
        "\n## Net order\n\nThe 45-degree router, one pass with no rip-up, on {ORDERS} random net orders for each of the {} cases that are not ruled out. It finishes every wire in {full} of {runs} runs ({:.0}%), and on {depends} cases the number of finished wires depends on the order. Sides first has no net order. Rip-up and retry repairs many of these runs: see the 45 degrees column.\n\n![Wires finished by net order](orders.svg)\n",
        tried.len(),
        100.0 * full as f64 / runs.max(1) as f64
    );
    t
}

fn cell(a: &Answer, wires: usize) -> String {
    match (a.outcome.as_str(), a.length_um) {
        ("routed", Some(l)) => format!("{l:.0}"),
        ("partial", _) => format!("{} of {wires} wires", a.completed),
        ("none", _) => "no layout found".into(),
        (other, _) => other.into(),
    }
}

fn table(r: &Report) -> String {
    let mut t = "## Every case\n\nLengths, then the smallest gap between centre lines of the sides-first layout as a share of the pitch, then seconds and peak memory in MB. The gaps are measured in floating point.\n\n| Case | Wires | Obstacles | Lower bound | Sides first | Rubber band | Field | 45 degrees | Gap / pitch | Sides, s | Rubber, s | Field, s | 45, s | Sides, MB | Rubber, MB | Field, MB | 45, MB |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n".to_string();
    let every = cases::every();
    for c in &r.cases {
        let all = [&c.sides, &c.rubber, &c.field, &c.a45];
        let pitch = every
            .iter()
            .find(|x| x.name == c.name)
            .map_or(1.0, |x| x.problem.pitch as f64 / 1000.0);
        let gap = c
            .sides
            .min_spacing_um
            .map_or(String::new(), |g| format!("{:.4}", g / pitch));
        let _ = writeln!(
            t,
            "| {} | {} | {} | {:.0} | {} | {gap} | {:.4} | {:.3} | {:.1} | {:.1} | {} |",
            c.name,
            c.wires,
            c.obstacles,
            c.lower_bound_um,
            all.map(|a| cell(a, c.wires)).join(" | "),
            c.sides.seconds,
            c.rubber.seconds,
            c.field.seconds,
            c.a45.seconds,
            all.map(|a| a.memory_mb.map_or(String::new(), |m| format!("{m:.0}")))
                .join(" | "),
        );
    }
    t
}

/// One line per case: how many wires the sequential router finishes, over random net orders.
fn chart(r: &Report) -> String {
    let share = |c: &Row, done: usize| done as f64 / c.wires as f64;
    let middle = |c: &Row| {
        let mut v = c.random_orders.clone();
        v.sort();
        share(c, v[v.len() / 2])
    };
    let mut rows: Vec<&Row> = r
        .cases
        .iter()
        .filter(|c| !c.random_orders.is_empty())
        .collect();
    rows.sort_by(|a, b| middle(a).total_cmp(&middle(b)).then(a.name.cmp(&b.name)));
    let (left, right, top, step) = (170.0, 700.0, 92.0, 15.0);
    let bottom = top + step * rows.len() as f64;
    let x = |v: f64| left + v * (right - left);
    let mut t = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 740 {:.0}\" font-family=\"system-ui, sans-serif\" font-size=\"11\" fill=\"#666666\">\n<title>Share of wires finished by a one-at-a-time router over {ORDERS} random net orders, for each case</title>\n<rect width=\"740\" height=\"{:.0}\" fill=\"#ffffff\"/>\n<text x=\"16\" y=\"26\" font-size=\"15\" font-weight=\"600\" fill=\"#191919\">Routing one wire at a time, the result depends on the order</text>\n<text x=\"16\" y=\"44\">Share of wires finished in one pass, no rip-up. {ORDERS} random orders per case.</text>\n",
        bottom + 40.0,
        bottom + 40.0
    );
    let _ = write!(
        t,
        "<rect x=\"16\" y=\"58\" width=\"24\" height=\"6\" rx=\"3\" fill=\"#c2c2c2\"/><circle cx=\"28\" cy=\"61\" r=\"4\" fill=\"#666666\"/><text x=\"46\" y=\"65\">45-degree router: worst to best order, dot at the median</text>\n<circle cx=\"372\" cy=\"61\" r=\"4\" fill=\"#257de0\"/><text x=\"382\" y=\"65\">Sides first: every wire finished, one run (drawn beside 100%)</text>\n"
    );
    for tick in 0..=4 {
        let v = tick as f64 / 4.0;
        let _ = writeln!(
            t,
            "<line x1=\"{0:.1}\" x2=\"{0:.1}\" y1=\"{1:.1}\" y2=\"{2:.1}\" stroke=\"#e7e7e7\"/><text x=\"{0:.1}\" y=\"{3:.1}\" text-anchor=\"middle\">{4}%</text>",
            x(v),
            top - 8.0,
            bottom,
            bottom + 18.0,
            tick * 25
        );
    }
    for (i, c) in rows.iter().enumerate() {
        let y = top + step * i as f64;
        let least = share(c, *c.random_orders.iter().min().unwrap());
        let most = share(c, *c.random_orders.iter().max().unwrap());
        let _ = writeln!(
            t,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\">{}</text><rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"6\" rx=\"3\" fill=\"#c2c2c2\"/><circle cx=\"{:.1}\" cy=\"{y:.1}\" r=\"4\" fill=\"#666666\" stroke=\"#ffffff\" stroke-width=\"1\"/>",
            left - 14.0,
            y + 4.0,
            c.name,
            x(least) - 3.0,
            y - 3.0,
            x(most) - x(least) + 6.0,
            x(middle(c)),
        );
        if c.sides.routed() {
            // Beside the 100% line, so that it never hides the grey dot.
            let _ = writeln!(
                t,
                "<circle cx=\"{:.1}\" cy=\"{y:.1}\" r=\"4\" fill=\"#257de0\"/>",
                x(1.0) + 14.0
            );
        }
    }
    t + "</svg>\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_published_report_matches_the_published_results() {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../bench/results");
        let r = last(folder).unwrap();
        let text = summary(&r, &small_cases(folder).unwrap()) + &table(&r);
        let published = std::fs::read_to_string(format!("{folder}/bench.md")).unwrap();
        assert!(text == published, "run `woodgrain bench report`");
    }

    #[test]
    fn speed_groups_are_named_by_the_numbers_of_obstacles_they_hold() {
        let r = last(concat!(env!("CARGO_MANIFEST_DIR"), "/../../bench/results")).unwrap();
        let text = by_obstacles(&r);
        let names: Vec<&str> = text
            .lines()
            .filter_map(|l| l.strip_prefix("| ")?.split(" |").next())
            .filter(|name| name.starts_with(|c: char| c.is_ascii_digit()))
            .collect();
        assert_eq!(names, ["0 to 1", "2 to 5", "10", "20"]);
    }

    #[test]
    fn a_different_length_or_outcome_is_a_difference_and_rounding_is_not() {
        let routed = |um: f64| Answer {
            length_um: Some(um),
            ..Answer::new("routed", String::new())
        };
        let saved = routed(5000.0);
        assert_eq!(difference(&saved, &routed(5000.0)), None);
        assert_eq!(difference(&saved, &routed(5000.004)), None);
        assert!(difference(&saved, &routed(5000.006)).is_some());
        assert!(difference(&saved, &routed(4999.99)).is_some());
        let none = Answer::new("none", String::new());
        assert!(difference(&saved, &none).is_some());
        assert!(difference(&none, &none).is_some(), "both must finish");
    }

    #[test]
    fn both_routers_finished_the_small_cases_in_the_saved_results() {
        let r = last(concat!(env!("CARGO_MANIFEST_DIR"), "/../../bench/results")).unwrap();
        for name in SMALL {
            let row = r.cases.iter().find(|c| c.name == name).unwrap();
            assert!(row.sides.routed() && row.rubber.routed(), "{name}");
        }
    }

    #[test]
    fn min_spacing_measures_the_closest_neighbours() {
        let wire = |p: &[(i64, i64)]| p.iter().map(|&(x, y)| Point { x, y }).collect();
        let l = Layout {
            wires: vec![
                wire(&[(0, 0), (100, 0)]),
                wire(&[(0, 9), (50, 5), (100, 9)]),
                wire(&[(0, 20), (100, 20)]),
            ],
        };
        assert_eq!(min_spacing(&l), Some(5.0));
    }

    #[test]
    fn a_stopped_run_goes_on_where_it_was() {
        let root = std::env::temp_dir().join(format!("woodgrain-saved-{}", std::process::id()));
        let stamp = |commit: &str| Stamp {
            commit: commit.into(),
            machine: "a machine".into(),
            date: "a date".into(),
            power: Some("mains".into()),
        };
        let cases = || {
            let mut c = cases::all();
            c.truncate(4);
            c
        };
        let calls = AtomicUsize::new(0);
        let work = |commit: &str, stop_at: usize| {
            let saved = Saved::open(&root, "test", &stamp(commit)).unwrap();
            each(&cases(), &saved, "part", 1, |c| {
                if calls.load(Ordering::Relaxed) == stop_at {
                    return Err("stopped".into());
                }
                calls.fetch_add(1, Ordering::Relaxed);
                Ok((c.name.clone(), 0.1 + 0.2))
            })
        };
        assert!(work("abc", 2).is_err());
        let all = work("abc", usize::MAX).unwrap();
        assert_eq!(
            calls.load(Ordering::Relaxed),
            4,
            "two were saved and two were left"
        );
        let names: Vec<String> = cases().into_iter().map(|c| c.name).collect();
        assert!(all.iter().map(|a| &a.0).eq(&names));
        assert!(
            all.iter().all(|a| a.1 == 0.1 + 0.2),
            "saving must not change a number"
        );
        // Another commit, or changed code, starts afresh.
        work("def", usize::MAX).unwrap();
        assert_eq!(calls.load(Ordering::Relaxed), 8);
        work("def-dirty", usize::MAX).unwrap();
        work("def-dirty", usize::MAX).unwrap();
        assert_eq!(calls.load(Ordering::Relaxed), 16);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
