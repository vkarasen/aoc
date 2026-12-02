//! Session-cookie handling for adventofcode.com.
//!
//! The token is looked for in two places, in order:
//!
//! 1. the `AOC_SESSION` environment variable,
//! 2. the first line of `$XDG_CONFIG_HOME/aoc/session` (`~/.config/aoc/session`).
//!
//! A secret manager can be swapped in later by replacing [`Session::load`];
//! everything else only ever sees an opaque [`Session`].
//!
//! A session also remembers *where* its token came from ([`Source`]), so a
//! rejected cookie can be reported with a pointer to the exact place to fix
//! ([`Session::invalidation_hint`]).

use std::env;
use std::fmt;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use directories::ProjectDirs;
use sha2::{Digest, Sha256};

use crate::cache::APP_NAME;
use crate::error::WebError;

/// Environment variable holding the session token.
pub const SESSION_ENV_VAR: &str = "AOC_SESSION";

/// File name (inside the XDG config dir) holding the session token.
pub const SESSION_FILE_NAME: &str = "session";

/// Where a session token was found.
///
/// `Debug` is fine here: this never holds the token itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// The [`SESSION_ENV_VAR`] environment variable.
    Env,
    /// The first line of this file — the resolved path that was actually
    /// opened, so it already honours `XDG_CONFIG_HOME`.
    File(PathBuf),
}

/// An `AoC` session cookie value, plus where it was read from.
///
/// `Debug` is hand-written so the token never ends up in logs.
#[derive(Clone, PartialEq, Eq)]
pub struct Session {
    token: String,
    source: Source,
}

impl Session {
    /// Builds a session from a raw token, trimming surrounding whitespace.
    ///
    /// There is no file involved, so the source is recorded as
    /// [`Source::Env`]: that is the only other place a token comes from, and it
    /// makes a rejected token from a caller-built session point at the
    /// environment variable.
    pub fn new(token: impl Into<String>) -> Self {
        Self::with_source(token, Source::Env)
    }

    /// Builds a session from a raw token and an explicit source, trimming
    /// surrounding whitespace.
    pub fn with_source(token: impl Into<String>, source: Source) -> Self {
        Self {
            token: token.into().trim().to_owned(),
            source,
        }
    }

    /// The raw cookie value (no `session=` prefix).
    #[must_use]
    pub fn token(&self) -> &str {
        &self.token
    }

    /// Where this token was read from.
    #[must_use]
    pub fn source(&self) -> &Source {
        &self.source
    }

    /// A stable, non-reversible identifier for this token: the lowercase-hex
    /// sha256 of its bytes (64 characters).
    ///
    /// Used to notice that the session cookie was swapped between runs (a
    /// different account means different puzzle inputs) without ever writing
    /// the token itself to disk.
    #[must_use]
    pub fn fingerprint(&self) -> String {
        let digest = Sha256::digest(self.token().as_bytes());
        format!("{digest:x}")
    }

    /// What the user has to change when this cookie is rejected.
    ///
    /// Rendered as the tail of [`WebError::SessionInvalid`], so it names the one
    /// place the token actually came from instead of listing every possibility.
    /// For a token read from a file it is the path that was actually opened
    /// (the `directories`-resolved one, so `XDG_CONFIG_HOME` is honoured) rather
    /// than a hardcoded `~/…` string.
    #[must_use]
    pub fn invalidation_hint(&self) -> String {
        match &self.source {
            Source::Env => format!(
                "the {SESSION_ENV_VAR} environment variable is set — unset it or set it to a \
                 fresh cookie"
            ),
            Source::File(path) => format!("overwrite or delete {}", path.display()),
        }
    }

    /// Reads the token from `AOC_SESSION`, if set and non-empty.
    #[must_use]
    pub fn from_env() -> Option<Self> {
        Self::from_env_value(env::var(SESSION_ENV_VAR).ok())
    }

    /// [`Session::from_env`] over an explicit value, so the parsing is testable
    /// without touching the process environment.
    fn from_env_value(raw: Option<String>) -> Option<Self> {
        let raw = raw?;
        let session = Self::new(raw);
        (!session.token().is_empty()).then_some(session)
    }

    /// Reads the token from the first line of the XDG config file.
    ///
    /// A missing file, or one whose first line is empty, yields `Ok(None)`.
    ///
    /// # Errors
    ///
    /// Returns [`WebError::Io`] when the config file exists but cannot be read.
    pub fn from_file() -> Result<Option<Self>, WebError> {
        let Some(path) = session_file_path() else {
            return Ok(None);
        };
        Self::from_path(&path)
    }

    /// [`Session::from_file`] at an explicit path, which is recorded as the
    /// session's [`Source::File`].
    ///
    /// # Errors
    ///
    /// Returns [`WebError::Io`] when `path` exists but cannot be read.
    pub fn from_path(path: &Path) -> Result<Option<Self>, WebError> {
        match fs::read_to_string(path) {
            Ok(contents) => {
                let first = contents.lines().next().unwrap_or_default();
                let session = Self::with_source(first, Source::File(path.to_path_buf()));
                Ok((!session.token().is_empty()).then_some(session))
            }
            Err(err) if err.kind() == ErrorKind::NotFound => Ok(None),
            Err(err) => Err(err.into()),
        }
    }

