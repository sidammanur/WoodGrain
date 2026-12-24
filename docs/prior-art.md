# Prior art

Robert Kohn and Gilbert Strang published WoodGrain's central optimisation problem in 1987, as "the constrained least gradient problem": minimise ∫|∇u| with u fixed on the border and |∇u| ≤ 1. Scale WoodGrain's height field by the wire pitch, take the obstacles away, and the two problems are the same. WoodGrain adds obstacles as regions where the limit drops from 1 to 0. Cutting wires from the contours of such a field also has a precedent, in MRI coil design.

Searched on 2026-12-23.

## Novelty claim

We found no earlier router that takes a whole bundle of wires as contours of one slope-limited, minimum-total-variation field, and no earlier wire-spacing checker proved correct in a proof assistant; the optimisation is due to Kohn and Strang, and cutting wires from contours comes from coil design.

Other work may exist that the search missed. WoodGrain's Lean checker is proved sound; the Rust checker that the command line uses is only tested against it. Neither checks a wire's distance from itself.

## Closest work

### Kohn and Strang, 1987; Sternberg, Williams and Ziemer

The setting was structural design: the lightest bar that carries a given load. Graham Williams' survey notes give the problem as stated above and report that the solution exists and is unique. Polishchuk's thesis (below) credits Kohn and Strang with showing that flowlines at different stream-function values stay sufficiently separated. WoodGrain's spacing rule rests on the same fact.

