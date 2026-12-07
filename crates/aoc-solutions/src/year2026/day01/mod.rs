//! Day 1 — parse the input **once** into `Day` (the model), then solve from
//! that model. Parsing never repeats: not for part B, not in tests.

use aoc_framework::prelude::*;

use itertools::Itertools;
use std::cmp::Ordering;
use winnow::ascii::{dec_uint, line_ending};
use winnow::combinator::{opt, repeat, terminated};
use winnow::error::ContextError;
use winnow::Parser;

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

// The parsed model: one ID per line, in input order.
#[derive(Debug, PartialEq, Eq)]
pub struct Day(Vec<usize>);

// `flag-knob` reuse shape: one routine over the (id, count) table, the parts
// differ only by the ordering they pass in.
fn most_common(a: &(usize, usize), b: &(usize, usize)) -> Ordering {
    b.1.cmp(&a.1).then_with(|| b.0.cmp(&a.0))
}

fn reverse_cmp<F, T>(mut cmp: F) -> impl FnMut(&T, &T) -> Ordering
where
    F: FnMut(&T, &T) -> Ordering,
{
    move |a, b| cmp(a, b).reverse()
}

impl Day {
    fn product_of_extreme_3<F>(&self, cmp: F) -> usize
    where
        F: FnMut(&(usize, usize), &(usize, usize)) -> Ordering,
    {
        self.0
            .iter()
            .copied()
            .counts()
            .into_iter()
            .sorted_by(cmp)
            .take(3)
            .map(|(id, _count)| id)
            .product()
    }

    fn part_a(&self) -> usize {
        self.product_of_extreme_3(most_common)
    }

    fn part_b(&self) -> usize {
        self.product_of_extreme_3(reverse_cmp(most_common))
    }
}

impl Parse for Day {
    fn parse<R: BufRead>(mut reader: R) -> Result<Day, AocError> {
        // Streaming is deferred: slurp the input, then reuse the existing
        // `&str` parser over the buffer.
        let mut input = String::new();
        reader.read_to_string(&mut input)?;
        let s = input.as_str();
        parse_numbers(s).map(Day).map_err(AocError::Parse)
    }
}

// `Parser::parse` is the whole-input entry point: it checks for end of input.
fn parse_numbers(input: &str) -> Result<Vec<usize>, String> {
    repeat(
        1..,
        terminated(dec_uint::<_, usize, ContextError>, opt(line_ending)),
    )
    .parse(input)
    .map_err(|e| e.to_string())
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
// aoc_framework::register_visualize!(2026, 1, visualize);

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[fixture]
    fn example() -> &'static str {
        "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"
    }

    #[fixture]
    fn example_parsed() -> Day {
        Day(vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ])
    }

    #[rstest]
    fn parse_example_a(example: &'static str, example_parsed: Day) {
        let result: Day = Day::parse(reader(example)).unwrap();
        assert_eq!(result, example_parsed);
        assert_eq!(result.0.len(), 21);
    }

    #[rstest]
    fn test_part_a(example_parsed: Day) {
        assert_eq!(example_parsed.part_a(), 186_276);
    }

    #[rstest]
    fn test_part_b(example_parsed: Day) {
        assert_eq!(example_parsed.part_b(), 193_050);
    }
}

aoc_framework::register!(2026, 1, Day);
