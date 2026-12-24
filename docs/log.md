# Log

## 2026-12-23: prototype reproduced

`prototype/run.py`, Apple M5: lengths, percentages and spacing for cases A, B and C match the earlier table as rounded.

`prototype/speed.py`, half resolution, required spacing 4.00: spacing 3.74 with no tightening, 3.85 at 3%, 3.97 at 6%. A 150 x 100 grid takes 24 ms for 500 iterations and 66 to 75 ms for 1,500 (four warm runs each).

## 2026-12-23: shrinking obstacles is unsafe

Idea: with whole-number flat values, contours stay s/2 from flat spots, so change each obstacle by D - s/2, shrinking it when that is negative.

It failed at corners. With s = 4, D = 1 and the square [0, 20] x [0, 20], a contour can pass through (-0.414, -0.414), which is 0.586 from the square. Obstacles now grow by max(0, D - s/2) and never shrink.

## 2026-12-23: heights stay fixed all along the chip edges

Between pins, the border height is a straight ramp. The ramp is safe, but it can reject some legal layouts. Example: s = 1, D = 1, pins at (0, 1.1) and (0, -1.1), a disc of radius 0.1 at (0.65, 0). Straight wires are legal there, and the ramp breaks the slope limit.

Fixing heights only at the pins was tried in a separate test: 8 wires, pitch 4, pins 12 apart, right chip offset by 36, no obstacles. Two of the 8 contours missed their pins, one by 36 units. Bounding the heights between pins still let those two slide along the chip edge.

Decision: keep the ramp. Revisit only if the Gate 1 results show it matters.

## 2026-12-23: Phase 1 results

37 cases, 16 of them random with fixed seeds, none left out. Table and data: `bench/results/phase1.md` and `phase1.json`, commit 75e20c8. Every length comes from a layout that passed the exact checker, which is tested, not proved, and does not check a wire's distance from itself.

- Fully routed: rubber band 34, WoodGrain 31, 45 degrees 26. Two of the rest are shown unroutable by an exact cut.
- Against 45 degrees, WoodGrain is shorter on all 24 cases both finish, by 1.5% to 6.8%. It finishes 7 cases that 45 degrees does not. 45 degrees finishes 2 that WoodGrain does not: `slot-exact` and `small-clearance-slot`.
- **The rubber band wins.** WoodGrain is never shorter on the 31 cases both finish. It is longer by 0.04% at the median and 0.61% at worst. The rubber band also finishes 3 cases WoodGrain does not, and takes about 49 s in total against 439 s (rough times, several cases at once).

The rubber band first looked worse than it is. Its rounding margin closed pins one pitch apart, and it moved one obstacle at a time. A review found both; fixing them added 2 cases and removed WoodGrain's one win.

What WoodGrain misses:
- `slot-exact`: any margin makes a full gap impossible, and with none the solve does not converge.
- `small-clearance-slot`: D < s/2, so whole-number heights waste part of the gap. Expected from the grow-only rule.
- `random-08`: not explained. The solver stalls beside an obstacle, away from the chip edges, although the rubber band's heights obey every ramp limit.
- `split-exact`: no router finished it.

The ramp was not shown to cost any case. Keep it.

What changed in the field router: the slope limit now holds on every triangle, so spacing no longer depends on grid size. Contours next to curves and corners cut in slightly, so nearby nodes are held back by that amount. If straight pin-to-pin lines are legal they are returned at once.

Weak spot: uneven pins exactly one pitch apart leave no room for margin, and the solver does not converge. `uneven-pins` passes the checker at 2%, but partly by luck.

Mistake: commit c2399f1 went in with two failing route tests. 96eefa5 fixes them.

## 2026-12-23: choosing sides first

Sid's idea: give each obstacle a whole number, the wires above it. Limit how far two numbers may differ by how many wires fit between them, solve with Bellman-Ford, then draw. Code: `sides.rs` and `cut.rs`, commit 9d3df6c.

**The claim as proposed, with the pin ramp, fails.** One wire on a 10 x 10 chip with pins at y = 2 and a disc at (1, 8) of radius 1, s = 1, D = 0.5: a straight wire is legal and the ramp says impossible. In 2,000 small seeded cases (`bench/results/brute.json`) the ramp rejects 144 that have a checked legal layout. The ramp was also not enough on its own: facing chip edges need a limit too.

