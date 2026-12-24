# WoodGrain

WoodGrain is a program that routes wires between two chiplets, which are small chips side by side in one package. You can [try it in your browser](https://sidammanur.github.io/WoodGrain/).

![Fifty wires between two chips, bending around nine round obstacles with numbers on them](site/stills/hero-wide.svg)

## The problem

Each chip has a column of pins. Each pin connects to the matching pin on the other chip. Wires must stay a set distance apart, stay clear of obstacles, and be short. Many routers place one wire at a time, so an early wire can take the space a later one needs.

## How it works

WoodGrain gives each obstacle a whole number, which is how many wires pass above it. The rest pass below. It picks a starting number for every obstacle before it draws any wire.

If two obstacles have the numbers 35 and 25, then 10 wires must go through the gap between them. Each gap has limited room, which limits how far apart the two numbers can be. If the limits contradict each other, no layout exists, and the program names the gaps responsible.

The starting numbers are close to those of straight lines. Each wire is drawn as the shortest path that keeps its distances. Then WoodGrain changes one number at a time, moving others only if the limits force it, and keeps the change if the wires get shorter in total. The result may not be the shortest possible.

My first version computed a height map and used its contour lines as wires, so an obstacle's height was the number of wires above it. It finished fewer cases than the rubber-band router described below, so I replaced it. It's still in the repo.

## Speed

I also wrote a rubber-band router and timed both. The difference in time grows with the number of obstacles.

| Obstacles | Cases | Rubber band time divided by WoodGrain time (median) |
|---|---:|---:|
| 0 or 1 | 15 | 1.1 |
| 2 to 5 | 29 | 2.8 |
| 10 | 19 | 13.9 |
| 20 | 10 | 21.0 |

On the 73 cases where both routers find a layout, WoodGrain is about 5x faster at the median, with a range of 1.0 to 31. Both pull each wire tight with the same code, but the rubber-band router draws 172,487 choices of sides on those cases and WoodGrain draws 3,620. These numbers only compare my two programs.

The wires come out about the same length. WoodGrain's total is about 0.01% longer.

The benchmark has 107 cases. 21 are impossible, WoodGrain finds a layout for the other 86, and the rubber band finds one for 73. 12 of the 13 cases that only WoodGrain finishes come from a set I picked using WoodGrain's own gap limits, so that comparison isn't neutral. Both finish all 20 cases that were built without using either router.

I ran the cases one at a time on a plugged-in Apple M5 with macOS 26.6.2.

## Run it

You need Rust installed.

```sh
git clone https://github.com/sidammanur/WoodGrain
cd WoodGrain
cargo run --release -p woodgrain-cli -- bench quick
```

This runs both routers again and rewrites the tables in `bench/results/bench.md`. It takes about 20 minutes, and your times will differ a little from mine.

## What is proved

There are two checkers. One is written in Lean, a language for writing proofs. It is proved to accept only layouts that connect the right pins and keep the wires far enough from each other, the obstacles and the top and bottom edges.

The other is written in Rust, and the `woodgrain` command, the benchmark and the page all use that one. It has no proof, but it is tested against the Lean one. The router has no proof either.

Neither checker measures how close a wire comes to itself, beyond crossings and sharp bends.

## Limits

- All the wires are on one layer and in the same order on both chips, so they can't cross.
- Of 1,519 small test cases it didn't rule out, there is 1 it can't draw.

## Prior work

Most of the idea of choosing sides with numbers was already published. WoodGrain is a small step from [Polishchuk's 2007 thesis](https://repo.library.stonybrook.edu/xmlui/handle/11401/71796?show=full) (Theorem 6.21, thick paths) and from [Favreau et al.](https://arxiv.org/html/2603.02476) (2026, tilings). Kohn and Strang published the height-map problem behind my first version, without obstacles, in 1987, and cutting wires from contour lines comes from MRI coil design. The full list is in [`docs/prior-art.md`](docs/prior-art.md).

## License

MIT or Apache-2.0
