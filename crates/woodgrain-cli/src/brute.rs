//! Tries every choice of sides on small random problems, and compares.
//!
//! "Legal" means that some router or some choice of sides gave a layout that passes the
//! exact checker.

use crate::bench::Stamp;
use crate::cases::small;
use serde::Serialize;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use woodgrain_check::check;
use woodgrain_core::{
    Drawn, SidesOutcome, find_cut, finish, length, ramp_allows_some_sides, route_rubber,
    route_sides,
};

const CASES: u64 = 2_000;

#[derive(Serialize, Default)]
struct Summary {
    cases: u64,
    legal: usize,
    shown_impossible: usize,
    /// Not shown impossible, but nothing gave a layout.
    open: Vec<u64>,
    /// How many open cases some choice of sides draws once D is 1 nm less and the pitch 2 nm less.
    open_drawn_with_1_nm_of_slack: usize,
    /// Wrong proofs of impossibility. Must be empty.
    cut_but_legal: Vec<u64>,
    /// Legal, but no whole numbers obey the ramp.
    legal_but_ramp_says_no: Vec<u64>,
    /// Whole numbers obey the ramp, but no choice of sides gave bands.
    ramp_says_yes_but_no_bands: Vec<u64>,
    sides_routed: usize,
    sides_missed: Vec<u64>,
    drawn_from_contours: Vec<u64>,
    /// Longer than the best choice of sides by more than 0.01%, and by how much.
    sides_not_shortest: Vec<(u64, f64)>,
    rubber_routed: usize,
    rubber_missed: Vec<u64>,
}

#[derive(Serialize)]
struct Report {
    #[serde(flatten)]
    stamp: Stamp,
    #[serde(flatten)]
    summary: Summary,
}

fn one(seed: u64, out: &Mutex<Summary>) -> Result<(), String> {
    let q = small(seed);
    let n = q.left.len() as i64;
    let m = q.obstacles.len() as u32;
    let illegal = |v| format!("small case {seed}: illegal: {v:?}");
    let mut best: Option<f64> = None;
    let choices = || {
        (0..(n + 1).pow(m))
            .map(|code| -> Vec<i64> { (0..m).map(|i| code / (n + 1).pow(i) % (n + 1)).collect() })
    };
    for above in choices() {
        if let Some(l) = finish(&q, &above) {
            check(&q, &l).map_err(illegal)?;
            best = Some(best.map_or(length(&l), |b| b.min(length(&l))));
        }
    }
    let cut = find_cut(&q).is_some();
    let ramp = ramp_allows_some_sides(&q);
    let sides = match route_sides(&q)? {
        SidesOutcome::Routed(r) => {
            check(&q, &r.layout).map_err(illegal)?;
            Some(r)
        }
        _ => None,
    };
    let rubber = route_rubber(&q).is_some();
    let legal = best.is_some() || sides.is_some() || rubber;
    let mut looser = q.clone();
    looser.pitch -= 2;
    looser.obstacle_clearance -= 1;
    let slack = !legal && !cut && choices().any(|above| finish(&looser, &above).is_some());
    let mut s = out.lock().unwrap();
    s.open_drawn_with_1_nm_of_slack += slack as usize;
    s.legal += legal as usize;
    s.shown_impossible += cut as usize;
    s.sides_routed += sides.is_some() as usize;
    s.rubber_routed += rubber as usize;
    let mut note = |yes: bool, list: fn(&mut Summary) -> &mut Vec<u64>| {
        if yes {
            list(&mut s).push(seed);
        }
    };
    note(!legal && !cut, |s| &mut s.open);
    note(legal && cut, |s| &mut s.cut_but_legal);
    note(legal && !ramp, |s| &mut s.legal_but_ramp_says_no);
    note(ramp && best.is_none(), |s| {
        &mut s.ramp_says_yes_but_no_bands
    });
    note(legal && sides.is_none(), |s| &mut s.sides_missed);
    note(legal && !rubber, |s| &mut s.rubber_missed);
    if let Some(r) = sides {
        note(r.drawn == Drawn::Contours, |s| &mut s.drawn_from_contours);
        if let Some(b) = best.filter(|b| r.length > b * 1.0001) {
            s.sides_not_shortest.push((seed, r.length / b - 1.0));
        }
    }
    Ok(())
}

pub fn run() -> Result<(), String> {
    let out = Mutex::new(Summary {
        cases: CASES,
        ..Summary::default()
    });
    let next = AtomicU64::new(1);
    let failed = Mutex::new(Ok(()));
    let threads = std::thread::available_parallelism().map_or(1, |t| t.get());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    let seed = next.fetch_add(1, Ordering::Relaxed);
                    if seed > CASES {
                        break;
                    }
                    if let Err(e) = one(seed, &out) {
                        *failed.lock().unwrap() = Err(e);
                    }
                }
            });
        }
    });
    failed.into_inner().unwrap()?;
    let mut summary = out.into_inner().unwrap();
    for list in [
        &mut summary.open,
        &mut summary.cut_but_legal,
        &mut summary.legal_but_ramp_says_no,
        &mut summary.ramp_says_yes_but_no_bands,
        &mut summary.sides_missed,
        &mut summary.drawn_from_contours,
        &mut summary.rubber_missed,
    ] {
        list.sort();
    }
    summary.sides_not_shortest.sort_by_key(|x| x.0);
    let report = Report {
        stamp: Stamp::now(),
        summary,
    };
    let text = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())? + "\n";
    std::fs::create_dir_all("bench/results").map_err(|e| e.to_string())?;
    std::fs::write("bench/results/brute.json", &text).map_err(|e| e.to_string())?;
    let r = &report.summary;
    println!(
        "{} cases: legal {}, shown impossible {}, open {}",
        r.cases,
        r.legal,
        r.shown_impossible,
        r.open.len()
    );
    println!(
        "open cases drawn with 1 nm of slack: {}",
        r.open_drawn_with_1_nm_of_slack
    );
    println!("wrong impossibility proofs: {}", r.cut_but_legal.len());
    println!(
        "legal but the ramp says no: {}",
        r.legal_but_ramp_says_no.len()
    );
    println!(
        "ramp says yes but no bands: {}",
        r.ramp_says_yes_but_no_bands.len()
    );
    println!(
        "sides first: routed {}, missed {}, drawn from contours {}, not shortest {}",
        r.sides_routed,
        r.sides_missed.len(),
        r.drawn_from_contours.len(),
        r.sides_not_shortest.len()
    );
    println!(
        "rubber band: routed {}, missed {}",
        r.rubber_routed,
        r.rubber_missed.len()
    );
    Ok(())
}
