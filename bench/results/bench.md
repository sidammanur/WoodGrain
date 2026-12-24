# Benchmark

Sides first and the rubber band: commit 621d21b, Apple M5, macOS 26.6.2, 2026-12-23, on mains power, one at a time.

The field router, the 45-degree router and the random net orders come from an earlier run: commit 17ed967, Apple M5, macOS 26.6.2, 2026-12-23. Three cases ran at once, so their times are rough and should not be set against the others.

`woodgrain bench` regenerates everything here. `woodgrain bench quick` runs only sides first and the rubber band and keeps the rest.

**Against our own rubber-band implementation, sides first is about 5x faster at the median**, over the 73 cases both finish. It draws 3620 choices of sides on them, and the rubber band 172487.

Sides first finished all 86 cases it didn't rule out in this 107-case benchmark; the rubber band finished 73. Both finish all 20 independently built cases. Our own gap limits chose the other dense set, where they finish 20 and 8. Of 1,519 small test cases it didn't rule out, there is 1 it can't draw.

Every finished layout passed the exact Rust checker, which is tested, not proved, and does not check a wire's distance from itself. Lengths are in micrometres.

## Finished

| Cases | Count | Impossible | Sides first | Rubber band | Field | 45 degrees |
|---|---|---|---|---|---|---|
| First 37 | 37 | 2 | 35 | 35 | 31 | 26 |
| 30 with 5, 10 or 20 discs | 30 | 19 | 11 | 10 | 10 | 3 |
| 20 dense, kept by the gap limits | 20 | 0 | 20 | 8 | 11 | 0 |
| 20 dense, planted around a known layout | 20 | 0 | 20 | 20 | 20 | 1 |
| All | 107 | 21 | 86 | 73 | 72 | 30 |

## Time against our own rubber-band implementation

| Cases | Count | Sides first, s | Rubber band, s | Rubber band after the impossibility test, s |
|---|---|---|---|---|
| Both finish, first 67 | 45 | 6.819 | 40.7 | 40.659 |
| Both finish, dense | 8 | 5.677 | 64.0 | 64.038 |
| Both finish, planted | 20 | 17.428 | 311.8 | 311.841 |
| Not ruled out, not finished by both | 13 | 20.451 | 74.0 | 73.971 |
| Impossible | 21 | 0.005 | 46.0 | 0.006 |

Per case, over the 73 that both finish, the rubber band takes 1.0 to 31 times as long, 5.1 at the median.

The ratio grows with the number of obstacles:

| Obstacles | Cases both finish | Rubber band time / sides first time, median | Range |
|---|---|---|---|
| 0 to 1 | 15 | 1.1 | 1.0 to 1.6 |
| 2 to 5 | 29 | 2.8 | 1.0 to 8.3 |
| 10 | 19 | 13.9 | 2.3 to 30.3 |
| 20 | 10 | 21.0 | 9.7 to 30.8 |

How optimised each router is:

- **Shared.** Sides first and rubber band draw wires with the same code: one thread per few wires, and only the wires that a change can affect are drawn again. A profile of both routers puts nearly all their time here. It has not been tuned. If a router finds no layout, it searches again and lets wires turn back in x.
- **Sides first** tests for impossibility, then moves one obstacle by one wire at a time inside limits worked out in advance. It starts from at most two places.
- **Rubber band** moves single obstacles and pairs of obstacles, by up to 8 wires for one and 2 for a pair, from up to 5 starts, and keeps the first that helps. It skips choices it has tried before, sides that send too many wires through a gap, and trials that can no longer win, and it tries several moves at once. None of that changes its results. A better search could still close some of the gap, so the ratio is about these two programs, not about rubber-band routing.
- **Field and 45 degrees** are plain versions with several threads. Three cases ran at once, so their times in the table are rough. The 45-degree router tries 8 net orders, with rip-up and retry.

## Length

On the 73 cases both finish, sides first totals 1421571 and rubber band 1421433 (+0.0097%). Sides first is shorter on 7, longer on 20 and within 0.001% on the rest.

No layout can be shorter than straight lines from pin to pin. Sides first is 1.41% above that at the median and 11.22% at worst. The bound ignores obstacles and spacing, so the shortest legal layout may be well above it.

## Where sides first loses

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

## Net order

