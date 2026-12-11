## Problem
Sequence of independent regions (blank-line-separated grids of `.`/`#`/`@`/`S`; robots == shelters per region). Part A: one robot, one step per instruction (sequential) — fewest steps so every robot ends on a distinct shelter. Part B: "broadcast mode" — one instruction sends one direction to ALL robots at once, each moving iff its target is walkable — fewest broadcasts until every robot is on a shelter simultaneously. Answer (both parts) = product of per-region minima.

## Technique
- Structure (verified): each robot is alone in a disjoint tree component with exactly one shelter, so it has a unique simple path, there is no collision, and movement is "move iff walkable" (the occupancy rule never fires). No voluntary wait: a robot stalls only when the broadcast direction is a wall for it, so a done robot can be dragged off its shelter.
- Part A: BFS cost matrix (robot → shelter distances) + minimum-cost perfect matching via subset DP over a shelters bitmask (O(n·2^n)).
- Part B: A* over the joint position state (tuple of robot tiles), h = max over robots of BFS distance-to-shelter (admissible + consistent). Ground truth = joint BFS; A* == BFS asserted on the examples. Makespan > max(distance) because the shared instruction stream forces backtracking/branch excursions to keep stragglers blocked — there is no greedy/local strategy. The admissible h collapses the 12-robot region from 17^12 to ~174k states.

## Shape
Two search tiers over one parse-once `Region` model (part B reuse: `new-algorithm`, sharing only the model + BFS helpers). Reusable pieces: `min_matching` (subset DP), `min_broadcasts` (A*), and the `draw_char_table` renderer in `aoc_solutions::viz`.

## Crates
stdlib only for the algorithms (`BinaryHeap`/`HashMap` for A*, `VecDeque` for BFS); no new dependencies. `ndarray` reused for CharTable distance arrays.

## Similar-to
- `year2026/day05` — graph reachability: BFS to a fixpoint over a finite value space with a visited-set dedup.
- `year2026/day06` — BFS distance fields (via `petgraph` dijkstra) recovering intrinsic coordinates; layer peeling.
- `year2026/day09` — work-queue propagation to a fixpoint plus DFS backtracking with DSU pruning; the closest search-shaped day (though neither weighted shortest-path nor mask DP — the matching/A* pair here is new in this repo).
