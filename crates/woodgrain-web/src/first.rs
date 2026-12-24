
// Added to the copy of `sides.rs` by `build.rs`, so it can call what is private there.

/// Why there is no first answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nothing {
    /// The exact gap test proves that no layout exists.
    Impossible,
    /// Not found this way. A layout may still exist.
    NotFound,
    BadProblem,
}

/// The sides `route_sides` starts from, drawn once. It does not go on to look for shorter
/// wires, and it does not check the layout.
pub fn first_answer(q: &Problem) -> Result<(Layout, Vec<i64>), Nothing> {
    q.validate().map_err(|_| Nothing::BadProblem)?;
    if find_cut(q).is_some() {
        return Err(Nothing::Impossible);
    }
    let exact = close(bounds(q)).ok_or(Nothing::NotFound)?;
    let target: Vec<i64> = q.obstacles.iter().map(|o| lines_above(q, o)).collect();
    let above = nearest(&exact, &target);
    let layout = crate::rubber::drawn_once(q, &above).ok_or(Nothing::NotFound)?;
    Ok((layout, above))
}

/// What `route_sides` finds: the first answer, then a search for shorter wires.
pub fn full_answer(q: &Problem) -> Result<(Layout, Vec<i64>), Nothing> {
    match route_sides(q).map_err(|_| Nothing::BadProblem)? {
        SidesOutcome::Routed(r) => Ok((r.layout, r.above)),
        SidesOutcome::Unroutable(_) => Err(Nothing::Impossible),
        SidesOutcome::NoLayout => Err(Nothing::NotFound),
    }
}
