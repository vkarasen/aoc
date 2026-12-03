## Problem

Robot walks an infinite repeating six-colour cycle `roygbv`, starting on red; each
instruction names a colour and the robot advances to the next waypoint of that
colour (strictly ahead, wrapping the cycle). Part A: sum the distances of the given
program. Part B: rearrange the program to maximise total distance, replaying
greedily from red (always take the remaining colour that moves furthest now).

## Technique

Part A: left fold over the program with state `(current_colour, total)`; the hop
distance is the 1-indexed modular distance
`(to.index() + Color::COUNT - 1 - from.index()) % Color::COUNT + 1`.

Part B: the total telescopes to `Color::COUNT * (N - 1) + m`, where `m` is the
smallest non-red colour index present, or `Color::COUNT` for an all-red program.
Every hop is same-or-backward (worth a full lap) except the single forward hop off
red, and the per-hop index deltas cancel down to the finishing colour.

## Shape

`new-algorithm` — the parts share only the parsed model (`Vec<Color>`). Part A folds
distances; part B counts colours into a fixed `[usize; Color::COUNT]` array and
applies the closed form.

## Crates

- `winnow` 1.0.5 — `one_of` / `repeat` / `terminated` / `opt(line_ending)`
- (no new deps — a fixed index array beats `itertools::counts` on a closed 6-slot
  domain)

## Similar-to

- `year2026/day01` — winnow parse + rstest fixture/`#[case]` style
