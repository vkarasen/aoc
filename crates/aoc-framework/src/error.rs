/// The single error type of the library.
///
/// The framework has no helper-crate dependency, so helper errors (e.g.
/// `aoc_core::CoreError`) travel through [`AocError::Other`] via
/// [`AocError::other`]: they are all `Error + Send + Sync`, but `?` only applies
/// a single `From` conversion, so `Result<_, HelperError>` cannot reach this type
/// implicitly.
#[derive(Debug, thiserror::Error)]
pub enum AocError {
    #[error("parse error: {0}")]
    Parse(String),
    /// Reading the puzzle input failed — `Parse::parse` takes a
    /// [`std::io::BufRead`], so I/O failures reach this error type.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Other(#[from] Box<dyn std::error::Error + Send + Sync>),
}

impl AocError {
    /// Wraps any boxable error as [`AocError::Other`].
    ///
    /// The bridge for helper-crate errors: `parse_char_table(s).map_err(AocError::other)?`.
    /// `?` alone cannot do it — it applies exactly one `From` conversion, so a
    /// `CoreError` would have to be boxed first anyway.
    pub fn other<E>(error: E) -> Self
    where
        E: std::error::Error + Send + Sync + 'static,
    {
        Self::Other(Box::new(error))
    }
}
