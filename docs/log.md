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

37 cases, 16 of them random with fixed seeds, none left out. Table and data: `bench/results/phase1.md` and `phase1.json`, commit 75e20c8. Every length comes from a layout that passed the exact checker, which is tested, not proved.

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
