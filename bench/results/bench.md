# Benchmark

Commit ee87b45, Apple M5, macOS 26.6.2, 2026-12-23. Regenerate everything here with `cargo run --release -p woodgrain-cli -- bench`.

Every finished layout passed the exact Rust checker, which is tested, not proved, and does not check a wire's distance from itself. Lengths are in micrometres.

## Finished

| Cases | Count | Impossible | Sides first | Rubber band | Field | 45 degrees |
|---|---|---|---|---|---|---|
| First 37 | 37 | 2 | 35 | 35 | 31 | 26 |
| 30 with 5, 10 or 20 discs | 30 | 19 | 11 | 10 | 10 | 3 |
| 20 dense, kept by the gap limits | 20 | 0 | 19 | 8 | 11 | 0 |
| 20 dense, planted around a known layout | 20 | 0 | 20 | 20 | 20 | 1 |
| All | 107 | 21 | 85 | 73 | 72 | 30 |

## Time against our own rubber-band implementation

| Cases | Count | Sides first, s | Rubber band, s | Rubber band after the impossibility test, s |
|---|---|---|---|---|
| Both finish, first 67 | 45 | 7.664 | 44.0 | 43.978 |
| Both finish, dense | 8 | 6.444 | 74.4 | 74.393 |
| Both finish, planted | 20 | 20.521 | 359.1 | 359.152 |
| Not ruled out, not finished by both | 13 | 15.543 | 60.1 | 60.124 |
| Impossible | 21 | 0.005 | 35.7 | 0.007 |

Per case, over the 73 that both finish, the rubber band takes 1.0 to 34 times as long, 5 at the median.

How optimised each router is:

- **Shared.** Sides first and rubber band draw wires with the same code: one thread per few wires, and only the wires that a change can affect are drawn again. A profile of both routers puts nearly all their time here. It has not been tuned.
- **Sides first** tests for impossibility, then moves one obstacle by one wire at a time inside limits worked out in advance. It starts from at most two places.
- **Rubber band** moves single obstacles and pairs of obstacles, by up to 8 wires for one and 2 for a pair, from up to 5 starts, and keeps the first that helps. It skips choices it has tried before, sides that send too many wires through a gap, and trials that can no longer win, and it tries several moves at once. None of that changes its results. A better search could still close some of the gap, so the ratio is about these two programs, not about rubber-band routing.
- **Field and 45 degrees** are plain versions with several threads. Three cases ran at once, so their times in the table are rough. The 45-degree router tries 8 net orders, with rip-up and retry.

## Length

On the 73 cases both finish, sides first totals 1421571 and rubber band 1421433 (+0.0097%). Sides first is shorter on 7, longer on 20 and within 0.001% on the rest.

No layout can be shorter than straight lines from pin to pin. Sides first is 1.35% above that at the median and 8.06% at worst. The bound ignores obstacles and spacing, so the shortest legal layout may be well above it.

## Where sides first loses

- `wide-border`: slower than rubber band.
- `discs-05-02`: 0.061% longer than rubber band; 0.012% longer than field.
- `discs-05-05`: 0.047% longer than rubber band; 0.018% longer than field.
- `dense-10-16`: 0.002% longer than rubber band.
- `dense-10-19`: 0.140% longer than rubber band.
- `dense-10-21`: 0.091% longer than rubber band; 0.049% longer than field.
- `dense-10-23`: 0.002% longer than rubber band.
- `planted-10-02`: 0.134% longer than rubber band; 0.107% longer than field.
- `planted-10-03`: 0.158% longer than rubber band; 0.164% longer than field.
- `planted-10-04`: 0.147% longer than rubber band; 0.139% longer than field.
- `planted-10-05`: 0.012% longer than rubber band.
- `planted-10-06`: 0.001% longer than rubber band.
- `planted-10-07`: 0.224% longer than rubber band; 0.202% longer than field.
- `planted-10-08`: 0.069% longer than rubber band; 0.137% longer than field.
- `planted-10-09`: 0.128% longer than rubber band; 0.090% longer than field.
- `planted-10-10`: 0.078% longer than rubber band; 0.055% longer than field.
- `planted-20-01`: 0.017% longer than rubber band.
- `planted-20-05`: 0.112% longer than rubber band; 0.029% longer than field.
- `planted-20-06`: 0.042% longer than rubber band.
- `planted-20-09`: 0.004% longer than rubber band.
- `planted-20-10`: 0.051% longer than rubber band.
- `dense-20-19`: not ruled out, and sides first finds no layout.

