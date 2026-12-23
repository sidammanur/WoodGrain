use woodgrain_check::*;

fn p(x: i64, y: i64) -> Point {
    Point { x, y }
}

/// Two straight wires, pitch 4000, obstacle clearance D = 2000, edge clearance E = 2000.
fn problem() -> Problem {
    Problem {
        width: 100_000,
        height: 40_000,
        pitch: 4_000,
        wire_width: 2_000,
        obstacle_clearance: 1_000,
        edge_clearance: 1_000,
        left: vec![10_000, 14_000],
        right: vec![10_000, 14_000],
        obstacles: vec![],
    }
}

fn straight() -> Layout {
    Layout {
        wires: vec![
            vec![p(0, 10_000), p(100_000, 10_000)],
            vec![p(0, 14_000), p(100_000, 14_000)],
        ],
    }
}

fn square(a: i64, b: i64) -> Obstacle {
    Obstacle::Polygon {
        points: vec![p(a, a), p(b, a), p(b, b), p(a, b)],
    }
}

#[test]
fn accepts_wires_exactly_one_pitch_apart() {
    assert_eq!(check(&problem(), &straight()), Ok(()));
}

#[test]
fn rejects_wires_one_nanometre_too_close() {
    let mut l = straight();
    l.wires[0] = vec![p(0, 10_000), p(50_000, 10_001), p(100_000, 10_000)];
    assert!(matches!(
        check(&problem(), &l),
        Err(Violation::WireSpacing { a: 0, b: 1, .. })
    ));
}

#[test]
fn rejects_crossing_wires_whose_vertices_are_far_apart() {
    let mut q = problem();
    q.left = vec![10_000, 30_000];
    q.right = vec![10_000, 30_000];
    let l = Layout {
        wires: vec![
            vec![p(0, 10_000), p(100_000, 10_000)],
            vec![
                p(0, 30_000),
                p(40_000, 30_000),
                p(50_000, 3_000),
                p(60_000, 30_000),
                p(100_000, 30_000),
            ],
        ],
    };
    assert!(check(&q, &l).is_err());
}

#[test]
fn every_wire_must_start_and_end_on_its_own_pins() {
    let q = problem();
    let mut l = straight();
    l.wires[1][0] = p(0, 14_001);
    assert_eq!(check(&q, &l), Err(Violation::WrongPin { wire: 1 }));
    let mut l = straight();
    l.wires[0][1] = p(99_999, 10_000);
    assert_eq!(check(&q, &l), Err(Violation::WrongPin { wire: 0 }));
    let mut l = straight();
    l.wires.swap(0, 1);
    assert_eq!(check(&q, &l), Err(Violation::WrongPin { wire: 0 }));
    let mut l = straight();
    l.wires.pop();
    assert_eq!(
        check(&q, &l),
        Err(Violation::WireCount {
            expected: 2,
            found: 1
        })
    );
    let mut l = straight();
    l.wires[0].pop();
    assert_eq!(check(&q, &l), Err(Violation::TooShort { wire: 0 }));
}

#[test]
fn circle_clearance_is_exact() {
    let mut q = problem();
    let circle = |r| {
        vec![Obstacle::Circle {
            x: 50_000,
            y: 20_000,
            r,
        }]
    };
    q.obstacles = circle(4_000); // 14_000 + 2_000 + 4_000 = 20_000
    assert_eq!(check(&q, &straight()), Ok(()));
    q.obstacles = circle(4_001);
    assert_eq!(
        check(&q, &straight()),
        Err(Violation::ObstacleClearance {
            wire: 1,
            obstacle: 0
        })
    );
}

#[test]
fn polygon_clearance_is_exact_and_covers_the_inside() {
    let mut q = problem();
    q.obstacles = vec![square(16_000, 30_000)];
    assert_eq!(check(&q, &straight()), Ok(()));
    q.obstacles = vec![square(15_999, 30_000)];
    assert_eq!(
        check(&q, &straight()),
        Err(Violation::ObstacleClearance {
            wire: 1,
            obstacle: 0
        })
    );
    // A short wire segment far from every edge, but inside the polygon.
    assert!(!segment_clears(
        p(50_000, 50_000),
        p(50_100, 50_000),
        &square(0, 100_000),
        2_000
    ));
}

#[test]
fn square_corner_counterexample_to_shrinking() {
    // s = 4, D = 1, square [0, 20]^2 in micrometres. The contour through (-0.414, -0.414)
    // is 0.586 from the corner, so it must be rejected.
    let sq = square(0, 20_000);
    assert!(!segment_clears(
        p(-2_414, 1_586),
        p(1_586, -2_414),
        &sq,
        1_000
    ));
    assert!(segment_clears(
        p(-2_415, 1_000),
        p(1_000, -2_415),
        &sq,
        1_000
    ));
}

#[test]
fn edge_clearance_is_exact() {
    let mut q = problem();
    q.edge_clearance = 9_000; // E = 10_000, larger than s / 2
    assert_eq!(check(&q, &straight()), Ok(()));
    let mut l = straight();
    l.wires[0].insert(1, p(50_000, 9_999));
    assert_eq!(check(&q, &l), Err(Violation::EdgeClearance { wire: 0 }));
    let mut l = straight();
    l.wires[0].insert(1, p(-1, 10_000));
    assert_eq!(check(&q, &l), Err(Violation::EdgeClearance { wire: 0 }));
}

