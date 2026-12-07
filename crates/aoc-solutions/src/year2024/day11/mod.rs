use aoc_framework::prelude::*;

use aoc_core::parse::parse_usize;

use std::collections::HashMap;

use aoc_framework::viz::Visualize;

use ratatui::{widgets::Paragraph, Frame};

type StoneMap = HashMap<usize, usize>;

use nom::{
    bytes::complete::tag, character::complete::newline, combinator::map_res, error::Error,
    multi::separated_list1, sequence::terminated, Finish, IResult, Parser,
};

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
    stones: StoneMap,
}

impl Day {
    fn part_a(&self) -> usize {
        self.blink().nth(24).unwrap()
    }

    fn part_b(&self) -> usize {
        self.blink().nth(74).unwrap()
    }

    fn blink(&self) -> StoneIter {
        StoneIter {
            stones: self.stones.clone(),
        }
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
        terminated(separated_list1(tag(" "), parse_usize), newline),
        |v: Vec<usize>| -> Result<Day, AocError> {
            let mut stones = HashMap::new();

            for stone in v {
                stones.entry(stone).and_modify(|s| *s += 1).or_insert(1);
            }

            Ok(Day { stones })
        },
    )
    .parse(input)
}

struct StoneIter {
    stones: StoneMap,
}

impl StoneIter {
    fn blink(&self) -> StoneMap {
        let mut retval = HashMap::new();
        for (stone, number) in &self.stones {
            let mut interr = |stone: usize| {
                retval
                    .entry(stone)
                    .and_modify(|s| *s += *number)
                    .or_insert(*number);
            };
            let stonestr = format!("{stone}");
            if *stone == 0 {
                interr(1);
            } else if stonestr.len() % 2 == 0 {
                interr(stonestr[..stonestr.len() / 2].parse().unwrap());
                interr(stonestr[stonestr.len() / 2..].parse().unwrap());
            } else {
                interr(stone * 2024);
            }
        }
        retval
    }
}

impl std::iter::Iterator for StoneIter {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        self.stones = self.blink();

        Some(self.stones.values().sum())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[fixture]
    fn example() -> &'static str {
        "\
        125 17\n\
        "
    }

    #[fixture]
    fn example_parsed() -> Day {
        Day {
            stones: [(17, 1), (125, 1)].into(),
        }
    }

    #[rstest]
    fn parse_example_a(example: &'static str, example_parsed: Day) {
        let result: Day = Day::parse(reader(example)).unwrap();
        assert_eq!(result, example_parsed);
    }

    #[rstest]
    fn test_part_a(example_parsed: Day) {
        assert_eq!(example_parsed.part_a(), 55312);
    }
}

aoc_framework::register!(2024, 11, Day);

/// Minimal TUI prototype: a per-step counter rather than a full stone layout, so
/// it mainly exercises the `Visualize` trait shape with cheap state.
struct Viz {
    stones: StoneMap,
    step: usize,
}

/// The number of blinks part B solves for; playback stops once we get there.
const MAX_STEPS: usize = 75;

impl Visualize for Viz {
    fn draw(&self, frame: &mut Frame<'_>) {
        let total: usize = self.stones.values().sum();
        frame.render_widget(
            Paragraph::new(format!(
                "step {}/{}\n\nstones: {}\ndistinct values: {}",
                self.step,
                MAX_STEPS,
                total,
                self.stones.len()
            )),
            frame.area(),
        );
    }

    fn advance(&mut self) -> bool {
        if self.step >= MAX_STEPS {
            return false;
        }
        self.stones = StoneIter {
            stones: self.stones.clone(),
        }
        .blink();
        self.step += 1;
        true
    }
}

fn visualize(input: &str) -> Result<Box<dyn Visualize>, AocError> {
    let day: Day = Day::parse(reader(input))?;
    Ok(Box::new(Viz {
        stones: day.stones,
        step: 0,
    }))
}

aoc_framework::register_visualize!(2024, 11, visualize);
