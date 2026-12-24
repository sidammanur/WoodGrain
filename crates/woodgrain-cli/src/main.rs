mod bench;
mod brute;
mod cases;
mod compare;
mod planted;
mod render;

use serde::de::DeserializeOwned;
use std::process::ExitCode;
use woodgrain_check::{Layout, Problem, check};
use woodgrain_core::{SidesOutcome, route_sides};

const USAGE: &str = "usage:
  woodgrain route <problem.json>                  print a layout as JSON, sides first
  woodgrain check <problem.json> <layout.json>    check a layout exactly, except a wire's distance from itself
  woodgrain render <problem.json> <layout.json>   print a layout as SVG
  woodgrain bench                                 run every router on every case, rewrite bench/results/bench.*, tries.json and orders.svg; goes on if it was stopped
  woodgrain run <router> <case>                   run sides, rubber, field or a45 on one case
  woodgrain bench quick                           only sides first and the rubber band; keep the other results
  woodgrain bench check                           run five small cases and compare their lengths with the saved ones
  woodgrain bench report                          write bench.md again from the last results
  woodgrain brute                                 try every side on small cases, rewrite bench/results/brute.json
  woodgrain compare                               ask the Rust and Lean checkers about the same layouts
  woodgrain case <name>                           print a benchmark case as JSON";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match args[..] {
        ["route", problem] => route_file(problem),
        ["check", problem, layout] => check_files(problem, layout),
        ["render", problem, layout] => render_files(problem, layout),
        ["bench"] => bench::run(),
        ["bench", "quick"] => bench::run_quick(),
        ["bench", "check"] => bench::check_small(),
        ["bench", "report"] => bench::report(),
        ["run", router, case] => bench::one(router, case),
        ["brute"] => brute::run(),
        ["compare"] => compare::run(),
        ["case", name] => print_case(name),
        _ => Err(USAGE.into()),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn read<T: DeserializeOwned>(path: &str) -> Result<T, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("{path}: {e}"))
}

fn json<T: serde::Serialize>(value: &T) -> Result<String, String> {
    serde_json::to_string(value).map_err(|e| e.to_string())
}

fn route_file(path: &str) -> Result<(), String> {
    let problem: Problem = read(path)?;
    match route_sides(&problem)? {
        SidesOutcome::Routed(r) => {
            println!("{}", json(&r.layout)?);
            Ok(())
        }
        SidesOutcome::NoLayout => Err("no layout found".into()),
        SidesOutcome::Unroutable(cut) => Err(format!("unroutable: {cut}")),
    }
}

fn check_files(problem: &str, layout: &str) -> Result<(), String> {
    let problem: Problem = read(problem)?;
    let layout: Layout = read(layout)?;
    problem.validate()?;
    check(&problem, &layout).map_err(|v| format!("illegal: {v:?}"))?;
    println!("legal");
    Ok(())
}

fn render_files(problem: &str, layout: &str) -> Result<(), String> {
    println!("{}", render::svg(&read(problem)?, &read(layout)?));
    Ok(())
}

fn print_case(name: &str) -> Result<(), String> {
    let case = cases::every().into_iter().find(|c| c.name == name);
    println!(
        "{}",
        json(
            &case
                .ok_or_else(|| format!("there is no case called {name}"))?
                .problem
        )?
    );
    Ok(())
}
