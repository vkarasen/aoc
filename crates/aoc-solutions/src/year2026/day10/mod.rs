//! Day 10 — parse the input **once** into `Day` (the model), then solve from
//! that model. Parsing never repeats: not for part B, not in tests.
//!
//! The TUI mode is a broadcast playground: pick one of the three example
//! regions or any region of the real input, then steer every robot at once with
//! the arrow keys and watch the instruction count climb until each robot stands
//! on a shelter.

use aoc_core::table::{
    from_pattern, into_shape, offset, parse_char_table, CharTable, TableDir, TableIdx,
};
use aoc_framework::prelude::*;

use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use vek::Vec2;
use winnow::ascii::line_ending;
use winnow::combinator::{opt, repeat, terminated};
use winnow::error::{ContextError, ParseError};
use winnow::token::take_while;
use winnow::Parser;

// The TUI lives beside the solver: same model, separate concern.
mod viz;

/// The three example regions from the puzzle description, asterisks stripped.
/// Tests and the visualizer share them, so they live here rather than in the
/// test module.
const EXAMPLE_1: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";

const EXAMPLE_2: &str = "\
#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################";

const EXAMPLE_3: &str = "\
#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
// `Solution` is the registry-facing contract. It does nothing but forward to the
// inherent methods below, so tests and part B can call those without importing
// the trait.
impl Solution for Day {
    fn part_a(&self) -> Result<Answer, AocError> {
        Ok(self.part_a().into())
    }

    fn part_b(&self) -> Option<Result<Answer, AocError>> {
        Some(Ok(self.part_b().into()))
    }
}

/// One isolated group of robots: its map plus the tiles the search needs.
#[derive(Debug, PartialEq, Eq)]
pub struct Region {
    table: CharTable,
    robots: Vec<TableIdx>,
    shelters: Vec<TableIdx>,
}

// The parsed model: the regions in input order.
#[derive(Debug, PartialEq, Eq)]
pub struct Day {
    regions: Vec<Region>,
}

/// The four orthogonal steps, in `(x, y)` = `(column, row)` order.
const DIRS: [TableDir; 4] = [
    Vec2 { x: 0, y: -1 },
    Vec2 { x: 0, y: 1 },
    Vec2 { x: -1, y: 0 },
    Vec2 { x: 1, y: 0 },
];

/// Minimum-cost perfect matching of robots to shelters, by subset DP.
///
/// `cost[r][s]` is the step count from robot `r` to shelter `s`;
/// `usize::MAX` means unreachable. `dp[mask]` is the cheapest way to fill
/// exactly the shelters in `mask` with the first `popcount(mask)` robots, so
/// the robot assigned next is always `popcount(mask) - 1`.
fn min_matching(cost: &[Vec<usize>]) -> usize {
    let n = cost.len();
    let mut dp = vec![usize::MAX; 1usize << n];
    dp[0] = 0;
    for mask in 1..1usize << n {
        let robot = mask.count_ones() as usize - 1;
        for shelter in 0..n {
            if mask & (1 << shelter) == 0 {
                continue;
            }
            let rest = dp[mask ^ (1 << shelter)];
            let step = cost[robot][shelter];
            if rest == usize::MAX || step == usize::MAX {
                continue;
            }
            dp[mask] = dp[mask].min(rest + step);
        }
    }
    dp[(1usize << n) - 1]
}

/// One joint robot position, ordered lexicographically by `(row, column)`.
///
/// A binary heap needs a total order on its elements, and `vek::Vec2` derives
/// neither `PartialOrd` nor `Ord` (no single component ordering is sensible for
/// a position). Only the priority key `f` decides which state A* expands next;
/// this order merely has to be total and deterministic so ties resolve the same
/// way on every run.
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
struct JointState(Vec<TableIdx>);

impl Ord for JointState {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0
            .iter()
            .map(|pos| (pos.y, pos.x))
            .cmp(other.0.iter().map(|pos| (pos.y, pos.x)))
    }
}

