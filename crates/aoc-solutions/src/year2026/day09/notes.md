## Problem
Grid of pipe tiles (#, ., |, -, F, 7, L, J); each trace connects to exactly 2 of 4 neighbours. Part A: deduce every locally-forced tile (degree-2 constraint propagation to a fixpoint). Part B: fully repair so all traces form one connected loop (a Hamiltonian cycle over the non-# cells). Score = sum of base[shape] * (1 + row + 1000*col).

## Technique
Part A: work-queue propagation to a fixpoint; a `.` tile is forced iff t == 2 or c == 2 (t = neighbours already pointing at it, c = directions not ruled out). Part B: backtracking (DFS) over the ambiguous tiles, most-constrained-first; the "single loop" rule becomes candidate filtering via a union-find (DSU) — a shape that would close a loop not yet covering every tile is illegal. The unique-solution guarantee makes every dead branch definitively dead (sound pruning).

## Shape
Model shared (CharTable). Part A's `deduce` seeds Part B's search; part_b is a new-algorithm layer over the same model and degree-2 propagation.

## Crates
aoc-core (CharTable, TableIdx/TableDir, shift), std::collections::VecDeque. No new dependencies.

## Similar-to
year2024/day06 (CharTable + direction arithmetic reuse; different algorithm). No same-shape prior art in repo.
