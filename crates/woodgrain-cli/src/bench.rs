//! Runs all three routers on every case and writes the results.

use crate::cases::{self, Case};
use serde::Serialize;
use std::fmt::Write;
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;
use woodgrain_check::{Layout, check};
use woodgrain_core::{
    Drawn, Error45, Options, Outcome, SidesOutcome, find_cut, ramp_allows_some_sides, route,
    route_45, route_rubber, route_sides,
};

/// Cases run at the same time. Each case uses several threads, so times are only rough.
const AT_ONCE: usize = 3;

/// When, where and from which commit a result came.
#[derive(Serialize)]
pub struct Stamp {
    commit: String,
    machine: String,
    date: String,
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
        }
    }
}

#[derive(Serialize)]
struct Report {
    #[serde(flatten)]
    stamp: Stamp,
    note: &'static str,
    cases: Vec<Row>,
}

#[derive(Serialize)]
struct Row {
    name: String,
    wires: usize,
    obstacles: usize,
    sides: Answer,
    woodgrain: Answer,
    rubber: Answer,
    a45: Answer,
    /// Fewest and most wires the 45-degree router finished, over 8 orders, before retrying.
    a45_first_pass: Option<(usize, usize)>,
}

#[derive(Serialize)]
struct Answer {
    /// routed, partial, none, unroutable or not-run
    outcome: &'static str,
    completed: usize,
    length_um: Option<f64>,
    tightening: Option<f64>,
    detail: String,
    rough_seconds: f64,
}

impl Answer {
    fn new(outcome: &'static str, detail: String) -> Self {
        Answer {
            outcome,
            completed: 0,
            length_um: None,
            tightening: None,
            detail,
            rough_seconds: 0.0,
        }
    }

    fn full(completed: usize, nm: f64) -> Self {
        Answer {
            completed,
            length_um: Some(nm / 1000.0),
            ..Answer::new("routed", String::new())
        }
    }
}

fn shell(program: &str, args: &[&str]) -> String {
    Command::new(program)
        .args(args)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

fn timed(f: impl FnOnce() -> Answer) -> Answer {
    let start = Instant::now();
    let mut a = f();
    a.rough_seconds = (start.elapsed().as_secs_f64() * 1000.0).round() / 1000.0;
    a
}

fn must_pass(case: &Case, layout: &Layout) -> Result<(), String> {
    check(&case.problem, layout)
        .map_err(|v| format!("{}: a router returned an illegal layout: {v:?}", case.name))
}

/// The two quick routers, run with nothing else going.
fn run_quick(case: &Case) -> Result<(Answer, Answer), String> {
    let q = &case.problem;
    q.validate().map_err(|e| format!("{}: {e}", case.name))?;
    let n = q.left.len();
    let mut bad = Ok(());
    let sides = timed(|| match route_sides(q) {
        Ok(SidesOutcome::Routed(r)) => {
            bad = must_pass(case, &r.layout);
            let mut a = Answer::full(n, r.length);
            if r.drawn == Drawn::Contours {
                a.detail = "drawn from contours".into();
            }
            a
        }
        Ok(SidesOutcome::NoLayout) => Answer::new("none", String::new()),
        Ok(SidesOutcome::Unroutable(cut)) => Answer::new("unroutable", cut.to_string()),
        Err(e) => Answer::new("not-run", e),
    });
    bad?;
    let mut bad = Ok(());
    let rubber = timed(|| match route_rubber(q) {
        Some(r) => {
            bad = must_pass(case, &r.layout);
            Answer::full(n, r.length)
        }
        None => Answer::new("none", String::new()),
    });
    bad?;
    Ok((sides, rubber))
}

fn run_case(case: &Case, sides: Answer, rubber: Answer) -> Result<Row, String> {
    let q = &case.problem;
    let n = q.left.len();
    let mut bad = Ok(());
    let woodgrain = timed(|| match route(q, &Options::default()) {
        Ok(Outcome::Routed(r)) => {
            bad = must_pass(case, &r.layout);
            Answer {
                tightening: Some(r.tightening),
                ..Answer::full(n, r.length)
            }
        }
        Ok(Outcome::NoLayout { reason }) => Answer::new("none", reason),
        Ok(Outcome::Unroutable(cut)) => Answer::new("unroutable", cut.to_string()),
        Err(e) => Answer::new("not-run", e),
    });
    bad?;
    let mut bad = Ok(());
    let mut a45_first_pass = None;
    let a45 = timed(|| match route_45(q) {
        Ok(r) => {
            a45_first_pass = Some(r.first_pass);
            if let Some(l) = &r.layout {
                bad = must_pass(case, l);
            }
            let outcome = if r.completed == n {
                "routed"
            } else {
                "partial"
            };
            Answer {
                outcome,
                ..Answer::full(r.completed, r.length)
            }
        }
        Err(Error45::Unsupported(e)) => Answer::new("not-run", e),
        Err(e) => {
            bad = Err(format!("{}: {e}", case.name));
            Answer::new("illegal", e.to_string())
        }
    });
    bad?;
    let all = [&sides, &woodgrain, &rubber, &a45];
    let any = |o: &str| all.iter().any(|a| a.outcome == o);
    if any("unroutable") && any("routed") {
        return Err(format!(
            "{}: called unroutable, but another router routed it",
            case.name
        ));
    }
    Ok(Row {
        name: case.name.clone(),
        wires: n,
        obstacles: q.obstacles.len(),
        sides,
        woodgrain,
        rubber,
        a45,
        a45_first_pass,
    })
}

pub fn run() -> Result<(), String> {
    let cases = cases::all();
    let mut quick = Vec::new();
    for case in &cases {
        quick.push(Mutex::new(Some(run_quick(case)?)));
    }
    eprintln!("quick routers done");
    let next = AtomicUsize::new(0);
    let rows: Mutex<Vec<(usize, Result<Row, String>)>> = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..AT_ONCE {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(case) = cases.get(i) else { break };
                    let (sides, rubber) = quick[i].lock().unwrap().take().unwrap();
                    let row = run_case(case, sides, rubber);
                    eprintln!("{}", case.name);
                    rows.lock().unwrap().push((i, row));
                }
            });
        }
    });
    let mut rows = rows.into_inner().unwrap();
    rows.sort_by_key(|r| r.0);
    let cases = rows
        .into_iter()
        .map(|r| r.1)
        .collect::<Result<Vec<_>, _>>()?;
    let report = Report {
        stamp: Stamp::now(),
        note: "Every length is from a layout that passed the exact Rust checker, which is tested, not proved, and does not check a wire's distance from itself. Sides-first and rubber-band times had the machine to themselves. Field and 45-degree times are rough: three cases ran at once.",
        cases,
    };
    let folder = "bench/results";
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let write = |name: &str, text: String| {
        std::fs::write(format!("{folder}/{name}"), text).map_err(|e| e.to_string())
    };
    write(
        "sides.json",
        serde_json::to_string_pretty(&report).map_err(|e| e.to_string())? + "\n",
    )?;
    let table = table(&report);
    println!("{table}");
    write("sides.md", table)
}

