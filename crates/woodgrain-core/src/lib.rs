//! The WoodGrain router and the two routers it is compared with.
//!
//! The router uses floating point and is not trusted. Every layout it returns has passed
//! the exact checker in `woodgrain-check`, which does not check a wire's distance from itself.

mod baseline45;
mod choose;
mod cut;
mod extract;
mod field;
mod geometry;
mod mesh;
mod route;
mod rubber;
mod sides;
mod turn;

pub use baseline45::{Error45, Routed45, first_passes_45, route_45};
pub use cut::{Cut, Gap, Place, find_cut};
pub use field::SolveReport;
pub use route::{Options, Outcome, Routed, length, route};
pub use rubber::{
    RoutedRubber, Tries, finish, route_rubber, route_rubber_after_cut, route_rubber_in_full,
};
pub use sides::{Drawn, RoutedSides, SidesOutcome, ramp_allows_some_sides, route_sides};
