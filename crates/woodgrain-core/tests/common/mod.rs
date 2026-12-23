#![allow(dead_code)]
use woodgrain_check::*;
use woodgrain_core::*;

/// Micrometres to nanometres.
pub const UM: i64 = 1_000;

/// Pitch 4 um, D = E = 2 um unless changed.
pub fn bundle(w: i64, h: i64, n: i64, pin_pitch: i64) -> Problem {
    let top = (h - (n - 1) * pin_pitch) / 2;
    let pins: Vec<i64> = (0..n).map(|k| top + k * pin_pitch).collect();
    Problem {
        width: w,
        height: h,
        pitch: 4 * UM,
        wire_width: 2 * UM,
        obstacle_clearance: UM,
        edge_clearance: UM,
        left: pins.clone(),
        right: pins,
        obstacles: vec![],
    }
}

pub fn circle(x: i64, y: i64, r: i64) -> Obstacle {
    Obstacle::Circle { x, y, r }
}

pub fn rect(x0: i64, y0: i64, x1: i64, y1: i64) -> Obstacle {
    let p = |x, y| Point { x, y };
    Obstacle::Polygon {
        points: vec![p(x0, y0), p(x1, y0), p(x1, y1), p(x0, y1)],
    }
}

/// Runs the exact checker, and checks the pins a second time without it.
pub fn assert_legal(q: &Problem, layout: &Layout) {
    assert_eq!(check(q, layout), Ok(()));
    assert_eq!(layout.wires.len(), q.left.len());
    for (k, w) in layout.wires.iter().enumerate() {
        assert_eq!((w[0].x, w[0].y), (0, q.left[k]), "wire {k} start");
        let end = w[w.len() - 1];
        assert_eq!((end.x, end.y), (q.width, q.right[k]), "wire {k} end");
    }
}

pub fn must_route(q: &Problem) -> Routed {
    must_route_with(q, &Options::default())
}

/// Skips the straight-line shortcut.
pub fn must_route_by_field(q: &Problem) -> Routed {
    must_route_with(
        q,
        &Options {
            try_straight: false,
            ..Options::default()
        },
    )
}

fn must_route_with(q: &Problem, options: &Options) -> Routed {
    match route(q, options).expect("valid input") {
        Outcome::Routed(r) => {
            assert_legal(q, &r.layout);
            r
        }
        other => panic!("expected a layout, got {other:?}"),
    }
}
