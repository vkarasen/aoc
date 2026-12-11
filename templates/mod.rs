//! Day template — the canonical shape of a day.
//!
//! Parse the input **once** into `Day` (the model), then solve from that model.
//! Parsing never repeats: not for part B, not in tests. Part B transforms the
//! *model* (or reuses part A's routines over it); it never re-reads or re-parses
//! the input string.

use aoc_framework::prelude::*;

// Scaffolding imports for the usual winnow parsers. Delete the ones you do not
// use once `parse_day` is written. `winnow` 1.0 (`year2026/day01` is the worked
// reference) is the parser of record: `nom` survives only in `aoc-core`'s
// `parse_usize`/`parse_isize` helpers and the pre-rework 2024 days.
#[allow(unused_imports)]
use winnow::ascii::{dec_uint, line_ending};
#[allow(unused_imports)]
use winnow::combinator::{opt, repeat, terminated};
#[allow(unused_imports)]
use winnow::error::ContextError;
#[allow(unused_imports)]
use winnow::Parser;

// `Solution` is the registry-facing contract. It does nothing but forward to the
// inherent methods below, so tests and part B can call those without importing
// the trait.
impl Solution for Day {
    fn part_a(&self) -> Result<Answer, AocError> {
        Ok(self.part_a().into())
    }

    // `None` = part B not implemented (the CLI prints "not implemented yet").
    // To implement: fill in the inherent `part_b` below, then change this to
    // `Some(Ok(self.part_b().into()))` and remove the `#[allow(dead_code)]` on
    // it.
    fn part_b(&self) -> Option<Result<Answer, AocError>> {
        None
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
//   (vi)  projection            hoist the heavy work into `Parse::parse`; parts become thin
//                               aggregations over the precomputed model
//   (vii) flag-knob             one algorithm parameterised by a bool or op-table
// There is no "re-parse" case: the input string is consumed exactly once, here.
impl Day {
    // Inherent methods keep tests ergonomic: `example_parsed.part_a()` needs no
    // trait import.
    fn part_a(&self) -> usize {
        todo!("part a")
    }

    // `#[allow(dead_code)]` only until `Solution::part_b` calls this.
    #[allow(dead_code)]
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

impl Parse for Day {
    // Tier 1 is the only place the input is read. A streaming day would consume
    // `reader` line by line; until then, slurp once and reuse the `&str` parser.
    // `mut reader` is what `read_to_string` needs.
    fn parse<R: BufRead>(mut reader: R) -> Result<Day, AocError> {
        let mut input = String::new();
        reader.read_to_string(&mut input)?;
        parse_day(input.as_str()).map_err(AocError::Parse)
    }
}

// Fill this in, returning the parsed `Day`. Do all one-time work (indexing,
// graph building, projections for case (vi)) here.
//
// `Parser::parse` is the whole-input entry point: it rejects trailing input, so
// a real day usually wraps its last element in `terminated(..., opt(line_ending))`
// to tolerate the final newline. The placeholder below reads whitespace-free
// `usize`s and drops them; replace it with the day's grammar.
fn parse_day(input: &str) -> Result<Day, String> {
    repeat(0.., terminated(dec_uint::<_, usize, ContextError>, opt(line_ending)))
        .parse(input)
        .map(|_: Vec<usize>| Day {})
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
//
//     fn on_key(&mut self, _key: ratatui::crossterm::event::KeyEvent) -> bool {
//         false // return true to exit the TUI
//     }
// }
//
// fn visualize(input: &str) -> Result<Box<dyn aoc_framework::viz::Visualize>, AocError> {
//     let day = Day::parse(reader(input))?;
//     let _ = &day; // build the Viz state from the parsed model
//     Ok(Box::new(Viz { step: 0 }))
// }
//
// aoc_framework::register_visualize!(YEAR, DAY, visualize);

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
        let result = Day::parse(reader(example)).unwrap();
        assert_eq!(result, example_parsed);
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

aoc_framework::register!(YEAR, DAY, Day);
