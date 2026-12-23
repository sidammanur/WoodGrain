mod common;
use common::*;
use woodgrain_check::*;
use woodgrain_core::*;

#[test]
fn straight_wires_stay_straight() {
    let q = bundle(100 * UM, 60 * UM, 8, 4 * UM);
    let r = must_route(&q);
    assert!((r.length - 800_000.0).abs() < 1.0, "{}", r.length);
}

#[test]
fn odd_wire_counts_around_a_centred_obstacle() {
    for n in [1, 3, 51] {
        let mut q = bundle(300 * UM, 360 * UM, n, 5 * UM);
        q.obstacles = vec![circle(150 * UM, 180 * UM, 30 * UM)];
        let r = must_route(&q);
        assert!(
            r.flat[0] == n / 2 || r.flat[0] == n / 2 + 1,
            "n {n}: {:?}",
            r.flat
        );
    }
}

#[test]
fn square_corner_with_small_clearance() {
    // s = 4, D = 1, square [0, 20]^2, moved into the middle of the domain.
    for n in [1, 8] {
        let mut q = bundle(120 * UM, 120 * UM, n, 5 * UM);
        q.obstacle_clearance = 0;
        assert_eq!(q.d(), UM);
        q.obstacles = vec![rect(50 * UM, 50 * UM, 70 * UM, 70 * UM)];
        must_route(&q);
    }
}

#[test]
fn border_clearance_larger_than_half_the_pitch() {
    let mut q = bundle(300 * UM, 160 * UM, 20, 5 * UM);
    q.edge_clearance = 9 * UM;
    assert!(q.e() > q.pitch / 2);
    q.obstacles = vec![circle(150 * UM, 80 * UM, 22 * UM)];
    let r = must_route(&q);
    let highest = r.layout.wires[0].iter().map(|p| p.y).min().unwrap();
    assert!(highest >= 10 * UM);
}

#[test]
fn offset_chips_keep_every_wire_on_its_pins() {
    // 8 wires, pitch 4, pins 12 apart, right chip offset by 36, no obstacles.
    let mut q = bundle(200 * UM, 200 * UM, 8, 12 * UM);
    for k in 0..8 {
        q.left[k] -= 18 * UM;
        q.right[k] += 18 * UM;
    }
    must_route(&q);
    // Straight lines are legal here, so also make the field do it.
    let r = must_route_by_field(&q);
    let shortest = 8.0 * 200_000f64.hypot(36_000.0);
    assert!(
        r.length < 1.001 * shortest,
        "{} against {shortest}",
        r.length
    );
}

#[test]
fn unevenly_spaced_pins() {
    let mut q = bundle(200 * UM, 120 * UM, 5, 10 * UM);
    q.left = vec![20_123, 24_123, 41_007, 60_500, 90_001];
    q.right = vec![30_000, 47_311, 51_311, 55_311, 80_777];
    must_route(&q);
}

#[test]
fn obstacles_touching_each_other_and_the_border() {
    let mut q = bundle(300 * UM, 200 * UM, 10, 5 * UM);
    q.obstacles = vec![
        circle(140 * UM, 100 * UM, 15 * UM),
        circle(170 * UM, 100 * UM, 15 * UM),
        rect(200 * UM, 0, 220 * UM, 40 * UM),
        rect(80 * UM, 160 * UM, 90 * UM, 200 * UM),
    ];
    let r = must_route(&q);
    assert_eq!(r.flat[0], r.flat[1]);
    assert_eq!((r.flat[2], r.flat[3]), (0, 10));
}

#[test]
fn obstacle_covering_a_pin_is_rejected() {
    let mut q = bundle(100 * UM, 100 * UM, 3, 5 * UM);
    q.obstacles = vec![rect(0, 45 * UM, 10 * UM, 55 * UM)];
    let e = route(&q, &Options::default()).unwrap_err();
    assert!(e.contains("covers left pin"), "{e}");
}

