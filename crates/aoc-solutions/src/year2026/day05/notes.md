# Year 2026 Day 05 — notes

## Problem
Sum every distinct value reachable from 0 by repeatedly applying the input's "button" operations (append digit, multiply, floor-divide, digit-replace, to-octal, backspace). Part A: at most 3 presses. Part B: any number of presses, with a 4-digit display cap — a button whose result would exceed 9999 does nothing.

## Technique
Graph reachability — BFS to a fixpoint over a finite value space. The visited set dedups on the value (HashSet<u64>), collapsing an otherwise infinite sequence-tree (self-loops: bksp / *N / /N / oct on 0) into a graph of at most 10,000 nodes. Part B's 4-digit cap is what makes "any number of presses" terminate.

## Shape
flag-knob — one shared `reachable(max_presses: Option<usize>, max_value: Option<u64>)` walk; part A = (Some(3), None), part B = (None, Some(9_999)). The display cap lives in the walk, not in `Instruction::apply`, which stays a pure u64 -> u64.

## Crates
std only (HashSet). No new dependencies.

## Similar-to
None found — no prior day (year2026 day01–day04) has a reachability/BFS/fixpoint note; day03 (`crates/aoc-solutions/src/year2026/day03/notes.md`) shares the flag-knob shape but is a geometry enumeration, not a graph search.
