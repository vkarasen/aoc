## Problem

A square grid of lights, given as a tangled undirected adjacency list (arbitrary
IDs, each edge listed once, not one line per node). Part A: the ID of the light
exactly in the center of the grid. Part B: the absolute coordinates of light
2026, given lights 1/2/3 at fixed coordinates.

## Technique

Part A — graph center by layer peeling: a border light has degree <= 3 (corners
2, edges 3), the interior degree 4; strip the border round by round until one
light survives.

Part B — grid embedding + isometry fit: two corner BFS fields recover intrinsic
(i,j) for every light (distance to corner a = i+j, to the adjacent corner b =
(side-i)+j); enumerate the 8 D4 signed permutations, fix the translation from
anchor 1, keep the unique one that also lands anchors 2 and 3, apply to 2026.

Distance-only L1 trilateration (|X-Xi|+|Y-Yi| = di) is NOT sufficient: three L1
balls can share an edge, leaving a whole run of lattice points (19 on the real
input). The full isometry is required.

## Shape

One model (`Day { graph: UnGraph<u32, ()> }`, node weight = light ID) serves both
parts; each part is a new algorithm over it.

## Crates

petgraph (UnGraph, algo::dijkstra for the BFS fields), winnow (parse).

## Similar-to

year2026/day05 (graph reachability / BFS). D4 isometry fit is new in this repo.
