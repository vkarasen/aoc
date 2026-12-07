use aoc_framework::prelude::*;

use aoc_core::parse::parse_usize;

use itertools::{sorted, Itertools};
use std::iter::zip;

use nom::{
    character::complete::{newline, space1},
    combinator::map_res,
    error::Error,
    multi::separated_list1,
    sequence::{separated_pair, terminated},
    Finish, IResult, Parser,
};

impl Solution for Day {
    fn part_a(&self) -> Result<Answer, AocError> {
        Ok(self.total_distance().into())
    }

    fn part_b(&self) -> Option<Result<Answer, AocError>> {
        Some(Ok(self.similarity_score().into()))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Day {
    left: Vec<usize>,
    right: Vec<usize>,
}

impl Day {
    fn total_distance(&self) -> usize {
        zip(sorted(self.left.iter()), sorted(self.right.iter()))
            .map(|(x, y)| x.abs_diff(*y))
            .sum()
    }

    fn similarity_score(&self) -> usize {
        let counts = self.right.iter().counts();
        self.left
            .iter()
            .map(|x| match counts.get(x) {
                Some(val) => x * *val,
                None => 0,
            })
            .sum()
    }
}

impl Parse for Day {
    fn parse<R: BufRead>(mut reader: R) -> Result<Day, AocError> {
        // Streaming is deferred: slurp the input, then reuse the existing
        // `&str` parser over the buffer.
        let mut input = String::new();
        reader.read_to_string(&mut input)?;
        let s = input.as_str();
        match parse_two_lists(s).finish() {
            Ok(("", parsed)) => Ok(parsed),
            Ok((rest, parsed)) => Err(AocError::Parse(format!(
                "Successful parsed {parsed:?}, but input was not fully consumed! ({rest:?})"
            ))),
            Err(Error { input, code }) => {
                Err(AocError::Parse(format!("input: {input}, code: {code:?}")))
            }
        }
    }
}

fn parse_two_lists(input: &str) -> IResult<&str, Day> {
    map_res(
        terminated(
            separated_list1(newline, separated_pair(parse_usize, space1, parse_usize)),
            newline,
        ),
        |vec| -> Result<Day, AocError> {
            let (left, right) = vec.into_iter().unzip();
            Ok(Day { left, right })
        },
    )
    .parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[fixture]
    fn example() -> &'static str {
        "\
        3   4\n\
        4   3\n\
        2   5\n\
        1   3\n\
        3   9\n\
        3   3\n\
        "
    }

    #[fixture]
    fn example_parsed() -> Day {
        Day {
            left: [3, 4, 2, 1, 3, 3].into(),
            right: [4, 3, 5, 3, 9, 3].into(),
        }
    }

    #[rstest]
    fn parse_example_a(example: &'static str, example_parsed: Day) {
        let result: Day = Day::parse(reader(example)).unwrap();
        assert_eq!(result, example_parsed);
    }

    #[rstest]
    fn total_distance_a(example_parsed: Day) {
        assert_eq!(example_parsed.total_distance(), 11);
    }

    #[rstest]
    fn test_similarity_score(example_parsed: Day) {
        assert_eq!(example_parsed.similarity_score(), 31);
    }
}

aoc_framework::register!(2024, 1, Day);