**A corrected version survived.** Replace the ramp with one limit for each part of a chip edge between neighbouring pins, plus one between facing parts. These are still limits on differences. Necessary: every line between two things is crossed by at least the difference in wires. Sufficient: a hand argument that builds each wire from grown shapes. Neither direction is proved in Lean.

- 2,000 small cases: 481 shown impossible, none of them wrongly as far as trying every choice of sides can tell. 1,469 routed and checked. The other 50 have a layout by the direct construction, measured in floating point in a scratch script to within 0.03 nm. They are not checked integer layouts.
- Our drawing step cannot make those 50 (the cause is in the correction below). So the router does not find a layout whenever one exists. It returns "no layout found" there.
- On 3 of the 1,469 it is longer than the best choice of sides, by up to 4.3%.

**67 benchmark cases** (`bench/results/sides.md`): the 37 old ones and 30 new ones with 5, 10 and 20 discs, seeds fixed before any router ran.

| | Sides first | Rubber band | Field | 45 degrees |
|---|---|---|---|---|
| Fully routed | 46 | 45 | 41 | 29 |
| Shown impossible | 21 | 0 | 21 | 0 |
| Total time | 7.8 s | 1,172 s | 1,696 s, rough | 491 s, rough |

- Length against the rubber band, 45 shared cases: the same on 42, shorter on 1 (0.02%), longer on 2 (0.05% and 0.06%). The gain is time, not length.
- The dense cases say little about routing. Of the 20 with 10 or 20 discs, 18 are impossible, so only 2 compare layouts. The generator was fixed in advance and was not changed afterwards.
- The rubber band's time is mostly its search over pairs of obstacles, which was kept in full.

**Both routers got better on the way.** The shared drawing code lost a fraction of a nanometre on arcs, so gaps that were exactly full failed, as did turns around a pin one pitch away. Outlines now stay exact at their extremes and take a margin only on the curves. The Phase 1 table is older than this fix: the rubber band now routes `split-exact`. The Phase 1 entry says the ramp was not shown to cost any case. These small cases show that it does.

Not new: see "Choosing sides with whole numbers" in `docs/prior-art.md`.

## 2026-12-23: Phase 2, the proved checker

Lean 4.37.1 and Mathlib 4.37.1, pinned in `lean/`. `tools/check_proofs.sh` builds the proofs and fails on a shortcut or an unexpected axiom.

**Proved.** If the Lean checker returns `true`, then at every real point: the centre lines of different wires are at least one pitch apart, every centre line keeps its distance from every obstacle and from the top and bottom edges, and wire `i` runs from left pin `i` to right pin `i`. Three more theorems turn this into distances between the metal of the wires, the obstacles and those edges. Whatever proposes the directions is not trusted. None of this says how close a wire comes to itself, which is not checked.

**Not proved.**

- The Rust checker. `woodgrain check` runs that one, and so does every benchmark. It is tested against the Lean checker.
- Reading the numbers, cutting polygons that are not convex into triangles, and the Lean compiler.
- Bends, repeated points and self-crossing. Both checkers test them; no theorem mentions them.
- A wire's distance from itself. Neither checker tests it beyond crossing and sharp bends.
- The left and right edges of the chip hold for centre lines only.

**A skeptic read the statements** and could not break the proofs, but the Lean checker accepted problems that make no sense: wires wider than their pitch, a negative radius, an obstacle with no points, no pins. The Rust checker's `validate` stopped these; Lean did not. Lean now rejects them, `Correct` says so, and the theorems about the metal were added.

**Departures from the brief.** The Rust checker is the Phase 1 one, not a line-by-line port. It measures distances, while Lean looks for a separating direction, so agreement between them says more. Directions are found inside the checker, with no rounding, so no margin is needed and exactly full gaps pass.

**Comparison** (`woodgrain compare`, `bench/results/compare.json`): random layouts, routed layouts, and layouts set exactly at a limit and then broken by one nanometre. The first version never made a wire cross itself; a test caught that and loops were added.

Theorem 1, that contours one step apart are one pitch apart, is proved in `lean/WoodGrain/Theorem1.lean` and explained in `docs/theorem-1.md`.

## 2026-12-23: corrections to the sides-first entry

**Why the 50 cases are not drawn.** An earlier version of the entry above blamed bands that may not double back. That was a guess, and it was wrong. In all 50, some wire has to run exactly straight up or down through a gap with nothing to spare, often along the edge of the chip. The drawing code treats a wire as one height for each x, so it cannot make a vertical run. With D 1 nm smaller and the pitch 2 nm smaller, all 50 are drawn (`woodgrain brute`, field `open_drawn_with_1_nm_of_slack`). These cases use whole micrometres, which makes exactly full gaps common. The drawing code has not been changed. A test in `tests/sides.rs` records the limit on one wire.

