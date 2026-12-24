use std::path::PathBuf;
use std::process::{Command, Output};

const PROBLEM: &str = r#"{
  "width": 100000, "height": 80000, "pitch": 4000, "wire_width": 2000,
  "obstacle_clearance": 1000, "edge_clearance": 1000,
  "left": [35000, 40000, 45000], "right": [35000, 40000, 45000],
  "obstacles": [{ "circle": { "x": 50000, "y": 40000, "r": 10000 } }]
}"#;

fn file(name: &str, text: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&path, text).unwrap();
    path
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_woodgrain"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn a_routed_layout_passes_check_and_a_broken_one_does_not() {
    let problem = file("p.json", PROBLEM);
    let problem = problem.to_str().unwrap();
    let out = run(&["route", problem]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    let layout = file("l.json", &text);
    assert!(
        run(&["check", problem, layout.to_str().unwrap()])
            .status
            .success()
    );

    // Move the first wire's start one nanometre off its pin.
    let mut broken: serde_json::Value = serde_json::from_str(&text).unwrap();
    broken["wires"][0][0]["y"] = 35001.into();
    let broken = file("b.json", &broken.to_string());
    let out = run(&["check", problem, broken.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("WrongPin"));
}

#[test]
fn an_unroutable_problem_names_the_gap() {
    let wall = PROBLEM.replace(
        r#"{ "circle": { "x": 50000, "y": 40000, "r": 10000 } }"#,
        r#"{ "polygon": { "points": [{"x":40000,"y":7999},{"x":60000,"y":7999},{"x":60000,"y":80000},{"x":40000,"y":80000}] } }"#,
    );
    let out = run(&["route", file("w.json", &wall).to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        text.contains("unroutable: this gap fits 1 wires and needs 3"),
        "{text}"
    );
}

#[test]
fn a_misspelled_key_is_an_error() {
    let typo = PROBLEM.replace("\"obstacles\"", "\"obstacle\"");
    let out = run(&["route", file("typo.json", &typo).to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("unknown field"));
}

#[test]
fn cases_stay_the_same() {
    // Changing a generator would silently change the benchmark.
    let hash = |name: &str| {
        let out = run(&["case", name]);
        assert!(out.status.success());
        out.stdout.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
            (h ^ *b as u64).wrapping_mul(0x100_0000_01b3)
        })
    };
    let seen: Vec<u64> = ["random-16", "discs-05-01", "discs-20-10"]
        .map(hash)
        .to_vec();
    assert_eq!(seen, FROZEN);
}

const FROZEN: [u64; 3] = [
    15688577850945355712,
    15122289897202742188,
    1796916229088847043,
];

#[test]
fn route_uses_sides_first() {
    // The field router finds no layout for this exactly full slot; sides first does.
    let case = run(&["case", "slot-exact"]);
    let problem = file("slot.json", &String::from_utf8(case.stdout).unwrap());
    let problem = problem.to_str().unwrap();
    let out = run(&["route", problem]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let layout = file("slot-l.json", &String::from_utf8(out.stdout).unwrap());
    assert!(
        run(&["check", problem, layout.to_str().unwrap()])
            .status
            .success()
    );
}

#[test]
fn dense_20_19_can_be_solved() {
    // Some wires must turn back in x. A separate script drew this layout before any router here
    // could, which showed that the gap limits are right not to rule the case out.
    let case = run(&["case", "dense-20-19"]);
    let problem = file("d19.json", &String::from_utf8(case.stdout).unwrap());
    let layout = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/dense-20-19.layout.json"
    );
    let out = run(&["check", problem.to_str().unwrap(), layout]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = std::fs::read_to_string(layout).unwrap();
    let layout: serde_json::Value = serde_json::from_str(&text).unwrap();
    let x = |p: &serde_json::Value| p["x"].as_i64().unwrap();
    let turns_back = |w: &&serde_json::Value| {
        let points = w.as_array().unwrap();
        points.windows(2).any(|p| x(&p[1]) < x(&p[0]))
    };
    let wires = layout["wires"].as_array().unwrap();
    assert_eq!(wires.len(), 50);
    assert_eq!(wires.iter().filter(turns_back).count(), 13);
}
