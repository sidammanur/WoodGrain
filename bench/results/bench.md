# Benchmark

Commit ffd33d2, Apple M5, macOS 26.6.2, 2026-12-23. Regenerate everything here with `cargo run --release -p woodgrain-cli -- bench`.

Every finished layout passed the exact Rust checker, which is tested, not proved, and does not check a wire's distance from itself. Lengths are in micrometres.

## Finished

| Cases | Count | Impossible | Sides first | Rubber band | Field | 45 degrees |
|---|---|---|---|---|---|---|
| First 37 | 37 | 2 | 35 | 35 | 31 | 26 |
| 30 with 5, 10 or 20 discs | 30 | 19 | 11 | 10 | 10 | 3 |
| 20 dense, not ruled out | 20 | 0 | 19 | 8 | 11 | 0 |
| All | 87 | 21 | 65 | 53 | 52 | 29 |

## Time against our own rubber-band implementation

| Cases | Count | Sides first, s | Rubber band, s | Rubber band after the impossibility test, s |
|---|---|---|---|---|
| Both finish, first 67 | 45 | 8.217 | 270.5 | 270.526 |
| Both finish, dense | 8 | 6.510 | 632.8 | 632.811 |
| Possible, not finished by both | 13 | 15.258 | 835.6 | 835.604 |
| Impossible | 21 | 0.005 | 831.4 | 0.007 |

Per case, over the 53 that both finish, the rubber band takes 1.1 to 167 times as long, 21 at the median.

How optimised each router is:

- **Shared.** Sides first and rubber band draw wires with the same code: one thread per few wires, and only the wires that a change can affect are drawn again. That code has not been profiled.
- **Sides first** tests for impossibility, then moves one obstacle by one wire at a time inside limits worked out in advance. It starts from at most two places.
- **Rubber band** moves single obstacles and pairs of obstacles, by up to 8 wires for one and 2 for a pair, from up to 5 starts, and tries every such move. It has no pruning. A better search would close some of the gap, so the ratio is about these two programs, not about rubber-band routing.
- **Field and 45 degrees** are plain versions with several threads. Three cases ran at once, so their times in the table are rough. The 45-degree router tries 8 net orders, with rip-up and retry.

## Length

On the 53 cases both finish, sides first totals 813977 and rubber band 814139 (-0.0199%). Sides first is shorter on 4, longer on 6 and within 0.001% on the rest.

No layout can be shorter than straight lines from pin to pin. Sides first is 1.65% above that at the median and 8.06% at worst. The bound ignores obstacles and spacing, so the shortest legal layout may be well above it.

## Where sides first loses

- `discs-05-02`: 0.061% longer than rubber band; 0.012% longer than field.
- `discs-05-05`: 0.047% longer than rubber band; 0.018% longer than field.
- `dense-10-16`: 0.002% longer than rubber band.
- `dense-10-19`: 0.140% longer than rubber band.
- `dense-10-21`: 0.091% longer than rubber band; 0.049% longer than field.
- `dense-10-23`: 0.002% longer than rubber band.
- `dense-20-19`: not ruled out, and sides first finds no layout.

## Net order

The 45-degree router, one pass with no rip-up, on 100 random net orders for each of the 66 cases that are not ruled out. It finishes every wire in 501 of 6600 runs (8%), and on 63 cases the number of finished wires depends on the order. Sides first has no net order. Rip-up and retry repairs many of these runs: see the 45 degrees column.

![Wires finished by net order](orders.svg)

## Every case

Lengths, then the smallest gap between centre lines of the sides-first layout as a share of the pitch, then seconds and peak memory in MB. The gaps are measured in floating point.

