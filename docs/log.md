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
