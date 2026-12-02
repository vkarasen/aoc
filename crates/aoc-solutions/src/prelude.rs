pub type Answer = usize;

pub use aoc_core::parse::{parse_isize, parse_usize};

pub use crate::error::AocError;

pub trait Solution: std::str::FromStr<Err = AocError> {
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
