# Theorem 1

Contours one step apart in height are at least one pitch apart on the chip.

Let `s` be the pitch and `ψ` the height field. The slope limit says that between any two points `a` and `b`, the height changes by at most `dist(a, b) / s`.

1. Take `a` and `b` on contours at least one step apart, so the height changes by at least 1.
2. By the slope limit, that change is at most `dist(a, b) / s`.
3. So `1 ≤ dist(a, b) / s`. Multiply by `s`, which is positive: `s ≤ dist(a, b)`.

The Lean proof is `one_step_apart` in `lean/WoodGrain/Theorem1.lean`. It is about an exact field in the plane, not the grid the field router solves on. The checker does not use it.