#[test]
fn several_obstacles_are_chosen_together() {
    let mut q = bundle(400 * UM, 260 * UM, 24, 5 * UM);
    q.obstacles = vec![
        circle(120 * UM, 90 * UM, 25 * UM),
        circle(200 * UM, 170 * UM, 25 * UM),
        circle(280 * UM, 110 * UM, 25 * UM),
        rect(190 * UM, 60 * UM, 215 * UM, 90 * UM),
    ];
    must_route(&q);
}

/// A slot between two blocks. `width` is the gap; everything else is walled off.
fn slot(n: i64, width: i64) -> Problem {
    let h = 160 * UM;
    let mut q = bundle(240 * UM, h, n, 6 * UM);
    let top = 60 * UM;
    q.obstacles = vec![
        rect(100 * UM, 0, 140 * UM, top),
        rect(100 * UM, top + width, 140 * UM, h),
    ];
    q
}

#[test]
fn a_slot_with_one_percent_to_spare_is_routed() {
    // 2 D + (n - 1) s = 40 um for 10 wires.
    let r = must_route(&slot(10, 40_400));
    assert_eq!(r.flat, vec![0, 10]);
}

#[test]
fn a_slot_that_fits_exactly_is_never_called_unroutable() {
    let q = slot(10, 40_000);
    match route(&q, &Options::default()).unwrap() {
        Outcome::Routed(r) => assert_legal(&q, &r.layout),
        Outcome::NoLayout { .. } => {}
        Outcome::Unroutable(c) => panic!("not a cut: {c}"),
    }
}

#[test]
fn a_slot_one_nanometre_too_small_is_unroutable() {
    match route(&slot(10, 39_999), &Options::default()).unwrap() {
        Outcome::Unroutable(cut) => {
            assert_eq!((cut.fits, cut.needs), (9, 10));
            assert!(
                cut.to_string()
                    .starts_with("this gap fits 9 wires and needs 10"),
                "{cut}"
            );
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_legal_case_the_ramp_rejects_is_not_called_unroutable() {
    // s = 1, D = 1, pins 2.2 apart, disc of radius 0.1 at 0.65 from the left edge, in 10 um.
    let mut q = bundle(200 * UM, 200 * UM, 2, 22 * UM);
    q.pitch = 10 * UM;
    q.obstacle_clearance = 9 * UM;
    q.obstacles = vec![circle(6_500, 100 * UM, UM)];
    let straight = Layout {
        wires: (0..2)
            .map(|k| {
                vec![
                    Point { x: 0, y: q.left[k] },
                    Point {
                        x: q.width,
                        y: q.right[k],
                    },
                ]
            })
            .collect(),
    };
    assert_eq!(check(&q, &straight), Ok(()));
    must_route(&q);
    let field = Options {
        try_straight: false,
        ..Options::default()
    };
    assert!(matches!(
        route(&q, &field).unwrap(),
        Outcome::NoLayout { .. }
    ));
}

#[test]
fn the_solver_stops_on_a_measured_gap() {
    let mut q = bundle(200 * UM, 160 * UM, 10, 5 * UM);
    q.obstacles = vec![circle(100 * UM, 80 * UM, 20 * UM)];
    let r = must_route(&q);
    let solve = r.solve.expect("the obstacle blocks straight lines");
    assert!(solve.converged);
    assert!(
        solve.relative_gap <= Options::default().gap_tolerance,
        "{solve:?}"
    );
    assert!(
        solve.relative_gap >= -1e-9,
        "the lower bound is above the optimum: {solve:?}"
    );
}

#[test]
fn sharp_corners_in_tight_surroundings() {
    // Taken from random-03 in the benchmark, where mesh error at the corners once made every
    // attempt illegal.
    let p = |x: i64, y: i64| Point {
        x: x * UM,
        y: y * UM,
    };
    let mut q = bundle(260 * UM, 200 * UM, 27, 5 * UM);
    q.obstacles = vec![
        Obstacle::Polygon {
            points: vec![p(87, 78), p(100, 52), p(113, 71)],
        },
        Obstacle::Polygon {
            points: vec![p(147, 84), p(164, 50), p(181, 75)],
        },
        circle(105 * UM, 84 * UM, 24 * UM),
    ];
    must_route(&q);
}