impl PartialOrd for JointState {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Region {
    /// Shortest walkable distance from `from` to every tile; `usize::MAX` where
    /// the tile is walled off.
    fn distances(&self, from: TableIdx) -> ndarray::Array2<usize> {
        let mut dist = ndarray::Array2::from_elem(self.table.raw_dim(), usize::MAX);
        dist[into_shape(from)] = 0;
        let mut queue = VecDeque::from([from]);
        while let Some(cur) = queue.pop_front() {
            let d = dist[into_shape(cur)];
            for dir in DIRS {
                let Some(next) = offset(cur, dir, 1) else {
                    continue;
                };
                let Some(&tile) = self.table.get(into_shape(next)) else {
                    continue;
                };
                if tile == '#' || dist[into_shape(next)] != usize::MAX {
                    continue;
                }
                dist[into_shape(next)] = d + 1;
                queue.push_back(next);
            }
        }
        dist
    }

    /// Each robot's unique walk to its shelter, endpoints inclusive.
    ///
    /// The corridors are trees and each robot reaches exactly one shelter, so
    /// the walk between them is unique; it is rebuilt from BFS parent pointers.
    /// A robot with no reachable shelter yields just its own tile.
    fn paths_to_shelters(&self) -> Vec<Vec<TableIdx>> {
        self.robots
            .iter()
            .map(|&robot| {
                let mut parent =
                    ndarray::Array2::<Option<TableIdx>>::from_elem(self.table.raw_dim(), None);
                let mut seen = ndarray::Array2::from_elem(self.table.raw_dim(), false);
                seen[into_shape(robot)] = true;
                let mut queue = VecDeque::from([robot]);
                while let Some(cur) = queue.pop_front() {
                    for dir in DIRS {
                        let Some(next) = offset(cur, dir, 1) else {
                            continue;
                        };
                        let Some(&tile) = self.table.get(into_shape(next)) else {
                            continue;
                        };
                        if tile == '#' || seen[into_shape(next)] {
                            continue;
                        }
                        seen[into_shape(next)] = true;
                        parent[into_shape(next)] = Some(cur);
                        queue.push_back(next);
                    }
                }
                let Some(&shelter) = self.shelters.iter().find(|s| seen[into_shape(**s)]) else {
                    return vec![robot];
                };
                let mut path = vec![shelter];
                let mut cur = shelter;
                while cur != robot {
                    let Some(prev) = parent[into_shape(cur)] else {
                        break;
                    };
                    path.push(prev);
                    cur = prev;
                }
                path.reverse();
                path
            })
            .collect()
    }

    /// Fewest instructions that put every robot in its own shelter.
    fn min_instructions(&self) -> usize {
        let cost: Vec<Vec<usize>> = self
            .robots
            .iter()
            .map(|&robot| {
                let dist = self.distances(robot);
                self.shelters
                    .iter()
                    .map(|&shelter| dist[into_shape(shelter)])
                    .collect()
            })
            .collect();
        min_matching(&cost)
    }

