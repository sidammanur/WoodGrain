//! Solves for the height field: least total slope, with the slope limited everywhere.
//!
//! Method: primal-dual hybrid gradient (Chambolle and Pock) with diagonal step sizes and
//! over-relaxation. Lengths are measured in units of the pitch, so the slope limit is 1.

use crate::mesh::Mesh;

#[derive(Clone, Copy, Debug)]
pub struct SolveReport {
    pub converged: bool,
    pub iterations: usize,
    /// (total slope - lower bound) / total slope. The bound comes from the dual.
    pub relative_gap: f64,
    /// Steepest triangle divided by the limit.
    pub steepest: f64,
}

/// Lower and upper limits on every node. Equal limits fix the node.
pub struct Limits {
    pub lo: Vec<f64>,
    pub hi: Vec<f64>,
}

pub struct Stop {
    pub gap: f64,
    pub slope: f64,
    pub max_iterations: usize,
}

/// Reused between solves of the same mesh as a warm start.
#[derive(Clone)]
pub struct State {
    pub u: Vec<f64>,
    y: Vec<[f64; 2]>,
}

struct Triangle {
    v: [u32; 3],
    /// slope = a (u1 - u0) + b (u2 - u0)
    a: [f64; 2],
    b: [f64; 2],
    area: f64,
    step: f64,
}

impl Triangle {
    fn slope(&self, u: &[f64]) -> [f64; 2] {
        let u0 = u[self.v[0] as usize];
        let (p, q) = (u[self.v[1] as usize] - u0, u[self.v[2] as usize] - u0);
        [self.a[0] * p + self.b[0] * q, self.a[1] * p + self.b[1] * q]
    }

    fn scatter(&self, y: [f64; 2], out: &mut [f64]) {
        let p = self.a[0] * y[0] + self.a[1] * y[1];
        let q = self.b[0] * y[0] + self.b[1] * y[1];
        out[self.v[0] as usize] -= p + q;
        out[self.v[1] as usize] += p;
        out[self.v[2] as usize] += q;
    }
}

pub struct Solver {
    triangles: Vec<Triangle>,
    node_step: Vec<f64>,
}

impl Solver {
    /// `unit` is the length in nanometres that one step of height needs. Nodes sharing a
    /// name in `names` are one unknown.
    pub fn new(mesh: &Mesh, unit: f64, names: Option<&[u32]>) -> Self {
        let name = |i: u32| names.map_or(i, |n| n[i as usize]);
        let mut node_sum = vec![0.0; mesh.nodes.len()];
        let mut triangles = Vec::with_capacity(mesh.triangles.len());
        for t in &mesh.triangles {
            let [p0, p1, p2] = t.map(|i| {
                let p = mesh.nodes[i as usize];
                (p.0 / unit, p.1 / unit)
            });
            let (e1, e2) = ((p1.0 - p0.0, p1.1 - p0.1), (p2.0 - p0.0, p2.1 - p0.1));
            let det = e1.0 * e2.1 - e1.1 * e2.0;
            let a = [e2.1 / det, -e2.0 / det];
            let b = [-e1.1 / det, e1.0 / det];
            let v = t.map(name);
            if v[0] == v[1] && v[1] == v[2] {
                continue;
            }
            let row = |k: usize| a[k].abs() + b[k].abs() + (a[k] + b[k]).abs();
            node_sum[v[0] as usize] += (a[0] + b[0]).abs() + (a[1] + b[1]).abs();
            node_sum[v[1] as usize] += a[0].abs() + a[1].abs();
            node_sum[v[2] as usize] += b[0].abs() + b[1].abs();
            let step = 1.0 / row(0).max(row(1));
            triangles.push(Triangle {
                v,
                a,
                b,
                area: det.abs() / 2.0,
                step,
            });
        }
        let node_step = node_sum
            .iter()
            .map(|s| if *s > 0.0 { 1.0 / s } else { 0.0 })
            .collect();
        Solver {
            triangles,
            node_step,
        }
    }

    pub fn start(&self, u: Vec<f64>) -> State {
        State {
            u,
            y: vec![[0.0; 2]; self.triangles.len()],
        }
    }

    /// Leaves the best field found in `state.u`.
    pub fn solve(
        &self,
        state: &mut State,
        limits: &Limits,
        stop: &Stop,
        balance: f64,
    ) -> SolveReport {
        const RELAX: f64 = 1.8;
        let n = state.u.len();
        let mut pull = vec![0.0; n];
        let mut next = state.u.clone();
        let mut ahead = state.u.clone();
        let mut dual = state.y.clone();
        let mut report = SolveReport {
            converged: false,
            iterations: 0,
            relative_gap: f64::INFINITY,
            steepest: f64::INFINITY,
        };
        while report.iterations < stop.max_iterations {
            pull.fill(0.0);
            for (t, y) in self.triangles.iter().zip(&state.y) {
                t.scatter(*y, &mut pull);
            }
            for i in 0..n {
                let moved = state.u[i] - balance * self.node_step[i] * pull[i];
                next[i] = moved.clamp(limits.lo[i], limits.hi[i]);
                ahead[i] = 2.0 * next[i] - state.u[i];
                state.u[i] += RELAX * (next[i] - state.u[i]);
            }
            for ((t, y), d) in self.triangles.iter().zip(&mut state.y).zip(&mut dual) {
                let g = t.slope(&ahead);
                let step = t.step / balance;
                let q = [y[0] + step * g[0], y[1] + step * g[1]];
                let size = q[0].hypot(q[1]);
                // Shrink by the area, then limit the slope to 1.
                let slope = ((size - t.area) / step).clamp(0.0, 1.0);
                let keep = if size > 0.0 {
                    1.0 - step * slope / size
                } else {
                    0.0
                };
                *d = [q[0] * keep, q[1] * keep];
                y[0] += RELAX * (d[0] - y[0]);
                y[1] += RELAX * (d[1] - y[1]);
            }
            report.iterations += 1;
            if report.iterations.is_multiple_of(50) {
                (report.relative_gap, report.steepest) =
                    self.measure(&next, &dual, limits, &mut pull);
                if report.relative_gap <= stop.gap && report.steepest <= 1.0 + stop.slope {
                    report.converged = true;
                    break;
                }
            }
        }
        state.u = next;
        state.y = dual;
        report
    }

    fn measure(&self, u: &[f64], y: &[[f64; 2]], limits: &Limits, pull: &mut [f64]) -> (f64, f64) {
        pull.fill(0.0);
        let (mut total, mut bound, mut steepest) = (0.0, 0.0, 0.0f64);
        for (t, y) in self.triangles.iter().zip(y) {
            let g = t.slope(u);
            let size = g[0].hypot(g[1]);
            total += t.area * size;
            steepest = steepest.max(size);
            bound -= (y[0].hypot(y[1]) - t.area).max(0.0);
            t.scatter(*y, pull);
        }
        for ((p, lo), hi) in pull.iter().zip(&limits.lo).zip(&limits.hi) {
            bound += (p * lo).min(p * hi);
        }
        ((total - bound) / total, steepest)
    }
}
