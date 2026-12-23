//! Chooses the whole-number height of every obstacle, all together.

use crate::geometry::{P, distance_between, distance_to};
use crate::route::Margin;
use woodgrain_check::{Obstacle, Problem};

/// Obstacles that touch once grown share a height, so they form one group.
pub struct Groups {
    pub members: Vec<Vec<usize>>,
    /// Growth: max(0, D - s/2). Never negative.
    pub grow: f64,
}

impl Groups {
    pub fn new(q: &Problem) -> Self {
        let grow = (q.d() as f64 - q.pitch as f64 / 2.0).max(0.0);
        let mut group: Vec<usize> = (0..q.obstacles.len()).collect();
        for i in 0..q.obstacles.len() {
            for j in 0..i {
                if distance_between(&q.obstacles[i], &q.obstacles[j]) <= 2.0 * grow {
                    let (a, b) = (group[i], group[j]);
                    group.iter_mut().filter(|g| **g == a).for_each(|g| *g = b);
                }
            }
        }
        let mut members: Vec<Vec<usize>> = Vec::new();
        let mut names: Vec<usize> = Vec::new();
        for (i, g) in group.iter().enumerate() {
            match names.iter().position(|n| n == g) {
                Some(k) => members[k].push(i),
                None => {
                    names.push(*g);
                    members.push(vec![i]);
                }
            }
        }
        Groups { members, grow }
    }

    /// Distance from a point to the grown obstacles of group `g`.
    pub fn distance(&self, obstacles: &[Obstacle], g: usize, p: P) -> f64 {
        let near = |i: &usize| distance_to(&obstacles[*i], p);
        (self.members[g]
            .iter()
            .map(near)
            .fold(f64::INFINITY, f64::min)
            - self.grow)
            .max(0.0)
    }

    fn between(&self, obstacles: &[Obstacle], g: usize, h: usize) -> f64 {
        let mut best = f64::INFINITY;
        for &i in &self.members[g] {
            for &j in &self.members[h] {
                best = best.min(distance_between(&obstacles[i], &obstacles[j]));
            }
        }
        best - 2.0 * self.grow
    }
}

/// What a slope-limited field allows: a range for each group, and a largest difference
/// for each pair.
pub struct Allowed {
    pub range: Vec<(i64, i64)>,
    pub apart: Vec<Vec<i64>>,
}

/// Absorbs floating-point error in a division that should come out whole.
const SNAP: f64 = 1e-9;

impl Allowed {
    pub fn new(q: &Problem, groups: &Groups, margin: Margin, border: &[(P, f64)]) -> Self {
        let k = groups.members.len();
        let range = (0..k)
            .map(|g| {
                let (mut lo, mut hi) = (f64::NEG_INFINITY, f64::INFINITY);
                for (p, height) in border {
                    let room =
                        (groups.distance(&q.obstacles, g, *p) - margin.grow).max(0.0) / margin.unit;
                    lo = lo.max(height - room);
                    hi = hi.min(height + room);
                }
                ((lo - SNAP).ceil() as i64, (hi + SNAP).floor() as i64)
            })
            .collect();
        let apart = (0..k)
            .map(|g| {
                (0..k)
                    .map(|h| {
                        if g == h {
                            0
                        } else {
                            ((groups.between(&q.obstacles, g, h) - 2.0 * margin.grow) / margin.unit
                                + SNAP)
                                .floor() as i64
                        }
                    })
                    .collect()
            })
            .collect();
        Allowed { range, apart }
    }

    /// Up to `count` joint choices, nearest to `target` first.
    pub fn nearest(&self, target: &[f64], count: usize) -> Vec<Vec<i64>> {
        let mut found: Vec<(f64, Vec<i64>)> = Vec::new();
        let mut budget = 200_000;
        self.search(target, count, 0.0, &mut Vec::new(), &mut found, &mut budget);
        found.into_iter().map(|f| f.1).collect()
    }

    fn search(
        &self,
        target: &[f64],
        count: usize,
        cost: f64,
        chosen: &mut Vec<i64>,
        found: &mut Vec<(f64, Vec<i64>)>,
        budget: &mut usize,
    ) {
        if *budget == 0 || (found.len() == count && cost >= found[count - 1].0) {
            return;
        }
        *budget -= 1;
        let g = chosen.len();
        if g == target.len() {
            let at = found.partition_point(|f| f.0 <= cost);
            found.insert(at, (cost, chosen.clone()));
            found.truncate(count);
            return;
        }
        let (mut lo, mut hi) = self.range[g];
        for (h, m) in chosen.iter().enumerate() {
            lo = lo.max(m - self.apart[g][h]);
            hi = hi.min(m + self.apart[g][h]);
        }
        let mut options: Vec<i64> = (lo..=hi).collect();
        let away = |m: &i64| (*m as f64 - target[g]).abs();
        options.sort_by(|a, b| away(a).total_cmp(&away(b)));
        for m in options {
            chosen.push(m);
            self.search(target, count, cost + away(&m), chosen, found, budget);
            chosen.pop();
        }
    }
}
