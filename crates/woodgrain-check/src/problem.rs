use crate::exact::{edges, folds_back, gap_at_least, intersect};
use serde::{Deserialize, Serialize};

/// About one metre in nanometres.
pub const MAX_COORD: i64 = 1 << 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Obstacle {
    Circle {
        x: i64,
        y: i64,
        r: i64,
    },
    /// A simple polygon, in either direction.
    Polygon {
        points: Vec<Point>,
    },
}

/// One ordered bundle on one layer. `y` grows downwards from the top edge.
/// Left pins sit at `x = 0`, right pins at `x = width`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Problem {
    pub width: i64,
    pub height: i64,
    /// Smallest distance between the centres of two wires.
    pub pitch: i64,
    pub wire_width: i64,
    /// Smallest distance from a wire's side to an obstacle.
    pub obstacle_clearance: i64,
    /// Smallest distance from a wire's side to the top or bottom edge.
    pub edge_clearance: i64,
    pub left: Vec<i64>,
    pub right: Vec<i64>,
    #[serde(default)]
    pub obstacles: Vec<Obstacle>,
}

/// One path per wire, from its left pin to its right pin.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    pub wires: Vec<Vec<Point>>,
}

impl Problem {
    /// Required distance from a wire's centre to an obstacle.
    pub fn d(&self) -> i64 {
        self.obstacle_clearance + (self.wire_width + 1) / 2
    }

    /// Required distance from a wire's centre to the top or bottom edge.
    pub fn e(&self) -> i64 {
        self.edge_clearance + (self.wire_width + 1) / 2
    }

    pub fn validate(&self) -> Result<(), String> {
        let sizes = [
            ("width", self.width),
            ("height", self.height),
            ("pitch", self.pitch),
            ("wire_width", self.wire_width),
        ];
        for (name, v) in sizes {
            if v <= 0 {
                return Err(format!("{name} must be positive, but it is {v}"));
            }
            if v > MAX_COORD {
                return Err(format!(
                    "{name} is too large: {v} nm, and the limit is {MAX_COORD} nm"
                ));
            }
        }
        for (name, v) in [
            ("obstacle_clearance", self.obstacle_clearance),
            ("edge_clearance", self.edge_clearance),
        ] {
            if !(0..=MAX_COORD).contains(&v) {
                return Err(format!(
                    "{name} must be between 0 and {MAX_COORD} nm, but it is {v}"
                ));
            }
        }
        if self.pitch < self.wire_width {
            return Err(format!(
                "the pitch is {} nm, but the wires are {} nm wide",
                self.pitch, self.wire_width
            ));
        }
        self.validate_pins()?;
        for (i, o) in self.obstacles.iter().enumerate() {
            self.validate_obstacle(i, o)?;
        }
        Ok(())
    }

    fn validate_pins(&self) -> Result<(), String> {
        if self.left.len() != self.right.len() {
            return Err(format!(
                "there are {} left pins but {} right pins",
                self.left.len(),
                self.right.len()
            ));
        }
        if self.left.is_empty() {
            return Err("there are no pins".into());
        }
        let e = self.e();
        for (side, pins) in [("left", &self.left), ("right", &self.right)] {
            for (i, &y) in pins.iter().enumerate() {
                if y < e || y > self.height - e {
                    return Err(format!(
                        "{side} pin {i} is too close to the top or bottom edge: wires must stay {e} nm away"
                    ));
                }
            }
            for (i, w) in pins.windows(2).enumerate() {
                if w[1] - w[0] < self.pitch {
                    return Err(format!(
                        "{side} pins {i} and {} are {} nm apart, but the pitch is {} nm",
                        i + 1,
                        w[1] - w[0],
                        self.pitch
                    ));
                }
            }
        }
        Ok(())
    }

    fn validate_obstacle(&self, i: usize, o: &Obstacle) -> Result<(), String> {
        let inside = |x: i64, y: i64, r: i64| {
            r >= 0 && x >= r && x <= self.width - r && y >= r && y <= self.height - r
        };
        let ok = match o {
            Obstacle::Circle { x, y, r } => {
                if *r <= 0 {
                    return Err(format!("obstacle {i} must have a positive radius"));
                }
                *r <= MAX_COORD && inside(*x, *y, *r)
            }
            Obstacle::Polygon { points } => {
                if points.len() < 3 {
                    return Err(format!("obstacle {i} needs at least three points"));
                }
                points.iter().all(|p| inside(p.x, p.y, 0))
            }
        };
        if !ok {
            return Err(format!(
                "obstacle {i} must lie inside the domain (touching the edge is fine)"
            ));
        }
        if let Obstacle::Polygon { points } = o {
            let e: Vec<_> = edges(points).collect();
            if e.iter().any(|(a, b)| a == b) {
                return Err(format!("obstacle {i} repeats a point"));
            }
            if (0..e.len()).any(|k| folds_back(e[k].0, e[k].1, e[(k + 1) % e.len()].1)) {
                return Err(format!("obstacle {i} folds back on itself"));
            }
            for a in 0..e.len() {
                for b in a + 1..e.len() {
                    let neighbours = b == a + 1 || (a == 0 && b == e.len() - 1);
                    if !neighbours && intersect(e[a].0, e[a].1, e[b].0, e[b].1) {
                        return Err(format!("obstacle {i} crosses itself"));
                    }
                }
            }
        }
        for (side, x, pins) in [("left", 0, &self.left), ("right", self.width, &self.right)] {
            for (k, &y) in pins.iter().enumerate() {
                // A pin is a circle of radius 0.
                if !gap_at_least(&Obstacle::Circle { x, y, r: 0 }, o, self.d()) {
                    return Err(format!(
                        "obstacle {i} covers {side} pin {k} or is within {} nm of it",
                        self.d()
                    ));
                }
            }
        }
        Ok(())
    }
}
