## Problem
Resolve a target location's 2D coordinates from an unordered instruction set
where each location is defined absolutely (`X is at a,b`), relative to another
(`Y is dx,dy from X`), or as a midpoint (`Z is between X and Y`). The target
(SHOVEL in part A, X in part B) is buried in a web of rules that reference
each other arbitrarily — including cycles — amid lots of unrelated noise.

## Technique
The instruction set is a system of linear equations over the coordinates.
x and y decouple, and every rule has the same coefficient shape on both axes:
`Y - X = d` (offset), `2Z - X - Y = 0` (between), `X = a` (at). Because the
graph contains cycles (offset pairs, midpoint pairs), no one-directional
propagation resolves it; the solve is Gaussian elimination (RREF) over exact
rationals on the target's bidirectional connected component. The component is
underdetermined overall (more names than equations — the noise) yet the target
is pinned; free columns are left unpivoted.

## Shape
flag-knob — parse the whole input once into an equation system, then one
`solve(target)` over it: part A = `SHOVEL`, part B = `X`.

## Crates
`num-rational` (`Ratio<i128>`) — exact rational elimination. Midpoint halves
plus cycle elimination produce arbitrary rationals (not just dyadic), so `f64`
or `i64` division would silently round.

## Similar-to
None in-repo: first linear-system / Gaussian-elimination day.
