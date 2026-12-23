//! The benchmark cases. Units are micrometres here and nanometres in the problems.
//! The random cases use fixed seeds and none has been left out.

use woodgrain_check::{Obstacle, Point, Problem};

pub struct Case {
    pub name: String,
    pub problem: Problem,
}

const UM: i64 = 1_000;

/// Pitch 4, wires 2 wide, clearances 1 (so D = E = 2). Pins centred vertically.
fn bundle(w: i64, h: i64, n: i64, pin_pitch: i64) -> Problem {
    let top = (h - (n - 1) * pin_pitch) * UM / 2;
    let pins: Vec<i64> = (0..n).map(|k| top + k * pin_pitch * UM).collect();
    Problem {
        width: w * UM,
        height: h * UM,
        pitch: 4 * UM,
        wire_width: 2 * UM,
        obstacle_clearance: UM,
        edge_clearance: UM,
        left: pins.clone(),
        right: pins,
        obstacles: vec![],
    }
}

fn circle(x: i64, y: i64, r: i64) -> Obstacle {
    Obstacle::Circle {
        x: x * UM,
        y: y * UM,
        r: r * UM,
    }
}

fn polygon(points: &[(i64, i64)]) -> Obstacle {
    Obstacle::Polygon {
        points: points
            .iter()
            .map(|p| Point {
                x: p.0 * UM,
                y: p.1 * UM,
            })
            .collect(),
    }
}

fn rect(x0: i64, y0: i64, x1: i64, y1: i64) -> Obstacle {
    polygon(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)])
}

fn offset(mut q: Problem, by: i64) -> Problem {
    q.left.iter_mut().for_each(|y| *y -= by * UM / 2);
    q.right.iter_mut().for_each(|y| *y += by * UM / 2);
    q
}

fn with(mut q: Problem, obstacles: Vec<Obstacle>) -> Problem {
    q.obstacles = obstacles;
    q
}

/// Ten wires through a slot of the given width in nanometres.
fn slot(width: i64) -> Problem {
    let mut q = with(
        bundle(240, 160, 10, 6),
        vec![rect(100, 0, 140, 60), rect(100, 100, 140, 160)],
    );
    if let Obstacle::Polygon { points } = &mut q.obstacles[1] {
        points[0].y = 60 * UM + width;
        points[1].y = 60 * UM + width;
    }
    q
}

/// Twenty wires past a block with room for twelve above and eight below, less `short` nm.
fn split(short: i64) -> Problem {
    let mut q = with(bundle(300, 200, 20, 5), vec![rect(130, 48, 170, 168)]);
    if let Obstacle::Polygon { points } = &mut q.obstacles[0] {
        points[0].y -= short;
        points[1].y -= short;
    }
    q
}

pub struct Random(u64);

impl Random {
    /// A whole number from `lo` to `hi`, both included.
    pub fn new(seed: u64) -> Self {
        Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15))
    }

    pub fn pick(&mut self, lo: i64, hi: i64) -> i64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        lo + (self.0 >> 11) as i64 % (hi - lo + 1)
    }
}

fn random(seed: u64) -> Problem {
    let mut r = Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let (w, h) = (20 * r.pick(12, 20), 20 * r.pick(10, 14));
    let pin_pitch = r.pick(5, 7);
    let n = r.pick(8, (h - 60) / pin_pitch);
    // An even total, so pins land on whole micrometres.
    let n = if (h - (n - 1) * pin_pitch) % 2 == 0 {
        n
    } else {
        n - 1
    };
    let mut q = bundle(w, h, n, pin_pitch);
    let slack = (q.left[0] / UM - 4).min(30) / 2;
    q = offset(q, 2 * r.pick(-slack, slack));
    for _ in 0..r.pick(1, 5) {
        let size = r.pick(4, h / 9);
        let (x, y) = (r.pick(60, w - 60), r.pick(size + 1, h - size - 1));
        q.obstacles.push(match r.pick(0, 2) {
            0 => circle(x, y, size),
            1 => rect(x - size / 2, y - size, x + size / 2, y + size),
            _ => polygon(&[
                (x - size, y + size),
                (x, y - size),
                (x + size, y + size / 2),
            ]),
        });
    }
    q
}

