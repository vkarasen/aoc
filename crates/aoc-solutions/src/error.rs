#[derive(Debug, thiserror::Error)]
pub enum AocError {
    #[error("parse error: {0}")]
    Parse(String),
    #[error(transparent)]
    Core(#[from] aoc_core::CoreError),
    /// Reading the puzzle input failed — `Parse::parse` takes a
    /// [`std::io::BufRead`], so I/O failures reach this error type.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Other(#[from] Box<dyn std::error::Error + Send + Sync>),
}
