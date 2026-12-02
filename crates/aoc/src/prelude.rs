pub type Answer = usize;

pub use aoc_core::parse::{parse_isize, parse_usize};

pub use crate::error::AocError;

pub trait Solution: std::str::FromStr<Err = AocError> {
    fn part_a(&self) -> Result<Answer, AocError>;
    fn part_b(&self) -> Option<Result<Answer, AocError>>;
}