## Net order

The 45-degree router, one pass with no rip-up, on 100 random net orders for each of the 86 cases that are not ruled out. It finishes every wire in 501 of 8600 runs (6%), and on 83 cases the number of finished wires depends on the order. Sides first has no net order. Rip-up and retry repairs many of these runs: see the 45 degrees column.

![Wires finished by net order](orders.svg)

## Every case

Lengths, then the smallest gap between centre lines of the sides-first layout as a share of the pitch, then seconds and peak memory in MB. The gaps are measured in floating point.

| Case | Wires | Obstacles | Lower bound | Sides first | Rubber band | Field | 45 degrees | Gap / pitch | Sides, s | Rubber, s | Field, s | 45, s | Sides, MB | Rubber, MB | Field, MB | 45, MB |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| proto-a | 50 | 1 | 30000 | 30140 | 30140 | 30141 | 31036 | 1.0000 | 0.1882 | 0.205 | 64.7 | 7.6 | 18 | 17 | 95 | 238 |
| proto-b | 50 | 1 | 30150 | 30291 | 30291 | 30292 | 31408 | 1.0000 | 0.1875 | 0.206 | 70.7 | 8.4 | 19 | 17 | 96 | 250 |
| proto-c | 50 | 1 | 30000 | 31016 | 31016 | 31036 | 30 of 50 wires | 1.0000 | 0.1972 | 0.209 | 40.7 | 29.5 | 19 | 17 | 90 | 611 |
| odd-1 | 1 | 1 | 300 | 305 | 305 | 305 | 322 |  | 0.0002 | 0.000 | 7.3 | 0.0 | 4 | 4 | 43 | 70 |
| odd-3 | 3 | 1 | 900 | 912 | 912 | 918 | 960 | 1.0000 | 0.0017 | 0.002 | 6.4 | 0.1 | 4 | 4 | 44 | 92 |
| odd-51 | 51 | 1 | 15300 | 15336 | 15336 | 15337 | 15563 | 1.0000 | 0.1990 | 0.204 | 8.1 | 4.3 | 18 | 16 | 42 | 101 |
| square-corner | 9 | 1 | 1080 | 1090 | 1090 | 1095 | 1159 | 1.0000 | 0.0089 | 0.009 | 0.2 | 0.1 | 5 | 5 | 10 | 19 |
| wide-border | 21 | 1 | 6300 | 6342 | 6342 | 6343 | 14 of 21 wires | 1.0000 | 0.0452 | 0.045 | 3.3 | 1.2 | 8 | 7 | 31 | 52 |
| offset-36 | 8 | 0 | 1626 | 1626 | 1626 | 1626 | 1719 | 2.9525 | 0.0023 | 0.003 | 0.0 | 0.0 | 4 | 4 | 4 | 38 |
| offset-blocked | 21 | 1 | 6425 | 6445 | 6445 | 6445 | 6822 | 1.0000 | 0.0350 | 0.038 | 6.6 | 1.8 | 8 | 7 | 40 | 75 |
| uneven-pins | 5 | 1 | 1002 | 1003 | 1003 | 1003 | 1030 | 1.0000 | 0.0031 | 0.004 | 66.0 | 0.0 | 4 | 4 | 18 | 26 |
| touching | 11 | 4 | 3300 | 3309 | 3309 | 3310 | 3389 | 1.0000 | 0.0183 | 0.034 | 2.7 | 0.5 | 6 | 6 | 34 | 61 |
| three-discs | 25 | 3 | 10000 | 10122 | 10122 | 10126 | 10864 | 1.0000 | 0.0867 | 0.389 | 9.9 | 2.6 | 9 | 10 | 43 | 105 |
| column | 20 | 3 | 6000 | 6031 | 6031 | 6034 | 6212 | 1.0000 | 0.0638 | 0.112 | 21.5 | 0.7 | 8 | 8 | 29 | 62 |
| l-shape | 17 | 1 | 5100 | 5241 | 5241 | 5247 | 5546 | 1.0000 | 0.0381 | 0.052 | 2.1 | 0.9 | 7 | 7 | 33 | 63 |
| slot-exact | 10 | 2 | 2400 | 2403 | 2403 | no layout found | 2441 | 1.0000 | 0.0122 | 0.014 | 8.6 | 0.4 | 5 | 5 | 9 | 42 |
| slot-minus-1nm | 10 | 2 | 2400 | unroutable | no layout found | unroutable | 9 of 10 wires |  | 0.0000 | 0.007 | 0.0 | 0.6 | 4 | 5 | 4 | 43 |
| slot-plus-1pc | 10 | 2 | 2400 | 2403 | 2403 | 2404 | 2441 | 1.0000 | 0.0124 | 0.014 | 17.2 | 0.3 | 5 | 5 | 11 | 42 |
| split-exact | 20 | 1 | 6000 | 6459 | 6459 | no layout found | 12 of 20 wires | 1.0000 | 0.0319 | 0.044 | 14.8 | 3.5 | 7 | 7 | 11 | 159 |
| split-minus-1nm | 20 | 1 | 6000 | unroutable | no layout found | unroutable | 12 of 20 wires |  | 0.0000 | 0.008 | 0.0 | 4.4 | 4 | 4 | 4 | 160 |
| small-clearance-slot | 10 | 2 | 2400 | 2403 | 2403 | no layout found | 2437 | 1.0000 | 0.0123 | 0.012 | 0.1 | 0.5 | 5 | 5 | 6 | 42 |
| random-01 | 8 | 3 | 3043 | 3043 | 3043 | 3043 | 3093 | 1.4244 | 0.0072 | 0.014 | 2.4 | 0.1 | 5 | 5 | 46 | 79 |
| random-02 | 15 | 2 | 3902 | 3944 | 3944 | 3950 | 13 of 15 wires | 1.0000 | 0.0339 | 0.093 | 8.8 | 0.6 | 6 | 7 | 32 | 72 |
| random-03 | 27 | 4 | 7020 | 7173 | 7173 | 7181 | 20 of 27 wires | 1.0000 | 0.1285 | 0.592 | 6.5 | 0.9 | 11 | 12 | 28 | 65 |
| random-04 | 15 | 3 | 4801 | 4858 | 4858 | 4861 | 5105 | 1.0000 | 0.0298 | 0.078 | 3.7 | 0.5 | 7 | 7 | 36 | 78 |
| random-05 | 16 | 5 | 5121 | 5172 | 5172 | 5177 | 5487 | 1.0000 | 0.0514 | 0.131 | 4.8 | 0.6 | 7 | 8 | 36 | 79 |
| random-06 | 15 | 3 | 5715 | 5749 | 5749 | 5752 | 6005 | 1.0000 | 0.0447 | 0.119 | 2.5 | 0.8 | 7 | 7 | 45 | 89 |
| random-07 | 15 | 1 | 4805 | 4805 | 4805 | 4805 | 4887 | 1.0001 | 0.0170 | 0.018 | 1.7 | 0.0 | 6 | 6 | 42 | 69 |
| random-08 | 24 | 4 | 8656 | 8690 | 8690 | no layout found | 23 of 24 wires | 1.0000 | 0.0852 | 0.118 | 98.1 | 2.2 | 10 | 10 | 39 | 85 |
| random-09 | 33 | 5 | 7947 | 8078 | 8078 | 8110 | 25 of 33 wires | 1.0000 | 0.2021 | 0.490 | 17.3 | 1.5 | 14 | 15 | 36 | 72 |
| random-10 | 31 | 3 | 9310 | 9357 | 9357 | 9361 | 27 of 31 wires | 1.0000 | 0.1074 | 0.246 | 6.6 | 1.8 | 13 | 13 | 39 | 88 |
| random-11 | 11 | 4 | 4186 | 4234 | 4234 | 4237 | 4410 | 1.0000 | 0.0324 | 0.091 | 5.9 | 0.6 | 6 | 6 | 39 | 81 |
| random-12 | 21 | 1 | 5476 | 5480 | 5480 | 5481 | 5636 | 1.0000 | 0.0363 | 0.036 | 1.3 | 0.9 | 8 | 7 | 27 | 57 |
| random-13 | 21 | 5 | 6314 | 6332 | 6332 | 6337 | 6515 | 1.0000 | 0.0795 | 0.323 | 3.1 | 1.0 | 9 | 10 | 37 | 67 |
| random-14 | 27 | 2 | 7061 | 7061 | 7061 | 7062 | 7333 | 1.0001 | 0.0550 | 0.073 | 0.9 | 0.9 | 10 | 10 | 38 | 62 |
| random-15 | 21 | 4 | 8005 | 8033 | 8033 | 8034 | 8329 | 1.0000 | 0.0544 | 0.149 | 3.4 | 1.6 | 9 | 9 | 47 | 85 |
| random-16 | 13 | 3 | 4684 | 4785 | 4785 | 4792 | 10 of 13 wires | 1.0000 | 0.0354 | 0.188 | 5.8 | 1.3 | 6 | 7 | 39 | 87 |
| discs-05-01 | 50 | 5 | 30000 | unroutable | no layout found | unroutable | 42 of 50 wires |  | 0.0002 | 0.547 | 0.0 | 16.0 | 4 | 8 | 4 | 268 |
| discs-05-02 | 50 | 5 | 30000 | 30852 | 30833 | 30848 | 37 of 50 wires | 1.0000 | 0.7317 | 4.092 | 135.8 | 11.0 | 20 | 21 | 93 | 270 |
| discs-05-03 | 50 | 5 | 30000 | 30722 | 30722 | 30729 | 32376 | 1.0000 | 0.5001 | 3.937 | 103.5 | 13.3 | 20 | 20 | 97 | 256 |
| discs-05-04 | 50 | 5 | 30000 | 30769 | 30769 | 30777 | 45 of 50 wires | 1.0000 | 0.7294 | 2.343 | 68.8 | 11.4 | 20 | 20 | 100 | 270 |
| discs-05-05 | 50 | 5 | 30000 | 30428 | 30414 | 30423 | 44 of 50 wires | 1.0000 | 0.4779 | 4.160 | 100.4 | 12.6 | 21 | 20 | 93 | 265 |
| discs-05-06 | 50 | 5 | 30000 | 30144 | 30144 | 30148 | 32619 | 1.0000 | 0.3185 | 2.306 | 71.7 | 8.1 | 18 | 19 | 99 | 260 |
| discs-05-07 | 50 | 5 | 30000 | 30550 | 30550 | 30557 | 49 of 50 wires | 1.0000 | 0.5336 | 4.188 | 105.8 | 11.3 | 21 | 21 | 94 | 264 |
| discs-05-08 | 50 | 5 | 30000 | 30128 | 30128 | 30131 | 31433 | 1.0000 | 0.3662 | 2.181 | 80.0 | 8.3 | 20 | 19 | 99 | 244 |
| discs-05-09 | 50 | 5 | 30000 | 30862 | 30862 | 30881 | 43 of 50 wires | 1.0000 | 0.4812 | 3.303 | 87.8 | 14.7 | 20 | 22 | 98 | 269 |
| discs-05-10 | 50 | 5 | 30000 | 31233 | 31233 | 31242 | 48 of 50 wires | 1.0000 | 0.6130 | 3.435 | 94.5 | 17.0 | 21 | 22 | 98 | 263 |
| discs-10-01 | 50 | 10 | 30000 | 30764 | 30771 | 30806 | 38 of 50 wires | 1.0000 | 0.7683 | 9.671 | 94.3 | 10.6 | 22 | 23 | 101 | 272 |
| discs-10-02 | 50 | 10 | 30000 | unroutable | no layout found | unroutable | 30 of 50 wires |  | 0.0002 | 0.499 | 0.0 | 19.4 | 4 | 9 | 4 | 270 |
| discs-10-03 | 50 | 10 | 30000 | unroutable | no layout found | unroutable | 32 of 50 wires |  | 0.0002 | 0.556 | 0.0 | 17.9 | 4 | 8 | 4 | 269 |
| discs-10-04 | 50 | 10 | 30000 | unroutable | no layout found | unroutable | 36 of 50 wires |  | 0.0002 | 1.153 | 0.0 | 13.7 | 4 | 9 | 4 | 271 |
| discs-10-05 | 50 | 10 | 30000 | unroutable | no layout found | unroutable | 28 of 50 wires |  | 0.0002 | 0.470 | 0.0 | 13.2 | 4 | 8 | 4 | 273 |
| discs-10-06 | 50 | 10 | 30000 | unroutable | no layout found | unroutable | 20 of 50 wires |  | 0.0002 | 0.525 | 0.0 | 11.8 | 4 | 9 | 4 | 272 |
| discs-10-07 | 50 | 10 | 30000 | unroutable | no layout found | unroutable | 30 of 50 wires |  | 0.0002 | 3.613 | 0.0 | 21.7 | 4 | 10 | 4 | 272 |
| discs-10-08 | 50 | 10 | 30000 | unroutable | no layout found | unroutable | 23 of 50 wires |  | 0.0002 | 0.256 | 0.0 | 17.0 | 4 | 8 | 4 | 269 |
| discs-10-09 | 50 | 10 | 30000 | unroutable | no layout found | unroutable | 25 of 50 wires |  | 0.0002 | 0.960 | 0.0 | 17.2 | 4 | 9 | 4 | 275 |
| discs-10-10 | 50 | 10 | 30000 | unroutable | no layout found | unroutable | 22 of 50 wires |  | 0.0002 | 0.810 | 0.0 | 14.9 | 4 | 8 | 4 | 270 |
| discs-20-01 | 50 | 20 | 30000 | 31318 | no layout found | no layout found | 22 of 50 wires | 1.0000 | 0.9165 | 12.445 | 106.7 | 13.9 | 29 | 15 | 111 | 271 |
| discs-20-02 | 50 | 20 | 30000 | unroutable | no layout found | unroutable | 19 of 50 wires |  | 0.0004 | 0.681 | 0.0 | 13.5 | 4 | 10 | 4 | 270 |
| discs-20-03 | 50 | 20 | 30000 | unroutable | no layout found | unroutable | 28 of 50 wires |  | 0.0004 | 4.482 | 0.0 | 10.3 | 4 | 12 | 4 | 271 |
| discs-20-04 | 50 | 20 | 30000 | unroutable | no layout found | unroutable | 23 of 50 wires |  | 0.0003 | 5.775 | 0.0 | 13.5 | 4 | 13 | 4 | 275 |
| discs-20-05 | 50 | 20 | 30000 | unroutable | no layout found | unroutable | 28 of 50 wires |  | 0.0004 | 0.998 | 0.0 | 10.4 | 4 | 10 | 4 | 271 |
| discs-20-06 | 50 | 20 | 30000 | unroutable | no layout found | unroutable | 18 of 50 wires |  | 0.0003 | 1.830 | 0.0 | 12.9 | 4 | 11 | 4 | 272 |
| discs-20-07 | 50 | 20 | 30000 | unroutable | no layout found | unroutable | 26 of 50 wires |  | 0.0004 | 5.126 | 0.0 | 13.6 | 4 | 11 | 4 | 272 |
| discs-20-08 | 50 | 20 | 30000 | unroutable | no layout found | unroutable | 24 of 50 wires |  | 0.0004 | 2.167 | 0.0 | 14.3 | 4 | 12 | 4 | 270 |
| discs-20-09 | 50 | 20 | 30000 | unroutable | no layout found | unroutable | 31 of 50 wires |  | 0.0004 | 3.842 | 0.0 | 16.8 | 4 | 12 | 4 | 271 |
| discs-20-10 | 50 | 20 | 30000 | unroutable | no layout found | unroutable | 24 of 50 wires |  | 0.0004 | 1.439 | 0.0 | 12.2 | 4 | 9 | 4 | 275 |
| dense-10-11 | 50 | 10 | 30000 | 30850 | 30926 | 30864 | 40 of 50 wires | 1.0000 | 0.9309 | 2.907 | 59.4 | 15.6 | 22 | 23 | 99 | 275 |
| dense-10-12 | 50 | 10 | 30000 | 30915 | 31021 | 30931 | 40 of 50 wires | 1.0000 | 0.9250 | 9.325 | 147.6 | 10.7 | 22 | 23 | 99 | 269 |
| dense-10-14 | 50 | 10 | 30000 | 31306 | no layout found | 31418 | 38 of 50 wires | 1.0000 | 0.7381 | 2.718 | 114.4 | 13.5 | 22 | 9 | 102 | 270 |
| dense-10-16 | 50 | 10 | 30000 | 31138 | 31137 | 31253 | 37 of 50 wires | 1.0000 | 0.6536 | 13.239 | 134.1 | 12.4 | 21 | 23 | 93 | 268 |
| dense-10-18 | 50 | 10 | 30000 | 30847 | 30847 | 30921 | 35 of 50 wires | 1.0000 | 0.6656 | 12.307 | 108.9 | 10.5 | 20 | 22 | 103 | 267 |
| dense-10-19 | 50 | 10 | 30000 | 30918 | 30875 | 30938 | 38 of 50 wires | 1.0000 | 0.8691 | 12.395 | 80.2 | 9.8 | 20 | 22 | 105 | 270 |
| dense-10-21 | 50 | 10 | 30000 | 30523 | 30495 | 30508 | 41 of 50 wires | 1.0000 | 0.7880 | 9.357 | 93.8 | 9.9 | 20 | 21 | 103 | 269 |
| dense-10-22 | 50 | 10 | 30000 | 31239 | 31318 | 31403 | 32 of 50 wires | 1.0000 | 0.6869 | 4.890 | 60.4 | 10.0 | 22 | 22 | 108 | 270 |
| dense-10-23 | 50 | 10 | 30000 | 31422 | 31422 | 31436 | 44 of 50 wires | 1.0000 | 0.9247 | 9.971 | 79.5 | 14.6 | 21 | 23 | 113 | 269 |
| dense-10-24 | 50 | 10 | 30000 | 31497 | no layout found | 31517 | 30 of 50 wires | 1.0000 | 0.6291 | 0.946 | 49.1 | 12.4 | 23 | 9 | 108 | 272 |
| dense-20-14 | 50 | 20 | 30000 | 31370 | no layout found | no layout found | 32 of 50 wires | 1.0000 | 1.1546 | 11.349 | 3.8 | 12.3 | 25 | 14 | 22 | 270 |
| dense-20-19 | 50 | 20 | 30000 | no layout found | no layout found | no layout found | 23 of 50 wires |  | 1.7131 | 1.051 | 3.2 | 13.4 | 56 | 11 | 21 | 273 |
| dense-20-65 | 50 | 20 | 30000 | 31219 | no layout found | no layout found | 34 of 50 wires | 1.0000 | 2.0230 | 2.206 | 2.7 | 13.4 | 28 | 10 | 22 | 275 |
| dense-20-103 | 50 | 20 | 30000 | 31426 | no layout found | no layout found | 26 of 50 wires | 1.0000 | 1.2548 | 3.800 | 2.6 | 12.7 | 25 | 12 | 21 | 273 |
| dense-20-118 | 50 | 20 | 30000 | 31970 | no layout found | no layout found | 26 of 50 wires | 1.0000 | 1.2654 | 3.371 | 107.0 | 14.1 | 25 | 12 | 111 | 271 |
| dense-20-146 | 50 | 20 | 30000 | 32417 | no layout found | no layout found | 29 of 50 wires | 1.0000 | 0.8774 | 2.698 | 1.8 | 12.7 | 26 | 11 | 21 | 271 |
| dense-20-151 | 50 | 20 | 30000 | 31745 | no layout found | no layout found | 33 of 50 wires | 1.0000 | 1.2927 | 1.395 | 2.0 | 12.3 | 28 | 10 | 21 | 275 |
| dense-20-159 | 50 | 20 | 30000 | 31266 | no layout found | no layout found | 30 of 50 wires | 1.0000 | 1.1024 | 2.301 | 3.5 | 11.0 | 27 | 10 | 22 | 271 |
| dense-20-202 | 50 | 20 | 30000 | 31805 | no layout found | 31859 | 33 of 50 wires | 1.0000 | 1.0965 | 14.006 | 86.5 | 13.2 | 28 | 17 | 109 | 271 |
| dense-20-224 | 50 | 20 | 30000 | 31526 | no layout found | no layout found | 32 of 50 wires | 1.0000 | 1.4792 | 1.833 | 3.9 | 10.7 | 24 | 11 | 21 | 270 |
| planted-10-01 | 50 | 10 | 30000 | 30253 | 30253 | 30334 | 44 of 50 wires | 1.0000 | 0.4502 | 2.230 | 70.8 | 11.1 | 20 | 20 | 111 | 265 |
| planted-10-02 | 50 | 10 | 30000 | 30245 | 30205 | 30213 | 47 of 50 wires | 1.0000 | 0.6470 | 10.094 | 36.7 | 10.1 | 21 | 22 | 112 | 263 |
| planted-10-03 | 50 | 10 | 30000 | 30363 | 30315 | 30313 | 45 of 50 wires | 1.0000 | 0.6312 | 12.609 | 67.8 | 10.1 | 22 | 23 | 110 | 267 |
| planted-10-04 | 50 | 10 | 30000 | 30342 | 30298 | 30300 | 44 of 50 wires | 1.0000 | 1.1465 | 7.433 | 102.1 | 9.8 | 20 | 21 | 103 | 266 |
| planted-10-05 | 50 | 10 | 30000 | 30472 | 30469 | 30482 | 44 of 50 wires | 1.0000 | 0.7899 | 26.472 | 80.6 | 6.7 | 22 | 22 | 106 | 263 |
| planted-10-06 | 50 | 10 | 30000 | 30319 | 30318 | 30342 | 38 of 50 wires | 1.0000 | 0.7123 | 13.932 | 44.1 | 7.6 | 21 | 23 | 102 | 268 |
| planted-10-07 | 50 | 10 | 30000 | 30454 | 30386 | 30393 | 43 of 50 wires | 1.0000 | 0.6895 | 13.542 | 80.2 | 8.6 | 22 | 22 | 104 | 261 |
| planted-10-08 | 50 | 10 | 30000 | 30368 | 30347 | 30327 | 46 of 50 wires | 1.0000 | 0.9283 | 7.189 | 88.3 | 8.0 | 22 | 22 | 102 | 264 |
| planted-10-09 | 50 | 10 | 30000 | 30399 | 30361 | 30372 | 31701 | 1.0000 | 0.8536 | 15.551 | 85.3 | 7.9 | 20 | 20 | 103 | 245 |
| planted-10-10 | 50 | 10 | 30000 | 30308 | 30285 | 30292 | 49 of 50 wires | 1.0000 | 0.6899 | 14.543 | 69.0 | 14.3 | 21 | 20 | 110 | 265 |
| planted-20-01 | 50 | 20 | 30000 | 30358 | 30352 | 30440 | 38 of 50 wires | 1.0000 | 1.2109 | 29.657 | 147.0 | 10.0 | 23 | 30 | 97 | 268 |
| planted-20-02 | 50 | 20 | 30000 | 30325 | 30341 | 30383 | 37 of 50 wires | 1.0000 | 1.1026 | 22.013 | 118.1 | 9.2 | 23 | 30 | 109 | 270 |
| planted-20-03 | 50 | 20 | 30000 | 30465 | 30504 | 30474 | 38 of 50 wires | 1.0000 | 2.0288 | 23.348 | 68.9 | 9.9 | 27 | 29 | 118 | 264 |
| planted-20-04 | 50 | 20 | 30000 | 30487 | 30487 | 30557 | 33 of 50 wires | 1.0000 | 0.8529 | 18.255 | 95.4 | 12.0 | 25 | 30 | 110 | 266 |
| planted-20-05 | 50 | 20 | 30000 | 30423 | 30389 | 30414 | 35 of 50 wires | 1.0000 | 1.3662 | 30.540 | 68.8 | 9.7 | 24 | 31 | 118 | 266 |
| planted-20-06 | 50 | 20 | 30000 | 30650 | 30638 | 30716 | 33 of 50 wires | 1.0000 | 2.1148 | 22.450 | 60.0 | 12.1 | 28 | 30 | 109 | 268 |
| planted-20-07 | 50 | 20 | 30000 | 30442 | 30444 | 30494 | 37 of 50 wires | 1.0000 | 1.0392 | 21.361 | 89.6 | 9.3 | 27 | 27 | 100 | 266 |
| planted-20-08 | 50 | 20 | 30000 | 30225 | 30225 | 30278 | 36 of 50 wires | 1.0000 | 0.9510 | 29.564 | 105.0 | 7.4 | 24 | 29 | 100 | 268 |
| planted-20-09 | 50 | 20 | 30000 | 30290 | 30289 | 30323 | 32 of 50 wires | 1.0000 | 1.0738 | 23.436 | 90.2 | 7.6 | 23 | 28 | 110 | 270 |
| planted-20-10 | 50 | 20 | 30000 | 30404 | 30388 | 30439 | 39 of 50 wires | 1.0000 | 1.2427 | 14.928 | 31.4 | 5.1 | 24 | 27 | 111 | 267 |