| Case | Wires | Obstacles | Lower bound | Sides first | Rubber band | Field | 45 degrees | Gap / pitch | Sides, s | Rubber, s | Field, s | 45, s | Sides, MB | Rubber, MB | Field, MB | 45, MB |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| proto-a | 50 | 1 | 30000 | 30140 | 30140 | 30141 | 31036 | 1.0000 | 0.2105 | 0.239 | 56.1 | 7.0 | 17 | 16 | 95 | 239 |
| proto-b | 50 | 1 | 30150 | 30291 | 30291 | 30292 | 31408 | 1.0000 | 0.1925 | 0.239 | 60.4 | 8.1 | 19 | 17 | 101 | 249 |
| proto-c | 50 | 1 | 30000 | 31016 | 31016 | 31036 | 30 of 50 wires | 1.0000 | 0.2091 | 0.293 | 33.7 | 27.1 | 19 | 17 | 104 | 616 |
| odd-1 | 1 | 1 | 300 | 305 | 305 | 305 | 322 |  | 0.0002 | 0.000 | 6.7 | 0.0 | 4 | 4 | 46 | 77 |
| odd-3 | 3 | 1 | 900 | 912 | 912 | 918 | 960 | 1.0000 | 0.0017 | 0.002 | 6.3 | 0.0 | 4 | 4 | 42 | 88 |
| odd-51 | 51 | 1 | 15300 | 15336 | 15336 | 15337 | 15563 | 1.0000 | 0.2670 | 0.311 | 9.4 | 3.5 | 16 | 16 | 40 | 102 |
| square-corner | 9 | 1 | 1080 | 1090 | 1090 | 1095 | 1159 | 1.0000 | 0.0095 | 0.013 | 0.2 | 0.1 | 5 | 5 | 10 | 19 |
| wide-border | 21 | 1 | 6300 | 6342 | 6342 | 6343 | 14 of 21 wires | 1.0000 | 0.0485 | 0.060 | 4.3 | 1.1 | 7 | 7 | 29 | 53 |
| offset-36 | 8 | 0 | 1626 | 1626 | 1626 | 1626 | 1719 | 2.9525 | 0.0024 | 0.003 | 0.0 | 0.0 | 4 | 4 | 4 | 25 |
| offset-blocked | 21 | 1 | 6425 | 6445 | 6445 | 6445 | 6822 | 1.0000 | 0.0369 | 0.049 | 6.6 | 1.3 | 7 | 7 | 44 | 77 |
| uneven-pins | 5 | 1 | 1002 | 1003 | 1003 | 1003 | 1030 | 1.0000 | 0.0033 | 0.005 | 66.4 | 0.0 | 4 | 5 | 19 | 25 |
| touching | 11 | 4 | 3300 | 3309 | 3309 | 3310 | 3389 | 1.0000 | 0.0188 | 0.323 | 2.0 | 0.3 | 5 | 5 | 28 | 60 |
| three-discs | 25 | 3 | 10000 | 10122 | 10122 | 10126 | 10864 | 1.0000 | 0.0913 | 2.011 | 9.4 | 2.0 | 9 | 9 | 45 | 104 |
| column | 20 | 3 | 6000 | 6031 | 6031 | 6034 | 6212 | 1.0000 | 0.0650 | 1.043 | 20.0 | 0.7 | 8 | 7 | 36 | 61 |
| l-shape | 17 | 1 | 5100 | 5241 | 5241 | 5247 | 5546 | 1.0000 | 0.0390 | 0.053 | 1.8 | 0.8 | 7 | 6 | 33 | 62 |
| slot-exact | 10 | 2 | 2400 | 2403 | 2403 | no layout found | 2441 | 1.0000 | 0.0131 | 0.044 | 9.2 | 0.3 | 5 | 5 | 10 | 38 |
| slot-minus-1nm | 10 | 2 | 2400 | unroutable | no layout found | unroutable | 9 of 10 wires |  | 0.0000 | 0.034 | 0.0 | 0.4 | 3 | 4 | 4 | 42 |
| slot-plus-1pc | 10 | 2 | 2400 | 2403 | 2403 | 2404 | 2441 | 1.0000 | 0.0128 | 0.038 | 14.9 | 0.3 | 5 | 5 | 11 | 41 |
| split-exact | 20 | 1 | 6000 | 6459 | 6459 | no layout found | 12 of 20 wires | 1.0000 | 0.0402 | 0.057 | 13.0 | 6.0 | 7 | 7 | 11 | 161 |
| split-minus-1nm | 20 | 1 | 6000 | unroutable | no layout found | unroutable | 12 of 20 wires |  | 0.0000 | 0.036 | 0.0 | 5.8 | 3 | 4 | 4 | 159 |
| small-clearance-slot | 10 | 2 | 2400 | 2403 | 2403 | no layout found | 2437 | 1.0000 | 0.0138 | 0.026 | 0.0 | 0.4 | 5 | 5 | 6 | 41 |
| random-01 | 8 | 3 | 3043 | 3043 | 3043 | 3043 | 3093 | 1.4244 | 0.0078 | 0.086 | 3.1 | 0.1 | 4 | 4 | 38 | 73 |
| random-02 | 15 | 2 | 3902 | 3944 | 3944 | 3950 | 13 of 15 wires | 1.0000 | 0.0350 | 0.467 | 8.4 | 0.8 | 6 | 6 | 32 | 71 |
| random-03 | 27 | 4 | 7020 | 7173 | 7173 | 7181 | 20 of 27 wires | 1.0000 | 0.1341 | 3.433 | 5.4 | 1.2 | 11 | 11 | 30 | 65 |
| random-04 | 15 | 3 | 4801 | 4858 | 4858 | 4861 | 5105 | 1.0000 | 0.0322 | 0.736 | 4.5 | 0.7 | 6 | 6 | 38 | 78 |
| random-05 | 16 | 5 | 5121 | 5172 | 5172 | 5177 | 5487 | 1.0000 | 0.0583 | 2.030 | 5.7 | 0.9 | 8 | 7 | 36 | 80 |
| random-06 | 15 | 3 | 5715 | 5749 | 5749 | 5752 | 6005 | 1.0000 | 0.0403 | 0.999 | 2.7 | 1.0 | 6 | 6 | 41 | 85 |
| random-07 | 15 | 1 | 4805 | 4805 | 4805 | 4805 | 4887 | 1.0001 | 0.0182 | 0.020 | 2.1 | 0.0 | 6 | 5 | 35 | 69 |
| random-08 | 24 | 4 | 8656 | 8690 | 8690 | no layout found | 23 of 24 wires | 1.0000 | 0.0891 | 3.093 | 99.2 | 1.6 | 9 | 8 | 41 | 84 |
| random-09 | 33 | 5 | 7947 | 8078 | 8078 | 8110 | 25 of 33 wires | 1.0000 | 0.2072 | 8.826 | 16.3 | 1.2 | 16 | 13 | 36 | 72 |
| random-10 | 31 | 3 | 9310 | 9357 | 9357 | 9361 | 27 of 31 wires | 1.0000 | 0.1774 | 2.707 | 6.0 | 1.8 | 12 | 12 | 41 | 87 |
| random-11 | 11 | 4 | 4186 | 4234 | 4234 | 4237 | 4410 | 1.0000 | 0.0417 | 1.297 | 5.5 | 0.5 | 6 | 5 | 39 | 81 |
| random-12 | 21 | 1 | 5476 | 5480 | 5480 | 5481 | 5636 | 1.0000 | 0.0386 | 0.050 | 1.1 | 0.6 | 8 | 7 | 27 | 57 |
| random-13 | 21 | 5 | 6314 | 6332 | 6332 | 6337 | 6515 | 1.0000 | 0.0749 | 4.827 | 3.0 | 0.8 | 9 | 8 | 36 | 67 |
| random-14 | 27 | 2 | 7061 | 7061 | 7061 | 7062 | 7333 | 1.0001 | 0.0594 | 0.471 | 1.0 | 0.7 | 9 | 9 | 35 | 69 |
| random-15 | 21 | 4 | 8005 | 8033 | 8033 | 8034 | 8329 | 1.0000 | 0.0576 | 1.650 | 3.4 | 1.6 | 8 | 8 | 42 | 85 |
| random-16 | 13 | 3 | 4684 | 4785 | 4785 | 4792 | 10 of 13 wires | 1.0000 | 0.0374 | 1.448 | 5.1 | 1.2 | 7 | 6 | 38 | 86 |
| discs-05-01 | 50 | 5 | 30000 | unroutable | no layout found | unroutable | 42 of 50 wires |  | 0.0002 | 3.154 | 0.0 | 11.0 | 4 | 6 | 4 | 270 |
| discs-05-02 | 50 | 5 | 30000 | 30852 | 30833 | 30848 | 37 of 50 wires | 1.0000 | 0.5239 | 18.696 | 109.1 | 9.2 | 21 | 18 | 97 | 274 |
| discs-05-03 | 50 | 5 | 30000 | 30722 | 30722 | 30729 | 32376 | 1.0000 | 0.5041 | 23.570 | 85.5 | 8.6 | 21 | 19 | 101 | 254 |
| discs-05-04 | 50 | 5 | 30000 | 30769 | 30769 | 30777 | 45 of 50 wires | 1.0000 | 0.5361 | 21.774 | 51.9 | 8.7 | 21 | 19 | 98 | 272 |
| discs-05-05 | 50 | 5 | 30000 | 30428 | 30414 | 30423 | 44 of 50 wires | 1.0000 | 0.7584 | 15.699 | 76.2 | 12.2 | 19 | 18 | 95 | 266 |
| discs-05-06 | 50 | 5 | 30000 | 30144 | 30144 | 30148 | 32619 | 1.0000 | 0.3447 | 15.466 | 51.1 | 7.3 | 20 | 18 | 97 | 258 |
| discs-05-07 | 50 | 5 | 30000 | 30550 | 30550 | 30557 | 49 of 50 wires | 1.0000 | 0.5632 | 18.599 | 90.8 | 10.5 | 21 | 18 | 99 | 264 |
| discs-05-08 | 50 | 5 | 30000 | 30128 | 30128 | 30131 | 31433 | 1.0000 | 0.3918 | 17.438 | 79.4 | 6.4 | 19 | 17 | 100 | 247 |
| discs-05-09 | 50 | 5 | 30000 | 30862 | 30862 | 30881 | 43 of 50 wires | 1.0000 | 0.5037 | 18.787 | 84.1 | 11.1 | 21 | 18 | 102 | 274 |
| discs-05-10 | 50 | 5 | 30000 | 31233 | 31233 | 31242 | 48 of 50 wires | 1.0000 | 0.9453 | 19.137 | 85.6 | 11.9 | 20 | 20 | 98 | 269 |
| discs-10-01 | 50 | 10 | 30000 | 30764 | 30771 | 30806 | 38 of 50 wires | 1.0000 | 0.7607 | 64.409 | 84.7 | 11.5 | 22 | 20 | 108 | 272 |
| discs-10-02 | 50 | 10 | 30000 | unroutable | no layout found | unroutable | 30 of 50 wires |  | 0.0002 | 12.704 | 0.0 | 12.0 | 3 | 6 | 4 | 270 |
| discs-10-03 | 50 | 10 | 30000 | unroutable | no layout found | unroutable | 32 of 50 wires |  | 0.0002 | 10.111 | 0.0 | 13.5 | 4 | 7 | 4 | 270 |
| discs-10-04 | 50 | 10 | 30000 | unroutable | no layout found | unroutable | 36 of 50 wires |  | 0.0002 | 10.339 | 0.0 | 9.7 | 3 | 7 | 4 | 274 |
| discs-10-05 | 50 | 10 | 30000 | unroutable | no layout found | unroutable | 28 of 50 wires |  | 0.0002 | 19.685 | 0.0 | 11.5 | 4 | 7 | 3 | 271 |
| discs-10-06 | 50 | 10 | 30000 | unroutable | no layout found | unroutable | 20 of 50 wires |  | 0.0002 | 17.423 | 0.0 | 9.7 | 4 | 7 | 4 | 271 |
| discs-10-07 | 50 | 10 | 30000 | unroutable | no layout found | unroutable | 30 of 50 wires |  | 0.0002 | 26.941 | 0.0 | 16.8 | 3 | 7 | 4 | 270 |
| discs-10-08 | 50 | 10 | 30000 | unroutable | no layout found | unroutable | 23 of 50 wires |  | 0.0002 | 11.776 | 0.0 | 13.7 | 3 | 7 | 4 | 270 |
| discs-10-09 | 50 | 10 | 30000 | unroutable | no layout found | unroutable | 25 of 50 wires |  | 0.0002 | 10.010 | 0.0 | 15.8 | 3 | 7 | 3 | 271 |
| discs-10-10 | 50 | 10 | 30000 | unroutable | no layout found | unroutable | 22 of 50 wires |  | 0.0002 | 10.811 | 0.0 | 13.0 | 3 | 7 | 4 | 270 |
| discs-20-01 | 50 | 20 | 30000 | 31318 | no layout found | no layout found | 22 of 50 wires | 1.0000 | 0.9827 | 132.532 | 120.3 | 12.5 | 24 | 7 | 108 | 275 |
| discs-20-02 | 50 | 20 | 30000 | unroutable | no layout found | unroutable | 19 of 50 wires |  | 0.0004 | 76.286 | 0.0 | 13.6 | 4 | 7 | 4 | 270 |
| discs-20-03 | 50 | 20 | 30000 | unroutable | no layout found | unroutable | 28 of 50 wires |  | 0.0003 | 111.452 | 0.0 | 10.4 | 3 | 8 | 4 | 270 |
| discs-20-04 | 50 | 20 | 30000 | unroutable | no layout found | unroutable | 23 of 50 wires |  | 0.0004 | 103.653 | 0.0 | 14.7 | 3 | 7 | 4 | 274 |
| discs-20-05 | 50 | 20 | 30000 | unroutable | no layout found | unroutable | 28 of 50 wires |  | 0.0004 | 49.256 | 0.0 | 12.1 | 4 | 7 | 4 | 270 |
| discs-20-06 | 50 | 20 | 30000 | unroutable | no layout found | unroutable | 18 of 50 wires |  | 0.0004 | 81.347 | 0.0 | 15.1 | 4 | 7 | 4 | 271 |
| discs-20-07 | 50 | 20 | 30000 | unroutable | no layout found | unroutable | 26 of 50 wires |  | 0.0003 | 71.345 | 0.0 | 15.2 | 3 | 7 | 4 | 271 |
| discs-20-08 | 50 | 20 | 30000 | unroutable | no layout found | unroutable | 24 of 50 wires |  | 0.0004 | 92.922 | 0.0 | 15.6 | 3 | 7 | 4 | 270 |
| discs-20-09 | 50 | 20 | 30000 | unroutable | no layout found | unroutable | 31 of 50 wires |  | 0.0004 | 66.303 | 0.0 | 15.3 | 3 | 8 | 4 | 270 |
| discs-20-10 | 50 | 20 | 30000 | unroutable | no layout found | unroutable | 24 of 50 wires |  | 0.0004 | 45.778 | 0.0 | 9.5 | 3 | 7 | 4 | 278 |
| dense-10-11 | 50 | 10 | 30000 | 30850 | 30926 | 30864 | 40 of 50 wires | 1.0000 | 0.8210 | 13.291 | 52.9 | 14.5 | 22 | 20 | 108 | 274 |
| dense-10-12 | 50 | 10 | 30000 | 30915 | 31021 | 30931 | 40 of 50 wires | 1.0000 | 0.7919 | 86.637 | 132.5 | 11.6 | 21 | 20 | 107 | 270 |
| dense-10-14 | 50 | 10 | 30000 | 31306 | no layout found | 31418 | 38 of 50 wires | 1.0000 | 0.6144 | 25.173 | 96.2 | 13.0 | 21 | 7 | 107 | 270 |
| dense-10-16 | 50 | 10 | 30000 | 31138 | 31137 | 31253 | 37 of 50 wires | 1.0000 | 0.5548 | 78.819 | 121.5 | 11.9 | 22 | 20 | 110 | 268 |
| dense-10-18 | 50 | 10 | 30000 | 30847 | 30847 | 30921 | 35 of 50 wires | 1.0000 | 0.6377 | 106.508 | 112.2 | 9.1 | 21 | 19 | 111 | 267 |
| dense-10-19 | 50 | 10 | 30000 | 30918 | 30875 | 30938 | 38 of 50 wires | 1.0000 | 0.7346 | 92.299 | 80.2 | 9.5 | 21 | 20 | 110 | 270 |
| dense-10-21 | 50 | 10 | 30000 | 30523 | 30495 | 30508 | 41 of 50 wires | 1.0000 | 0.6405 | 69.757 | 96.1 | 8.8 | 22 | 20 | 107 | 269 |
| dense-10-22 | 50 | 10 | 30000 | 31239 | 31318 | 31403 | 32 of 50 wires | 1.0000 | 0.6079 | 66.443 | 57.9 | 8.5 | 22 | 20 | 106 | 269 |
| dense-10-23 | 50 | 10 | 30000 | 31422 | 31422 | 31436 | 44 of 50 wires | 1.0000 | 1.7217 | 119.054 | 77.7 | 12.2 | 26 | 20 | 107 | 270 |
| dense-10-24 | 50 | 10 | 30000 | 31497 | no layout found | 31517 | 30 of 50 wires | 1.0000 | 0.6324 | 12.520 | 53.6 | 8.8 | 21 | 7 | 104 | 272 |
| dense-20-14 | 50 | 20 | 30000 | 31370 | no layout found | no layout found | 32 of 50 wires | 1.0000 | 1.2332 | 96.442 | 3.9 | 9.9 | 24 | 8 | 21 | 270 |
| dense-20-19 | 50 | 20 | 30000 | no layout found | no layout found | no layout found | 23 of 50 wires |  | 1.5562 | 79.281 | 3.3 | 10.5 | 68 | 7 | 21 | 274 |
| dense-20-65 | 50 | 20 | 30000 | 31219 | no layout found | no layout found | 34 of 50 wires | 1.0000 | 2.2571 | 68.484 | 4.3 | 9.4 | 24 | 7 | 22 | 271 |
| dense-20-103 | 50 | 20 | 30000 | 31426 | no layout found | no layout found | 26 of 50 wires | 1.0000 | 1.2022 | 64.764 | 3.9 | 8.0 | 28 | 8 | 20 | 272 |
| dense-20-118 | 50 | 20 | 30000 | 31970 | no layout found | no layout found | 26 of 50 wires | 1.0000 | 1.2730 | 40.170 | 89.8 | 9.3 | 26 | 8 | 114 | 275 |
| dense-20-146 | 50 | 20 | 30000 | 32417 | no layout found | no layout found | 29 of 50 wires | 1.0000 | 0.8444 | 41.585 | 3.0 | 10.4 | 25 | 8 | 20 | 270 |
| dense-20-151 | 50 | 20 | 30000 | 31745 | no layout found | no layout found | 33 of 50 wires | 1.0000 | 1.2268 | 45.940 | 3.7 | 9.8 | 25 | 7 | 21 | 272 |
| dense-20-159 | 50 | 20 | 30000 | 31266 | no layout found | no layout found | 30 of 50 wires | 1.0000 | 1.0534 | 43.514 | 3.4 | 9.5 | 31 | 8 | 21 | 275 |
| dense-20-202 | 50 | 20 | 30000 | 31805 | no layout found | 31859 | 33 of 50 wires | 1.0000 | 1.0186 | 112.854 | 66.2 | 8.9 | 26 | 8 | 111 | 270 |
| dense-20-224 | 50 | 20 | 30000 | 31526 | no layout found | no layout found | 32 of 50 wires | 1.0000 | 1.3633 | 72.343 | 3.8 | 9.5 | 25 | 7 | 21 | 270 |