**All 67 cases judged again** (`woodgrain limits`, `bench/results/limits.json`). The 21 impossible verdicts always came from the corrected limits, never from the ramp. None of the 67 answers changed. The ramp calls none of the 46 routed cases impossible, so on this set it does no harm; the 144 it wrongly rejects are small cases.

**Fairer times.** The totals above mix in cases that cannot be routed, where the rubber band searches in vain because it has no test for impossibility. Apart:

| | Cases | Sides first | Rubber band |
|---|---|---|---|
| Both finish | 45 | 6.9 s | 237.6 s |
| Impossible | 21 | under 0.001 s each | 823.1 s |
| Only sides first finishes | 1 | 1.0 s | 111.1 s |

Total length on the 45 is 566,126 against 566,099 micrometres, so sides first is 0.005% longer. The same impossibility test could be put in front of the rubber band and would save it the 823 s.

## 2026-12-23: vertical wires, and rules for the dense cases

**Vertical runs.** Bands may now run straight up or down where an obstacle's outline begins or ends. Two tests failed first. Of the 1,519 small test cases it didn't rule out, the ones it can't draw fall from 50 to 1, for both routers, because they share the drawing code.

The one left is seed 2000. Its wires pass between a pin and a corner exactly 10,000 nm apart on a slant, and that gap is exactly full. Curves are drawn as short sides just outside the true circle, so the gap closes by a fraction of a nanometre. Not fixed.

**Dense cases, fixed before any router ran on them.** Of the old 10 and 20 disc cases, 18 of 20 are impossible. The new rule: for 10 discs and for 20, take seeds 11, 12, 13 and so on, drop those the corrected limits rule out, and keep the first 10. The limits read only the geometry, but they are the same limits the sides-first router starts from, so these cases are ones its own test calls possible.

- 10 discs: 14 seeds read. 20 discs: 214 seeds read.

## 2026-12-23: Phase 3 benchmark

`woodgrain bench` runs four routers on 87 cases: the earlier 67 and the 20 dense ones. It writes `bench/results/bench.json`, `bench.md` and `orders.svg`. Older files in that folder (`sides.*`, `limits.json`, `phase1.*`) are kept as history, and `woodgrain limits` is gone because the benchmark now records the same verdicts.

**Finished.** Of the 66 cases that are not ruled out, sides first finishes 65, the rubber band 53, the field 52 and the 45-degree router 29.

**Time, against our own rubber-band implementation.** On the 45 earlier cases both finish: 8.2 s against 270.5 s. On the 8 dense cases both finish: 6.5 s against 632.8 s. Per case the rubber band takes 1.1 to 167 times as long, 21 at the median. With one obstacle the two are nearly equal. Our rubber band tries every move and has no pruning, so a better one would close some of the gap.

**The impossibility test in front of the rubber band.** On the 21 impossible cases it cuts 831 s to under 0.01 s. It changes nothing on the others.

**Where sides first loses.** It is longer than the rubber band on 6 of 53 cases, by 0.14% at worst (`dense-10-19`), and shorter on 4. It uses slightly more memory than the rubber band on most large cases.

**One case nobody finishes.** `dense-20-19` is not ruled out, and no router draws all its wires. Taking 200 nm off the 4,000 nm pitch and 100 nm off the clearance does not help; taking off 400 and 200 does. So this is not the exactly full gap of seed 2000.

*Settled later the same day: the limits are right and the drawing code is wrong.* The case can be solved. The gap limits leave discs 9 and 12 one choice, with 33 wires above the first and 39 above the second, so six wires pass below disc 9 and above disc 12. Grown by the spacing those wires need, the two discs do not touch, so there is room. But they overlap in x, so each of the six has to turn back on itself, and the drawing code only makes wires that never turn back in x.

A separate script that allows turning back drew all 50 wires. Thirteen of them turn back. The exact Rust checker accepts the layout, which is kept in `crates/woodgrain-cli/tests/data/dense-20-19.layout.json` with a test. The drawing code has not been changed, so sides first and the rubber band both still miss this case.

**Bias to keep in mind.** The dense cases were kept by the same limits that sides first starts from. They were fixed before any router ran on them, but the filter and the router share an idea.

**No published cases.** The set is hand-made and random. We have not found published pin and obstacle data to recreate.