- Differs: no wires, no pins, no grid solver, and no obstacles in the version Williams describes.
- Beats us: on the theory, yes.
- Sources: Williams, [Least gradient problems](https://maths.anu.edu.au/files/CMAProcVol26-Williams.pdf) and [Regularity for obstacle problems](https://maths.anu.edu.au/files/CMAProcVol30-Williams.pdf). We have not read the 1987 paper itself.

### Strang 1983, Mitchell 1990: continuous max-flow

A divergence-free flow in the plane, turned 90 degrees, is the gradient of a stream function. A speed limit on the flow is then a slope limit on the function. Strang's [Maximum flows and minimum cuts in the plane](https://ceremade.dauphine.fr/~carlier/maxminplane) sets this out. Those papers ask how much flow can get through a region. WoodGrain fixes the amount and looks for short routes.

### Polishchuk and Mitchell, 2007: thick paths and minimum-cost flows

This is the closest work on paths. It finds shortest non-crossing paths of a given thickness among polygonal obstacles, and shows that a minimum-cost continuous flow splits into such paths. One of its cost functions is the total length of the streamlines. Wire routing is among the motivations it names; air traffic lanes are the main one.

- Differs: the algorithms are exact and geometric, not a field solved on a grid. Flow is fixed in total, not pin by pin.
- Beats us: on exactness, yes. With no holes, K shortest thick paths take O(n + K) time. With h holes the time is O((K+1)^h h! poly(n, K)), and the problem is NP-hard when h is not constant. WoodGrain avoids that cost by solving a convex relaxation, so it can miss the shortest legal wires.
- Source: [Polishchuk's thesis](https://repo.library.stonybrook.edu/xmlui/handle/11401/71796?show=full).

### Choosing sides with whole numbers

WoodGrain's second router gives each obstacle a whole number, the count of wires above it, and limits how far two numbers may differ by how many wires fit in the gap. Most of that is already published.

- Polishchuk's thesis, Theorem 6.21: the largest number of thick non-crossing paths equals the length of a shortest path from the top to the bottom border in the "thresholded critical graph", whose edges are gap widths rounded down to whole paths. Shortest-path lengths in such a graph are whole numbers of the kind we use. There the path ends may slide along two border pieces. We fix every pin, in order.
- Gao and others, Theorem 1: once each wire's route around the obstacles is fixed, a layout exists if and only if every straight cut is long enough for the wires that must cross it. A [UCSC report](https://tr.soe.ucsc.edu/sites/default/files/technical-reports/UCSC-CRL-97-07.pdf) states the same kind of result as Maley's Sketch Routability Theorem.
- Solving limits on differences with Bellman-Ford is textbook material.
- The same method is published for tilings. [Lozenge Tiling by Computing Distances](https://arxiv.org/html/2603.02476) (Favreau, Gerard, Lafourcade and Robert, 2026) finds whole-number heights from difference constraints with Bellman-Ford, and a tiling exists if and only if there is no negative cycle. It has no wires or spacing, and it leaves out regions with holes, which is what our obstacles are.

We found no paper that puts these together for ordered, fixed pins, where the parts of the chip edge between pins need their own limits. It is a small step from Polishchuk (2007) and Favreau et al. (2026), and a fuller search could turn it up.

### Poole and others, 2010: MRI coil design

Coil designers already cut wires from contours of a stream function and spread them by limiting its steepness. [Minimax Current Density Coil Design](https://arxiv.org/pdf/1002.3413) minimises the peak slope by convex programming, which maximises the smallest wire spacing. A [2014 follow-up](https://doi.org/10.1016/j.jmr.2014.04.015) allows other norms of current density; we have seen only its abstract.

- Differs: the goal is a magnetic field, with no pins to connect and no obstacles to avoid.
- Beats us: the tasks are too different to compare. Taking wires from the contours of a slope-limited field came from coil design, and WoodGrain applies it to routing.

## Routers

| Work | What it does | How WoodGrain differs | Does it beat us? |
|---|---|---|---|
| [SURF](https://tr.soe.ucsc.edu/sites/default/files/technical-reports/UCSC-CRL-92-39.pdf) (Dai, Dayan, Staepelaere, 1991-93) | Rubber-band sketch first, exact geometry later, multi-layer | One solve, no separate topology step | On scope, yes. Lengths not compared |
| Homotopic routing (Cole and Siegel; Leiserson and Maley; [Gao and others](https://people.mpi-inf.mpg.de/%7Emehlhorn/ftp/HomotopicOneLayerRouting.pdf)) | Given which side of each obstacle every wire takes, decides whether legal wires exist and minimises total length | Chooses the sides itself | Yes, once the sides are known: exact, and it detects impossible cases |
| [Fat edges](https://www.cs.arizona.edu/~kobourov/fatedges.pdf) (Duncan, Efrat, Kobourov, Wenk) | Keeps the topology, maximises wire separation with minimum-length wires | Spacing is an input | Yes, for a fixed topology |
| River routing (Leiserson and Pinter, 1981) | Ordered terminals across a channel | Obstacles and any angle | On speed for its own case, probably. Not tested |
| [Any-angle RDL routing](https://scholars.lib.ntu.edu.tw/handle/123456789/636609) (Chung, Chuang, Chang, DAC 2023) and [US 12547811 B2](https://patents.google.com/patent/US12547811B2/en) | Triangulated global routing, then tile-by-tile detailed routing, net by net, multi-layer with vias | No net order; one layer, no vias | On scope, yes. Reports 15.7% shorter wires than a traditional RDL router |
| [Any-angle die-to-die routing](https://ispd.cc/slides/2026/protected/slides_3_3.pdf) (Chang, Jiang, Chang, Lai, ISPD 2026) | Routes nets concurrently with an integer program, with vias and shielding | One convex field, no integer program | Very likely. Reports 100% routability on 16 industrial-derived cases |
| [Circular Frame](https://arxiv.org/pdf/2105.07892) (Seong and others, 2021) | Turns substrate routing into chords of a circle | Works on real geometry directly | Not compared |
| [Topola](https://codeberg.org/topola/topola) | Open-source rubber-band PCB router in Rust, work in progress | Batch solve for one bundle | On scope, yes. A candidate for the Phase 1 baseline |

Many routers place wires sequentially, including the DAC 2023 router above and the simple baseline in this repo. The ISPD 2026 router does not: its own comparison table lists seven earlier package routers as sequential and itself as concurrent. Having no net order is therefore something WoodGrain shares with recent work.

## Proved checkers

We found no layout or spacing checker proved in Lean, Rocq or Isabelle. The nearest hit was [QCCDCert](https://arxiv.org/pdf/2611.23469), a Lean-verified compiler for trapped-ion hardware that reportedly runs outside routing proposals through a proved checker. We know it from a search summary only. Pairing an untrusted tool with a proved checker is an established pattern.

## What we could not read

- Kohn and Strang 1987, and the SoCG 2007 paper (the thesis stands in for it).
- The full DAC 2023 paper, and the patent's claims word for word. Nothing here is legal advice.
- SURF and river routing beyond search summaries.
- Leiserson and Maley 1985, Cole and Siegel 1984, and Maley's book. Gao and others and the UCSC report stand in for them.
- Arkin, Mitchell and Polishchuk, *Maximum thick paths in static and dynamic environments* (2010). The publisher blocked access, so the thesis stands in for it.
