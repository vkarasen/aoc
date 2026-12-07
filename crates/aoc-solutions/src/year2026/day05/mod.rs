//! Day 5 — parse the single instruction line **once** into `Day` (the model),
//! then solve from that model. Parsing never repeats: not for part B, not in
//! tests.
//!
//! The factory starts at value `0` and each button is a pure value -> value
//! operation. Both parts are a breadth-first walk over *values*, collecting
//! every distinct value ever produced and summing them: part A stops after
//! three levels of presses, part B runs to the fixpoint (the display caps the
//! state space at ten thousand values, so a button that would leave four digits
//! is a no-op and the walk always terminates).

use aoc_framework::prelude::*;

use std::collections::HashSet;

use winnow::ascii::{dec_uint, multispace0};
use winnow::combinator::{alt, delimited, preceded, repeat, terminated};
use winnow::error::ContextError;
use winnow::token::{literal, one_of};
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

/// The screen shows at most four digits, so a button that would exceed 9999
/// does nothing.
const DISPLAY_MAX: u64 = 9_999;

// The parsed model: the six button kinds, in input order. Each is a pure
// `u64 -> u64` operation, so the model holds no state beyond the program.
#[derive(Debug, PartialEq, Eq)]
pub struct Day {
    instructions: Vec<Instruction>,
}

/// One button of the factory panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    /// `[A]` — append the digit `A`, i.e. `v * 10 + A` (so `0` becomes `A`).
    Append(u8),
    /// `[*A]` — multiply by `A`.
    Multiply(u64),
    /// `[/A]` — integer (floor) divide by `A`.
    Divide(u64),
    /// `[A->B]` — replace every digit `A` of the decimal repr with `B`.
    Replace { from: u8, to: u8 },
    /// `[oct]` — read the decimal digits as an octal literal
    /// (`format!("{v:o}")`, then parse as decimal).
    Octal,
    /// `[bksp]` — drop the last decimal digit (`v / 10`).
    Backspace,
}

impl Instruction {
    /// Apply the button once. Pure: same value in, same value out.
    ///
    /// # Panics
    ///
    /// [`Instruction::Divide`] with a zero divisor, and a [`Instruction::Replace`]
    /// whose digits are not decimal, would panic; the parser only produces
    /// legal buttons.
    fn apply(&self, v: u64) -> u64 {
        match *self {
            Instruction::Append(digit) => v * 10 + u64::from(digit),
            Instruction::Multiply(factor) => v * factor,
            Instruction::Divide(divisor) => v / divisor,
            Instruction::Replace { from, to } => {
                let (from, to) = (char::from(b'0' + from), char::from(b'0' + to));
                // `str::replace` over the decimal repr, as the puzzle words it.
                v.to_string()
                    .replace(from.to_string().as_str(), to.to_string().as_str())
                    .parse()
                    .expect("replacing digits keeps a non-empty decimal numeral")
            }
            Instruction::Octal => format!("{v:o}")
                .parse()
                .expect("an octal repr is a non-empty decimal numeral"),
            Instruction::Backspace => v / 10,
        }
    }
}

// `flag-knob` reuse shape: one shared `reachable` walk serves both parts — A is
// 3 levels with no display cap, B is a fixpoint capped at DISPLAY_MAX.
impl Day {
    // Inherent methods keep tests ergonomic: `example_parsed.part_a()` needs no
    // trait import.
    /// Distinct values reachable from 0. `max_presses` bounds the number of
    /// levels (`None` = run to fixpoint); `max_value` bounds the display (a
    /// result strictly greater than it is a no-op and is not inserted).
    fn reachable(&self, max_presses: Option<usize>, max_value: Option<u64>) -> HashSet<u64> {
        let mut seen = HashSet::from([0u64]);
        let mut frontier = HashSet::from([0u64]);
        let mut depth = 0usize;
        loop {
            if max_presses.is_some_and(|m| depth == m) {
                break;
            }
            let mut next = HashSet::new();
            for &value in &frontier {
                for instruction in &self.instructions {
                    let pressed = instruction.apply(value);
                    if max_value.is_some_and(|cap| pressed > cap) {
                        continue;
                    }
                    if seen.insert(pressed) {
                        next.insert(pressed);
                    }
                }
            }
            if next.is_empty() {
                break;
            }
            frontier = next;
            depth += 1;
        }
        seen
    }

