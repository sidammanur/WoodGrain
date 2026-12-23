# Choosing sides first

Commit 9d3df6c, Apple M5, macOS 26.6.2, 2026-12-23. Lengths in micrometres. Every length is from a layout that passed the exact Rust checker, which is tested, not proved, and does not check a wire's distance from itself. Sides-first and rubber-band times had the machine to themselves. Field and 45-degree times are rough: three cases ran at once.
Regenerate with `cargo run --release -p woodgrain-cli -- bench`.

| Case | Wires | Obstacles | Sides first | Field | Rubber band | 45 degrees | Sides vs rubber | Sides vs 45 | Sides, s | Rubber, s | Field, s | 45, s |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| proto-a | 50 | 1 | 30140 | 30141 | 30140 | 31036 | +0.000% | -2.887% | 0.187 | 0.207 | 86.9 | 11.8 |
| proto-b | 50 | 1 | 30291 | 30292 | 30291 | 31408 | +0.000% | -3.558% | 0.172 | 0.210 | 95.4 | 11.4 |
| proto-c | 50 | 1 | 31016 | 31036 | 31016 | 30 of 50 wires | +0.000% |  | 0.191 | 0.215 | 54.0 | 44.4 |
| odd-1 | 1 | 1 | 305 | 305 | 305 | 322 | +0.000% | -5.427% | 0.000 | 0.000 | 9.2 | 0.0 |
| odd-3 | 3 | 1 | 912 | 918 | 912 | 960 | +0.000% | -5.046% | 0.002 | 0.002 | 8.7 | 0.0 |
| odd-51 | 51 | 1 | 15336 | 15337 | 15336 | 15563 | -0.000% | -1.454% | 0.184 | 0.227 | 15.3 | 4.4 |
| square-corner | 9 | 1 | 1090 | 1095 | 1090 | 1159 | +0.000% | -5.988% | 0.008 | 0.011 | 0.3 | 0.1 |
| wide-border | 21 | 1 | 6342 | 6343 | 6342 | 14 of 21 wires | +0.000% |  | 0.043 | 0.051 | 7.3 | 1.5 |
| offset-36 | 8 | 0 | 1626 | 1626 | 1626 | 1719 | +0.000% | -5.443% | 0.002 | 0.002 | 0.0 | 0.0 |
| offset-blocked | 21 | 1 | 6445 | 6445 | 6445 | 6822 | +0.000% | -5.532% | 0.035 | 0.043 | 11.4 | 1.6 |
| uneven-pins | 5 | 1 | 1003 | 1003 | 1003 | 1030 | +0.000% | -2.597% | 0.003 | 0.004 | 87.5 | 0.0 |
| touching | 11 | 4 | 3309 | 3310 | 3309 | 3389 | +0.000% | -2.348% | 0.018 | 0.287 | 2.7 | 0.6 |
| three-discs | 25 | 3 | 10122 | 10126 | 10122 | 10864 | +0.000% | -6.834% | 0.083 | 1.760 | 12.8 | 2.7 |
| column | 20 | 3 | 6031 | 6034 | 6031 | 6212 | +0.000% | -2.915% | 0.060 | 1.009 | 24.7 | 1.0 |
| l-shape | 17 | 1 | 5241 | 5247 | 5241 | 5546 | +0.000% | -5.492% | 0.036 | 0.049 | 2.3 | 1.0 |
| slot-exact | 10 | 2 | 2403 | no layout found | 2403 | 2441 | +0.000% | -1.561% | 0.012 | 0.041 | 11.5 | 0.4 |
| slot-minus-1nm | 10 | 2 | unroutable | unroutable | no layout found | 9 of 10 wires |  |  | 0.000 | 0.036 | 0.0 | 0.6 |
| slot-plus-1pc | 10 | 2 | 2403 | 2404 | 2403 | 2441 | +0.000% | -1.569% | 0.012 | 0.035 | 18.5 | 0.4 |
| split-exact | 20 | 1 | 6459 | no layout found | 6459 | 12 of 20 wires | +0.000% |  | 0.034 | 0.047 | 15.7 | 6.5 |
| split-minus-1nm | 20 | 1 | unroutable | unroutable | no layout found | 12 of 20 wires |  |  | 0.000 | 0.027 | 0.0 | 6.0 |
| small-clearance-slot | 10 | 2 | 2403 | no layout found | 2403 | 2437 | +0.000% | -1.413% | 0.012 | 0.023 | 0.1 | 0.4 |
| random-01 | 8 | 3 | 3043 | 3043 | 3043 | 3093 | +0.000% | -1.627% | 0.007 | 0.080 | 3.2 | 0.1 |
| random-02 | 15 | 2 | 3944 | 3950 | 3944 | 13 of 15 wires | +0.000% |  | 0.033 | 0.394 | 10.4 | 0.8 |
| random-03 | 27 | 4 | 7173 | 7181 | 7173 | 20 of 27 wires | +0.000% |  | 0.123 | 2.283 | 6.7 | 1.4 |
| random-04 | 15 | 3 | 4858 | 4861 | 4858 | 5105 | +0.000% | -4.827% | 0.031 | 0.688 | 6.7 | 0.9 |
| random-05 | 16 | 5 | 5172 | 5177 | 5172 | 5487 | +0.000% | -5.729% | 0.052 | 1.804 | 8.6 | 1.2 |
| random-06 | 15 | 3 | 5749 | 5752 | 5749 | 6005 | +0.000% | -4.253% | 0.039 | 0.950 | 3.8 | 1.4 |
| random-07 | 15 | 1 | 4805 | 4805 | 4805 | 4887 | +0.000% | -1.681% | 0.017 | 0.018 | 2.8 | 0.1 |
| random-08 | 24 | 4 | 8690 | no layout found | 8690 | 23 of 24 wires | +0.000% |  | 0.087 | 2.410 | 134.3 | 1.7 |
| random-09 | 33 | 5 | 8078 | 8110 | 8078 | 25 of 33 wires | +0.000% |  | 0.179 | 6.217 | 24.6 | 1.9 |
| random-10 | 31 | 3 | 9357 | 9361 | 9357 | 27 of 31 wires | +0.000% |  | 0.104 | 1.437 | 8.4 | 2.6 |
| random-11 | 11 | 4 | 4234 | 4237 | 4234 | 4410 | +0.000% | -3.995% | 0.033 | 1.179 | 7.6 | 0.7 |
| random-12 | 21 | 1 | 5480 | 5481 | 5480 | 5636 | +0.000% | -2.771% | 0.034 | 0.044 | 1.7 | 0.9 |
| random-13 | 21 | 5 | 6332 | 6337 | 6332 | 6515 | +0.000% | -2.800% | 0.069 | 4.231 | 4.7 | 1.6 |
| random-14 | 27 | 2 | 7061 | 7062 | 7061 | 7333 | +0.000% | -3.710% | 0.053 | 0.416 | 1.4 | 1.0 |
| random-15 | 21 | 4 | 8033 | 8034 | 8033 | 8329 | +0.000% | -3.548% | 0.054 | 1.443 | 4.8 | 1.9 |
| random-16 | 13 | 3 | 4785 | 4792 | 4785 | 10 of 13 wires | +0.000% |  | 0.035 | 1.150 | 7.1 | 1.7 |
| discs-05-01 | 50 | 5 | unroutable | unroutable | no layout found | 42 of 50 wires |  |  | 0.000 | 2.898 | 0.0 | 15.5 |
| discs-05-02 | 50 | 5 | 30852 | 30848 | 30833 | 37 of 50 wires | +0.061% |  | 0.465 | 16.920 | 130.2 | 9.6 |
| discs-05-03 | 50 | 5 | 30722 | 30729 | 30722 | 32376 | +0.000% | -5.110% | 0.473 | 17.303 | 101.9 | 9.2 |
| discs-05-04 | 50 | 5 | 30769 | 30777 | 30769 | 45 of 50 wires | +0.000% |  | 0.443 | 19.843 | 54.0 | 9.5 |
| discs-05-05 | 50 | 5 | 30428 | 30423 | 30414 | 44 of 50 wires | +0.047% |  | 0.435 | 13.228 | 85.4 | 17.1 |
| discs-05-06 | 50 | 5 | 30144 | 30148 | 30144 | 32619 | +0.000% | -7.589% | 0.337 | 13.926 | 58.1 | 8.5 |
| discs-05-07 | 50 | 5 | 30550 | 30557 | 30550 | 49 of 50 wires | +0.000% |  | 0.484 | 16.872 | 106.1 | 10.2 |
| discs-05-08 | 50 | 5 | 30128 | 30131 | 30128 | 31433 | +0.000% | -4.152% | 0.376 | 12.845 | 87.8 | 6.6 |
| discs-05-09 | 50 | 5 | 30862 | 30881 | 30862 | 43 of 50 wires | +0.000% |  | 0.485 | 16.310 | 87.1 | 11.8 |
| discs-05-10 | 50 | 5 | 31233 | 31242 | 31233 | 48 of 50 wires | +0.000% |  | 0.549 | 18.356 | 91.5 | 11.7 |
| discs-10-01 | 50 | 10 | 30764 | 30806 | 30771 | 38 of 50 wires | -0.022% |  | 0.761 | 62.999 | 90.1 | 11.4 |
| discs-10-02 | 50 | 10 | unroutable | unroutable | no layout found | 30 of 50 wires |  |  | 0.000 | 9.524 | 0.0 | 12.6 |
| discs-10-03 | 50 | 10 | unroutable | unroutable | no layout found | 32 of 50 wires |  |  | 0.000 | 9.929 | 0.0 | 13.9 |
| discs-10-04 | 50 | 10 | unroutable | unroutable | no layout found | 36 of 50 wires |  |  | 0.000 | 10.079 | 0.0 | 10.0 |
| discs-10-05 | 50 | 10 | unroutable | unroutable | no layout found | 28 of 50 wires |  |  | 0.000 | 15.623 | 0.0 | 12.3 |
| discs-10-06 | 50 | 10 | unroutable | unroutable | no layout found | 20 of 50 wires |  |  | 0.000 | 15.734 | 0.0 | 10.4 |
| discs-10-07 | 50 | 10 | unroutable | unroutable | no layout found | 30 of 50 wires |  |  | 0.000 | 23.037 | 0.0 | 17.5 |
| discs-10-08 | 50 | 10 | unroutable | unroutable | no layout found | 23 of 50 wires |  |  | 0.000 | 11.041 | 0.0 | 13.5 |
| discs-10-09 | 50 | 10 | unroutable | unroutable | no layout found | 25 of 50 wires |  |  | 0.000 | 10.241 | 0.0 | 15.9 |
| discs-10-10 | 50 | 10 | unroutable | unroutable | no layout found | 22 of 50 wires |  |  | 0.000 | 10.289 | 0.0 | 14.3 |
| discs-20-01 | 50 | 20 | 31318 | no layout found | no layout found | 22 of 50 wires |  |  | 0.994 | 111.086 | 102.8 | 5.8 |
| discs-20-02 | 50 | 20 | unroutable | unroutable | no layout found | 19 of 50 wires |  |  | 0.000 | 66.276 | 0.0 | 14.1 |
| discs-20-03 | 50 | 20 | unroutable | unroutable | no layout found | 28 of 50 wires |  |  | 0.000 | 90.863 | 0.0 | 11.2 |
| discs-20-04 | 50 | 20 | unroutable | unroutable | no layout found | 23 of 50 wires |  |  | 0.000 | 108.711 | 0.0 | 16.7 |
| discs-20-05 | 50 | 20 | unroutable | unroutable | no layout found | 28 of 50 wires |  |  | 0.000 | 48.532 | 0.0 | 14.0 |
| discs-20-06 | 50 | 20 | unroutable | unroutable | no layout found | 18 of 50 wires |  |  | 0.000 | 78.797 | 0.0 | 15.6 |
| discs-20-07 | 50 | 20 | unroutable | unroutable | no layout found | 26 of 50 wires |  |  | 0.000 | 67.595 | 0.0 | 15.8 |
| discs-20-08 | 50 | 20 | unroutable | unroutable | no layout found | 24 of 50 wires |  |  | 0.000 | 110.672 | 0.0 | 16.9 |
| discs-20-09 | 50 | 20 | unroutable | unroutable | no layout found | 31 of 50 wires |  |  | 0.000 | 75.470 | 0.0 | 16.3 |
| discs-20-10 | 50 | 20 | unroutable | unroutable | no layout found | 24 of 50 wires |  |  | 0.000 | 57.736 | 0.0 | 8.3 |

Fully routed: sides first 46, field 41, rubber band 45, 45 degrees 29, of 67 cases. Shown unroutable by an exact cut: 21.