`woodgrain route` now uses sides first. It used the field router before, which fails on `slot-exact`.

## 2026-12-23: a fairer rubber band, and dense cases not chosen by our own limits

**Profile.** On `planted-20-05` about 90% of the busy time of both routers goes into the drawing code they share: following the path through its gates, building the outlines, and allocating memory. So what separates them is how much they draw.

**Pruning.** The rubber band now skips choices of sides it has tried before, rejects sides that send too many wires through a gap without drawing them, and stops a trial once it cannot win. It also tries several moves at once. The moves and their order are the same. All 87 earlier cases gave the same result as before, and a test compares it with the full search.

| Both finish | Cases | Sides first | Rubber band before | Rubber band now |
|---|---|---|---|---|
| First 67 | 45 | 7.7 s | 270.5 s | 44.0 s |
| Dense, kept by the gap limits | 8 | 6.4 s | 632.8 s | 74.4 s |
| Planted | 20 | 20.5 s | not run | 359.1 s |

So most of the gap in the last entry came from a wasteful rubber band. Per case it now takes 1.0 to 34 times as long as sides first, 5 at the median. On `wide-border` it is slightly faster.

**Tries** (`woodgrain tries`, `bench/results/tries.json`). On the 73 cases both finish, sides first draws 3,620 choices of sides. The rubber band draws 172,735, and would draw 728,049 without pruning. The times differ by less than that because many of its tries stop early.

**Planted cases.** The rule is in `crates/woodgrain-cli/src/planted.rs`: make a legal layout from random numbers, then put discs in its openings. No router and no gap limit is involved, and every case can be solved. The rule was changed once, to make the cases more crowded, before any router had run on them.

**They remove most of the lead in finished cases.** On the 20 planted cases both routers finish all 20, and the rubber band's wires are shorter on 14 against 3. Overall sides first finishes 85 and the rubber band 73, but 11 of those 12 extra cases are in the set that sides first's own limits selected. The other is `discs-20-01`.

**Length.** Over the 73 cases sides first is 0.0097% longer in total, longer on 20 and shorter on 7. The worst is 0.22% longer (`planted-10-07`) and the best 0.34% shorter.

**Commit stamps.** `bench.json` was made at ee87b45 and `tries.json` at df73b7a. The branch was then moved onto main, where the same commits are 5d32dc4 and c8400c6. The move brought in a comment, a test and the license field, and no change to how anything routes.

## 2026-12-23: wires that turn back

**Result.** On the 73 cases both finish, sides first is about 5x faster at the median than our own rubber-band implementation (5.1 times, from 1.0 to 31). It draws 3,620 choices of sides there, against 172,487. In total that is 29.9 s against 416.5 s.

Sides first finished all 86 cases it didn't rule out in this 107-case benchmark; the rubber band finished 73. Both finish all 20 independently built cases. Of the 13 extra cases, 12 are in the set our own gap limits chose. The other is `discs-20-01`. Of 1,519 small test cases it didn't rule out, there is 1 it can't draw: seed 2000, where an exactly full gap lies on a slant.

**What changed.** Both routers can now draw a wire that turns back in x (`turn.rs`). They try it only when the normal search finds no layout. An earlier version always tried it. That version made no case shorter and took longer, so it was dropped.

**What it gained.** One case, `dense-20-19`, and only for sides first, which takes 7.1 s on it. The rubber band can draw such wires too, and a test has it do so, but on `dense-20-19` its search still finds no layout. The other 106 cases have the same outcome and length as before for every router, and so do all 2,000 small cases.

**Where the times come from.** Sides first and the rubber band were run again on their own, on mains power, one at a time, at 621d21b. The desktop was open and used 2% of one core at the median, 22% at most. The field router, the 45-degree router and the random net orders are from a longer run at 17ed967, on battery and with other work going on, so those times are rough. The turn-back change does not touch those routers.

**Benchmark commands.** `woodgrain bench` saves each case as it finishes and goes on from there if it is stopped. `woodgrain bench quick` runs only sides first and the rubber band and keeps the rest. Both write `tries.json`, so `woodgrain tries` is gone.

**By number of obstacles.** The ratio of times grows with it: 1.1 at the median for 0 or 1 obstacle, 2.8 for 2 to 5, 13.9 for 10 and 21.0 for 20. `bench.md` has the ranges. `woodgrain bench report` writes that file again from the saved results.

**The idea is not new.** Choosing sides from limits on differences is a small step from Polishchuk (2007) and Favreau et al. (2026). See `prior-art.md`.
