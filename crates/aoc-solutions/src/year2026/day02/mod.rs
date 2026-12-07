//! Day 2 — parse the single instruction line **once** into `Day` (the model),
//! then solve from that model. Parsing never repeats: not for part B, not in
//! tests.
//!
//! The waypoints are a repeating six-colour cycle `roygbv`. The robot starts at
//! `Red`; each instruction costs the walk to the next waypoint of that colour
//! (strictly ahead, wrapping the cycle), and the answer is the total walk.

use aoc_framework::prelude::*;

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

    fn part_b(&self) -> Option<Result<Answer, AocError>> {
        Some(Ok(self.part_b().into()))
    }
}

// The parsed model: the program, one colour per instruction, in input order.
#[derive(Debug, PartialEq, Eq)]
pub struct Day(Vec<Color>);

// The six waypoint colours, in cycle order. The fieldless order is the cycle
// order, and `index` makes it explicit without any `as` casts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    /// Number of colours in the cycle.
    const COUNT: usize = 6;

    /// Map a program letter to its colour: the six `roygbv` cycle letters,
    /// `None` for anything else (day 4's `?` unknown cell included).
    #[must_use]
    pub const fn from_char(c: char) -> Option<Color> {
        match c {
            'r' => Some(Color::Red),
            'o' => Some(Color::Orange),
            'y' => Some(Color::Yellow),
            'g' => Some(Color::Green),
            'b' => Some(Color::Blue),
            'v' => Some(Color::Violet),
            _ => None,
        }
    }

    /// Position of this colour in the `roygbv` cycle (`Red == 0`).
    const fn index(self) -> usize {
        match self {
            Color::Red => 0,
            Color::Orange => 1,
            Color::Yellow => 2,
            Color::Green => 3,
            Color::Blue => 4,
            Color::Violet => 5,
        }
    }
}

/// Walk from `from` to the next waypoint of colour `to`: strictly ahead, so the
/// same colour costs a full lap and the result is always in `1..=Color::COUNT`.
const fn distance(from: Color, to: Color) -> usize {
    (to.index() + Color::COUNT - 1 - from.index()) % Color::COUNT + 1
}

impl Day {
    // Inherent methods keep tests ergonomic: `example_parsed.part_a()` needs no
    // trait import.
    //
    // `new-algorithm` reuse shape: both parts share only this parsed model, so
    // part A stays a fold over distances and part B counts colours into a
    // closed form.
    fn part_a(&self) -> usize {
        self.0
            .iter()
            .copied()
            .fold((Color::Red, 0_usize), |(current, total), next| {
                (next, total + distance(current, next))
            })
            .1
    }

    /// Solve part B: red may be replayed at any point, so every other colour is
    /// worth one full lap and the last instruction is the only one whose
    /// distance is not forced. The total telescopes to
    /// `Color::COUNT * (n - 1) + m`, where `m` is the smallest non-red colour
    /// index present, or the `Color::COUNT` sentinel for an all-red program —
    /// which finishes one full lap past red.
    fn part_b(&self) -> usize {
        let mut counts = [0_usize; Color::COUNT];
        for color in &self.0 {
            counts[color.index()] += 1;
        }
        let m = (1..Color::COUNT)
            .filter(|&i| counts[i] > 0)
            .min()
            .unwrap_or(Color::COUNT);
        Color::COUNT * (self.0.len() - 1) + m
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

/// Parse the one line of program letters into colours.
///
/// The letters are mapped to [`Color`] here, inside the parser, so no `char`
/// escapes into the solver.
///
/// # Errors
///
/// Returns a message when the input holds anything but `r`/`o`/`y`/`g`/`b`/`v`
/// letters on a single line, or when it is empty.
fn parse_day(input: &str) -> Result<Day, String> {
    // `Color::from_char` is the single char -> colour mapping; `one_of` only
    // yields the six program letters, so it always yields `Some` and the
    // fallback is genuinely unreachable.
    let letter = one_of::<_, _, ContextError>(&['r', 'o', 'y', 'g', 'b', 'v'])
        .map(|c: char| Color::from_char(c).expect("one_of only yields the six program letters"));
    // `Parser::parse` is the whole-input entry point: it rejects trailing input,
    // so the trailing newline is consumed explicitly.
    terminated(repeat(1.., letter), opt(line_ending))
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
// aoc_framework::register_visualize!(2026, 2, visualize);

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[fixture]
    fn example() -> &'static str {
        "\
obbvb
"
    }

    #[fixture]
    fn example_parsed() -> Day {
        Day(vec![
            Color::Orange,
            Color::Blue,
            Color::Blue,
            Color::Violet,
            Color::Blue,
        ])
    }

    #[rstest]
    fn parse_example_a(example: &'static str, example_parsed: Day) {
        let result = Day::parse(reader(example)).unwrap();
        assert_eq!(result, example_parsed);
        assert_eq!(result.0.len(), 5);
    }

    #[rstest]
    fn test_part_a(example_parsed: Day) {
        assert_eq!(example_parsed.part_a(), 16);
    }

    #[rstest]
    #[case("obbvb", 16)]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn test_part_a_cases(#[case] program: &str, #[case] expected: usize) {
        let day: Day = Day::parse(reader(program)).unwrap();
        assert_eq!(day.part_a(), expected);
    }

    #[rstest]
    fn test_part_b(example_parsed: Day) {
        assert_eq!(example_parsed.part_b(), 25);
    }

    #[rstest]
    #[case("rybryb", 32)]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    #[case("rrrr", 24)]
    fn test_part_b_cases(#[case] program: &str, #[case] expected: usize) {
        let day: Day = Day::parse(reader(program)).unwrap();
        assert_eq!(day.part_b(), expected);
    }
}

aoc_framework::register!(2026, 2, Day);
