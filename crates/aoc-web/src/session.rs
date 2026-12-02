//! Session-cookie handling for adventofcode.com.
//!
//! The token is looked for in two places, in order:
//!
//! 1. the `AOC_SESSION` environment variable,
//! 2. the first line of `$XDG_CONFIG_HOME/aoc/session` (`~/.config/aoc/session`).
//!
//! A secret manager can be swapped in later by replacing [`Session::load`];
//! everything else only ever sees an opaque [`Session`].

use std::env;
use std::fmt;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use directories::ProjectDirs;

use crate::cache::APP_NAME;
use crate::error::WebError;

/// Environment variable holding the session token.
pub const SESSION_ENV_VAR: &str = "AOC_SESSION";

/// File name (inside the XDG config dir) holding the session token.
pub const SESSION_FILE_NAME: &str = "session";

/// An AoC session cookie value.
///
/// `Debug` is hand-written so the token never ends up in logs.
#[derive(Clone, PartialEq, Eq)]
pub struct Session(String);

impl Session {
    /// Builds a session from a raw token, trimming surrounding whitespace.
    pub fn new(token: impl Into<String>) -> Self {
        Self(token.into().trim().to_owned())
    }

    /// The raw cookie value (no `session=` prefix).
    pub fn token(&self) -> &str {
        &self.0
    }

    /// Reads the token from `AOC_SESSION`, if set and non-empty.
    pub fn from_env() -> Option<Self> {
        let raw = env::var(SESSION_ENV_VAR).ok()?;
        let session = Self::new(raw);
        (!session.token().is_empty()).then_some(session)
    }

    /// Reads the token from the first line of the XDG config file.
    ///
    /// A missing file, or one whose first line is empty, yields `Ok(None)`.
    pub fn from_file() -> Result<Option<Self>, WebError> {
        let Some(path) = session_file_path() else {
            return Ok(None);
        };
        match fs::read_to_string(&path) {
            Ok(contents) => {
                let first = contents.lines().next().unwrap_or_default();
                let session = Self::new(first);
                Ok((!session.token().is_empty()).then_some(session))
            }
            Err(err) if err.kind() == ErrorKind::NotFound => Ok(None),
            Err(err) => Err(err.into()),
        }
    }

    /// Env var first, then the config file; `None` when neither is present.
    pub fn load() -> Result<Option<Self>, WebError> {
        if let Some(session) = Self::from_env() {
            return Ok(Some(session));
        }
        Self::from_file()
    }

    /// Like [`Session::load`], but a missing token becomes
    /// [`WebError::MissingSession`] (the friendly "how do I set this" error).
    pub fn load_required() -> Result<Self, WebError> {
        Self::load()?.ok_or(WebError::MissingSession)
    }
}

impl fmt::Debug for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Session(<redacted>)")
    }
}

impl From<&str> for Session {
    fn from(token: &str) -> Self {
        Self::new(token)
    }
}

impl From<String> for Session {
    fn from(token: String) -> Self {
        Self::new(token)
    }
}

/// `$XDG_CONFIG_HOME/aoc/session`, or `None` when no home directory is known.
pub fn session_file_path() -> Option<PathBuf> {
    ProjectDirs::from("", "", APP_NAME).map(|dirs| dirs.config_dir().join(SESSION_FILE_NAME))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_is_trimmed() {
        assert_eq!(Session::new("  abc123\n").token(), "abc123");
    }

    #[test]
    fn debug_does_not_leak_the_token() {
        let session = Session::new("secret-token");
        let rendered = format!("{session:?}");
        assert!(!rendered.contains("secret-token"), "got {rendered}");
    }

    #[test]
    fn empty_token_is_not_a_session() {
        assert_eq!(Session::new("").token(), "");
        assert!(Session::new("\n\t ").token().is_empty());
    }

    #[test]
    fn session_file_path_ends_with_app_and_file() {
        let path = session_file_path().expect("test host has a home dir");
        assert!(path.ends_with("aoc/session"), "got {}", path.display());
    }
}