The 45-degree router, one pass with no rip-up, on 100 random net orders for each of the 86 cases that are not ruled out. It finishes every wire in 501 of 8600 runs (6%), and on 83 cases the number of finished wires depends on the order. Sides first has no net order. Rip-up and retry repairs many of these runs: see the 45 degrees column.

![Wires finished by net order](orders.svg)

## Every case

Lengths, then the smallest gap between centre lines of the sides-first layout as a share of the pitch, then seconds and peak memory in MB. The gaps are measured in floating point.

| Case | Wires | Obstacles | Lower bound | Sides first | Rubber band | Field | 45 degrees | Gap / pitch | Sides, s | Rubber, s | Field, s | 45, s | Sides, MB | Rubber, MB | Field, MB | 45, MB |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| proto-a | 50 | 1 | 30000 | 30140 | 30140 | 30141 | 31036 | 1.0000 | 0.1858 | 0.205 | 63.8 | 12.9 | 19 | 19 | 93 | 239 |
| proto-b | 50 | 1 | 30150 | 30291 | 30291 | 30292 | 31408 | 1.0000 | 0.1868 | 0.208 | 69.1 | 15.6 | 20 | 17 | 100 | 251 |
| proto-c | 50 | 1 | 30000 | 31016 | 31016 | 31036 | 30 of 50 wires | 1.0000 | 0.1986 | 0.214 | 43.7 | 39.1 | 19 | 17 | 99 | 612 |
| odd-1 | 1 | 1 | 300 | 305 | 305 | 305 | 322 |  | 0.0002 | 0.000 | 11.0 | 0.0 | 5 | 4 | 46 | 82 |
| odd-3 | 3 | 1 | 900 | 912 | 912 | 918 | 960 | 1.0000 | 0.0016 | 0.002 | 8.6 | 0.1 | 4 | 4 | 42 | 93 |
| odd-51 | 51 | 1 | 15300 | 15336 | 15336 | 15337 | 15563 | 1.0000 | 0.1988 | 0.213 | 9.1 | 2.9 | 17 | 16 | 46 | 102 |
| square-corner | 9 | 1 | 1080 | 1090 | 1090 | 1095 | 1159 | 1.0000 | 0.0085 | 0.009 | 0.3 | 0.1 | 5 | 5 | 11 | 19 |
| wide-border | 21 | 1 | 6300 | 6342 | 6342 | 6343 | 14 of 21 wires | 1.0000 | 0.0460 | 0.047 | 3.5 | 1.2 | 8 | 7 | 26 | 53 |
| offset-36 | 8 | 0 | 1626 | 1626 | 1626 | 1626 | 1719 | 2.9525 | 0.0022 | 0.002 | 0.0 | 0.0 | 4 | 4 | 4 | 37 |
| offset-blocked | 21 | 1 | 6425 | 6445 | 6445 | 6445 | 6822 | 1.0000 | 0.0362 | 0.037 | 6.4 | 1.3 | 8 | 7 | 39 | 75 |
| uneven-pins | 5 | 1 | 1002 | 1003 | 1003 | 1003 | 1030 | 1.0000 | 0.0033 | 0.004 | 73.8 | 0.0 | 5 | 4 | 20 | 25 |
| touching | 11 | 4 | 3300 | 3309 | 3309 | 3310 | 3389 | 1.0000 | 0.0190 | 0.036 | 2.4 | 0.5 | 6 | 6 | 33 | 61 |
| three-discs | 25 | 3 | 10000 | 10122 | 10122 | 10126 | 10864 | 1.0000 | 0.0851 | 0.354 | 13.0 | 2.9 | 9 | 10 | 42 | 107 |
| column | 20 | 3 | 6000 | 6031 | 6031 | 6034 | 6212 | 1.0000 | 0.0637 | 0.108 | 25.2 | 0.8 | 8 | 8 | 30 | 62 |
| l-shape | 17 | 1 | 5100 | 5241 | 5241 | 5247 | 5546 | 1.0000 | 0.0361 | 0.039 | 2.5 | 0.8 | 7 | 6 | 30 | 56 |
| slot-exact | 10 | 2 | 2400 | 2403 | 2403 | no layout found | 2441 | 1.0000 | 0.0122 | 0.013 | 8.4 | 0.4 | 5 | 5 | 10 | 42 |
| slot-minus-1nm | 10 | 2 | 2400 | unroutable | no layout found | unroutable | 9 of 10 wires |  | 0.0000 | 0.012 | 0.0 | 0.5 | 4 | 6 | 4 | 43 |
| slot-plus-1pc | 10 | 2 | 2400 | 2403 | 2403 | 2404 | 2441 | 1.0000 | 0.0121 | 0.014 | 20.0 | 0.3 | 5 | 5 | 9 | 42 |
| split-exact | 20 | 1 | 6000 | 6459 | 6459 | no layout found | 12 of 20 wires | 1.0000 | 0.0327 | 0.034 | 16.8 | 3.8 | 7 | 7 | 11 | 161 |
| split-minus-1nm | 20 | 1 | 6000 | unroutable | no layout found | unroutable | 12 of 20 wires |  | 0.0000 | 0.025 | 0.0 | 3.6 | 4 | 5 | 4 | 160 |
| small-clearance-slot | 10 | 2 | 2400 | 2403 | 2403 | no layout found | 2437 | 1.0000 | 0.0125 | 0.013 | 0.1 | 0.4 | 5 | 5 | 7 | 38 |
| random-01 | 8 | 3 | 3043 | 3043 | 3043 | 3043 | 3093 | 1.4244 | 0.0073 | 0.015 | 2.0 | 0.1 | 5 | 5 | 41 | 65 |
| random-02 | 15 | 2 | 3902 | 3944 | 3944 | 3950 | 13 of 15 wires | 1.0000 | 0.0343 | 0.094 | 7.3 | 0.5 | 6 | 6 | 33 | 72 |
| random-03 | 27 | 4 | 7020 | 7173 | 7173 | 7181 | 20 of 27 wires | 1.0000 | 0.1240 | 0.539 | 4.9 | 1.1 | 11 | 12 | 30 | 65 |
| random-04 | 15 | 3 | 4801 | 4858 | 4858 | 4861 | 5105 | 1.0000 | 0.0303 | 0.083 | 3.8 | 0.7 | 6 | 7 | 36 | 79 |
| random-05 | 16 | 5 | 5121 | 5172 | 5172 | 5177 | 5487 | 1.0000 | 0.0511 | 0.126 | 5.0 | 0.6 | 7 | 8 | 38 | 79 |
| random-06 | 15 | 3 | 5715 | 5749 | 5749 | 5752 | 6005 | 1.0000 | 0.0385 | 0.108 | 2.5 | 0.8 | 6 | 7 | 43 | 88 |
| random-07 | 15 | 1 | 4805 | 4805 | 4805 | 4805 | 4887 | 1.0001 | 0.0169 | 0.018 | 1.5 | 0.1 | 6 | 6 | 39 | 64 |
| random-08 | 24 | 4 | 8656 | 8690 | 8690 | no layout found | 23 of 24 wires | 1.0000 | 0.0820 | 0.113 | 97.4 | 2.3 | 10 | 10 | 41 | 85 |
| random-09 | 33 | 5 | 7947 | 8078 | 8078 | 8110 | 25 of 33 wires | 1.0000 | 0.1743 | 0.466 | 18.0 | 1.1 | 18 | 14 | 35 | 72 |
| random-10 | 31 | 3 | 9310 | 9357 | 9357 | 9361 | 27 of 31 wires | 1.0000 | 0.1018 | 0.228 | 7.1 | 1.7 | 13 | 13 | 41 | 87 |
| random-11 | 11 | 4 | 4186 | 4234 | 4234 | 4237 | 4410 | 1.0000 | 0.0310 | 0.093 | 6.0 | 0.5 | 5 | 6 | 37 | 82 |
| random-12 | 21 | 1 | 5476 | 5480 | 5480 | 5481 | 5636 | 1.0000 | 0.0353 | 0.037 | 1.1 | 0.8 | 8 | 7 | 29 | 58 |
| random-13 | 21 | 5 | 6314 | 6332 | 6332 | 6337 | 6515 | 1.0000 | 0.0714 | 0.263 | 3.4 | 1.0 | 10 | 10 | 35 | 66 |
| random-14 | 27 | 2 | 7061 | 7061 | 7061 | 7062 | 7333 | 1.0001 | 0.0544 | 0.073 | 1.1 | 0.8 | 9 | 9 | 36 | 69 |
| random-15 | 21 | 4 | 8005 | 8033 | 8033 | 8034 | 8329 | 1.0000 | 0.0547 | 0.143 | 3.8 | 1.6 | 8 | 9 | 45 | 85 |
| random-16 | 13 | 3 | 4684 | 4785 | 4785 | 4792 | 10 of 13 wires | 1.0000 | 0.0346 | 0.180 | 5.3 | 1.2 | 6 | 7 | 38 | 87 |
| discs-05-01 | 50 | 5 | 30000 | unroutable | no layout found | unroutable | 42 of 50 wires |  | 0.0001 | 0.511 | 0.0 | 12.2 | 4 | 8 | 4 | 275 |
| discs-05-02 | 50 | 5 | 30000 | 30852 | 30833 | 30848 | 37 of 50 wires | 1.0000 | 0.4544 | 3.757 | 132.7 | 10.6 | 20 | 21 | 109 | 274 |
| discs-05-03 | 50 | 5 | 30000 | 30722 | 30722 | 30729 | 32376 | 1.0000 | 0.4658 | 3.642 | 104.5 | 11.8 | 22 | 21 | 98 | 256 |
| discs-05-04 | 50 | 5 | 30000 | 30769 | 30769 | 30777 | 45 of 50 wires | 1.0000 | 0.4437 | 2.259 | 69.7 | 9.6 | 21 | 20 | 97 | 270 |
| discs-05-05 | 50 | 5 | 30000 | 30428 | 30414 | 30423 | 44 of 50 wires | 1.0000 | 0.4430 | 3.620 | 103.7 | 20.5 | 21 | 21 | 103 | 266 |
| discs-05-06 | 50 | 5 | 30000 | 30144 | 30144 | 30148 | 32619 | 1.0000 | 0.2939 | 2.140 | 69.9 | 10.8 | 20 | 21 | 97 | 263 |
| discs-05-07 | 50 | 5 | 30000 | 30550 | 30550 | 30557 | 49 of 50 wires | 1.0000 | 0.5046 | 3.849 | 122.9 | 13.5 | 20 | 21 | 95 | 264 |
| discs-05-08 | 50 | 5 | 30000 | 30128 | 30128 | 30131 | 31433 | 1.0000 | 0.3516 | 2.287 | 109.5 | 9.7 | 20 | 19 | 98 | 247 |
| discs-05-09 | 50 | 5 | 30000 | 30862 | 30862 | 30881 | 43 of 50 wires | 1.0000 | 0.4689 | 3.203 | 112.8 | 16.2 | 21 | 22 | 94 | 271 |
| discs-05-10 | 50 | 5 | 30000 | 31233 | 31233 | 31242 | 48 of 50 wires | 1.0000 | 0.5627 | 3.085 | 116.8 | 12.9 | 21 | 22 | 95 | 264 |
| discs-10-01 | 50 | 10 | 30000 | 30764 | 30771 | 30806 | 38 of 50 wires | 1.0000 | 0.7477 | 8.680 | 106.7 | 14.7 | 23 | 23 | 100 | 272 |
| discs-10-02 | 50 | 10 | 30000 | unroutable | no layout found | unroutable | 30 of 50 wires |  | 0.0002 | 0.648 | 0.0 | 16.3 | 4 | 9 | 4 | 270 |
| discs-10-03 | 50 | 10 | 30000 | unroutable | no layout found | unroutable | 32 of 50 wires |  | 0.0002 | 0.809 | 0.0 | 22.7 | 4 | 8 | 4 | 271 |
| discs-10-04 | 50 | 10 | 30000 | unroutable | no layout found | unroutable | 36 of 50 wires |  | 0.0002 | 1.575 | 0.0 | 17.3 | 4 | 9 | 4 | 270 |
| discs-10-05 | 50 | 10 | 30000 | unroutable | no layout found | unroutable | 28 of 50 wires |  | 0.0002 | 0.617 | 0.0 | 18.1 | 4 | 8 | 4 | 271 |
| discs-10-06 | 50 | 10 | 30000 | unroutable | no layout found | unroutable | 20 of 50 wires |  | 0.0002 | 0.614 | 0.0 | 17.5 | 4 | 9 | 4 | 270 |
| discs-10-07 | 50 | 10 | 30000 | unroutable | no layout found | unroutable | 30 of 50 wires |  | 0.0002 | 4.176 | 0.0 | 25.9 | 4 | 10 | 4 | 274 |
| discs-10-08 | 50 | 10 | 30000 | unroutable | no layout found | unroutable | 23 of 50 wires |  | 0.0002 | 0.451 | 0.0 | 22.2 | 4 | 9 | 4 | 269 |
| discs-10-09 | 50 | 10 | 30000 | unroutable | no layout found | unroutable | 25 of 50 wires |  | 0.0002 | 1.237 | 0.0 | 23.4 | 4 | 10 | 4 | 274 |
| discs-10-10 | 50 | 10 | 30000 | unroutable | no layout found | unroutable | 22 of 50 wires |  | 0.0002 | 1.147 | 0.0 | 15.6 | 4 | 9 | 4 | 271 |
| discs-20-01 | 50 | 20 | 30000 | 31318 | no layout found | no layout found | 22 of 50 wires | 1.0000 | 0.9221 | 14.799 | 128.5 | 17.9 | 25 | 17 | 113 | 271 |
| discs-20-02 | 50 | 20 | 30000 | unroutable | no layout found | unroutable | 19 of 50 wires |  | 0.0003 | 0.923 | 0.0 | 14.7 | 4 | 10 | 4 | 270 |
| discs-20-03 | 50 | 20 | 30000 | unroutable | no layout found | unroutable | 28 of 50 wires |  | 0.0003 | 5.891 | 0.0 | 13.2 | 4 | 12 | 4 | 271 |
| discs-20-04 | 50 | 20 | 30000 | unroutable | no layout found | unroutable | 23 of 50 wires |  | 0.0004 | 7.501 | 0.0 | 18.1 | 4 | 13 | 4 | 271 |
| discs-20-05 | 50 | 20 | 30000 | unroutable | no layout found | unroutable | 28 of 50 wires |  | 0.0003 | 1.324 | 0.0 | 11.8 | 4 | 10 | 4 | 270 |
| discs-20-06 | 50 | 20 | 30000 | unroutable | no layout found | unroutable | 18 of 50 wires |  | 0.0003 | 2.455 | 0.0 | 16.9 | 4 | 12 | 4 | 271 |
| discs-20-07 | 50 | 20 | 30000 | unroutable | no layout found | unroutable | 26 of 50 wires |  | 0.0003 | 6.346 | 0.0 | 16.4 | 4 | 12 | 4 | 271 |
| discs-20-08 | 50 | 20 | 30000 | unroutable | no layout found | unroutable | 24 of 50 wires |  | 0.0004 | 2.988 | 0.0 | 18.5 | 4 | 12 | 4 | 270 |
| discs-20-09 | 50 | 20 | 30000 | unroutable | no layout found | unroutable | 31 of 50 wires |  | 0.0004 | 4.805 | 0.0 | 15.9 | 4 | 12 | 4 | 271 |
| discs-20-10 | 50 | 20 | 30000 | unroutable | no layout found | unroutable | 24 of 50 wires |  | 0.0004 | 1.969 | 0.0 | 12.6 | 4 | 10 | 4 | 278 |
| dense-10-11 | 50 | 10 | 30000 | 30850 | 30926 | 30864 | 40 of 50 wires | 1.0000 | 0.8355 | 1.926 | 69.1 | 18.1 | 21 | 22 | 102 | 272 |
| dense-10-12 | 50 | 10 | 30000 | 30915 | 31021 | 30931 | 40 of 50 wires | 1.0000 | 0.8224 | 7.671 | 169.0 | 12.0 | 22 | 24 | 95 | 270 |
| dense-10-14 | 50 | 10 | 30000 | 31306 | no layout found | 31418 | 38 of 50 wires | 1.0000 | 0.6391 | 2.596 | 129.3 | 15.4 | 22 | 10 | 99 | 270 |
| dense-10-16 | 50 | 10 | 30000 | 31138 | 31137 | 31253 | 37 of 50 wires | 1.0000 | 0.5581 | 11.131 | 159.2 | 18.3 | 23 | 23 | 100 | 264 |
| dense-10-18 | 50 | 10 | 30000 | 30847 | 30847 | 30921 | 35 of 50 wires | 1.0000 | 0.5656 | 10.616 | 147.0 | 13.0 | 21 | 24 | 105 | 267 |
| dense-10-19 | 50 | 10 | 30000 | 30918 | 30875 | 30938 | 38 of 50 wires | 1.0000 | 0.7568 | 10.531 | 109.4 | 12.2 | 21 | 23 | 105 | 270 |
| dense-10-21 | 50 | 10 | 30000 | 30523 | 30495 | 30508 | 41 of 50 wires | 1.0000 | 0.6510 | 7.656 | 122.3 | 12.8 | 22 | 23 | 101 | 270 |
| dense-10-22 | 50 | 10 | 30000 | 31239 | 31318 | 31403 | 32 of 50 wires | 1.0000 | 0.6166 | 4.613 | 77.3 | 12.3 | 22 | 23 | 103 | 270 |
| dense-10-23 | 50 | 10 | 30000 | 31422 | 31422 | 31436 | 44 of 50 wires | 1.0000 | 0.8708 | 9.892 | 96.2 | 14.0 | 23 | 24 | 102 | 271 |
| dense-10-24 | 50 | 10 | 30000 | 31497 | no layout found | 31517 | 30 of 50 wires | 1.0000 | 0.5631 | 1.096 | 56.7 | 14.5 | 22 | 9 | 101 | 271 |
| dense-20-14 | 50 | 20 | 30000 | 31370 | no layout found | no layout found | 32 of 50 wires | 1.0000 | 1.0939 | 13.402 | 3.6 | 13.8 | 24 | 14 | 22 | 271 |
| dense-20-19 | 50 | 20 | 30000 | 33366 | no layout found | no layout found | 23 of 50 wires | 1.0000 | 7.0650 | 1.353 | 4.8 | 13.9 | 47 | 12 | 21 | 271 |
| dense-20-65 | 50 | 20 | 30000 | 31219 | no layout found | no layout found | 34 of 50 wires | 1.0000 | 2.0561 | 3.294 | 2.8 | 13.8 | 25 | 11 | 22 | 272 |
| dense-20-103 | 50 | 20 | 30000 | 31426 | no layout found | no layout found | 26 of 50 wires | 1.0000 | 1.2202 | 4.903 | 2.4 | 13.9 | 25 | 12 | 22 | 276 |
| dense-20-118 | 50 | 20 | 30000 | 31970 | no layout found | no layout found | 26 of 50 wires | 1.0000 | 1.2790 | 4.133 | 131.9 | 17.8 | 29 | 13 | 100 | 271 |
| dense-20-146 | 50 | 20 | 30000 | 32417 | no layout found | no layout found | 29 of 50 wires | 1.0000 | 0.8555 | 4.116 | 2.9 | 16.0 | 29 | 13 | 21 | 270 |
| dense-20-151 | 50 | 20 | 30000 | 31745 | no layout found | no layout found | 33 of 50 wires | 1.0000 | 1.2598 | 2.409 | 3.3 | 15.3 | 26 | 16 | 22 | 271 |
| dense-20-159 | 50 | 20 | 30000 | 31266 | no layout found | no layout found | 30 of 50 wires | 1.0000 | 1.0920 | 3.536 | 3.5 | 12.4 | 25 | 11 | 21 | 270 |
| dense-20-202 | 50 | 20 | 30000 | 31805 | no layout found | 31859 | 33 of 50 wires | 1.0000 | 1.0436 | 15.608 | 104.9 | 16.7 | 29 | 18 | 101 | 271 |
| dense-20-224 | 50 | 20 | 30000 | 31526 | no layout found | no layout found | 32 of 50 wires | 1.0000 | 1.3618 | 2.721 | 4.3 | 14.3 | 26 | 11 | 21 | 269 |
| planted-10-01 | 50 | 10 | 30000 | 30253 | 30253 | 30334 | 44 of 50 wires | 1.0000 | 0.3982 | 1.866 | 92.4 | 12.4 | 20 | 20 | 104 | 264 |
| planted-10-02 | 50 | 10 | 30000 | 30245 | 30205 | 30213 | 47 of 50 wires | 1.0000 | 0.5611 | 9.073 | 42.1 | 11.2 | 22 | 22 | 102 | 263 |
| planted-10-03 | 50 | 10 | 30000 | 30363 | 30315 | 30313 | 45 of 50 wires | 1.0000 | 0.6056 | 11.008 | 74.6 | 11.7 | 22 | 23 | 100 | 267 |
| planted-10-04 | 50 | 10 | 30000 | 30342 | 30298 | 30300 | 44 of 50 wires | 1.0000 | 0.6952 | 7.486 | 110.3 | 12.7 | 22 | 22 | 103 | 266 |
| planted-10-05 | 50 | 10 | 30000 | 30472 | 30469 | 30482 | 44 of 50 wires | 1.0000 | 0.7613 | 23.091 | 88.6 | 11.2 | 22 | 23 | 100 | 263 |
| planted-10-06 | 50 | 10 | 30000 | 30319 | 30318 | 30342 | 38 of 50 wires | 1.0000 | 0.6103 | 12.229 | 48.0 | 9.4 | 22 | 22 | 101 | 268 |
| planted-10-07 | 50 | 10 | 30000 | 30454 | 30386 | 30393 | 43 of 50 wires | 1.0000 | 0.5822 | 11.899 | 111.4 | 8.4 | 21 | 22 | 105 | 264 |
| planted-10-08 | 50 | 10 | 30000 | 30368 | 30347 | 30327 | 46 of 50 wires | 1.0000 | 0.7839 | 6.115 | 119.0 | 9.3 | 22 | 21 | 104 | 269 |
| planted-10-09 | 50 | 10 | 30000 | 30399 | 30361 | 30372 | 31701 | 1.0000 | 0.7364 | 12.867 | 111.4 | 9.3 | 22 | 22 | 106 | 251 |
| planted-10-10 | 50 | 10 | 30000 | 30308 | 30285 | 30292 | 49 of 50 wires | 1.0000 | 0.5519 | 11.911 | 77.0 | 16.8 | 22 | 22 | 108 | 266 |
| planted-20-01 | 50 | 20 | 30000 | 30358 | 30352 | 30440 | 38 of 50 wires | 1.0000 | 0.8573 | 26.338 | 174.3 | 12.0 | 23 | 32 | 110 | 268 |
| planted-20-02 | 50 | 20 | 30000 | 30325 | 30341 | 30383 | 37 of 50 wires | 1.0000 | 0.8480 | 18.318 | 139.0 | 10.8 | 23 | 34 | 115 | 270 |
| planted-20-03 | 50 | 20 | 30000 | 30465 | 30504 | 30474 | 38 of 50 wires | 1.0000 | 1.6512 | 20.273 | 88.1 | 13.1 | 24 | 30 | 110 | 261 |
| planted-20-04 | 50 | 20 | 30000 | 30487 | 30487 | 30557 | 33 of 50 wires | 1.0000 | 0.8166 | 16.849 | 135.6 | 14.7 | 24 | 29 | 104 | 267 |
| planted-20-05 | 50 | 20 | 30000 | 30423 | 30389 | 30414 | 35 of 50 wires | 1.0000 | 1.2210 | 26.182 | 101.8 | 11.9 | 25 | 33 | 116 | 265 |
| planted-20-06 | 50 | 20 | 30000 | 30650 | 30638 | 30716 | 33 of 50 wires | 1.0000 | 2.0465 | 19.886 | 91.0 | 15.3 | 24 | 31 | 102 | 268 |
| planted-20-07 | 50 | 20 | 30000 | 30442 | 30444 | 30494 | 37 of 50 wires | 1.0000 | 0.9348 | 18.332 | 119.2 | 12.0 | 24 | 31 | 106 | 264 |
| planted-20-08 | 50 | 20 | 30000 | 30225 | 30225 | 30278 | 36 of 50 wires | 1.0000 | 0.7990 | 24.592 | 137.2 | 8.8 | 27 | 30 | 102 | 268 |
| planted-20-09 | 50 | 20 | 30000 | 30290 | 30289 | 30323 | 32 of 50 wires | 1.0000 | 0.9289 | 20.471 | 118.9 | 9.5 | 24 | 29 | 105 | 269 |
| planted-20-10 | 50 | 20 | 30000 | 30404 | 30388 | 30439 | 39 of 50 wires | 1.0000 | 1.0381 | 13.050 | 37.9 | 7.1 | 24 | 28 | 110 | 263 |
