use aoc_framework::prelude::*;

use aoc_core::table::{
    cast_ray, into_idx, into_shape, parse_char_table, shift, CharTable, TableDir, TableIdx,
};

use ndarray::Ix2;

use itertools::iproduct;

impl Solution for Day {
    fn part_a(&self) -> Result<Answer, AocError> {
        Ok(self.part_a().into())
    }

    fn part_b(&self) -> Option<Result<Answer, AocError>> {
        Some(Ok(self.part_b().into()))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Day {
    table: CharTable,
}

const XMAS: &str = "XMAS";
const ALL_DIRS: [TableDir; 8] = [
    TableDir::new(0, 1),
    TableDir::new(0, -1),
    TableDir::new(1, 1),
    TableDir::new(1, -1),
    TableDir::new(-1, 1),
    TableDir::new(-1, -1),
    TableDir::new(1, 0),
    TableDir::new(-1, 0),
];

const X_CORNERS: [TableDir; 4] = [
    TableDir::new(-1, -1),
    TableDir::new(1, -1),
    TableDir::new(1, 1),
    TableDir::new(-1, 1),
];

impl Day {
    fn is_xmas(&self, origin: TableIdx, dir: TableDir) -> bool {
        let mut ray = cast_ray(&self.table, origin, dir).take(4);

        for c in XMAS.chars() {
            match ray.next() {
                None => {
                    return false;
                }
                Some((_, v)) if *v != c => {
                    return false;
                }
                _ => {}
            }
        }

        true
    }

    fn is_x_mas(&self, origin: TableIdx) -> bool {
        if let Some('A') = self.table.get(into_shape(origin)) {
            if let Some(x) = X_CORNERS
                .iter()
                .map(|c| self.table.get(into_shape(shift(origin, *c))))
                .collect::<Option<String>>()
            {
                return ["MSSM", "MMSS", "SMMS", "SSMM"].contains(&x.as_str());
            }
        }
        false
    }

    fn part_a(&self) -> usize {
        let (height, width) = self.table.dim();
        iproduct!(0..width, 0..height)
            .flat_map(|(x, y)| std::iter::repeat(into_idx(Ix2(x, y))).zip(ALL_DIRS.iter()))
            .map(|(origin, dir)| self.is_xmas(origin, *dir))
            .filter(|x| *x)
            .count()
    }

    fn part_b(&self) -> usize {
        let (height, width) = self.table.dim();
        iproduct!(0..width, 0..height)
            .map(|(x, y)| self.is_x_mas(into_idx(Ix2(x, y))))
            .filter(|x| *x)
            .count()
    }
}

impl Parse for Day {
    fn parse<R: BufRead>(mut reader: R) -> Result<Day, AocError> {
        // Streaming is deferred: slurp the input, then reuse the existing
        // `&str` parser over the buffer.
        let mut input = String::new();
        reader.read_to_string(&mut input)?;
        let s = input.as_str();
        let table = parse_char_table(s).map_err(AocError::other)?;

        Ok(Day { table })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    use ndarray::arr2;

    #[fixture]
    fn example() -> &'static str {
        "\
        MMMSXXMASM\n\
        MSAMXMSMSA\n\
        AMXSXMAAMM\n\
        MSAMASMSMX\n\
        XMASAMXAMM\n\
        XXAMMXXAMA\n\
        SMSMSASXSS\n\
        SAXAMASAAA\n\
        MAMMMXMMMM\n\
        MXMXAXMASX\n\
        "
    }

    #[fixture]
    fn example_parsed() -> Day {
        Day {
            table: arr2(&[
                ['M', 'M', 'M', 'S', 'X', 'X', 'M', 'A', 'S', 'M'],
                ['M', 'S', 'A', 'M', 'X', 'M', 'S', 'M', 'S', 'A'],
                ['A', 'M', 'X', 'S', 'X', 'M', 'A', 'A', 'M', 'M'],
                ['M', 'S', 'A', 'M', 'A', 'S', 'M', 'S', 'M', 'X'],
                ['X', 'M', 'A', 'S', 'A', 'M', 'X', 'A', 'M', 'M'],
                ['X', 'X', 'A', 'M', 'M', 'X', 'X', 'A', 'M', 'A'],
                ['S', 'M', 'S', 'M', 'S', 'A', 'S', 'X', 'S', 'S'],
                ['S', 'A', 'X', 'A', 'M', 'A', 'S', 'A', 'A', 'A'],
                ['M', 'A', 'M', 'M', 'M', 'X', 'M', 'M', 'M', 'M'],
                ['M', 'X', 'M', 'X', 'A', 'X', 'M', 'A', 'S', 'X'],
            ]),
        }
    }

    #[rstest]
    fn parse_example_a(example: &'static str, example_parsed: Day) {
        let result: Day = Day::parse(reader(example)).unwrap();
        assert_eq!(result, example_parsed);
    }

    #[rstest]
    #[case(TableIdx::new(4, 0), TableDir::new(1, 1))]
    #[case(TableIdx::new(5, 0), TableDir::new(1, 0))]
    #[case(TableIdx::new(9, 9), TableDir::new(0, -1))]
    #[case(TableIdx::new(9, 9), TableDir::new(-1, -1))]
    #[case(TableIdx::new(9, 3), TableDir::new(-1, 1))]
    fn test_xmas_ray(example_parsed: Day, #[case] origin: TableIdx, #[case] dir: TableDir) {
        assert!(example_parsed.is_xmas(origin, dir));
    }

    #[rstest]
    fn test_part_a(example_parsed: Day) {
        assert_eq!(example_parsed.part_a(), 18);
    }

    #[rstest]
    #[case(TableIdx::new(2, 1))]
    fn test_x_mas(example_parsed: Day, #[case] origin: TableIdx) {
        assert!(example_parsed.is_x_mas(origin));
    }

    #[rstest]
    fn test_part_b(example_parsed: Day) {
        assert_eq!(example_parsed.part_b(), 9);
    }
}

aoc_framework::register!(2024, 4, Day);
