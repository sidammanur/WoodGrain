import WoodGrain.Soundness

/-!
# Why contours are spaced

If a height field never climbs faster than one step per pitch, two points one step apart in
height are at least one pitch apart on the chip. The checker does not rely on this.
-/

namespace WoodGrain

theorem one_step_apart (s : ℝ) (hs : 0 < s) (ψ : Plane → ℝ)
    (slope : ∀ a b, |ψ a - ψ b| ≤ dist a b / s)
    (a b : Plane) (step : 1 ≤ |ψ a - ψ b|) : s ≤ dist a b := by
  -- The height changes by at least 1, and by at most `dist a b / s`.
  have h : 1 ≤ dist a b / s := step.trans (slope a b)
  -- Multiply both sides by `s`, which is positive.
  rwa [one_le_div hs] at h

end WoodGrain
