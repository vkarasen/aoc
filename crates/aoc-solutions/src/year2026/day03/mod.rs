//! Day 3 — parse the input **once** into `Day` (the model), then solve from
//! that model. Parsing never repeats: not for part B, not in tests.

use aoc_core::table::{into_shape, offset, parse_table, TableDir, TableIdx};
use aoc_framework::prelude::*;

use ndarray::Array2;
use rayon::prelude::*;

// `Solution` is the registry-facing contract. It does nothing but forward to the
// inherent methods below, so tests and part B can call those without importing
// the trait.
impl Solution for Day {
    fn part_a(&self) -> Result<Answer, AocError> {
        Ok(self.part_a())
    }

    // Part B is unsolved, so it stays `None` rather than pretending to run.
    fn part_b(&self) -> Option<Result<Answer, AocError>> {
        None
    }
}

/// One character of the map: a tree, or open ground.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Tree,
    Ground,
}

impl TryFrom<char> for Cell {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Tree),
            '.' => Ok(Self::Ground),
            other => Err(format!("unexpected cell {other:?}")),
        }
    }
}

/// The parsed model: the character grid, already typed as `Cell`s.
#[derive(Debug, PartialEq, Eq)]
pub struct Day {
    grid: Array2<Cell>,
}

/// The four corner directions of an axis-aligned square, anchor first, so the
/// `all` probe bails on ground cells after a single lookup.
const CORNERS: [TableDir; 4] = [
    TableDir::new(0, 0), // anchor (top-left)
    TableDir::new(1, 0), // east
    TableDir::new(0, 1), // south
    TableDir::new(1, 1), // south-east
];

/// True when the cell `side` steps from `origin` along `dir` is a tree.
fn is_tree(grid: &Array2<Cell>, origin: TableIdx, dir: TableDir, side: usize) -> bool {
    isize::try_from(side)
        .ok()
        .and_then(|scale| offset(origin, dir, scale))
        .is_some_and(|idx| grid.get(into_shape(idx)) == Some(&Cell::Tree))
}

impl Day {
    // Inherent methods keep tests ergonomic: `example_parsed.part_a()` needs no
    // trait import.
    //
    // The candidate space is every (cell, side) pair: each cell is a potential
    // top-left anchor and each legal side length a candidate square. A pair
    // counts when all four corners — anchor, +s east, +s south, +s south-east —
    // are trees; the anchor is probed first so a ground cell bails after one
    // lookup.
    fn part_a(&self) -> usize {
        let (height, width) = (self.grid.nrows(), self.grid.ncols());
        (0..height)
            .into_par_iter()
            .flat_map_iter(|row| (0..width).map(move |col| TableIdx::new(col, row)))
            .flat_map_iter(|origin| {
                let max_side = (height - origin.y).min(width - origin.x);
                (1..max_side).map(move |side| (origin, side))
            })
            .filter(|&(origin, side)| {
                CORNERS
                    .iter()
                    .all(|&dir| is_tree(&self.grid, origin, dir, side))
            })
            .count()
    }
}

impl Parse for Day {
    fn parse<R: BufRead>(mut reader: R) -> Result<Day, AocError> {
        // Streaming is deferred: slurp the input, then hand the whole buffer to
        // the grid parser (which checks the rows are all equally wide).
        let mut input = String::new();
        reader.read_to_string(&mut input)?;
        let grid = parse_table::<Cell>(input.as_str()).map_err(AocError::other)?;
        Ok(Day { grid })
    }
}

// --- Optional Tier 3: a TUI mode. Uncomment these to give this day a TUI mode.
//
// struct Viz {
//     step: usize,
// }
//
// impl aoc_framework::viz::Visualize for Viz {
//     fn draw(&self, _frame: &mut ratatui::Frame<'_>) {}
//
//     fn advance(&mut self) -> bool {
//         self.step += 1;
//         self.step <= 100
//     }
// }
//
// fn visualize(input: &str) -> Result<Box<dyn aoc_framework::viz::Visualize>, AocError> {
//     let day: Day = Day::parse(reader(input))?;
//     let _ = &day; // build the Viz state from the parsed model
//     Ok(Box::new(Viz { step: 0 }))
// }
//
// aoc_framework::register_visualize!(2026, 3, visualize);

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[fixture]
    fn example() -> &'static str {
        "\
#...#
.....
.....
.....
#...#"
    }

    #[fixture]
    fn example_parsed(example: &'static str) -> Day {
        let grid = parse_table::<Cell>(example).unwrap();
        Day { grid }
    }

    #[rstest]
    fn parse_example_a(example: &'static str, example_parsed: Day) {
        let result = Day::parse(reader(example)).unwrap();
        assert_eq!(result, example_parsed);
    }

    // Grid -> number of grid-aligned squares whose four corners are all trees.
    #[rstest]
    #[case("#...#\n.....\n.....\n.....\n#...#", 1)]
    #[case(".#..#\n.....\n.....\n.#..#\n.....", 1)]
    #[case(".....\n.....\n.##..\n.##..\n.....", 1)]
    #[case("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1)]
    #[case("#..#\n.##.\n.##.\n#..#", 2)]
    #[case("#...#\n.....\n..#.#\n.....\n#.#.#", 2)]
    #[case("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#", 2)]
    #[case(".##..\n.##.#\n.....\n#.##.\n..##.", 2)]
    #[case("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5)]
    #[case("#####\n#####\n#####\n#####\n#####", 30)]
    fn test_part_a(#[case] raw: &str, #[case] expected: usize) {
        let day = Day::parse(reader(raw)).unwrap();
        assert_eq!(day.part_a(), expected);
    }

    #[rstest]
    fn test_part_b_not_implemented(example_parsed: Day) {
        assert!(<Day as Solution>::part_b(&example_parsed).is_none());
    }
}

aoc_framework::register!(2026, 3, Day);
