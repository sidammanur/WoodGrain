//! The WoodGrain router and the two routers it is compared with.
//!
//! The router uses floating point and is not trusted. Every layout it returns has passed
//! the exact checker in `woodgrain-check`.

mod choose;
mod cut;
mod extract;
mod field;
mod geometry;
mod mesh;
mod route;

pub use cut::{Cut, Gap, Place, find_cut};
pub use field::SolveReport;
pub use route::{Options, Outcome, Routed, length, route};
