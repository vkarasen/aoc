use aoc_framework::prelude::*;

use rayon::prelude::*;
use std::collections::hash_map::RandomState;

use aoc_core::table::{from_pattern, into_shape, parse_char_table, shift, TableDir, TableIdx};

use petgraph::{algo, prelude::*};

use itertools::iproduct;

type TrailGraph = DiGraph<(), ()>;

use aoc_core::graph::{get_node_or_insert, NodeMap};

impl Solution for Day {
    fn part_a(&self) -> Result<Answer, AocError> {
        Ok(self.part_a().into())
    }

    fn part_b(&self) -> Option<Result<Answer, AocError>> {
        Some(Ok(self.part_b().into()))
    }
}

#[derive(Debug)]
pub struct Day {
    trails: Vec<(TableIdx, TableIdx, usize)>,
}

const ALL_CARD_DIRS: [TableDir; 4] = [
    TableDir::new(0, 1),
    TableDir::new(0, -1),
    TableDir::new(1, 0),
    TableDir::new(-1, 0),
];

impl Day {
    fn part_a(&self) -> usize {
        self.trails.len()
    }

    fn part_b(&self) -> usize {
        self.trails.iter().map(|x| x.2).sum()
    }
}

impl Parse for Day {
    fn parse<R: BufRead>(mut reader: R) -> Result<Day, AocError> {
        // Streaming is deferred: slurp the input, then reuse the existing
        // `&str` parser over the buffer.
        let mut input = String::new();
        reader.read_to_string(&mut input)?;
        let s = input.as_str();
        // `to_digit(10)` can only yield 0..=9, so the `u8` conversion is total;
        // building it with `try_from` keeps that guarantee in the type system
        // instead of hiding it behind a truncating cast.
        let table = (parse_char_table(s).map_err(AocError::other)?).map(|c| {
            u8::try_from(c.to_digit(10).expect("cell is not an ASCII digit"))
                .expect("a decimal digit always fits in u8")
        });
        let mut nodemap = NodeMap::new();
        let mut graph = TrailGraph::new();
        let mut trailheads = Vec::new();
        let mut peaks = Vec::new();

        for (x, height) in table.indexed_iter() {
            let curpos = from_pattern(x);
            let curnode = get_node_or_insert(&curpos, &mut graph, &mut nodemap);
            nodemap.insert(curnode, curpos);
            if height == &0 {
                trailheads.push(curnode);
            } else if height == &9 {
                peaks.push(curnode);
            }

            for dir in &ALL_CARD_DIRS {
                let neighborpos = shift(curpos, *dir);
                if let Some(neighborheight) = table.get(into_shape(neighborpos)) {
                    if height + 1 == *neighborheight {
                        let neighbornode =
                            get_node_or_insert(&neighborpos, &mut graph, &mut nodemap);
                        graph.add_edge(curnode, neighbornode, ());
                    }
                }
            }
        }

        let trails = iproduct!(trailheads.iter(), peaks.iter())
            .par_bridge()
            .filter_map(|(head, peak)| {
                let ways =
                    algo::all_simple_paths::<Vec<_>, _, RandomState>(&graph, *head, *peak, 1, None)
                        .collect::<Vec<_>>();

                if ways.is_empty() {
                    None
                } else {
                    Some((
                        *nodemap.get_by_left(head).unwrap(),
                        *nodemap.get_by_left(peak).unwrap(),
                        ways.len(),
                    ))
                }
            })
            .collect();

        Ok(Day { trails })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[fixture]
    fn small_example() -> &'static str {
        "\
        0123\n\
        1234\n\
        8765\n\
        9876\n\
        "
    }

    #[fixture]
    fn larger_example() -> &'static str {
        "\
        89010123\n\
        78121874\n\
        87430965\n\
        96549874\n\
        45678903\n\
        32019012\n\
        01329801\n\
        10456732\n\
        "
    }

    #[rstest]
    fn test_small_example_a(small_example: &'static str) {
        assert_eq!(Day::parse(reader(small_example)).unwrap().part_a(), 1);
    }

    #[rstest]
    fn test_larger_example_a(larger_example: &'static str) {
        assert_eq!(Day::parse(reader(larger_example)).unwrap().part_a(), 36);
    }

    #[rstest]
    fn test_larger_example_b(larger_example: &'static str) {
        assert_eq!(Day::parse(reader(larger_example)).unwrap().part_b(), 81);
    }
}

aoc_framework::register!(2024, 10, Day);
