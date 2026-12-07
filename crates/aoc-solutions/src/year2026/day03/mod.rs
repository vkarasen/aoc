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
        Ok(self.part_a().into())
    }

    fn part_b(&self) -> Option<Result<Answer, AocError>> {
        Some(Ok(self.part_b().into()))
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

/// The four corner directions of a square with legs `dx`/`dy`, anchor first, so
/// the `all` probe bails on ground cells after a single lookup. With `dy == 0`
/// this is an axis-aligned square of side `dx`; with `dy > 0` the square is
/// rotated (`dx`/`dy` are the legs of its bounding box).
fn corner_dirs(dx: usize, dy: usize) -> [TableDir; 4] {
    let dx = isize::try_from(dx).expect("grid dimension fits in isize");
    let dy = isize::try_from(dy).expect("grid dimension fits in isize");
    [
        TableDir::new(0, 0),             // anchor
        TableDir::new(dx, dy),           // + side
        TableDir::new(-dy, dx),          // + rot90(side)
        TableDir::new(dx - dy, dy + dx), // + side + rot90(side)
    ]
}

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
    // One flag-knob counter for both parts. The candidate space is every
    // (cell, dx, dy) triple: each cell is a potential anchor corner, `dx`/`dy`
    // the legs of the square's bounding box. `rotated == false` pins `dy == 0`,
    // so only axis-aligned squares are enumerated; `rotated == true` also walks
    // the rotated squares that stay inside the grid. A triple counts when all
    // four corners are trees; the anchor is probed first so a ground cell bails
    // after one lookup.
    fn count_squares(&self, rotated: bool) -> usize {
        let (height, width) = (self.grid.nrows(), self.grid.ncols());
        (0..height)
            .into_par_iter()
            .flat_map_iter(|y| (0..width).map(move |x| TableIdx::new(x, y)))
            .flat_map_iter(move |origin| {
                let max_leg = (width - origin.x).min(height - origin.y);
                (1..max_leg).flat_map(move |dx| {
                    let max_tilt = if rotated {
                        (origin.x + 1).min(height - origin.y - dx)
                    } else {
                        1
                    };
                    (0..max_tilt).map(move |dy| (origin, dx, dy))
                })
            })
            .filter(|&(origin, dx, dy)| {
                corner_dirs(dx, dy)
                    .iter()
                    .all(|&dir| is_tree(&self.grid, origin, dir, 1))
            })
            .count()
    }

    fn part_a(&self) -> usize {
        self.count_squares(false)
    }

    fn part_b(&self) -> usize {
        self.count_squares(true)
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

    // Grid -> number of rotated squares whose four corners are all trees.
    #[rstest]
    #[case("#...#\n.....\n.....\n.....\n#...#", 1)]
    #[case(".#...\n....#\n.....\n#....\n...#.", 1)]
    #[case("..#..\n.....\n#...#\n.....\n..#..", 1)]
    #[case("....#..\n.......\n#......\n.......\n......#\n.......\n..#....", 1)]
    #[case("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#", 6)]
    #[case("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..", 6)]
    #[case("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5)]
    #[case("#######\n#######\n#######\n#######\n#######\n#######\n#######", 196)]
    fn test_part_b(#[case] raw: &str, #[case] expected: usize) {
        let day = Day::parse(reader(raw)).unwrap();
        assert_eq!(day.part_b(), expected);
    }
}

aoc_framework::register!(2026, 3, Day);
