//! Day 6 — parse the input **once** into `Day` (the model), then solve from
//! that model. Parsing never repeats: not for part B, not in tests.

use aoc_framework::prelude::*;

use petgraph::algo::dijkstra;
use petgraph::graph::{NodeIndex, UnGraph};
use std::collections::BTreeMap;
use winnow::ascii::{dec_uint, line_ending};
use winnow::combinator::{opt, repeat, separated, terminated};
use winnow::error::ContextError;
use winnow::Parser;

// `Solution` is the registry-facing contract. It does nothing but forward to the
// inherent methods below, so tests and part B can call those without importing
// the trait.
impl Solution for Day {
    fn part_a(&self) -> Result<Answer, AocError> {
        Ok(self.part_a().into())
    }

    fn part_b(&self) -> Option<Result<Answer, AocError>> {
        let (x, y) = self.part_b();
        Some(Ok(Answer::new(format!("{x},{y}"))))
    }
}

// The parsed model: the wire graph, node weight = light ID.
#[derive(Debug)]
pub struct Day {
    graph: UnGraph<u32, ()>,
}

// The eight symmetries of the square lattice, as signed permutations of (i, j).
const D4: [(i64, i64, i64, i64); 8] = [
    (1, 0, 0, 1),
    (1, 0, 0, -1),
    (-1, 0, 0, 1),
    (-1, 0, 0, -1),
    (0, 1, 1, 0),
    (0, -1, 1, 0),
    (0, 1, -1, 0),
    (0, -1, -1, 0),
];

impl Day {
    // Peel every light with at most three still-alive neighbours, round by
    // round; whatever survives as the single remaining light is the middle one.
    fn part_a(&self) -> usize {
        let n = self.graph.node_count();
        let mut alive = vec![true; n];
        let mut alive_count = n;
        while alive_count > 1 {
            let border: Vec<NodeIndex> = self
                .graph
                .node_indices()
                .filter(|&i| {
                    alive[i.index()]
                        && self
                            .graph
                            .neighbors(i)
                            .filter(|&j| alive[j.index()])
                            .count()
                            <= 3
                })
                .collect();
            for i in &border {
                alive[i.index()] = false;
            }
            alive_count -= border.len();
        }
        let center = self
            .graph
            .node_indices()
            .find(|&i| alive[i.index()])
            .expect("peeling leaves exactly one light");
        let id = *self.graph.node_weight(center).expect("center has a weight");
        usize::try_from(id).expect("a light ID fits in usize")
    }

    // Part B: light 2026's absolute coordinates, fixed by three lights whose
    // absolute positions are known.
    fn part_b(&self) -> (i64, i64) {
        self.locate(2026, &[(1, 47, 30), (2, 29, 59), (3, 56, 35)])
    }

    // The node carrying a given light ID (`node_weight` = ID).
    fn node_with_id(&self, id: u32) -> NodeIndex {
        self.graph
            .node_indices()
            .find(|&i| self.graph.node_weight(i) == Some(&id))
            .unwrap_or_else(|| panic!("no light with ID {id} appears in the input"))
    }