#[test]
fn bends_must_be_obtuse() {
    let q = problem();
    let mut l = straight();
    l.wires[0] = vec![
        p(0, 10_000),
        p(50_000, 10_000),
        p(50_000, 5_000),
        p(100_000, 10_000),
    ];
    assert_eq!(
        check(&q, &l),
        Err(Violation::SharpBend { wire: 0, vertex: 1 })
    );
    let mut l = straight();
    l.wires[0].insert(1, p(0, 10_000));
    assert_eq!(
        check(&q, &l),
        Err(Violation::RepeatedPoint { wire: 0, vertex: 1 })
    );
}

#[test]
fn a_wire_may_not_cross_itself() {
    let mut q = problem();
    q.left = vec![10_000];
    q.right = vec![10_000];
    // A loop made only of obtuse bends.
    let l = Layout {
        wires: vec![vec![
            p(0, 10_000),
            p(50_000, 10_000),
            p(60_000, 16_000),
            p(60_000, 24_000),
            p(50_000, 30_000),
            p(40_000, 24_000),
            p(40_000, 16_000),
            p(46_000, 6_000),
            p(60_000, 4_000),
            p(100_000, 10_000),
        ]],
    };
    assert_eq!(check(&q, &l), Err(Violation::SelfCrossing { wire: 0 }));
}

#[test]
fn odd_wire_width_rounds_the_clearance_up() {
    let mut q = problem();
    q.wire_width = 2_001;
    assert_eq!(q.d(), 2_001);
    assert_eq!(q.e(), 2_001);
}

#[test]
fn bad_input_is_rejected_with_a_clear_message() {
    let msg = |f: &dyn Fn(&mut Problem)| {
        let mut q = problem();
        f(&mut q);
        q.validate().unwrap_err()
    };
    assert!(problem().validate().is_ok());
    assert_eq!(
        msg(&|q| q.left[1] = 13_999),
        "left pins 0 and 1 are 3999 nm apart, but the pitch is 4000 nm"
    );
    assert_eq!(
        msg(&|q| q.right[1] = 10_000),
        "right pins 0 and 1 are 0 nm apart, but the pitch is 4000 nm"
    );
    assert_eq!(
        msg(&|q| {
            q.right.pop();
        }),
        "there are 2 left pins but 1 right pins"
    );
    assert!(
        msg(&|q| {
            q.left = vec![];
            q.right = vec![];
        })
        .contains("no pins")
    );
    assert!(
        msg(&|q| q.left[0] = 1_999).contains("left pin 0 is too close to the top or bottom edge")
    );
    assert!(msg(&|q| q.pitch = 0).contains("pitch"));
    assert!(msg(&|q| q.width = MAX_COORD + 1).contains("too large"));
    assert!(
        msg(&|q| q.obstacles = vec![Obstacle::Circle {
            x: 1_000,
            y: 12_000,
            r: 1_000
        }])
        .contains("obstacle 0")
    );
    assert!(
        msg(&|q| q.obstacles = vec![Obstacle::Circle {
            x: 50_000,
            y: 0,
            r: 1_000
        }])
        .contains("inside the domain")
    );
    assert!(
        msg(&|q| q.obstacles = vec![Obstacle::Polygon {
            points: vec![p(1, 1), p(2, 2)]
        }])
        .contains("three")
    );
    let bow = vec![
        p(20_000, 20_000),
        p(30_000, 30_000),
        p(30_000, 20_000),
        p(20_000, 30_000),
    ];
    assert!(
        msg(&|q| q.obstacles = vec![Obstacle::Polygon {
            points: bow.clone()
        }])
        .contains("crosses itself")
    );
    let flat = vec![p(20_000, 20_000), p(30_000, 20_000), p(25_000, 20_000)];
    assert!(
        msg(&|q| q.obstacles = vec![Obstacle::Polygon {
            points: flat.clone()
        }])
        .contains("folds back")
    );
}

#[test]
fn an_obstacle_covering_a_pin_is_named() {
    let mut q = problem();
    q.obstacles = vec![Obstacle::Circle {
        x: 5_000,
        y: 14_000,
        r: 3_001,
    }];
    assert_eq!(
        q.validate().unwrap_err(),
        "obstacle 0 covers left pin 1 or is within 2000 nm of it"
    );
}

#[test]
fn largest_coordinates_do_not_overflow() {
    let m = MAX_COORD;
    assert!(segments_apart(p(0, 0), p(m, m), p(0, m), p(0, m - 1), 1));
    assert!(segments_apart(p(0, 0), p(m, 0), p(0, m), p(m, m), m));
    assert!(!segments_apart(p(0, 0), p(m, 1), p(0, m), p(m, m), m));
}

#[test]
fn gap_test_is_exact_to_the_nanometre() {
    let c = |x, r| Obstacle::Circle { x, y: 50_000, r };
    assert!(gap_at_least(&c(20_000, 5_000), &c(50_000, 5_000), 20_000));
    assert!(!gap_at_least(&c(20_000, 5_000), &c(50_000, 5_000), 20_001));
    let sq = square(40_000, 60_000);
    assert!(gap_at_least(&c(20_000, 5_000), &sq, 15_000));
    assert!(!gap_at_least(&c(20_000, 5_000), &sq, 15_001));
    assert!(!gap_at_least(&c(50_000, 10), &sq, 1)); // inside
    assert!(gap_at_least(&square(0, 30_000), &square(30_000, 60_000), 0)); // corners touch
    assert!(!gap_at_least(
        &square(0, 30_000),
        &square(30_000, 60_000),
        1
    ));
    assert!(!gap_at_least(&square(10, 20), &square(0, 60_000), 1)); // nested
}
