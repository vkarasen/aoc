## Problem

Count axis-aligned squares in a rectangular `#`/`.` grid whose four corner cells are
all trees (`#`). Edges and interior are irrelevant — only corners count. Part A only;
part B not yet solved.

## Technique

Oracle-search over the candidate space: every cell is a potential top-left anchor,
every legal side length a candidate square; a square counts iff all four corners
(anchor, `+s` east, `+s` south, `+s` south-east) are trees. Candidates are generated
lazily with `flat_map_iter` and filtered in parallel with rayon; `.all` short-circuits
with the anchor first so ground cells bail after one lookup. `O(N^3)` corner probes at
`O(1)` each; `O(1)` working memory.

## Shape

`projection` — parse once into a typed `Array2<Cell>`; part A is a thin parallel
aggregation over the candidate space.

## Crates

- `aoc_core::table::{parse_table, offset, into_shape, TableIdx, TableDir}` — typed parser
  and checked offset introduced this day
- `ndarray` — the `Array2<Cell>` model
- `rayon` — `into_par_iter` + `flat_map_iter` over rows

## Similar-to

- None yet (first day using `aoc_core::table`'s typed parser and `offset` helpers).