    /// Env var first, then the config file; `None` when neither is present.
    ///
    /// # Errors
    ///
    /// Propagates [`Session::from_file`].
    pub fn load() -> Result<Option<Self>, WebError> {
        if let Some(session) = Self::from_env() {
            return Ok(Some(session));
        }
        Self::from_file()
    }

    /// Like [`Session::load`], but a missing token becomes
    /// [`WebError::MissingSession`] (the friendly "how do I set this" error).
    ///
    /// # Errors
    ///
    /// Returns [`WebError::MissingSession`] when there is no token anywhere, and
    /// propagates [`Session::load`] otherwise.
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

/// The resolved config file path: `$XDG_CONFIG_HOME/aoc/session`, or `None` when
/// no home directory is known.
#[must_use]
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
        assert_eq!(Session::new("\n\t ").token(), "");
        assert_eq!(Session::from_env_value(Some(String::new())), None);
        assert_eq!(Session::from_env_value(None), None);
    }

    #[test]
    fn the_environment_is_the_source_for_a_built_session() {
        assert_eq!(Session::new("abc").source(), &Source::Env);
        let session = Session::from_env_value(Some("abc".to_owned())).unwrap();
        assert_eq!(session.source(), &Source::Env);
    }

    #[test]
    fn the_fingerprint_is_64_lowercase_hex_chars() {
        let fingerprint = Session::new("token").fingerprint();
        assert_eq!(fingerprint.len(), 64, "got {fingerprint}");
        assert!(
            fingerprint
                .chars()
                .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)),
            "got {fingerprint}"
        );
    }

    #[test]
    fn the_fingerprint_is_stable_for_one_token_and_differs_between_tokens() {
        assert_eq!(
            Session::new("token").fingerprint(),
            Session::new(" token ").fingerprint(),
            "whitespace is trimmed before hashing"
        );
        assert_ne!(
            Session::new("token").fingerprint(),
            Session::new("other-token").fingerprint()
        );
    }

    #[test]
    fn the_fingerprint_hashes_the_token_bytes() {
        // sha256("") is the well-known empty-input digest; if this holds, the
        // token bytes really are what goes into the hash.
        assert_eq!(
            Session::new("").fingerprint(),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn an_env_session_points_at_the_environment_variable() {
        let hint = Session::new("token").invalidation_hint();
        assert!(hint.contains(SESSION_ENV_VAR), "got {hint}");
        assert!(hint.contains("unset it"), "got {hint}");
    }

    #[test]
    fn a_file_session_points_at_the_resolved_path() {
        let session = Session::with_source(
            "token",
            Source::File(PathBuf::from("/tmp/xdgtest/aoc/session")),
        );
        assert_eq!(
            session.invalidation_hint(),
            "overwrite or delete /tmp/xdgtest/aoc/session"
        );
    }

    #[test]
    fn a_file_session_reads_the_first_line_and_remembers_the_path() {
        let dir = std::env::temp_dir().join(format!("aoc-web-session-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("session");
        fs::write(&path, "  abc123 \nignored second line\n").unwrap();

        let session = Session::from_path(&path).unwrap().expect("non-empty line");
        assert_eq!(session.token(), "abc123");
        assert_eq!(session.source(), &Source::File(path.clone()));
        assert_eq!(
            session.invalidation_hint(),
            format!("overwrite or delete {}", path.display())
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_file_is_not_a_session() {
        let path = std::env::temp_dir().join("aoc-web-session-does-not-exist");
        assert!(Session::from_path(&path).unwrap().is_none());
    }

    #[test]
    fn the_hint_uses_the_xdg_resolved_config_path() {
        // XDG_CONFIG_HOME must win over the ~/.config default, and the hint must
        // print that resolved path verbatim rather than a hardcoded ~/… string.
        let root = std::env::temp_dir().join(format!("aoc-xdgtest-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let dir = root.join(APP_NAME);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join(SESSION_FILE_NAME);
        fs::write(&path, "bogus-cookie\n").unwrap();

        std::env::set_var("XDG_CONFIG_HOME", &root);
        let resolved = session_file_path().expect("test host has a home dir");
        assert_eq!(
            resolved, path,
            "XDG_CONFIG_HOME is honoured when resolving the file"
        );

        let session = Session::from_file()
            .unwrap()
            .expect("the file holds a non-empty token");
        let hint = session.invalidation_hint();
        assert_eq!(
            hint,
            format!("overwrite or delete {}", path.display()),
            "the hint prints the resolved path verbatim"
        );
        assert!(!hint.contains('~'), "no home shorthand: {hint}");

        std::env::remove_var("XDG_CONFIG_HOME");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn session_file_path_ends_with_app_and_file() {
        let path = session_file_path().expect("test host has a home dir");
        assert!(path.ends_with("aoc/session"), "got {}", path.display());
    }
}
