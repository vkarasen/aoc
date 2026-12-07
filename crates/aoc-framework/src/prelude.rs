pub use crate::answer::Answer;
pub use crate::error::AocError;

// Days and registry entry points are written against the buffered-reader
// vocabulary, so it is part of the prelude rather than a per-day import.
pub use std::io::{BufRead, Read};

// Note: `parse_usize`/`parse_isize` are *not* re-exported here. They live in
// `aoc_core::parse` and a day that wants them imports them from there — the
// framework must not depend on `aoc-core`.

/// Tier 1: turn the puzzle input into the day's model.
///
/// This replaces [`std::str::FromStr`] so the input is handed over as a
/// [`BufRead`] instead of an already-materialised `&str`. The parse-once rule is
/// structural: [`Solution`] has `Parse` as a supertrait, so the only way to reach
/// `part_a`/`part_b` is through a parsed model. Current day implementations
/// still slurp the reader into a `String` and run their `&str` parser over it;
/// streaming is a later, per-day concern.
pub trait Parse: Sized {
    /// Parses the whole input into the model.
    ///
    /// # Errors
    ///
    /// Returns [`AocError`] when the input does not match the day's grammar or
    /// cannot be read.
    fn parse<R: BufRead>(reader: R) -> Result<Self, AocError>;
}

pub trait Solution: Parse {
    /// Solves part one.
    ///
    /// # Errors
    ///
    /// Returns [`AocError`] when the puzzle data is internally inconsistent —
    /// a parse stage that should have caught the input has not, or an answer
    /// cannot be derived from it.
    fn part_a(&self) -> Result<Answer, AocError>;

    /// Solves part two; `None` means "not implemented yet".
    fn part_b(&self) -> Option<Result<Answer, AocError>>;
}

/// Wraps a string literal as a [`Parse`] input — the ergonomic form for example
/// fixtures: `Day::parse(reader(EXAMPLE))`.
#[must_use]
pub fn reader(s: &str) -> std::io::Cursor<&[u8]> {
    std::io::Cursor::new(s.as_bytes())
}
