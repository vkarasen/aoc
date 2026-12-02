use std::io;

/// Everything that can go wrong when talking to adventofcode.com.
///
/// Library crates in this workspace use `thiserror`; `miette` appears only in
/// the binary crate (`crates/aoc`).
#[derive(Debug, thiserror::Error)]
pub enum WebError {
    /// No session cookie was available and one is required.
    #[error(
        "no Advent of Code session token found: set AOC_SESSION, or write your session cookie \
         (just the token, first line) to $XDG_CONFIG_HOME/aoc/session (~/.config/aoc/session)"
    )]
    MissingSession,

    /// The cookie was sent but adventofcode.com did not accept it (expired or
    /// revoked, or a typo'd token). The payload is the source-specific hint from
    /// [`Session::invalidation_hint`], so the message says which place to fix.
    ///
    /// [`Session::invalidation_hint`]: crate::session::Session::invalidation_hint
    #[error("this session cookie does not work (invalid or expired) — {0}")]
    SessionInvalid(String),

    /// The day is outside the 1..=25 range `AoC` uses.
    #[error("invalid day {0}: Advent of Code runs days 1 through 25")]
    InvalidDay(u8),

    /// The puzzle level is neither 1 nor 2.
    #[error("invalid level {0}: must be 1 (part one) or 2 (part two)")]
    InvalidLevel(u8),

    /// The server answered with a status we do not handle.
    #[error("http error {status} for {url}")]
    Http { status: u16, url: String },

    /// The puzzle (or its input) is not released yet.
    #[error("puzzle not released yet (or the day/session is wrong): the server answered 400/404")]
    NotReleased,

    /// A response body did not look the way it should.
    #[error("parse error: {0}")]
    Parse(String),

    /// Filesystem trouble while reading or writing the cache / session file.
    #[error(transparent)]
    Io(#[from] io::Error),

    /// The request never made it to (or back from) the server.
    #[error("transport error: {0}")]
    Transport(String),

    /// Anything the caller asked for that we could not make sense of.
    #[error("unexpected: {0}")]
    Unexpected(String),
}