#[derive(Serialize)]
struct Verdict {
    name: String,
    /// The contradiction among the corrected limits, if there is one.
    corrected_limits: Option<String>,
    ramp_says_impossible: bool,
    sides_outcome: &'static str,
}

/// Seconds come from `sides.json`, where these two routers had the machine to themselves.
#[derive(Serialize)]
struct Split {
    cases: usize,
    sides_seconds: f64,
    rubber_seconds: f64,
    sides_length_um: f64,
    rubber_length_um: f64,
    /// By more than 0.001%.
    sides_shorter: usize,
    sides_longer: usize,
}

#[derive(Serialize)]
struct Limits {
    #[serde(flatten)]
    stamp: Stamp,
    impossible_by_corrected_limits: usize,
    /// Routed and checked, although the ramp calls them impossible.
    routed_but_ramp_says_impossible: Vec<String>,
    /// Cases whose sides-first answer differs from `sides.json`.
    changed: Vec<String>,
    both_finish: Split,
    impossible: Split,
    only_sides_finishes: Split,
    cases: Vec<Verdict>,
}

/// Judges every case again with the corrected limits, and splits the times in `sides.json`.
pub fn limits() -> Result<(), String> {
    let path = "bench/results/sides.json";
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let old: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let old = old["cases"].as_array().ok_or("sides.json has no cases")?;
    let mut verdicts = Vec::new();
    let mut changed = Vec::new();
    for case in cases::all() {
        let q = &case.problem;
        let before = old
            .iter()
            .find(|c| c["name"] == case.name.as_str())
            .ok_or_else(|| format!("{path} has no case {}", case.name))?;
        let sides_outcome = match route_sides(q)? {
            SidesOutcome::Routed(r) => {
                must_pass(&case, &r.layout)?;
                "routed"
            }
            SidesOutcome::NoLayout => "none",
            SidesOutcome::Unroutable(_) => "unroutable",
        };
        if before["sides"]["outcome"] != sides_outcome {
            changed.push(case.name.clone());
        }
        verdicts.push(Verdict {
            corrected_limits: find_cut(q).map(|c| c.to_string()),
            ramp_says_impossible: !ramp_allows_some_sides(q),
            sides_outcome,
            name: case.name,
        });
    }
    let split = |sides: &str, rubber: &str| {
        let rows: Vec<_> = old
            .iter()
            .filter(|c| c["sides"]["outcome"] == sides && c["rubber"]["outcome"] == rubber)
            .collect();
        let get = |c: &serde_json::Value, r: &str, f: &str| c[r][f].as_f64().unwrap_or(0.0);
        let sum = |r: &str, f: &str| rows.iter().map(|c| get(c, r, f)).sum::<f64>();
        let ratio =
            |c: &serde_json::Value| get(c, "sides", "length_um") / get(c, "rubber", "length_um");
        let count = |f: &dyn Fn(f64) -> bool| rows.iter().filter(|c| f(ratio(c))).count();
        Split {
            cases: rows.len(),
            sides_seconds: sum("sides", "rough_seconds"),
            rubber_seconds: sum("rubber", "rough_seconds"),
            sides_length_um: sum("sides", "length_um"),
            rubber_length_um: sum("rubber", "length_um"),
            sides_shorter: count(&|r| r < 0.99999),
            sides_longer: count(&|r| r.is_finite() && r > 1.00001),
        }
    };
    let report = Limits {
        stamp: Stamp::now(),
        impossible_by_corrected_limits: verdicts
            .iter()
            .filter(|v| v.corrected_limits.is_some())
            .count(),
        routed_but_ramp_says_impossible: verdicts
            .iter()
            .filter(|v| v.ramp_says_impossible && v.sides_outcome == "routed")
            .map(|v| v.name.clone())
            .collect(),
        changed,
        both_finish: split("routed", "routed"),
        impossible: split("unroutable", "none"),
        only_sides_finishes: split("routed", "none"),
        cases: verdicts,
    };
    let text = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())? + "\n";
    std::fs::write("bench/results/limits.json", &text).map_err(|e| e.to_string())?;
    print!("{}", text.split("  \"cases\": [").next().unwrap_or(&text));
    Ok(())
}

