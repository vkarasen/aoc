## Problem

Multiply the three IDs that occur most often (part A) / least often (part B) in a list of integer IDs, one per line.

## Technique

Frequency histogram via `itertools::counts`; sort the (id, count) pairs by the desired ordering and take the product of the first three IDs.

## Shape

`flag-knob` — one routine (`product_of_extreme_3`) parameterised by the ordering comparator. Part A: `most_common` (count desc, id desc). Part B: `reverse_cmp(most_common)` (count asc, id asc) via `Ordering::reverse`.

## Crates

- `winnow` 1.0.5 — `dec_uint` / `line_ending` parse (first winnow consumer in the repo)
- `itertools` 0.15 — `counts`, `sorted_by`

## Similar-to

- None yet. First winnow-based day; prior days parse with `nom`. See `docs/winnow-migration-and-trait-model.md`.
