//! Crowded cases that are known to be solvable, made without any router or gap limit.
//!
//! The rule, fixed before any router ran on them:
//!
//! 1. The chip, pins and spacing are those of the other disc cases.
//! 2. Draw a legal layout first. Five columns stand across the chip. In each, the wires are
//!    packed 4.5 um apart (the pitch is 4) except at one fifth of the wanted number of
//!    openings, whose places and sizes are random. Little room is left at the top and
//!    bottom. Straight lines join the columns. A column
//!    is drawn again until its wires keep their spacing back to the column before.
//! 3. Put a disc in the middle of every opening, with the largest radius in whole
//!    micrometres that the exact checker allows. If one is under 3 um, start again.
//! 4. Take seeds 1 to 10 for 10 discs and for 20. None is dropped.
//!
//! The layout from step 2 shows that the case can be solved. No router sees it.

use crate::cases::{Case, Random};
use woodgrain_check::{Layout, Obstacle, Point, Problem, check};

const UM: i64 = 1000;
const COLUMNS: i64 = 5;
const PACKED: i64 = 4_500;
const SMALLEST: i64 = 3;

struct Column {
    x: i64,
    wires: Vec<i64>,
    /// The middle of each opening.
    middles: Vec<i64>,
}

fn empty_chip() -> Problem {
    let pins: Vec<i64> = (0..50).map(|k| (73 + 6 * k) * UM).collect();
    Problem {
        width: 600 * UM,
        height: 440 * UM,
        pitch: 4 * UM,
        wire_width: 2 * UM,
        obstacle_clearance: 2 * UM,
        edge_clearance: UM,
        left: pins.clone(),
        right: pins,
        obstacles: vec![],
    }
}

fn column(q: &Problem, r: &mut Random, x: i64, openings: usize) -> Column {
    let n = q.left.len() as i64;
    // Wires above each opening, all different.
    let mut above: Vec<i64> = Vec::new();
    while above.len() < openings {
        let m = r.pick(0, n);
        if !above.contains(&m) {
            above.push(m);
        }
    }
    above.sort();
    // The spare height, shared at random. Little of it goes to the two ends, where no disc is.
    let spare = q.height - 2 * q.e() - (n - 1) * PACKED;
    let parts: Vec<i64> = (0..openings + 2)
        .map(|i| r.pick(1, if i == 0 || i > openings { 10 } else { 100 }))
        .collect();
    let whole: i64 = parts.iter().sum();
    let size = |i: usize| spare * parts[i] / whole;
    let mut y = q.e() + size(0);
    let (mut wires, mut middles) = (Vec::new(), Vec::new());
    for k in 0..=n {
        if let Some(i) = above.iter().position(|m| *m == k) {
            // The opening lies between the wire above and the wire below.
            let from = if k == 0 { y } else { y - PACKED };
            middles.push((from + y + size(i + 1)) / 2);
            y += size(i + 1);
        }
        if k < n {
            wires.push(y);
            y += PACKED;
        }
    }
    Column { x, wires, middles }
}

fn spaced(q: &Problem, a: (i64, &[i64]), b: (i64, &[i64])) -> bool {
    // A chip that is only as wide as the space between the two columns.
    let mut part = q.clone();
    part.width = b.0 - a.0;
    (part.left, part.right) = (a.1.to_vec(), b.1.to_vec());
    let wires = part
        .left
        .iter()
        .zip(&part.right)
        .map(|(&l, &r)| {
            vec![
                Point { x: 0, y: l },
                Point {
                    x: part.width,
                    y: r,
                },
            ]
        })
        .collect();
    part.validate().is_ok() && check(&part, &Layout { wires }).is_ok()
}

/// The problem, and a layout that solves it.
pub fn planted(discs: usize, seed: u64) -> (Problem, Layout) {
    let mut r = Random::new((7_000_000 + discs as u64 * 1000 + seed).wrapping_mul(0x9E37_79B9));
    'again: loop {
        let mut q = empty_chip();
        let mut columns: Vec<Column> = Vec::new();
        for c in 1..=COLUMNS {
            let x = (100 * c + r.pick(-10, 10)) * UM;
            let mut tries = 0;
            let next = loop {
                let next = column(&q, &mut r, x, discs / COLUMNS as usize);
                let before = columns.last();
                let before = before.map_or((0, &q.left[..]), |b| (b.x, &b.wires[..]));
                let last = c < COLUMNS || spaced(&q, (x, &next.wires), (q.width, &q.right));
                if last && spaced(&q, before, (x, &next.wires)) {
                    break next;
                }
                tries += 1;
                if tries == 20_000 {
                    continue 'again;
                }
            };
            columns.push(next);
        }
        let wires = (0..q.left.len()).map(|k| {
            let mut w = vec![Point { x: 0, y: q.left[k] }];
            w.extend(columns.iter().map(|c| Point {
                x: c.x,
                y: c.wires[k],
            }));
            w.push(Point {
                x: q.width,
                y: q.right[k],
            });
            w
        });
        let layout = Layout {
            wires: wires.collect(),
        };
        for c in &columns {
            for &y in &c.middles {
                let y = (y + UM / 2) / UM * UM;
                let fits = |r: &i64| {
                    let mut one = q.clone();
                    one.obstacles = vec![Obstacle::Circle {
                        x: c.x,
                        y,
                        r: r * UM,
                    }];
                    one.validate().is_ok() && check(&one, &layout).is_ok()
                };
                let Some(r) = (SMALLEST..=100).rev().find(fits) else {
                    continue 'again;
                };
                q.obstacles.push(Obstacle::Circle {
                    x: c.x,
                    y,
                    r: r * UM,
                });
            }
        }
        if q.validate().is_ok() && check(&q, &layout).is_ok() {
            return (q, layout);
        }
    }
}

pub fn cases() -> Vec<Case> {
    let seeds = |discs| (1..=10).map(move |seed| (discs, seed));
    seeds(10)
        .chain(seeds(20))
        .map(|(discs, seed)| Case {
            name: format!("planted-{discs}-{seed:02}"),
            problem: planted(discs, seed).0,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_planted_case_has_a_layout() {
        for discs in [10, 20] {
            for seed in 1..=10 {
                let (q, layout) = planted(discs, seed);
                q.validate().unwrap();
                check(&q, &layout).unwrap();
                assert_eq!(q.obstacles.len(), discs);
                assert!(
                    woodgrain_core::find_cut(&q).is_none(),
                    "wrong proof: {discs} {seed}"
                );
            }
        }
    }

    #[test]
    fn the_planted_cases_stay_the_same() {
        let sum = |c: &Case| -> i64 {
            let one = |o: &Obstacle| match o {
                Obstacle::Circle { x, y, r } => x + 3 * y + 7 * r,
                Obstacle::Polygon { .. } => 0,
            };
            c.problem.obstacles.iter().map(one).sum::<i64>() / UM
        };
        let sums: Vec<i64> = cases().iter().map(sum).collect();
        assert_eq!(sums, SUMS);
    }

    const SUMS: [i64; 20] = [
        12744, 10737, 10956, 10537, 12462, 11728, 10722, 11438, 10767, 11731, 21835, 22152, 21944,
        21621, 20615, 20472, 23022, 20062, 22167, 22518,
    ];
}
