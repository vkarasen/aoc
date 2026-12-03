## Problem

Count squares in a rectangular `#`/`.` grid whose four corner cells are all
trees (`#`). Only the corners matter — edges and interior are irrelevant. Part A
counts axis-aligned squares; part B also counts squares at any rotation.

## Technique

One flag-knob counter (`count_squares(rotated)`) serves both parts. A (possibly
rotated) square is pinned by an anchor corner plus an integer side vector
`(dx, dy)` with `dx >= 1, dy >= 0`; the 90-degree rotation of an integer vector
is integer and equal-length, so the other three corners are
`P + (dx,dy)`, `P + (-dy,dx)`, `P + (dx-dy, dy+dx)`. The square's bounding box is
`(dx+dy) x (dx+dy)`, which gives the loop bounds
`dx < min(W-x, H-y)` and `dy <= min(x, H-y-dx-1)`. Part A is the `dy == 0` slice
(axis-aligned); part B enumerates every `dy`. Candidates stream through
`flat_map_iter` and are filtered in parallel with rayon; `.all` short-circuits
with the anchor first, so ground cells bail after one lookup.

## Shape

flag-knob — one algorithm parameterised by `rotated: bool`; the candidate
generator is shared and only the `dy` range differs between parts.

## Crates

`aoc_core::table::{parse_table, offset, into_shape, TableIdx, TableDir}` (typed
parser + checked offset introduced this day), `ndarray`, `rayon`.

## Similar-to

None yet — first day using `aoc_core::table`'s typed parser and offset helpers.
