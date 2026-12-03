use aoc_framework::prelude::*;

use aoc_core::table::{parse_char_table, CharTable};

#[derive(Debug, PartialEq, Eq)]
pub struct Day {
    table: CharTable,
}

impl Day {}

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

    #[fixture]
    fn example() -> &'static str {
        "\
        "
    }

    #[fixture]
    fn example_parsed(example: &'static str) -> Day {
        Day::parse(reader(example)).unwrap()
    }

    #[rstest]
    fn parse_example_a(example: &'static str, example_parsed: Day) {
        let result: Day = Day::parse(reader(example)).unwrap();
        assert_eq!(result, example_parsed);
    }
}
