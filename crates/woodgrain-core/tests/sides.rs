mod common;
use common::*;
use woodgrain_check::*;
use woodgrain_core::*;

fn must_route_by_sides(q: &Problem) -> RoutedSides {
    match route_sides(q).expect("valid input") {
        SidesOutcome::Routed(r) => {
            assert_legal(q, &r.layout);
            assert!((length(&r.layout) - r.length).abs() < 1e-6);
            r
        }
        other => panic!("expected a layout, got {other:?}"),
    }
}

/// Ten wires through a slot of the given width.
fn slot(width: i64) -> Problem {
    let mut q = bundle(240 * UM, 160 * UM, 10, 6 * UM);
    q.obstacles = vec![
        rect(100 * UM, 0, 140 * UM, 60 * UM),
        rect(100 * UM, 60 * UM + width, 140 * UM, 160 * UM),
    ];
    q
}

#[test]
fn a_full_slot_is_routed_and_one_nanometre_less_is_impossible() {
    assert_eq!(must_route_by_sides(&slot(40_000)).above, vec![0, 10]);
    match route_sides(&slot(39_999)).unwrap() {
        SidesOutcome::Unroutable(cut) => assert_eq!((cut.fits, cut.needs), (9, 10)),
        other => panic!("{other:?}"),
    }
}

#[test]
fn clearance_below_half_the_pitch_is_used_in_full() {
    let mut q = slot(39_000);
    q.obstacle_clearance = 0;
    must_route_by_sides(&q);
}

#[test]
fn no_obstacles_gives_straight_lines() {
    let mut q = bundle(200 * UM, 200 * UM, 8, 12 * UM);
    q.right.iter_mut().for_each(|y| *y += 36 * UM);
    let r = must_route_by_sides(&q);
    let exact = 8.0 * 200_000f64.hypot(36_000.0);
    assert!((r.length - exact).abs() < 1.0);
}

#[test]
fn the_ramp_does_not_hide_a_legal_layout() {
    // s = D = 4, pins 8.8 apart, a small disc between them near the edge. Straight lines are
    // legal, but no whole number fits under the ramp.
    let mut q = bundle(60 * UM, 40 * UM, 2, 8_800);
    q.obstacle_clearance = 3 * UM;
    q.obstacles = vec![circle(2_600, 20 * UM, 400)];
    assert!(!ramp_allows_some_sides(&q));
    must_route_by_sides(&q);
}

#[test]
fn obstacles_that_must_move_together_do() {
    // Two touching discs share a height, so changing one alone is never feasible.
    let mut q = bundle(300 * UM, 200 * UM, 20, 5 * UM);
    q.obstacles = vec![
        circle(140 * UM, 60 * UM, 20 * UM),
        circle(180 * UM, 60 * UM, 20 * UM),
    ];
    let r = must_route_by_sides(&q);
    assert_eq!(r.above[0], r.above[1]);
}

/// The wire has to pass below the disc, and the only way there is straight down the chip edge,
/// through a gap with nothing to spare.
#[test]
fn a_wire_runs_straight_down_the_chip_edge_through_a_full_gap() {
    let mut q = Problem {
        width: 40_000,
        height: 30_000,
        pitch: 4_000,
        wire_width: 2_000,
        obstacle_clearance: 2_000,
        edge_clearance: 1_000,
        left: vec![2_000],
        right: vec![14_000],
        obstacles: vec![Obstacle::Circle {
            x: 8_000,
            y: 6_000,
            r: 5_000,
        }],
    };
    let r = must_route_by_sides(&q);
    assert_eq!(r.above, vec![0]);
    assert!(route_rubber(&q).is_some());

    // One nanometre less and there is no way through.
    q.obstacle_clearance += 1;
    assert!(matches!(
        route_sides(&q),
        Ok(SidesOutcome::Unroutable(_)) | Err(_)
    ));
}

/// Two obstacles leave exactly room for one wire between them, side by side, so the wire has to
/// run vertically in the middle of the chip.
#[test]
fn a_wire_runs_vertically_between_two_obstacles() {
    let tri = [(3_000, 17_000), (8_000, 7_000), (13_000, 12_000)];
    let q = Problem {
        width: 42_000,
        height: 26_000,
        pitch: 4_000,
        wire_width: 2_000,
        obstacle_clearance: 2_000,
        edge_clearance: 1_000,
        left: vec![14_000, 19_000],
        right: vec![11_000, 20_000],
        obstacles: vec![
            Obstacle::Polygon {
                points: tri.map(|(x, y)| Point { x, y }).to_vec(),
            },
            rect(19_000, 1_000, 31_000, 13_000),
            Obstacle::Circle {
                x: 33_000,
                y: 6_000,
                r: 6_000,
            },
        ],
    };
    must_route_by_sides(&q);
}

#[test]
fn the_rubber_band_can_use_the_same_impossibility_test() {
    let impossible = slot(39_999);
    assert!(route_rubber(&impossible).is_none());
    assert!(route_rubber_after_cut(&impossible).is_err());
    let full = slot(40_000);
    let with = route_rubber_after_cut(&full).unwrap().unwrap();
    assert_eq!(with.layout, route_rubber(&full).unwrap().layout);
}

/// Two hooked walls. Every wire must go right under the first hook, back to the left between
/// the hooks, and right again over the second.
fn hooks(wires: i64) -> Problem {
    let wall = |points: &[(i64, i64)]| Obstacle::Polygon {
        points: points
            .iter()
            .map(|&(x, y)| Point {
                x: x * UM,
                y: y * UM,
            })
            .collect(),
    };
    let mut q = bundle(200 * UM, 160 * UM, wires, 6 * UM);
    q.obstacle_clearance = 2 * UM;
    q.obstacles = vec![
        wall(&[(50, 0), (60, 0), (60, 80), (120, 80), (120, 90), (50, 90)]),
        wall(&[
            (76, 56),
            (146, 56),
            (146, 160),
            (136, 160),
            (136, 66),
            (76, 66),
        ]),
    ];
    q
}

fn turns_back(layout: &Layout) -> bool {
    layout
        .wires
        .iter()
        .all(|w| w.windows(2).any(|p| p[1].x < p[0].x))
}

#[test]
fn sides_first_draws_wires_that_must_turn_back() {
    for wires in [1, 3] {
        let q = hooks(wires);
        assert!(find_cut(&q).is_none());
        let r = must_route_by_sides(&q);
        assert_eq!(r.above, vec![0, wires]);
        assert!(turns_back(&r.layout));
    }
}

#[test]
fn the_rubber_band_draws_wires_that_must_turn_back() {
    let q = hooks(3);
    let r = route_rubber(&q).expect("a layout exists");
    assert_legal(&q, &r.layout);
    assert!(turns_back(&r.layout));
}
