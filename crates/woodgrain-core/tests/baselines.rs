mod common;
use common::*;
use woodgrain_check::*;
use woodgrain_core::*;

fn sample() -> Vec<Problem> {
    let mut disc = bundle(200 * UM, 160 * UM, 11, 6 * UM);
    disc.obstacles = vec![circle(100 * UM, 80 * UM, 20 * UM)];
    let mut block = bundle(200 * UM, 160 * UM, 11, 6 * UM);
    block.obstacles = vec![rect(80 * UM, 60 * UM, 120 * UM, 110 * UM)];
    let mut offset = bundle(200 * UM, 200 * UM, 8, 12 * UM);
    offset.left.iter_mut().for_each(|y| *y -= 18 * UM);
    offset.right.iter_mut().for_each(|y| *y += 18 * UM);
    let mut two = bundle(240 * UM, 200 * UM, 11, 6 * UM);
    two.obstacles = vec![
        circle(80 * UM, 80 * UM, 20 * UM),
        circle(160 * UM, 120 * UM, 20 * UM),
    ];
    vec![disc, block, offset, two]
}

#[test]
fn the_45_degree_router_returns_legal_layouts() {
    for q in sample() {
        let r = route_45(&q).unwrap();
        assert_eq!(r.completed, q.left.len());
        let layout = r.layout.unwrap();
        assert_legal(&q, &layout);
        for w in layout.wires.iter().flat_map(|w| w.windows(2)) {
            let (dx, dy) = ((w[1].x - w[0].x).abs(), (w[1].y - w[0].y).abs());
            assert!(
                dx == 0 || dy == 0 || dx == dy,
                "not a multiple of 45 degrees: {w:?}"
            );
        }
    }
}

#[test]
fn a_single_45_degree_wire_is_as_short_as_possible() {
    let mut q = bundle(100 * UM, 100 * UM, 1, 5 * UM);
    q.right[0] += 30 * UM;
    let r = route_45(&q).unwrap();
    let best = 70_000.0 + 30_000.0 * 2f64.sqrt();
    assert!((r.length - best).abs() < 1.0, "{} against {best}", r.length);
}

#[test]
fn the_45_degree_router_says_when_pins_are_off_its_grid() {
    let mut q = bundle(100 * UM, 100 * UM, 2, 5 * UM);
    q.left[0] += 1;
    assert!(route_45(&q).unwrap_err().to_string().contains("grid"));
}

#[test]
fn net_order_changes_how_many_wires_the_first_pass_finishes() {
    // The prototype's case C on a smaller scale: a tall block with tight gaps.
    let mut q = bundle(300 * UM, 200 * UM, 25, 5 * UM);
    q.obstacles = vec![rect(130 * UM, 60 * UM, 170 * UM, 140 * UM)];
    let r = route_45(&q).unwrap();
    let (min, max) = r.first_pass;
    assert!(min < max, "{:?}", r.first_pass);
}

#[test]
fn the_rubber_band_router_returns_legal_layouts() {
    for q in sample() {
        let r = route_rubber(&q).expect("a layout");
        assert_legal(&q, &r.layout);
    }
}

#[test]
fn one_rubber_band_around_a_disc_has_the_known_length() {
    let mut q = bundle(200 * UM, 200 * UM, 1, 5 * UM);
    q.obstacles = vec![circle(100 * UM, 100 * UM, 38 * UM)];
    let r = route_rubber(&q).unwrap();
    // Two tangents to a circle of radius 40 at distance 100, and the arc between them.
    let (d, radius) = (100_000.0f64, 40_000.0f64);
    let exact = 2.0 * (d * d - radius * radius).sqrt() + 2.0 * radius * (radius / d).asin();
    assert!(
        r.length >= exact - 1.0,
        "{} is shorter than {exact}",
        r.length
    );
    assert!(r.length < exact * 1.001, "{} against {exact}", r.length);
}