    /// Fewest broadcasts that shelter every robot, by A* over joint positions.
    ///
    /// The search state is the robot vector itself (identity = index) and a
    /// successor is one of the four broadcasts, so the search models the puzzle
    /// exactly: `broadcast_makespan` is the same graph walked breadth-first.
    ///
    /// The heuristic is the largest remaining shelter distance, taken over one
    /// BFS map per robot (from that robot's own shelter, since distance is
    /// symmetric). One broadcast changes any robot's distance by at most one,
    /// so the heuristic is consistent and no state ever needs re-expanding for
    /// a better `g`; `best_g` still prunes both duplicates and stale heap
    /// entries.
    ///
    /// Returns `usize::MAX` when no sequence of broadcasts reaches the goal.
    fn min_broadcasts(&self) -> usize {
        // Each robot reaches exactly one shelter, so its path's last tile is
        // that robot's actual shelter — not shelter `i` by parse order.
        let dist_maps: Vec<ndarray::Array2<usize>> = self
            .paths_to_shelters()
            .iter()
            .map(|path| self.distances(*path.last().unwrap()))
            .collect();
        let heuristic = |state: &[TableIdx]| -> usize {
            state
                .iter()
                .zip(&dist_maps)
                .map(|(robot, dist)| dist[into_shape(*robot)])
                .max()
                .unwrap_or(0)
        };

        let start = self.robots.clone();
        let mut best_g: HashMap<Vec<TableIdx>, usize> = HashMap::from([(start.clone(), 0)]);
        let mut heap: BinaryHeap<Reverse<(usize, usize, JointState)>> = BinaryHeap::new();
        heap.push(Reverse((heuristic(&start), 0, JointState(start))));

        while let Some(Reverse((_, g, JointState(state)))) = heap.pop() {
            if all_sheltered(&state, &self.shelters) {
                return g;
            }
            if g > best_g[&state] {
                continue;
            }
            for dir in DIRS {
                let mut next = state.clone();
                step_broadcast(&mut next, &self.table, dir);
                let cost = g + 1;
                if best_g.get(&next).is_some_and(|&known| known <= cost) {
                    continue;
                }
                let h = heuristic(&next);
                // An unreachable tile means this robot can never reach its
                // shelter, so the successor is a dead end.
                if h == usize::MAX {
                    continue;
                }
                best_g.insert(next.clone(), cost);
                heap.push(Reverse((cost + h, cost, JointState(next))));
            }
        }
        usize::MAX
    }
}

impl Day {
    fn part_a(&self) -> usize {
        self.regions.iter().map(Region::min_instructions).product()
    }

    fn part_b(&self) -> usize {
        self.regions.iter().map(Region::min_broadcasts).product()
    }
}

impl Parse for Day {
    fn parse<R: BufRead>(mut reader: R) -> Result<Day, AocError> {
        // Streaming is deferred: slurp the input, then reuse the existing
        // `&str` parser over the buffer.
        let mut input = String::new();
        reader.read_to_string(&mut input)?;
        parse_day(input.as_str()).map_err(AocError::Parse)
    }
}

/// A region's rows, one at a time, dropping the row terminators.
fn region_rows<'a>(input: &mut &'a str) -> Result<Vec<&'a str>, ContextError> {
    repeat(
        1..,
        terminated(
            take_while(1.., |c: char| matches!(c, '.' | '#' | '@' | 'S')),
            opt(line_ending),
        ),
    )
    .parse_next(input)
}

// Regions are separated by one blank line; `region_rows` has already eaten the
// newline after each region's last row, so the separator is a single extra
// `line_ending`. `Parser::parse` is the whole-input entry point: the trailing
// `opt(line_ending)` tolerates the final newline.
fn parse_day(input: &str) -> Result<Day, String> {
    let mut blocks: Vec<Vec<&str>> = terminated(
        repeat(1.., terminated(region_rows, opt(line_ending))),
        opt(line_ending),
    )
    .parse(input)
    .map_err(|e: ParseError<&str, ContextError>| e.to_string())?;
    // The loops above may leave one empty block behind when the file ends with
    // a blank line: `region_rows` never matches, so `repeat` stops instead.
    blocks.retain(|rows| !rows.is_empty());
    blocks
        .into_iter()
        .map(|rows| {
            let table = parse_char_table(&rows.join("\n")).map_err(|e| e.to_string())?;
            let mut robots = Vec::new();
            let mut shelters = Vec::new();
            for (shape, &tile) in table.indexed_iter() {
                match tile {
                    '@' => robots.push(from_pattern(shape)),
                    'S' => shelters.push(from_pattern(shape)),
                    _ => {}
                }
            }
            Ok(Region {
                table,
                robots,
                shelters,
            })
        })
        .collect::<Result<Vec<Region>, String>>()
        .map(|regions| Day { regions })
}

