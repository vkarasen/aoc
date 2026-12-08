//! Day 8 — parse the input **once** into `Day` (the model), then solve from
//! that model. Parsing never repeats: not for part B, not in tests.

use aoc_framework::prelude::*;

use winnow::ascii::{dec_uint, line_ending};
use winnow::combinator::{opt, preceded, terminated};
use winnow::error::ContextError;
use winnow::stream::AsChar;
use winnow::token::take_while;
use winnow::Parser;

// `Solution` is the registry-facing contract. It does nothing but forward to the
// inherent methods below, so tests and part B can call those without importing
// the trait.
impl Solution for Day {
    fn part_a(&self) -> Result<Answer, AocError> {
        Ok(Answer::new(self.part_a()))
    }

    fn part_b(&self) -> Option<Result<Answer, AocError>> {
        Some(Ok(Answer::new(self.part_b())))
    }
}

/// Part B asks the same point query with the password window shifted forward by
/// 10^14 — the extended string is addressed on demand, so nothing else changes.
const PART_B_OFFSET: usize = 100_000_000_000_000;

// The parsed model: the seed plus the window of the extended string that holds
// the password. The extended string itself is never materialised — its length
// grows quadratically, so positions are addressed on demand by `Day::char_at`.
#[derive(Debug, PartialEq, Eq)]
pub struct Day {
    seed: String,
    start: usize,
    len: usize,
}

impl Day {
    /// Byte at 1-indexed position `k` of the extended string.
    ///
    /// Step `n` appends a reversed copy of `n` letters starting at position `n`,
    /// so with `L(n) = l0 + n(n+1)/2` the bytes appended by step `n` occupy
    /// positions `L(n-1)+1 ..= L(n)`. Position 1..=l0 is the seed. For a later
    /// position the batch `n` is found from the triangular number, and the
    /// position within the batch `x_n = k - L(n-1)` maps back to `2n - x_n`,
    /// which is strictly smaller than `k`, so the recursion terminates.
    fn char_at(&self, k: usize) -> u8 {
        let l0 = self.seed.len();
        if k <= l0 {
            return self.seed.as_bytes()[k - 1];
        }
        let m = k - l0;
        // Smallest `n >= 1` with `n(n+1)/2 >= m`; the guard fixes the floor's
        // rounding at the exact triangular boundaries.
        let root = usize::try_from((8 * (m as u128) + 1).isqrt()).unwrap_or(usize::MAX);
        let mut n = (root - 1) / 2;
        while n * (n + 1) / 2 < m {
            n += 1;
        }
        let before = l0 + (n - 1) * n / 2;
        let x_n = k - before;
        self.char_at(2 * n - x_n)
    }

    /// The `len` letters starting at position `start`.
    fn password(&self, start: usize) -> String {
        (start..start + self.len)
            .map(|k| self.char_at(k) as char)
            .collect()
    }

    fn part_a(&self) -> String {
        self.password(self.start)
    }

    fn part_b(&self) -> String {
        self.password(self.start + PART_B_OFFSET)
    }
}

impl Parse for Day {
    fn parse<R: BufRead>(mut reader: R) -> Result<Day, AocError> {
        // Streaming is deferred: slurp the input, then reuse the `&str` parser.
        let mut input = String::new();
        reader.read_to_string(&mut input)?;
        parse_day(input.as_str()).map_err(AocError::Parse)
    }
}

// `Parser::parse` is the whole-input entry point: it checks for end of input.
// The final line ending is optional so the last line may end either way.
fn parse_day(input: &str) -> Result<Day, String> {
    (
        terminated(
            preceded("Seed: ", take_while(1.., AsChar::is_alpha)),
            line_ending,
        ),
        terminated(
            preceded("Password start: ", dec_uint::<_, usize, ContextError>),
            line_ending,
        ),
        terminated(
            preceded("Password length: ", dec_uint::<_, usize, ContextError>),
            opt(line_ending),
        ),
    )
        .parse(input)
        .map(|(seed, start, len)| Day {
            seed: seed.to_owned(),
            start,
            len,
        })
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[fixture]
    fn example() -> &'static str {
        "\
Seed: abcde
Password start: 60
Password length: 8
"
    }

    #[fixture]
    fn example_parsed() -> Day {
        Day {
            seed: "abcde".to_owned(),
            start: 60,
            len: 8,
        }
    }

    #[rstest]
    fn parse_example_a(example: &'static str, example_parsed: Day) {
        let result: Day = Day::parse(reader(example)).unwrap();
        assert_eq!(result, example_parsed);
    }

    #[rstest]
    fn extended_string_prefix(example_parsed: Day) {
        // Step 8 of the diagram ends at length 5 + 8*9/2 = 41.
        let prefix: String = (1..=41)
            .map(|k| example_parsed.char_at(k) as char)
            .collect();
        assert_eq!(prefix, "abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb");
    }

    #[rstest]
    fn test_part_a(example_parsed: Day) {
        assert_eq!(example_parsed.part_a(), "dceacbed");
    }

    #[rstest]
    fn test_part_b(example_parsed: Day) {
        assert_eq!(example_parsed.part_b(), "edebcaac");
    }
}

aoc_framework::register!(2026, 8, Day);
