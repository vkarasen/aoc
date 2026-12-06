## Problem
One barcode per line, over six colours (`r o y g b v`) plus `?` (illegible: any
colour). For a barcode, the answer is the shortest instruction sequence whose
infinite repetition, truncated to the barcode's length, matches every known
colour in position. Part A sums that minimal length over all lines; Part B
removes the newlines (one giant barcode) and takes its minimal length.

## Technique
Minimal period of a string with don't-cares. A candidate period `n` is valid
iff no residue class `i mod n` holds two different known colours — a `?` is a
no-op, never a branch. The check is a single pass per `n` carrying a
`Vec<Option<Color>>` mask (one pinned colour per residue class, `None` = free),
early-exiting on the first conflict; the outer loop is `(1..=len).find(...)`.
Residue classes are independent, which collapses a would-be search into a
linear feasibility test. Worst case `O(L²)` per line, but the early exit keeps
it fast (part B's ~20k-char barcode: 0.058 s).

## Shape
transform-rerun — part A sums `minimal_period` per line; part B feeds the same
solver the concatenation of every line. Parse-once pays off: part B is just
`self.0.concat()` + `minimal_period`, with no re-read of the input.

## Crates
No new dependencies. Reuses `year2026::day02::Color` via `Color::from_char`;
parses with `winnow`.

## Similar-to
- `year2026/day02` — the `Color` enum and its char mapping.
