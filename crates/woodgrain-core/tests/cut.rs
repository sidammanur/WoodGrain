mod common;
use common::*;
use woodgrain_core::*;

/// A block with a gap above that fits exactly `a` wires and one below that fits exactly `b`.
/// D = E = 2 um, so a gap for n wires is 4 + 4 (n - 1) = 4 n um.
fn two_gaps(n: i64, a: i64, b: i64) -> woodgrain_check::Problem {
    let h = 200 * UM;
    let mut q = bundle(300 * UM, h, n, 5 * UM);
    q.obstacles = vec![rect(130 * UM, 4 * a * UM, 170 * UM, h - 4 * b * UM)];
    q
}

#[test]
fn gaps_that_fit_exactly_are_not_a_cut() {
    assert_eq!(find_cut(&two_gaps(20, 12, 8)), None);
    assert_eq!(find_cut(&two_gaps(1, 1, 0)), None);
}

#[test]
fn a_gap_one_nanometre_too_small_is_a_cut() {
    let mut q = two_gaps(20, 12, 8);
    q.obstacles = vec![rect(130 * UM, 48 * UM - 1, 170 * UM, 168 * UM)];
    let cut = find_cut(&q).expect("19 wires fit, 20 are needed");
    assert_eq!((cut.fits, cut.needs), (19, 20));
    assert_eq!(
        cut.to_string(),
        "these gaps fit 19 wires and need 20: top edge to obstacle 0 fits 11, obstacle 0 to bottom edge fits 8"
    );
}

#[test]
fn a_wall_from_edge_to_edge_is_a_cut() {
    let mut q = bundle(300 * UM, 100 * UM, 3, 5 * UM);
    q.obstacles = vec![rect(100 * UM, 0, 110 * UM, 100 * UM)];
    let cut = find_cut(&q).unwrap();
    assert_eq!((cut.fits, cut.needs), (0, 3));
}

#[test]
fn touching_obstacles_leave_no_gap_between_them() {
    let mut q = bundle(300 * UM, 100 * UM, 3, 5 * UM);
    q.obstacles = vec![
        rect(100 * UM, 0, 110 * UM, 50 * UM),
        rect(110 * UM, 50 * UM, 120 * UM, 100 * UM),
    ];
    let cut = find_cut(&q).unwrap();
    assert_eq!((cut.fits, cut.needs), (0, 3));
}

#[test]
fn gaps_are_judged_together() {
    // Three obstacles in a column: gaps of 1, 1, 1 and 1 wires, 5 needed.
    let mut q = bundle(300 * UM, 100 * UM, 5, 5 * UM);
    q.obstacles = vec![
        rect(100 * UM, 4 * UM, 110 * UM, 30 * UM),
        rect(100 * UM, 34 * UM, 110 * UM, 60 * UM),
        rect(100 * UM, 64 * UM, 110 * UM, 96 * UM),
    ];
    let cut = find_cut(&q).unwrap();
    assert_eq!((cut.fits, cut.needs), (4, 5));
    let mut four = bundle(300 * UM, 100 * UM, 4, 5 * UM);
    four.obstacles = q.obstacles;
    assert_eq!(find_cut(&four), None);
}

#[test]
fn pins_squeezed_diagonally_are_a_cut() {
    // 10 wires at pitch 4 must climb 60 um within 10 um.
    let mut q = bundle(10 * UM, 200 * UM, 10, 4 * UM);
    q.right.iter_mut().for_each(|y| *y += 60 * UM);
    assert!(find_cut(&q).is_some());
}

#[test]
fn clearance_smaller_than_half_the_pitch_is_counted_exactly() {
    // D = E = 1 um and s = 4 um: one wire needs a gap of 2 um, which the field cannot use.
    let mut q = bundle(300 * UM, 100 * UM, 1, 5 * UM);
    q.obstacle_clearance = 0;
    q.edge_clearance = 0;
    q.obstacles = vec![rect(100 * UM, 2 * UM, 110 * UM, 100 * UM)];
    assert_eq!(find_cut(&q), None);
    q.obstacles = vec![rect(100 * UM, 2 * UM - 1, 110 * UM, 100 * UM)];
    assert!(find_cut(&q).is_some());
}

#[test]
fn a_pin_sealed_in_by_obstacles_is_a_cut() {
    // The upper box touches the left edge between the pins, and the other box closes the way
    // round it. The pins alone show nothing wrong.
    let mut q = bundle(80 * UM, 80 * UM, 2, 56 * UM);
    q.obstacles = vec![
        rect(0, 36 * UM, 32 * UM, 44 * UM),
        rect(34 * UM, 20 * UM, 40 * UM, 80 * UM),
    ];
    let cut = find_cut(&q).expect("left pin 1 is sealed in");
    assert!(cut.to_string().contains("left edge"), "{cut}");
}

#[test]
fn facing_edges_too_close_together_are_a_cut() {
    // Both wires must cross the line y = 28, which is only 2 um long.
    let mut q = bundle(2 * UM, 64 * UM, 2, 8 * UM);
    q.left = vec![40 * UM, 48 * UM];
    q.right = vec![8 * UM, 16 * UM];
    let cut = find_cut(&q).unwrap();
    assert_eq!((cut.fits, cut.needs), (1, 2), "{cut}");
}