    fn part_a(&self) -> usize {
        // `seen` is the union of every level, so the answer is its sum once the
        // three levels are done.
        let total: u64 = self.reachable(Some(3), None).iter().sum();
        usize::try_from(total).expect("the reachable values sum fits in a usize")
    }

    fn part_b(&self) -> usize {
        // Any number of presses, but the display stops growing at four digits.
        let total: u64 = self.reachable(None, Some(DISPLAY_MAX)).iter().sum();
        usize::try_from(total).expect("the reachable values sum fits in a usize")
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

/// Parse the button panel: one bracketed instruction per token, space separated.
///
/// # Errors
///
/// Returns a message when the input holds no instruction, an unbracketed token,
/// an unknown button name, or a non-digit operand.
fn parse_day(input: &str) -> Result<Day, String> {
    // Buttons that end in a number: `*N` multiplies, `/N` divides.
    let number = dec_uint::<_, u64, ContextError>;
    // The grammar inside the brackets. Order matters: the named buttons first,
    // then the two-digit `A->B` form, and the bare digit last so a single digit
    // cannot shadow `A->B`.
    let button = alt((
        literal("oct").value(Instruction::Octal),
        literal("bksp").value(Instruction::Backspace),
        preceded(one_of::<_, _, ContextError>('*'), number).map(Instruction::Multiply),
        preceded(one_of::<_, _, ContextError>('/'), number).map(Instruction::Divide),
        (digit, literal("->"), digit).map(|(from, _, to)| Instruction::Replace { from, to }),
        digit.map(Instruction::Append),
    ));
    // `Parser::parse` is the whole-input entry point: it rejects trailing input,
    // so each token swallows its following whitespace (spaces or newline).
    repeat::<_, _, Vec<Instruction>, _, _>(
        1..,
        terminated(delimited('[', button, ']'), multispace0),
    )
    .parse(input)
    .map(|instructions| Day { instructions })
    .map_err(|e| e.to_string())
}

// One decimal digit as its numeric value, so `Append`/`Replace` never carry a
// non-decimal payload.
fn digit(input: &mut &str) -> Result<u8, ContextError> {
    one_of::<_, _, ContextError>('0'..='9')
        .map(|c: char| c as u8 - b'0')
        .parse_next(input)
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
// aoc_framework::register_visualize!(2026, 5, visualize);

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[fixture]
    fn example() -> &'static str {
        "\
[9] [*9] [/2] [1->9] [oct] [bksp]
"
    }

    #[fixture]
    fn example_parsed() -> Day {
        Day {
            instructions: vec![
                Instruction::Append(9),
                Instruction::Multiply(9),
                Instruction::Divide(2),
                Instruction::Replace { from: 1, to: 9 },
                Instruction::Octal,
                Instruction::Backspace,
            ],
        }
    }

    #[rstest]
    fn parse_example_a(example: &'static str, example_parsed: Day) {
        let result: Day = Day::parse(reader(example)).unwrap();
        assert_eq!(result, example_parsed);
        assert_eq!(result.instructions.len(), 6);
    }

    #[rstest]
    fn test_part_a(example_parsed: Day) {
        assert_eq!(example_parsed.part_a(), 4_268);
    }

    #[rstest]
    fn test_part_b(example_parsed: Day) {
        assert_eq!(example_parsed.part_b(), 35_332_647);
    }

    #[rstest]
    #[case::append_from_zero(Instruction::Append(5), 0, 5)]
    #[case::append(Instruction::Append(3), 12, 123)]
    #[case::multiply(Instruction::Multiply(11), 123, 1353)]
    #[case::divide_floor(Instruction::Divide(7), 118, 16)]
    #[case::replace(Instruction::Replace { from: 1, to: 8 }, 101, 808)]
    #[case::octal(Instruction::Octal, 123, 173)]
    #[case::backspace(Instruction::Backspace, 123, 12)]
    fn apply_cases(#[case] instruction: Instruction, #[case] value: u64, #[case] expected: u64) {
        assert_eq!(instruction.apply(value), expected);
    }
}

aoc_framework::register!(2026, 5, Day);
