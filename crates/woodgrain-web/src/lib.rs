//! Lets a web page ask the router for an answer, and the exact checker whether a layout
//! is legal. The router is the source of `woodgrain-core`, unchanged except that nothing runs
//! in parallel; see `build.rs`.
//!
//! The page writes a problem as JSON where `input` says, calls `first` or `full`, and reads whole numbers
//! from `output`: the wires above each obstacle, then for each wire its number of points and
//! their x and y in nanometres.

use std::cell::RefCell;
use woodgrain_check::{Layout, Problem, check};

include!(concat!(env!("OUT_DIR"), "/router/modules.rs"));

pub use sides::{Nothing, first_answer, full_answer};

/// Stands in for `std::thread`, doing each piece of work as it is handed over.
mod in_turn {
    pub struct Scope;
    pub struct Done<T>(T);
    impl<T> Done<T> {
        pub fn join(self) -> Result<T, ()> {
            Ok(self.0)
        }
    }
    impl Scope {
        pub fn spawn<T>(&self, work: impl FnOnce() -> T) -> Done<T> {
            Done(work())
        }
    }
    pub fn scope<T>(work: impl FnOnce(&Scope) -> T) -> T {
        work(&Scope)
    }
}

#[derive(Default)]
struct State {
    input: Vec<u8>,
    output: Vec<i32>,
    last: Option<(Problem, Layout)>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

/// Where to write a problem of `n` bytes.
#[unsafe(no_mangle)]
pub extern "C" fn input(n: usize) -> *mut u8 {
    STATE.with_borrow_mut(|s| {
        s.input = vec![0; n];
        s.input.as_mut_ptr()
    })
}

/// Finds the first answer, with no search for shorter wires. Returns the length of the output, or -1 if no layout exists, -2 if
/// none was found, -3 if the problem is not a legal one.
#[unsafe(no_mangle)]
pub extern "C" fn first() -> i32 {
    answer(first_answer)
}

/// Runs the whole search, which takes seconds. Returns the same as `first`.
#[unsafe(no_mangle)]
pub extern "C" fn full() -> i32 {
    answer(full_answer)
}

fn answer(router: impl Fn(&Problem) -> Result<(Layout, Vec<i64>), Nothing>) -> i32 {
    STATE.with_borrow_mut(|s| {
        s.last = None;
        let Ok(q) = serde_json::from_slice::<Problem>(&s.input) else {
            return -3;
        };
        match router(&q) {
            Ok((layout, above)) => {
                // Lengths are at most a metre in nanometres, so they fit.
                s.output = above.iter().map(|n| *n as i32).collect();
                for wire in &layout.wires {
                    s.output.push(wire.len() as i32);
                    s.output
                        .extend(wire.iter().flat_map(|p| [p.x as i32, p.y as i32]));
                }
                s.last = Some((q, layout));
                s.output.len() as i32
            }
            Err(Nothing::Impossible) => -1,
            Err(Nothing::NotFound) => -2,
            Err(Nothing::BadProblem) => -3,
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn output() -> *const i32 {
    STATE.with_borrow(|s| s.output.as_ptr())
}

/// Whether the last answer passes the exact checker, with `spare` nanometres less between wires
/// than it was drawn for and half that elsewhere, as rounding needs.
#[unsafe(no_mangle)]
pub extern "C" fn legal(spare: i32) -> i32 {
    STATE.with_borrow(|s| {
        s.last.as_ref().is_some_and(|(q, layout)| {
            let mut q = q.clone();
            q.pitch -= spare as i64;
            q.obstacle_clearance -= spare as i64 / 2;
            q.edge_clearance -= spare as i64 / 2;
            q.validate().is_ok() && check(&q, layout).is_ok()
        }) as i32
    })
}
