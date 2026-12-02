//! Day template — the canonical shape of a day.
//!
//! Parse the input **once** into `Day` (the model), then solve from that model.
//! Parsing never repeats: not for part B, not in tests. Part B transforms the
//! *model* (or reuses part A's routines over it); it never re-reads or re-parses
//! the input string.

use crate::prelude::*;

use std::str::FromStr;

// Scaffolding imports for the usual nom parsers. Delete the ones you do not use
// once `parse_day` is written.
#[allow(unused_imports)]
use nom::{
    character::complete::{digit1, space1, newline},
    combinator::map_res,
    error::Error,
    multi::separated_list1,
    sequence::{separated_pair, terminated},
    Finish, IResult,
};

// `Solution` is the registry-facing contract. It does nothing but forward to the
// inherent methods below, so tests and part B can call those without importing
// the trait.
impl Solution for Day {
    fn part_a(&self) -> Result<Answer, AocError> {
        Ok(self.part_a())
    }

    // Return `None` while part B is unsolved. It still gets a parsed `Day`, so
    // switching this to `Some(Ok(self.part_b()))` is the whole change.
    fn part_b(&self) -> Option<Result<Answer, AocError>> {
        Some(Ok(self.part_b()))
    }
}

// The parsed model. Keep it derived directly from the input; all puzzle logic
// lives in `impl Day`. Drop `PartialEq`/`Eq` if a field cannot be compared
// (e.g. a graph) — then test behaviour instead of comparing models.
#[derive(Debug, PartialEq, Eq)]
pub struct Day {
    // Model fields, e.g. `rows: Vec<Vec<char>>`.
}

// How part B reuses part A — pick the case that matches today's puzzle, so the
// part-B diff stays as small as possible:
//   (i)   run-longer            one algorithm, bigger N:  `self.solve(1)` vs `self.solve(2)`
//   (ii)  transform-then-rerun  part B = `self.solve(` over a transformed model,
//                               never re-parsing the string
//   (iv)  new-algorithm         only the parsed model is shared; add a second fn
//   (v)   oracle / search       run part A's routine over a generated candidate space
//   (vi)  projection            hoist the heavy work into `FromStr`; parts become thin
//                               aggregations over the precomputed model
//   (vii) flag-knob             one algorithm parameterised by a bool or op-table
// There is no "re-parse" case: the input string is consumed exactly once, here.
impl Day {
    // Inherent methods keep tests ergonomic: `example_parsed.part_a()` needs no
    // trait import.
    fn part_a(&self) -> usize {
        todo!("part a")
    }

    fn part_b(&self) -> usize {
        todo!("part b")
    }

    // Parameterised core: write the algorithm once and let each part pick its
    // arguments. This is the lowest-effort way to grow part B out of part A —
    // case (i) above calls it with a bigger `n`, case (ii) with a transformed
    // model, case (vii) with a different mode.
    #[allow(dead_code)]
    fn solve(&self, _n: u64) -> usize {
        todo!("day-specific algorithm")
    }
}

impl FromStr for Day {
    type Err = AocError;

    fn from_str(s: &str) -> Result<Day, AocError> {
        match parse_day(s).finish() {
            Ok(("", parsed)) => Ok(parsed),
            Ok((rest, parsed)) => Err(AocError::Parse(format!(
                "Successful parsed {:?}, but input was not fully consumed! ({:?})",
                parsed, rest
            ))),
            Err(Error { input, code }) => Err(AocError::Parse(format!(
                "input: {}, code: {:?}",
                input, code
            ))),
        }
    }
}

// Fill this in, returning the parsed `Day`. Do all one-time work (indexing,
// graph building, projections for case (vi)) here, and leave a trailing
// `terminated(..., newline)` / `opt` if the real input may end with a newline.
fn parse_day(_input: &str) -> IResult<&str, Day> {
    Ok(("", Day {}))
}

// --- Optional Tier 3: a TUI mode. Uncomment these to give this day a TUI mode.
//
// struct Viz {
//     step: usize,
// }
//
// impl crate::viz::Visualize for Viz {
//     fn draw(&self, _frame: &mut ratatui::Frame<'_>) {}
//
//     fn advance(&mut self) -> bool {
//         self.step += 1;
//         self.step <= 100
//     }
// }
//
// fn visualize(input: &str) -> Result<Box<dyn crate::viz::Visualize>, AocError> {
//     let day: Day = input.parse()?;
//     let _ = &day; // build the Viz state from the parsed model
//     Ok(Box::new(Viz { step: 0 }))
// }
//
// crate::register_visualize!(YEAR, DAY, visualize);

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
    fn example_parsed() -> Day {
        Day {
            // The model you expect `example` to parse into.
        }
    }

    #[rstest]
    fn parse_example_a(example: &'static str, example_parsed: Day) {
        let result: Day = example.parse().unwrap();
        assert_eq!(result, example_parsed)
    }

    // Uncomment once the parts are implemented:
    //
    // #[rstest]
    // fn test_part_a(example_parsed: Day) {
    //     assert_eq!(example_parsed.part_a(), 0);
    // }
    //
    // #[rstest]
    // fn test_part_b(example_parsed: Day) {
    //     assert_eq!(example_parsed.part_b(), 0);
    // }
}

crate::register!(YEAR, DAY, Day);
