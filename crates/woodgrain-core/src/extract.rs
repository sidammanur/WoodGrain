//! Reads wires off the field: contour `k + 1/2` for wire `k`, in whole nanometres.

use crate::geometry::P;
use crate::mesh::Mesh;
use std::collections::HashMap;
use woodgrain_check::{Layout, Point, Problem};

/// Follows every contour from its left pin. Returns `None` if one does not reach the right
/// edge. Closed loops at the same height are ignored: they are not part of the wire.
pub fn wires(q: &Problem, mesh: &Mesh, u: &[f64], tolerance: f64) -> Option<Layout> {
    let key = |a: u32, b: u32| (a.min(b), a.max(b));
    let mut across: HashMap<(u32, u32), [u32; 2]> = HashMap::new();
    for (i, t) in mesh.triangles.iter().enumerate() {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let sides = across.entry(key(a, b)).or_insert([u32::MAX; 2]);
            let free = usize::from(sides[0] != u32::MAX);
            sides[free] = i as u32;
        }
    }
    let mut wires = Vec::with_capacity(q.left.len());
    for k in 0..q.left.len() {
        let level = k as f64 + 0.5;
        let above = |i: u32| u[i as usize] >= level;
        let first = (1..mesh.rows).find(|r| mesh.ramp[*r] >= level)?;
        let mut edge = key(((first - 1) * mesh.cols) as u32, (first * mesh.cols) as u32);
        let mut path = vec![(0.0, q.left[k] as f64)];
        let mut from = u32::MAX;
        for step in 0.. {
            if step > mesh.triangles.len() {
                return None;
            }
            let sides = across[&edge];
            let next = if sides[0] == from { sides[1] } else { sides[0] };
            if next == u32::MAX {
                break;
            }
            let t = mesh.triangles[next as usize];
            let leave = [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]
                .into_iter()
                .find(|(a, b)| key(*a, *b) != edge && above(*a) != above(*b))?;
            edge = key(leave.0, leave.1);
            from = next;
            path.push(cross(mesh, u, edge, level));
        }
        let end = path.last_mut()?;
        if (end.0 - q.width as f64).abs() > 0.5 || (end.1 - q.right[k] as f64).abs() > 0.5 {
            return None;
        }
        *end = (q.width as f64, q.right[k] as f64);
        wires.push(tidy(&path, tolerance));
    }
    Some(Layout { wires })
}

fn cross(mesh: &Mesh, u: &[f64], (a, b): (u32, u32), level: f64) -> P {
    let (p, q) = (mesh.nodes[a as usize], mesh.nodes[b as usize]);
    let (ua, ub) = (u[a as usize], u[b as usize]);
    let t = (level - ua) / (ub - ua);
    (p.0 + t * (q.0 - p.0), p.1 + t * (q.1 - p.1))
}

/// Drops points that move the path by less than `tolerance`, then rounds.
fn tidy(path: &[P], tolerance: f64) -> Vec<Point> {
    let mut keep = vec![false; path.len()];
    keep[0] = true;
    keep[path.len() - 1] = true;
    let mut todo = vec![(0, path.len() - 1)];
    while let Some((i, j)) = todo.pop() {
        let (a, b) = (path[i], path[j]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len2 = dx * dx + dy * dy;
        let away = |p: P| {
            let t = if len2 > 0.0 {
                (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
        };
        let worst = (i + 1..j).max_by(|x, y| away(path[*x]).total_cmp(&away(path[*y])));
        if let Some(m) = worst.filter(|m| away(path[*m]) > tolerance) {
            keep[m] = true;
            todo.extend([(i, m), (m, j)]);
        }
    }
    let mut out: Vec<Point> = path
        .iter()
        .zip(&keep)
        .filter(|(_, k)| **k)
        .map(|(p, _)| Point {
            x: p.0.round() as i64,
            y: p.1.round() as i64,
        })
        .collect();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stray_loops_at_the_same_height_are_not_part_of_the_wire() {
        let q = Problem {
            width: 100_000,
            height: 60_000,
            pitch: 4_000,
            wire_width: 2_000,
            obstacle_clearance: 1_000,
            edge_clearance: 1_000,
            left: vec![30_000],
            right: vec![30_000],
            obstacles: vec![],
        };
        let mesh = Mesh::new(&q, 2_000.0);
        // The ramp, plus an island above wire 0 that also reaches height 1/2.
        let mut u: Vec<f64> = (0..mesh.nodes.len())
            .map(|i| mesh.ramp[i / mesh.cols])
            .collect();
        for (i, p) in mesh.nodes.iter().enumerate() {
            if (p.0 - 50_000.0).hypot(p.1 - 12_000.0) < 5_000.0 {
                u[i] = 0.9;
            }
        }
        let layout = wires(&q, &mesh, &u, 2.0).unwrap();
        assert_eq!(
            layout.wires[0],
            vec![
                Point { x: 0, y: 30_000 },
                Point {
                    x: 100_000,
                    y: 30_000
                }
            ]
        );
        assert_eq!(woodgrain_check::check(&q, &layout), Ok(()));
    }
}
