//! The puzzle answer type.

use std::fmt::{self, Display};

/// A puzzle answer, erased to its canonical text at the framework boundary.
///
/// A day's solver may produce any displayable type; [`Answer::new`] stringifies
/// it once, and the framework only ever prints, submits, and records that text.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Answer(String);

impl Answer {
    /// The single contract a day's answer must satisfy: it implements [`Display`].
    pub fn new(answer: impl Display) -> Self {
        Answer(answer.to_string())
    }
}

impl From<usize> for Answer {
    fn from(n: usize) -> Self {
        Answer::new(n)
    }
}

impl fmt::Display for Answer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl PartialEq<&str> for Answer {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}
