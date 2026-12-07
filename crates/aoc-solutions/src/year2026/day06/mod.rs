//! Day 6 — parse the input **once** into `Day` (the model), then solve from
//! that model. Parsing never repeats: not for part B, not in tests.

use aoc_framework::prelude::*;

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

    // `None` = part B not implemented (the CLI prints "not implemented yet").
    fn part_b(&self) -> Option<Result<Answer, AocError>> {
        None
    }
}

// The parsed model: the wire graph, node weight = light ID.
#[derive(Debug)]
pub struct Day {
    graph: UnGraph<u32, ()>,
}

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

    // `#[allow(dead_code)]` only until `Solution::part_b` calls this.
    #[allow(dead_code, clippy::unused_self)]
    fn part_b(&self) -> usize {
        todo!("part b")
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
}

aoc_framework::register!(2026, 6, Day);