#[test]
fn rubber_bands_fit_an_exact_gap_and_not_one_nanometre_less() {
    let slot = |width: i64| {
        let mut q = bundle(240 * UM, 160 * UM, 10, 6 * UM);
        q.obstacles = vec![
            rect(100 * UM, 0, 140 * UM, 60 * UM),
            rect(100 * UM, 60 * UM + width, 140 * UM, 160 * UM),
        ];
        q
    };
    assert_legal(
        &slot(40_010),
        &route_rubber(&slot(40_010)).expect("10 nm to spare").layout,
    );
    assert!(route_rubber(&slot(39_999)).is_none());
}

#[test]
fn rubber_bands_handle_pins_exactly_one_pitch_apart() {
    // uneven-pins from the benchmark. Rounding needs a margin, which must not close the pins.
    let mut q = bundle(200 * UM, 120 * UM, 5, 10 * UM);
    q.left = [20, 24, 41, 60, 90].map(|y| y * UM).to_vec();
    q.right = [30, 47, 51, 55, 80].map(|y| y * UM).to_vec();
    q.obstacles = vec![circle(100 * UM, 60 * UM, 10 * UM)];
    assert_legal(&q, &route_rubber(&q).expect("a layout").layout);
}

#[test]
fn rubber_bands_change_two_obstacles_at_once_when_needed() {
    // random-11 from the benchmark. No single change of side leads to a layout.
    let triangle = |v: [(i64, i64); 3]| Obstacle::Polygon {
        points: v
            .map(|(x, y)| Point {
                x: x * UM,
                y: y * UM,
            })
            .to_vec(),
    };
    let mut q = bundle(380 * UM, 220 * UM, 11, 6 * UM);
    q.left = (0..11).map(|k| (90 + 6 * k) * UM).collect();
    q.right = (0..11).map(|k| (70 + 6 * k) * UM).collect();
    q.obstacles = vec![
        triangle([(177, 150), (201, 102), (225, 138)]),
        circle(73 * UM, 152 * UM, 16 * UM),
        triangle([(193, 196), (216, 150), (239, 184)]),
        circle(68 * UM, 117 * UM, 12 * UM),
    ];
    assert_legal(&q, &route_rubber(&q).expect("a layout").layout);
}

#[test]
fn a_problem_too_large_for_memory_is_an_error() {
    let side = 1_000_000 * UM;
    let mut q = bundle(side, side, 1, UM);
    (q.pitch, q.wire_width) = (1000, 500);
    q.obstacles = vec![circle(side / 2, side / 2, 1000 * UM)];
    assert!(
        route(&q, &Options::default())
            .unwrap_err()
            .contains("too large")
    );
    assert!(route_45(&q).unwrap_err().to_string().contains("too large"));
}

#[test]
fn rubber_bands_turn_around_a_pin_exactly_one_pitch_away() {
    // The last wire leaves its pin and turns at once around the pin above it.
    let mut q = bundle(44 * UM, 28 * UM, 3, 4 * UM);
    q.left = [6, 18, 22].map(|y| y * UM).to_vec();
    q.right = [7, 18, 23].map(|y| y * UM).to_vec();
    q.obstacles = vec![circle(28 * UM, 20 * UM, 7 * UM)];
    assert_legal(&q, &route_rubber(&q).expect("a layout").layout);
}

#[test]
fn rubber_bands_pass_a_disc_in_a_gap_that_is_exactly_full() {
    // Two wires fit above the disc with nothing to spare: 8 um = E + D + s.
    let mut q = bundle(50 * UM, 31 * UM, 4, 4 * UM);
    q.left = [10, 14, 24, 29].map(|y| y * UM).to_vec();
    q.right = [13, 17, 25, 29].map(|y| y * UM).to_vec();
    q.obstacles = vec![circle(33 * UM, 15 * UM, 7 * UM)];
    assert_legal(&q, &route_rubber(&q).expect("a layout").layout);
}

#[test]
fn random_orders_repeat_and_never_finish_more_than_every_wire() {
    let q = bundle(200 * UM, 120 * UM, 5, 6 * UM);
    let a = first_passes_45(&q, 12).unwrap();
    assert_eq!(a.len(), 12);
    assert_eq!(a, first_passes_45(&q, 12).unwrap());
    assert!(a.iter().all(|&done| done == 5), "{a:?}");
}
