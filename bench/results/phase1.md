# Phase 1 results

Commit 75e20c8, Apple M5, macOS 26.6.2, 2026-12-23. Lengths in micrometres. Every length is from a layout that passed the exact Rust checker, which is tested, not proved, and does not check a wire's distance from itself. Times are rough: several cases ran at once.
Regenerate with `cargo run --release -p woodgrain-cli -- bench`.

| Case | Wires | WoodGrain | Rubber band | 45 degrees | WoodGrain vs rubber | WoodGrain vs 45 | 45, first pass | Tightening |
|---|---|---|---|---|---|---|---|---|
| proto-a | 50 | 30141 | 30140 | 31036 | +0.00% | -2.88% | 34 to 50 | 0.1% |
| proto-b | 50 | 30292 | 30291 | 31408 | +0.00% | -3.55% | 32 to 50 | 0.1% |
| proto-c | 50 | 31036 | 31016 | 30 of 50 wires | +0.06% |  | 16 to 30 | 0.1% |
| odd-1 | 1 | 305 | 305 | 322 | +0.19% | -5.25% | 1 to 1 | 0.1% |
| odd-3 | 3 | 918 | 912 | 960 | +0.61% | -4.47% | 2 to 3 | 0.1% |
| odd-51 | 51 | 15337 | 15336 | 15563 | +0.00% | -1.45% | 42 to 51 | 0.1% |
| square-corner | 9 | 1095 | 1090 | 1159 | +0.48% | -5.53% | 6 to 7 | 0.1% |
| wide-border | 21 | 6343 | 6342 | 14 of 21 wires | +0.02% |  | 12 to 14 | 0.1% |
| offset-36 | 8 | 1626 | 1626 | 1719 | +0.00% | -5.44% | 8 to 8 | 0.0% |
| offset-blocked | 21 | 6445 | 6445 | 6822 | +0.01% | -5.52% | 14 to 21 | 0.1% |
| uneven-pins | 5 | 1003 | 1003 | 1030 | +0.02% | -2.58% | 4 to 5 | 2.0% |
| touching | 11 | 3310 | 3309 | 3389 | +0.03% | -2.32% | 6 to 11 | 0.1% |
| three-discs | 25 | 10126 | 10122 | 10864 | +0.04% | -6.80% | 6 to 25 | 0.1% |
| column | 20 | 6034 | 6031 | 6212 | +0.05% | -2.86% | 12 to 20 | 0.1% |
| l-shape | 17 | 5247 | 5241 | 5546 | +0.11% | -5.39% | 4 to 17 | 0.1% |
| slot-exact | 10 | no layout found | 2403 | 2441 |  |  | 6 to 10 |  |
| slot-minus-1nm | 10 | unroutable | no layout found | 9 of 10 wires |  |  | 6 to 9 |  |
| slot-plus-1pc | 10 | 2404 | 2403 | 2441 | +0.03% | -1.54% | 6 to 10 | 0.5% |
| split-exact | 20 | no layout found | no layout found | 12 of 20 wires |  |  | 2 to 12 |  |
| split-minus-1nm | 20 | unroutable | no layout found | 12 of 20 wires |  |  | 2 to 12 |  |
| small-clearance-slot | 10 | no layout found | 2403 | 2437 |  |  | 7 to 10 |  |
| random-01 | 8 | 3043 | 3043 | 3093 | +0.01% | -1.62% | 8 to 8 | 0.1% |
| random-02 | 15 | 3950 | 3944 | 13 of 15 wires | +0.15% |  | 8 to 12 | 0.1% |
| random-03 | 27 | 7181 | 7173 | 20 of 27 wires | +0.11% |  | 15 to 20 | 0.1% |
| random-04 | 15 | 4861 | 4858 | 5105 | +0.06% | -4.77% | 9 to 15 | 0.1% |
| random-05 | 16 | 5177 | 5172 | 5487 | +0.09% | -5.64% | 6 to 16 | 0.1% |
| random-06 | 15 | 5752 | 5749 | 6005 | +0.05% | -4.21% | 8 to 15 | 0.1% |
| random-07 | 15 | 4805 | 4805 | 4887 | +0.00% | -1.68% | 14 to 15 | 0.1% |
| random-08 | 24 | no layout found | 8690 | 23 of 24 wires |  |  | 12 to 23 |  |
| random-09 | 33 | 8110 | 8078 | 25 of 33 wires | +0.39% |  | 15 to 25 | 0.1% |
| random-10 | 31 | 9361 | 9357 | 27 of 31 wires | +0.04% |  | 13 to 27 | 0.1% |
| random-11 | 11 | 4237 | 4234 | 4410 | +0.08% | -3.92% | 7 to 11 | 0.1% |
| random-12 | 21 | 5481 | 5480 | 5636 | +0.01% | -2.76% | 18 to 21 | 0.1% |
| random-13 | 21 | 6337 | 6332 | 6515 | +0.07% | -2.73% | 15 to 21 | 0.1% |
| random-14 | 27 | 7062 | 7061 | 7333 | +0.01% | -3.70% | 24 to 27 | 0.1% |
| random-15 | 21 | 8034 | 8033 | 8329 | +0.01% | -3.54% | 14 to 21 | 0.1% |
| random-16 | 13 | 4792 | 4785 | 10 of 13 wires | +0.15% |  | 3 to 8 | 0.1% |

Fully routed: WoodGrain 31, rubber band 34, 45 degrees 26, of 37 cases. Shown unroutable by an exact cut: 2.
