use std::fmt::Write;
use woodgrain_check::{Layout, Obstacle, Point, Problem};

/// Draws a layout at one unit per micrometre, wires at their real width.
pub fn svg(q: &Problem, layout: &Layout) -> String {
    let um = |v: i64| v as f64 / 1000.0;
    let list = |ps: &[Point]| {
        ps.iter()
            .map(|p| format!("{},{}", um(p.x), um(p.y)))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let (w, h) = (um(q.width), um(q.height));
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\">\n<rect width=\"{w}\" height=\"{h}\" fill=\"#F6F8F5\"/>\n"
    );
    for o in &q.obstacles {
        let _ = match o {
            Obstacle::Circle { x, y, r } => {
                writeln!(
                    out,
                    "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"#15211C\"/>",
                    um(*x),
                    um(*y),
                    um(*r)
                )
            }
            Obstacle::Polygon { points } => {
                writeln!(
                    out,
                    "<polygon points=\"{}\" fill=\"#15211C\"/>",
                    list(points)
                )
            }
        };
    }
    for wire in &layout.wires {
        let _ = writeln!(
            out,
            "<polyline points=\"{}\" fill=\"none\" stroke=\"#A4441B\" stroke-width=\"{}\"/>",
            list(wire),
            um(q.wire_width)
        );
    }
    out + "</svg>"
}
