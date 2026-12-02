//! The process-wide session cookie, and the [`WebError`] to message mapping.

use std::sync::OnceLock;

use aoc_web::{Session, WebError};

use miette::Result;

/// What the user should do when there is no session cookie.
pub(crate) const MISSING_SESSION_HELP: &str =
    "no session cookie — set AOC_SESSION or write it to ~/.config/aoc/session \
     (export it from your browser's adventofcode.com cookies)";

/// A cached session load; the error is flattened to a message because
/// [`WebError`] is not `Clone` and the result is shared for the whole process.
type SessionLoad = std::result::Result<Session, String>;

/// The session, loaded from `AOC_SESSION` / the config file at most once.
pub(crate) fn session() -> Result<&'static Session> {
    static SESSION: OnceLock<SessionLoad> = OnceLock::new();

    match SESSION.get_or_init(|| {
        Session::load_required().map_err(|err| match err {
            WebError::MissingSession => MISSING_SESSION_HELP.to_owned(),
            other => other.to_string(),
        })
    }) {
        Ok(session) => Ok(session),
        Err(message) => Err(miette::miette!("{message}")),
    }
}

/// The session if one is configured, loaded at most once.
///
/// Unlike [`session`], a missing cookie is not an error: `aoc problem` serves
/// Part One anonymously. A session file that cannot be read is treated as "no
/// session" for the same reason — the anonymous path still works.
pub(crate) fn optional_session() -> Option<&'static Session> {
    static OPTIONAL_SESSION: OnceLock<Option<Session>> = OnceLock::new();

    OPTIONAL_SESSION
        .get_or_init(|| Session::load().ok().flatten())
        .as_ref()
}

/// Turns a [`WebError`] into a message that says what the user can do about it.
pub(crate) fn web_error(err: WebError, year: u16, day: u8) -> miette::Report {
    match err {
        WebError::MissingSession => miette::miette!(MISSING_SESSION_HELP),
        // The error already names the source the cookie came from, so it only
        // needs the CLI's rejected marker in front.
        session_invalid @ WebError::SessionInvalid(_) => miette::miette!("✗ {session_invalid}"),
        WebError::NotReleased => {
            miette::miette!("day {year}/{day} is not released yet (or your session is invalid)")
        }
        WebError::Http { status, url } => miette::miette!("HTTP {status} for {url}"),
        other => miette::Report::from_err(other),
    }
}
