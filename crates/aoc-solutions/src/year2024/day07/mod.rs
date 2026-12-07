use aoc_framework::prelude::*;

use aoc_core::parse::parse_usize;

use nom::{
    bytes::complete::tag,
    character::complete::newline,
    combinator::map_res,
    error::Error,
    multi::separated_list1,
    sequence::{separated_pair, terminated},
    Finish, IResult, Parser,
};

use itertools::{repeat_n, Itertools};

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
    entries: Vec<Entry>,
}

impl Day {
    fn part_a(&self) -> usize {
        self.evaluates_with(&["*", "+"]).sum()
    }

    fn part_b(&self) -> usize {
        self.evaluates_with(&["*", "+", "||"]).sum()
    }

    fn evaluates_with<'a>(&'a self, ops: &'a [&'static str]) -> impl Iterator<Item = usize> + 'a {
        self.entries
            .iter()
            .filter_map(|e| if e.evaluates(ops) { Some(e.left) } else { None })
    }
}

impl Parse for Day {
    fn parse<R: BufRead>(mut reader: R) -> Result<Day, AocError> {
        // Streaming is deferred: slurp the input, then reuse the existing
        // `&str` parser over the buffer.
        let mut input = String::new();
        reader.read_to_string(&mut input)?;
        let s = input.as_str();
        match parse_day(s).finish() {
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

fn parse_day(input: &str) -> IResult<&str, Day> {
    map_res(
        terminated(separated_list1(newline, parse_entry), newline),
        |entries| -> Result<Day, AocError> { Ok(Day { entries }) },
    )
    .parse(input)
}

#[derive(Debug, PartialEq, Eq)]
struct Entry {
    left: usize,
    right: Vec<usize>,
}

impl Entry {
    fn evaluates(&self, ops: &[&'static str]) -> bool {
        let comblen = self.right.len() - 1;
        for ops in repeat_n(ops.iter(), comblen).multi_cartesian_product() {
            let mut acc = self.right[0];
            for (op, val) in ops.into_iter().zip(self.right.iter().skip(1)) {
                match *op {
                    "+" => {
                        acc += val;
                    }
                    "*" => {
                        acc *= val;
                    }
                    "||" => {
                        let numdigits = val.checked_ilog10().unwrap_or(0) + 1;
                        let acc_shifted = acc * (10_i32.pow(numdigits)) as usize;
                        acc = acc_shifted + val;
                    }
                    _ => unreachable!(),
                }
                if acc > self.left {
                    break;
                }
            }
            if acc == self.left {
                return true;
            }
        }
        false
    }
}

fn parse_entry(input: &str) -> IResult<&str, Entry> {
    map_res(
        separated_pair(
            parse_usize,
            tag(": "),
            separated_list1(tag(" "), parse_usize),
        ),
        |(left, right)| -> Result<Entry, AocError> { Ok(Entry { left, right }) },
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
            190: 10 19\n\
            3267: 81 40 27\n\
            83: 17 5\n\
            156: 15 6\n\
            7290: 6 8 6 15\n\
            161011: 16 10 13\n\
            192: 17 8 14\n\
            21037: 9 7 18 13\n\
            292: 11 6 16 20\n\
        "
    }

    #[fixture]
    fn example_parsed() -> Day {
        Day {
            entries: [
                Entry {
                    left: 190,
                    right: [10, 19].into(),
                },
                Entry {
                    left: 3267,
                    right: [81, 40, 27].into(),
                },
                Entry {
                    left: 83,
                    right: [17, 5].into(),
                },
                Entry {
                    left: 156,
                    right: [15, 6].into(),
                },
                Entry {
                    left: 7290,
                    right: [6, 8, 6, 15].into(),
                },
                Entry {
                    left: 161_011,
                    right: [16, 10, 13].into(),
                },
                Entry {
                    left: 192,
                    right: [17, 8, 14].into(),
                },
                Entry {
                    left: 21037,
                    right: [9, 7, 18, 13].into(),
                },
                Entry {
                    left: 292,
                    right: [11, 6, 16, 20].into(),
                },
            ]
            .into(),
        }
    }

    #[rstest]
    fn parse_example_a(example: &'static str, example_parsed: Day) {
        let result: Day = Day::parse(reader(example)).unwrap();
        assert_eq!(result, example_parsed);
    }

    #[rstest]
    fn test_part_a(example_parsed: Day) {
        assert_eq!(example_parsed.part_a(), 3749);
    }

    #[rstest]
    fn test_part_b(example_parsed: Day) {
        assert_eq!(example_parsed.part_b(), 11387);
    }
}

aoc_framework::register!(2024, 7, Day);