/// Moves every robot one step along `dir`, simultaneously.
///
/// Each robot's move is judged against the **pre-move** positions: the target
/// must be in bounds, walkable, and not currently occupied. Robots moving in
/// the same direction can never want the same target, so the order of the
/// decisions does not matter.
fn step_broadcast(robots: &mut [TableIdx], table: &CharTable, dir: TableDir) {
    let before = robots.to_vec();
    for robot in robots.iter_mut() {
        let Some(target) = offset(*robot, dir, 1) else {
            continue;
        };
        let blocked = match table.get(into_shape(target)) {
            None | Some(&'#') => true,
            Some(_) => before.contains(&target),
        };
        if !blocked {
            *robot = target;
        }
    }
}

/// Whether every robot already stands on a shelter.
fn all_sheltered(robots: &[TableIdx], shelters: &[TableIdx]) -> bool {
    robots.iter().all(|robot| shelters.contains(robot))
}

/// Fewest broadcasts that shelter every robot: ground truth for the movement
/// model, by breadth-first search over joint states.
///
/// A state is the robot vector itself (identity = index); its successors are
/// the four broadcasts applied to it. Joint BFS is only tractable because the
/// state space is the reachable product of the corridors, so this is a test
/// oracle, not a solver — hence `dead_code`, since nothing but the test calls
/// it. Returns `usize::MAX` when no sequence of broadcasts can shelter
/// everyone.
#[allow(dead_code)]
fn broadcast_makespan(robots: &[TableIdx], table: &CharTable, shelters: &[TableIdx]) -> usize {
    let start = robots.to_vec();
    if all_sheltered(&start, shelters) {
        return 0;
    }
    let mut seen: HashSet<Vec<TableIdx>> = HashSet::from([start.clone()]);
    let mut queue = VecDeque::from([(start, 0usize)]);
    while let Some((state, depth)) = queue.pop_front() {
        for dir in DIRS {
            let mut next = state.clone();
            step_broadcast(&mut next, table, dir);
            if !seen.insert(next.clone()) {
                continue;
            }
            if all_sheltered(&next, shelters) {
                return depth + 1;
            }
            queue.push_back((next, depth + 1));
        }
    }
    usize::MAX
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    // `concat!` only accepts literals, so the three shared regions are joined
    // here instead — still one source of truth for tests and visualizer.
    #[fixture]
    fn example() -> &'static str {
        static JOINED: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        JOINED.get_or_init(|| [EXAMPLE_1, EXAMPLE_2, EXAMPLE_3].join("\n\n"))
    }

    #[fixture]
    fn example_parsed(example: &'static str) -> Day {
        Day::parse(reader(example)).unwrap()
    }

    #[rstest]
    fn parse_example(example_parsed: Day) {
        let shape: Vec<(usize, usize)> = example_parsed
            .regions
            .iter()
            .map(|r| (r.robots.len(), r.shelters.len()))
            .collect();
        assert_eq!(shape, vec![(3, 3), (4, 4), (3, 3)]);
    }

    #[rstest]
    fn per_region_minima(example_parsed: Day) {
        let minima: Vec<usize> = example_parsed
            .regions
            .iter()
            .map(Region::min_instructions)
            .collect();
        assert_eq!(minima, vec![28, 36, 48]);
    }

    #[rstest]
    fn broadcast_makespan_matches_ground_truth(example_parsed: Day) {
        // Joint BFS over the three example regions: the fewest broadcasts that
        // shelter every robot, independent of the part-A matching.
        let makespans: Vec<usize> = example_parsed
            .regions
            .iter()
            .map(|r| broadcast_makespan(&r.robots, &r.table, &r.shelters))
            .collect();
        assert_eq!(makespans, vec![21, 16, 34]);
        assert_eq!(makespans.iter().product::<usize>(), 11424);
    }

    #[rstest]
    fn paths_to_shelters_are_walks_between_a_robot_and_a_shelter(example_parsed: Day) {
        for region in &example_parsed.regions {
            let paths = region.paths_to_shelters();
            assert_eq!(paths.len(), region.robots.len());
            for (robot, path) in region.robots.iter().zip(&paths) {
                assert_eq!(path.first(), Some(robot));
                assert!(region.shelters.contains(path.last().unwrap()));
                for step in path.windows(2) {
                    let delta = (step[1].x.abs_diff(step[0].x), step[1].y.abs_diff(step[0].y));
                    assert_eq!(delta.0 + delta.1, 1, "not a single step: {step:?}");
                    assert_ne!(region.table[into_shape(step[1])], '#');
                }
            }
        }
    }

    #[rstest]
    fn test_part_a(example_parsed: Day) {
        assert_eq!(example_parsed.part_a(), 48384);
    }

    #[rstest]
    fn test_part_b(example_parsed: Day) {
        // 21 * 16 * 34 broadcasts across the three example regions.
        assert_eq!(example_parsed.part_b(), 11424);
    }

    #[rstest]
    fn min_broadcasts_matches_the_breadth_first_ground_truth(example_parsed: Day) {
        // A* over joint positions is a re-ordering of the joint BFS in
        // `broadcast_makespan`: same states, same successors, same edge cost.
        // Any difference means a heuristic or search bug, not a modelling one.
        for (i, region) in example_parsed.regions.iter().enumerate() {
            assert_eq!(
                region.min_broadcasts(),
                broadcast_makespan(&region.robots, &region.table, &region.shelters),
                "region {}",
                i + 1
            );
        }
    }

    #[test]
    fn step_broadcast_moves_into_empty_space() {
        let table = parse_char_table("....").unwrap();
        let mut robots = vec![TableIdx { x: 0, y: 0 }];
        step_broadcast(&mut robots, &table, Vec2 { x: 1, y: 0 });
        assert_eq!(robots, vec![TableIdx { x: 1, y: 0 }]);
    }

    #[test]
    fn step_broadcast_stays_at_a_wall_and_at_the_edge() {
        let table = parse_char_table(".#.").unwrap();
        // Walking right from x = 0 runs into the wall at x = 1; the robot at the
        // edge (x = 2) would leave the table, which is equally blocked.
        let mut robots = vec![TableIdx { x: 0, y: 0 }, TableIdx { x: 2, y: 0 }];
        step_broadcast(&mut robots, &table, Vec2 { x: 1, y: 0 });
        assert_eq!(
            robots,
            vec![TableIdx { x: 0, y: 0 }, TableIdx { x: 2, y: 0 }]
        );
    }

    #[test]
    fn step_broadcast_moves_the_front_robot_and_blocks_the_rear_one() {
        let table = parse_char_table("...").unwrap();
        let mut robots = vec![TableIdx { x: 0, y: 0 }, TableIdx { x: 1, y: 0 }];
        step_broadcast(&mut robots, &table, Vec2 { x: 1, y: 0 });
        // Judged against the pre-move positions: the rear robot sees its target
        // still occupied even though the front robot vacates it.
        assert_eq!(
            robots,
            vec![TableIdx { x: 0, y: 0 }, TableIdx { x: 2, y: 0 }]
        );
    }

    #[test]
    fn all_sheltered_needs_every_robot_on_a_shelter() {
        let shelters = vec![TableIdx { x: 0, y: 0 }, TableIdx { x: 1, y: 0 }];
        assert!(all_sheltered(
            &[TableIdx { x: 0, y: 0 }, TableIdx { x: 1, y: 0 }],
            &shelters
        ));
        assert!(!all_sheltered(
            &[TableIdx { x: 0, y: 0 }, TableIdx { x: 2, y: 0 }],
            &shelters
        ));
    }
}

aoc_framework::register!(2026, 10, Day);
