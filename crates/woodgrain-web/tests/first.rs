use woodgrain_check::{Obstacle, Problem};
use woodgrain_web::{Nothing, first, first_answer, input, legal, output};

fn page(name: &str) -> Problem {
    let file = format!("{}/../../site/{name}.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap()
}

fn ask(q: &Problem) -> i32 {
    let text = serde_json::to_vec(q).unwrap();
    // SAFETY: `input` returns room for exactly this many bytes.
    unsafe { std::ptr::copy_nonoverlapping(text.as_ptr(), input(text.len()), text.len()) };
    first()
}

#[test]
fn the_page_starts_with_a_legal_first_answer() {
    for name in ["wide", "tall"] {
        let q = page(name);
        let n = ask(&q);
        assert!(n > 0, "{name}: {n}");
        assert_eq!(legal(200), 1, "{name}");
        // SAFETY: `first` has just said how long the output is.
        let out = unsafe { std::slice::from_raw_parts(output(), n as usize) };
        let (layout, above) = first_answer(&q).unwrap();
        let mut want: Vec<i32> = above.iter().map(|n| *n as i32).collect();
        for w in &layout.wires {
            want.push(w.len() as i32);
            want.extend(w.iter().flat_map(|p| [p.x as i32, p.y as i32]));
        }
        assert_eq!(out, want);
    }
}

#[test]
fn the_counts_are_the_wires_above() {
    let q = page("wide");
    let (layout, above) = first_answer(&q).unwrap();
    for (o, n) in q.obstacles.iter().zip(above) {
        let Obstacle::Circle { x, y, .. } = o else {
            panic!("only circles here")
        };
        let over = |w: &&Vec<woodgrain_check::Point>| {
            let i = w.iter().position(|p| p.x >= *x).unwrap();
            let (a, b) = (&w[i - 1], &w[i]);
            (a.y as f64) + (b.y - a.y) as f64 * (x - a.x) as f64 / ((b.x - a.x) as f64) < *y as f64
        };
        assert_eq!(layout.wires.iter().filter(over).count() as i64, n);
    }
}

#[test]
fn it_says_when_there_is_no_layout() {
    let mut q = page("wide");
    // A knot that nearly fills the chip leaves no room for fifty wires.
    q.obstacles = vec![Obstacle::Circle {
        x: 320_000,
        y: 200_000,
        r: 190_000,
    }];
    assert_eq!(first_answer(&q).unwrap_err(), Nothing::Impossible);
    assert_eq!(ask(&q), -1);
    assert_eq!(legal(200), 0);
    assert_eq!(ask(&Problem { width: 0, ..q }), -3);
}