    // Intrinsic grid coordinates from two corner BFS fields, then the one
    // symmetry of the square lattice that lands the known lights on their
    // absolute coordinates. Manhattan distances alone cannot do this job: the
    // L1 balls of three anchors can share an edge (here they do, along v = -10),
    // leaving a whole run of lattice points at the right distances, while the
    // grid's own layout pins the target to a single light.
    fn locate(&self, target: u32, anchors: &[(u32, i64, i64)]) -> (i64, i64) {
        // A grid's corners are its four degree-2 lights. Corner `a` is taken as
        // the origin; the far corner is `2 * side` hops away, so half of that
        // span is the side length.
        let corners: Vec<NodeIndex> = self
            .graph
            .node_indices()
            .filter(|&i| self.graph.neighbors(i).count() == 2)
            .collect();
        let a = *corners.first().expect("the grid has a corner");
        let dist_a = dijkstra(&self.graph, a, None, |_| 1_usize);
        let side = *dist_a.values().max().expect("the grid has lights") / 2;
        // Of the two corners one side away, either works as `b`.
        let b = *corners
            .iter()
            .find(|&&node| node != a && dist_a[&node] == side)
            .expect("the grid has two corners one side apart");
        let dist_b = dijkstra(&self.graph, b, None, |_| 1_usize);
        // With `a = (0, 0)` and `b = (side, 0)` the BFS fields are `i + j` and
        // `(side - i) + j`, so these two combinations recover `(i, j)`.
        let to_i64 = |v: usize| i64::try_from(v).expect("a hop count fits in i64");
        let intrinsic = |node: NodeIndex| {
            let (da, db) = (to_i64(dist_a[&node]), to_i64(dist_b[&node]));
            let side = to_i64(side);
            assert!(
                (da - db + side) % 2 == 0 && (da + db - side) % 2 == 0,
                "every light sits on the integer lattice"
            );
            (i64::midpoint(da - db, side), i64::midpoint(da + db, -side))
        };
        let (ax, ay) = (anchors[0].1, anchors[0].2);
        let first = intrinsic(self.node_with_id(anchors[0].0));
        let mut found: Vec<(i64, i64)> = Vec::new();
        for (m00, m01, m10, m11) in D4 {
            let apply = |(i, j): (i64, i64)| (m00 * i + m01 * j, m10 * i + m11 * j);
            // The translation is fixed by the first anchor, the rest confirm it.
            let (fi, fj) = apply(first);
            let t = (ax - fi, ay - fj);
            let fits = anchors.iter().all(|&(id, x, y)| {
                let (pi, pj) = apply(intrinsic(self.node_with_id(id)));
                (pi + t.0, pj + t.1) == (x, y)
            });
            if fits {
                let (pi, pj) = apply(intrinsic(self.node_with_id(target)));
                found.push((pi + t.0, pj + t.1));
            }
        }
        assert_eq!(
            found.len(),
            1,
            "the three anchors pin the grid's orientation: {found:?}"
        );
        found[0]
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

// One manual line is `ID '-' nb (',' nb)*`; the graph wants `(id, nb)` pairs.
fn parse_day(input: &str) -> Result<Day, String> {
    let lines: Vec<(u32, Vec<u32>)> = repeat(
        1..,
        terminated(
            (
                dec_uint::<_, u32, ContextError>,
                '-',
                separated(1.., dec_uint::<_, u32, ContextError>, ','),
            )
                .map(|(id, _dash, neighbours)| (id, neighbours)),
            opt(line_ending),
        ),
    )
    .parse(input)
    .map_err(|e| e.to_string())?;
    let edges: Vec<(u32, u32)> = lines
        .iter()
        .flat_map(|(id, neighbours)| neighbours.iter().map(move |n| (*id, *n)))
        .collect();
    Ok(Day {
        graph: build_graph(&edges),
    })
}

// IDs are sparse (the real input's are not 1..=n), so nodes are added on first
// sight and the light ID lives in the node weight.
fn build_graph(edges: &[(u32, u32)]) -> UnGraph<u32, ()> {
    let mut graph = UnGraph::<u32, ()>::default();
    let mut nodes: BTreeMap<u32, NodeIndex> = BTreeMap::new();
    for &(a, b) in edges {
        let na = *nodes.entry(a).or_insert_with(|| graph.add_node(a));
        let nb = *nodes.entry(b).or_insert_with(|| graph.add_node(b));
        graph.add_edge(na, nb, ());
    }
    graph
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[fixture]
    fn example() -> &'static str {
        "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
"
    }

    #[fixture]
    fn example_parsed(example: &'static str) -> Day {
        Day::parse(reader(example)).unwrap()
    }

    #[rstest]
    fn parse_example_shape(example_parsed: Day) {
        assert_eq!(example_parsed.graph.node_count(), 9);
        assert_eq!(example_parsed.graph.edge_count(), 12);
    }

    #[rstest]
    fn test_part_a(example_parsed: Day) {
        assert_eq!(example_parsed.part_a(), 6);
    }

    #[rstest]
    fn test_locate_example(example_parsed: Day) {
        let (x, y) = example_parsed.locate(7, &[(1, 11, 20), (2, 10, 22), (3, 12, 20)]);
        assert_eq!((x, y), (12, 22));
    }
}

aoc_framework::register!(2026, 6, Day);
