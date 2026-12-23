# Theorem 1, for Sid to prove

Contours one step apart in height are at least one pitch apart on the chip. Gate 2 stays open until you have written this proof.

Make a file `lean/WoodGrain/Theorem1.lean`, paste this in, and put your proof after `:= by`.

```lean
import WoodGrain.Soundness

namespace WoodGrain

theorem one_step_apart (s : ℝ) (hs : 0 < s) (ψ : Plane → ℝ)
    (slope : ∀ a b, |ψ a - ψ b| ≤ dist a b / s)
    (a b : Plane) (step : 1 ≤ |ψ a - ψ b|) : s ≤ dist a b := by

end WoodGrain
```

Then add `import WoodGrain.Theorem1` to `lean/WoodGrain.lean` and run `cd lean && lake build`.

**First hint.** Use `slope` at your own `a` and `b`, and put it next to `step`. Both talk about the same quantity. What do they say together about `dist a b / s`? Try it on paper first.

Ask for the next hint when you want it.