fn cell(a: &Answer, wires: usize) -> String {
    match (a.outcome, a.length_um) {
        ("routed", Some(l)) => format!("{l:.0}"),
        ("partial", _) => format!("{} of {wires} wires", a.completed),
        ("none", _) => "no layout found".into(),
        (other, _) => other.into(),
    }
}

fn table(r: &Report) -> String {
    let mut t = format!(
        "# Choosing sides first\n\nCommit {}, {}, {}. Lengths in micrometres. {}\nRegenerate with `cargo run --release -p woodgrain-cli -- bench`.\n\n",
        r.stamp.commit, r.stamp.machine, r.stamp.date, r.note
    );
    t += "| Case | Wires | Obstacles | Sides first | Field | Rubber band | 45 degrees | Sides vs rubber | Sides vs 45 | Sides, s | Rubber, s | Field, s | 45, s |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|\n";
    let against = |a: &Answer, b: &Answer| match (a.outcome, b.outcome, a.length_um, b.length_um) {
        ("routed", "routed", Some(x), Some(y)) => format!("{:+.3}%", 100.0 * (x / y - 1.0)),
        _ => "".into(),
    };
    for c in &r.cases {
        let answers = [&c.sides, &c.woodgrain, &c.rubber, &c.a45];
        let _ = writeln!(
            t,
            "| {} | {} | {} | {} | {} | {} | {:.3} | {:.3} | {:.1} | {:.1} |",
            c.name,
            c.wires,
            c.obstacles,
            answers.map(|a| cell(a, c.wires)).join(" | "),
            against(&c.sides, &c.rubber),
            against(&c.sides, &c.a45),
            c.sides.rough_seconds,
            c.rubber.rough_seconds,
            c.woodgrain.rough_seconds,
            c.a45.rough_seconds,
        );
    }
    let count =
        |f: fn(&Row) -> &Answer| r.cases.iter().filter(|c| f(c).outcome == "routed").count();
    let _ = writeln!(
        t,
        "\nFully routed: sides first {}, field {}, rubber band {}, 45 degrees {}, of {} cases. Shown unroutable by an exact cut: {}.",
        count(|c| &c.sides),
        count(|c| &c.woodgrain),
        count(|c| &c.rubber),
        count(|c| &c.a45),
        r.cases.len(),
        r.cases
            .iter()
            .filter(|c| c.sides.outcome == "unroutable")
            .count()
    );
    t
}
