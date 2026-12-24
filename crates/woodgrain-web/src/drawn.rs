
// Added to the copy of `rubber.rs` by `build.rs`.

/// One drawing with the given sides, as rough as the search uses.
pub(crate) fn drawn_once(q: &Problem, above: &[i64]) -> Option<Layout> {
    let trial = all_bands(q, above, 0.0, ROUGH, None);
    let wires: Option<Vec<_>> = trial.wires.iter().map(|w| w.as_deref().map(rounded)).collect();
    Some(Layout { wires: wires? })
}
