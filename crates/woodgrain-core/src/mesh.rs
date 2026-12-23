//! A triangle mesh whose rows run from left pin `k` to right pin `k`.
//!
//! The field is linear on each triangle, so if every triangle obeys the slope limit the
//! whole field does, exactly, however coarse the mesh. Pins are always mesh nodes, so
//! contour `k + 1/2` meets both edges exactly at its own pins.

use crate::geometry::P;
use woodgrain_check::Problem;

/// Larger problems are refused rather than running out of memory.
pub const MAX_NODES: i64 = 20_000_000;

/// Whether a mesh with this step stays below `MAX_NODES`.
pub fn fits(q: &Problem, step: f64) -> bool {
    let rows = q.height as f64 / step + 2.0 * q.left.len() as f64 + 4.0;
    rows * (q.width as f64 / step + 3.0) <= MAX_NODES as f64
}

pub struct Mesh {
    /// Nodes per row and number of rows.
    pub cols: usize,
    pub rows: usize,
    pub nodes: Vec<P>,
    /// Height of each row on the left and right edges: a straight ramp between pins.
    pub ramp: Vec<f64>,
    pub triangles: Vec<[u32; 3]>,
}

/// Height of the left edge, the right edge and the ramp there, from top to bottom.
pub fn rows(q: &Problem, step: f64) -> Vec<(f64, f64, f64)> {
    // The psi = 0 and psi = N lines sit E - s/2 inside the edges, or outside if negative.
    let shift = q.e() as f64 - q.pitch as f64 / 2.0;
    let lines = |pins: &[i64]| {
        let mut v = vec![shift];
        v.extend(pins.iter().map(|&y| y as f64));
        v.push(q.height as f64 - shift);
        v
    };
    let (left, right) = (lines(&q.left), lines(&q.right));
    let n = q.left.len();
    let mut heights = vec![0.0];
    heights.extend((0..n).map(|k| k as f64 + 0.5));
    heights.push(n as f64);

    let mut rows = vec![(left[0], right[0], 0.0)];
    for i in 0..=n {
        let widest = (left[i + 1] - left[i]).max(right[i + 1] - right[i]);
        let parts = ((widest / step).ceil() as usize).max(1);
        for j in 1..=parts {
            let t = j as f64 / parts as f64;
            let mix = |v: &[f64]| {
                if j == parts {
                    v[i + 1]
                } else {
                    v[i] + t * (v[i + 1] - v[i])
                }
            };
            rows.push((mix(&left), mix(&right), mix(&heights)));
        }
    }
    rows
}

impl Mesh {
    pub fn new(q: &Problem, step: f64) -> Self {
        let rows = rows(q, step);
        let w = q.width as f64;
        let columns = ((w / step).ceil() as usize).max(2);
        let cols = columns + 1;
        let mut nodes = Vec::with_capacity(cols * rows.len());
        for &(l, r, _) in &rows {
            for c in 0..cols {
                let t = c as f64 / columns as f64;
                nodes.push((t * w, l + t * (r - l)));
            }
        }
        let mut triangles = Vec::with_capacity(2 * columns * (rows.len() - 1));
        for j in 0..rows.len() - 1 {
            for c in 0..columns {
                let a = (j * cols + c) as u32;
                let (b, d, e) = (a + 1, a + cols as u32, a + cols as u32 + 1);
                // Alternate the diagonal so the mesh has no preferred direction.
                if (j + c) % 2 == 0 {
                    triangles.extend([[a, b, d], [e, d, b]]);
                } else {
                    triangles.extend([[b, e, a], [d, a, e]]);
                }
            }
        }
        Mesh {
            cols,
            rows: rows.len(),
            nodes,
            ramp: rows.iter().map(|r| r.2).collect(),
            triangles,
        }
    }

    /// Height fixed at a border node.
    pub fn border(&self, i: usize) -> Option<f64> {
        let (row, col) = (i / self.cols, i % self.cols);
        (row == 0 || row == self.rows - 1 || col == 0 || col == self.cols - 1)
            .then(|| self.ramp[row])
    }
}
