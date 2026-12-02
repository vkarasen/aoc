use crate::prelude::*;

use std::str::FromStr;

use aoc_core::table::{parse_char_table, CharTable};

#[derive(Debug, PartialEq, Eq)]
pub struct Day {
    table: CharTable,
}

impl Day {}

impl FromStr for Day {
    type Err = AocError;

    fn from_str(s: &str) -> Result<Day, AocError> {
        let table = parse_char_table(s)?;
        Ok(Day { table })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[fixture]
    fn example() -> &'static str {
        "\
        "
    }

    #[fixture]
    fn example_parsed(example: &'static str) -> Day {
        example.parse().unwrap()
    }

    #[rstest]
    fn parse_example_a(example: &'static str, example_parsed: Day) {
        let result: Day = example.parse().unwrap();
        assert_eq!(result, example_parsed);
    }
}
