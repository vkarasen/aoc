//! Day 4 — parse the barcode sheet **once** into `Day` (the model), then solve
//! from that model. Parsing never repeats: not for part B, not in tests.
//!
//! Each line is one barcode: a row of colour cells where `?` is an unknown cell.
//! A barcode *fits* a period `n` when repeating its first `n` cells reproduces
//! every known cell, i.e. no residue class `i % n` holds two different known
//! colours. Its **minimal period** is the smallest such `n`; part A sums it over
//! all barcodes.
//!
//! Part B (`transform-rerun` reuse shape) rereads the same model as one long
//! barcode by concatenating every line — the newlines are not cells — and takes
//! the minimal period of that single concatenated barcode.

use aoc_framework::prelude::*;

use crate::days::year2026::day02::Color;

use winnow::ascii::line_ending;
use winnow::combinator::{opt, repeat, terminated};
use winnow::error::ContextError;
use winnow::token::one_of;
use winnow::Parser;

// `Solution` is the registry-facing contract. It does nothing but forward to the
// inherent methods below, so tests and part B can call those without importing
// the trait.
impl Solution for Day {
    fn part_a(&self) -> Result<Answer, AocError> {
        Ok(self.part_a().into())
    }

    // Part B is implemented, so the "not implemented yet" channel is closed the
    // template's way: `Some(Ok(...))`. Returning `None` here is what the CLI
    // would print as `part b: not implemented yet`.
    fn part_b(&self) -> Option<Result<Answer, AocError>> {
        Some(Ok(self.part_b().into()))
    }
}

/// One barcode: a colour per cell, `None` for an unknown (`?`) cell.
pub type Barcode = Vec<Option<Color>>;

// The parsed model: one barcode per input line, in input order.
#[derive(Debug, PartialEq, Eq)]
pub struct Day(pub Vec<Barcode>);

/// Does `barcode` repeat with period `n`? A known cell must not contradict the
/// colour already pinned to its residue class `i % n`; unknown cells fit
/// anything. Single pass, bailing out at the first contradiction.
fn period_ok(barcode: &Barcode, n: usize) -> bool {
    barcode
        .iter()
        .enumerate()
        .try_fold(
            vec![None; n],
            |mut pinned: Vec<Option<Color>>, (i, cell)| {
                // An unknown cell constrains nothing.
                let Some(color) = *cell else {
                    return Ok(pinned);
                };
                match pinned[i % n] {
                    None => {
                        pinned[i % n] = Some(color);
                        Ok(pinned)
                    }
                    Some(prev) if prev == color => Ok(pinned),
                    Some(_) => Err(()),
                }
            },
        )
        .is_ok()
}

/// The smallest `n in 1..=len` that `barcode` repeats with. No contradiction is
/// ever possible for `n == len` (every residue class holds one cell), so the
/// search always succeeds; `unwrap_or` only satisfies the type checker.
fn minimal_period(barcode: &Barcode) -> usize {
    (1..=barcode.len())
        .find(|&n| period_ok(barcode, n))
        .unwrap_or(barcode.len())
}

impl Day {
    // Inherent methods keep tests ergonomic: `example_parsed.part_a()` needs no
    // trait import.
    //
    // `new-algorithm` reuse shape: part A reduces every barcode to its minimal
    // period; part B takes a different view of the same parsed model.
    fn part_a(&self) -> usize {
        self.0.iter().map(minimal_period).sum()
    }

    /// Part B: drop the line breaks and treat the whole sheet as one barcode,
    /// then report that barcode's minimal period.
    ///
    /// `transform-rerun` reuse shape: the model is unchanged, the solver
    /// (`minimal_period`) is unchanged — only the input it runs over is
    /// transformed by concatenating every line.
    fn part_b(&self) -> usize {
        minimal_period(&self.0.concat())
    }
}

impl Parse for Day {
    // Tier 1 is the only place the input is read. Streaming is deferred: slurp
    // the input, then reuse the `&str` parser over the buffer.
    fn parse<R: BufRead>(mut reader: R) -> Result<Day, AocError> {
        let mut input = String::new();
        reader.read_to_string(&mut input)?;
        parse_day(input.as_str()).map_err(AocError::Parse)
    }
}

/// Parse the barcode sheet: one line per barcode, cells mapped to [`Color`]
/// (`?` becomes `None`) so no `char` escapes into the solver.
///
/// # Errors
///
/// Returns a message when the input is empty, when a line holds anything but
/// `r`/`o`/`y`/`g`/`b`/`v`/`?` cells, or when a line is empty.
fn parse_day(input: &str) -> Result<Day, String> {
    // `from_char` is the single char -> `Color` mapping, shared with day 2; `?`
    // and every non-program letter fall through to `None`.
    let cell = one_of::<_, _, ContextError>(&['r', 'o', 'y', 'g', 'b', 'v', '?'])
        .map(|c: char| Color::from_char(c));
    let barcode = repeat::<_, _, Barcode, _, _>(1.., cell);
    // `Parser::parse` is the whole-input entry point: it rejects trailing input,
    // so the final newline is consumed explicitly.
    repeat::<_, _, Vec<Barcode>, _, _>(1.., terminated(barcode, opt(line_ending)))
        .parse(input)
        .map(Day)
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
//     let day = Day::parse(reader(input))?;
//     let _ = &day; // build the Viz state from the parsed model
//     Ok(Box::new(Viz { step: 0 }))
// }
//
// aoc_framework::register_visualize!(2026, 4, visualize);

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[fixture]
    fn example() -> &'static str {
        "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
"
    }

    #[fixture]
    fn example_parsed() -> Day {
        Day(vec![
            vec![
                Some(Color::Red),
                Some(Color::Green),
                Some(Color::Blue),
                Some(Color::Red),
                Some(Color::Green),
                Some(Color::Blue),
                Some(Color::Red),
                Some(Color::Green),
                Some(Color::Blue),
                Some(Color::Red),
            ],
            vec![None, Some(Color::Red), Some(Color::Violet)],
            vec![
                Some(Color::Orange),
                None,
                None,
                Some(Color::Violet),
                None,
                None,
                None,
                Some(Color::Yellow),
            ],
            vec![
                None,
                None,
                Some(Color::Blue),
                Some(Color::Green),
                None,
                Some(Color::Violet),
                None,
                None,
            ],
            vec![None, None, Some(Color::Blue), None, None, None, None, None],
            vec![None, None, None],
        ])
    }

    #[rstest]
    fn parse_example(example: &'static str, example_parsed: Day) {
        let result = Day::parse(reader(example)).unwrap();
        assert_eq!(result, example_parsed);
    }

    #[rstest]
    fn test_part_a(example_parsed: Day) {
        // 3 + 2 + 5 + 4 + 1 + 1
        assert_eq!(example_parsed.part_a(), 16);
    }

    #[fixture]
    fn example_b() -> &'static str {
        "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
"
    }

    #[rstest]
    fn test_part_b(example_b: &'static str) {
        let day = Day::parse(reader(example_b)).unwrap();
        assert_eq!(day.part_b(), 16);
    }

    #[rstest]
    #[case("???", 1)]
    #[case("roygbv", 6)]
    #[case("roygbvroygbv", 6)]
    #[case("rrr", 1)]
    fn test_part_a_cases(#[case] line: &str, #[case] expected: usize) {
        let day: Day = Day::parse(reader(line)).unwrap();
        assert_eq!(day.part_a(), expected);
    }
}

aoc_framework::register!(2026, 4, Day);