/// Separate discs on a 600 x 440 chip with 50 wires and D = 3, drawn the same way as in
/// `prototype/woodgrain_sides.py`.
fn discs(count: usize, seed: u64) -> Problem {
    let mut r = Random((count as u64 * 1000 + seed).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let mut q = bundle(600, 440, 50, 6);
    q.obstacle_clearance = 2 * UM;
    let largest = (240.0 / (count as f64).sqrt()).min(70.0) as i64;
    let mut kept: Vec<(i64, i64, i64)> = Vec::new();
    while kept.len() < count {
        let size = r.pick(6, largest);
        let (x, y) = (
            r.pick(size + 30, 600 - size - 30),
            r.pick(size + 12, 440 - size - 12),
        );
        // The grown discs stay more than 1 um apart.
        let clear =
            |o: &(i64, i64, i64)| (x - o.0).pow(2) + (y - o.1).pow(2) > (size + o.2 + 3).pow(2);
        if kept.iter().all(clear) {
            kept.push((x, y, size));
        }
    }
    q.obstacles = kept.iter().map(|o| circle(o.0, o.1, o.2)).collect();
    q
}

/// A small, crowded problem for checking against every choice of sides. D >= s/2.
pub fn small(seed: u64) -> Problem {
    let mut r = Random((1_000_000 + seed).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    loop {
        let n = r.pick(1, 5);
        let (w, h) = (r.pick(40, 80), 5 * n + r.pick(6, 40));
        let mut q = bundle(w, h, n, 4);
        q.obstacle_clearance = r.pick(1, 2) * UM;
        for side in [&mut q.left, &mut q.right] {
            let mut spare = h - 4 - 4 * (n - 1);
            let mut y = 2;
            for (k, pin) in side.iter_mut().enumerate() {
                let extra = r.pick(0, spare);
                spare -= extra;
                y += extra + if k > 0 { 4 } else { 0 };
                *pin = y * UM;
            }
        }
        for _ in 0..r.pick(1, 3) {
            let size = r.pick(1, h / 4);
            let (x, y) = (r.pick(size, w - size), r.pick(size, h - size));
            q.obstacles.push(match r.pick(0, 2) {
                0 => circle(x, y, size),
                1 => rect(x - size, y - size, x + size, y + size),
                _ => polygon(&[(x - size, y + size), (x, y - size), (x + size, y)]),
            });
        }
        if q.validate().is_ok() {
            return q;
        }
    }
}

pub fn all() -> Vec<Case> {
    let mut out: Vec<Case> = Vec::new();
    let mut add = |name: &str, problem: Problem| {
        out.push(Case {
            name: name.into(),
            problem,
        })
    };

    // The prototype's three cases, now with a real clearance around the obstacle.
    add(
        "proto-a",
        with(bundle(600, 440, 50, 6), vec![circle(300, 220, 50)]),
    );
    add(
        "proto-b",
        with(
            offset(bundle(600, 440, 50, 6), 60),
            vec![circle(300, 220, 50)],
        ),
    );
    add(
        "proto-c",
        with(bundle(600, 400, 50, 5), vec![rect(260, 115, 340, 285)]),
    );

    for n in [1, 3, 51] {
        add(
            &format!("odd-{n}"),
            with(bundle(300, 360, n, 6), vec![circle(150, 180, 25)]),
        );
    }
    let mut corner = with(bundle(120, 120, 9, 5), vec![rect(50, 50, 70, 70)]);
    corner.obstacle_clearance = 0;
    add("square-corner", corner);
    let mut border = with(bundle(300, 160, 21, 5), vec![circle(150, 80, 22)]);
    border.edge_clearance = 9 * UM;
    add("wide-border", border);
    add("offset-36", offset(bundle(200, 200, 8, 12), 36));
    add(
        "offset-blocked",
        with(
            offset(bundle(300, 240, 21, 6), 60),
            vec![circle(150, 120, 20)],
        ),
    );
    let mut uneven = with(bundle(200, 120, 5, 10), vec![circle(100, 60, 10)]);
    uneven.left = [20, 24, 41, 60, 90].map(|y| y * UM).to_vec();
    uneven.right = [30, 47, 51, 55, 80].map(|y| y * UM).to_vec();
    add("uneven-pins", uneven);
    add(
        "touching",
        with(
            bundle(300, 200, 11, 6),
            vec![
                circle(140, 100, 15),
                circle(170, 100, 15),
                rect(200, 0, 220, 40),
                rect(80, 160, 90, 200),
            ],
        ),
    );
    add(
        "three-discs",
        with(
            bundle(400, 260, 25, 6),
            vec![
                circle(120, 90, 25),
                circle(200, 170, 25),
                circle(280, 110, 25),
            ],
        ),
    );
    add(
        "column",
        with(
            bundle(300, 200, 20, 6),
            vec![
                rect(140, 40, 160, 70),
                rect(140, 95, 160, 110),
                rect(140, 135, 160, 165),
            ],
        ),
    );
    add(
        "l-shape",
        with(
            bundle(300, 200, 17, 6),
            vec![polygon(&[
                (110, 60),
                (190, 60),
                (190, 80),
                (130, 80),
                (130, 140),
                (110, 140),
            ])],
        ),
    );
    add("slot-exact", slot(40_000));
    add("slot-minus-1nm", slot(39_999));
    add("slot-plus-1pc", slot(40_400));
    add("split-exact", split(0));
    add("split-minus-1nm", split(1));
    // D = 1 is below half the pitch: legal gaps the field cannot use.
    let mut narrow = with(
        bundle(240, 160, 10, 6),
        vec![rect(100, 0, 140, 60), rect(100, 99, 140, 160)],
    );
    narrow.obstacle_clearance = 0;
    add("small-clearance-slot", narrow);

    for seed in 1..=16 {
        add(&format!("random-{seed:02}"), random(seed));
    }
    for count in [5, 10, 20] {
        for seed in 1..=10 {
            add(&format!("discs-{count:02}-{seed:02}"), discs(count, seed));
        }
    }
    out
}

/// Every benchmark case: the first 67, the dense ones and the planted ones.
pub fn every() -> Vec<Case> {
    let mut out = all();
    out.extend(dense());
    out.extend(crate::planted::cases());
    out
}

/// Seeds up to 10 are in `all`. These start after them.
const FIRST_NEW_SEED: u64 = 11;
const DENSE_EACH: usize = 10;

/// Crowded cases that the corrected limits do not rule out: 10 with 10 discs and 10 with 20.
///
/// The rule was fixed before any router ran on them. Take seeds 11, 12, 13 and so on in order,
/// drop those with an exact cut, and keep the first 10. Nothing is dropped for any other
/// reason, however a router does on it. The names give the seeds.
pub fn dense() -> Vec<Case> {
    let mut out = Vec::new();
    for count in [10, 20] {
        let kept = (FIRST_NEW_SEED..)
            .map(|seed| (seed, discs(count, seed)))
            .filter(|(_, q)| q.validate().is_ok() && woodgrain_core::find_cut(q).is_none())
            .take(DENSE_EACH);
        out.extend(kept.map(|(seed, problem)| Case {
            name: format!("dense-{count}-{seed}"),
            problem,
        }));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dense_rule_keeps_these_seeds() {
        let names: Vec<String> = dense().into_iter().map(|c| c.name).collect();
        let seeds = [
            (10, [11, 12, 14, 16, 18, 19, 21, 22, 23, 24]),
            (20, [14, 19, 65, 103, 118, 146, 151, 159, 202, 224]),
        ];
        let expected = seeds
            .iter()
            .flat_map(|(count, s)| s.map(|s| format!("dense-{count}-{s}")));
        assert_eq!(names, expected.collect::<Vec<_>>());
    }

    #[test]
    fn pruning_does_not_change_the_rubber_band() {
        let named = all().into_iter().filter(|c| c.problem.left.len() <= 21);
        let few = named.map(|c| c.problem).chain((1..=300).map(small));
        for (i, q) in few.enumerate() {
            let pruned =
                woodgrain_core::route_rubber(&q).map(|r| (r.layout, r.above, r.tries.considered));
            let full = woodgrain_core::route_rubber_in_full(&q)
                .map(|r| (r.layout, r.above, r.tries.considered));
            assert_eq!(pruned, full, "problem {i}");
        }
    }
}
