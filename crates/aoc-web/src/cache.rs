//! On-disk cache for puzzle inputs — and the record of which session filled it.
//!
//! Layout:
//!
//! * `$XDG_CACHE_HOME/aoc/inputs/{year}/day{day:02}.txt` — the inputs, e.g.
//!   `~/.cache/aoc/inputs/2024/day07.txt`,
//! * `$XDG_CACHE_HOME/aoc/problems/{year}/day{day:02}.md` — the puzzle
//!   descriptions (Part One, and Part Two when the session has earned it),
//! * `$XDG_STATE_HOME/aoc/session-fingerprint` — the lowercase-hex sha256 of the
//!   session token that last submitted, so that a session swap can be noticed
//!   before a cached input is sent to Advent of Code with an answer.
//!
//! Cached inputs belong to the account that downloaded them: a different session
//! means different puzzle inputs. [`reconcile_submit_cache`] compares the
//! recorded fingerprint with the current session and clears the inputs only when
//! they actually differ, so the ordinary case — the same cookie as last time —
//! keeps reusing the cache. The token itself is never written to disk, only its
//! hash.

use std::fs;
use std::path::{Path, PathBuf};

use directories::ProjectDirs;

use crate::error::WebError;
use crate::session::Session;

/// Application directory name shared by the cache and config lookups.
pub const APP_NAME: &str = "aoc";

/// File name (inside the XDG state dir) holding the last-submitting session's
/// fingerprint.
pub const SESSION_FINGERPRINT_FILE_NAME: &str = "session-fingerprint";

/// Root of the cache tree (`$XDG_CACHE_HOME/aoc`).
///
/// Falls back to `.cache/aoc` relative to the working directory on hosts with
/// no home directory at all, which keeps the crate usable in odd sandboxes.
#[must_use]
pub fn cache_root() -> PathBuf {
    ProjectDirs::from("", "", APP_NAME).map_or_else(
        || PathBuf::from(".cache").join(APP_NAME),
        |dirs| dirs.cache_dir().to_path_buf(),
    )
}

/// Directory holding the inputs for one year.
#[must_use]
pub fn inputs_dir(year: u16) -> PathBuf {
    cache_root().join("inputs").join(year.to_string())
}

/// Cache path for one puzzle input: `.../aoc/inputs/{year}/day{day:02}.txt`.
///
/// The day is zero-padded, so day 7 of 2024 lives in `day07.txt`.
#[must_use]
pub fn input_path(year: u16, day: u8) -> PathBuf {
    inputs_dir(year).join(format!("day{day:02}.txt"))
}

/// Directory holding the problem descriptions for one year.
#[must_use]
pub fn problems_dir(year: u16) -> PathBuf {
    cache_root().join("problems").join(year.to_string())
}

/// Cache path for one puzzle description:
/// `.../aoc/problems/{year}/day{day:02}.md`.
#[must_use]
pub fn problem_path(year: u16, day: u8) -> PathBuf {
    problems_dir(year).join(format!("day{day:02}.md"))
}

/// Reads a cached description, if it exists and is valid UTF-8.
///
/// Same contract as [`read_cached`]: the cache is an optimisation, so every IO
/// problem reads as a miss.
#[must_use]
pub fn read_cached_problem(year: u16, day: u8) -> Option<String> {
    fs::read_to_string(problem_path(year, day)).ok()
}

/// Writes a description to the cache, creating parent directories as needed.
///
/// Returns the path written, which is what `aoc problem` prints.
///
/// # Errors
///
/// Returns [`WebError::Io`] when a parent directory cannot be created or the
/// file cannot be written.
pub fn write_cached_problem(year: u16, day: u8, contents: &str) -> Result<PathBuf, WebError> {
    let path = problem_path(year, day);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, contents)?;
    Ok(path)
}

/// Reads a cached input, if it exists and is valid UTF-8.
///
/// IO errors other than "not found" are swallowed: the cache is a pure
/// optimisation, so a miss is always a signal to fetch again.
#[must_use]
pub fn read_cached(year: u16, day: u8) -> Option<String> {
    fs::read_to_string(input_path(year, day)).ok()
}

/// Writes an input to the cache, creating parent directories as needed.
///
/// Returns the path written, which is what callers hand back to the puzzle
/// runners.
///
/// # Errors
///
/// Returns [`WebError::Io`] when a parent directory cannot be created or the
/// file cannot be written.
pub fn write_cached(year: u16, day: u8, contents: &str) -> Result<PathBuf, WebError> {
    let path = input_path(year, day);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, contents)?;
    Ok(path)
}

/// Removes a cached input; `Ok(true)` when something was deleted.
///
/// # Errors
///
/// Returns [`WebError::Io`] for any failure other than the file being absent.
pub fn clear_cached(year: u16, day: u8) -> Result<bool, WebError> {
    match fs::remove_file(input_path(year, day)) {
        Ok(()) => Ok(true),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(err) => Err(err.into()),
    }
}

/// Removes every cached input (`$XDG_CACHE_HOME/aoc/inputs`).
///
/// Cached inputs belong to the account that downloaded them, so a session swap
/// invalidates all of them — not just the day being run: anything left behind
/// would be reused by a later `run`/`fetch` under the new session. A missing
/// tree is not an error.
///
/// # Errors
///
/// Returns [`WebError::Io`] when the tree exists but cannot be removed.
pub fn clear_inputs() -> Result<(), WebError> {
    match fs::remove_dir_all(cache_root().join("inputs")) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err.into()),
    }
}

/// Joins a custom cache root with the input layout.
///
/// [`input_path`] is this with [`cache_root`] filled in; tests use it to point
/// the layout at a temporary directory without touching the environment.
#[must_use]
pub fn input_path_in(root: &Path, year: u16, day: u8) -> PathBuf {
    root.join("inputs")
        .join(year.to_string())
        .join(format!("day{day:02}.txt"))
}

/// Joins a custom cache root with the problem layout.
///
/// [`problem_path`] is this with [`cache_root`] filled in; tests use it to point
/// the layout at a temporary directory without touching the environment.
#[must_use]
pub fn problem_path_in(root: &Path, year: u16, day: u8) -> PathBuf {
    root.join("problems")
        .join(year.to_string())
        .join(format!("day{day:02}.md"))
}

/// `$XDG_STATE_HOME/aoc/session-fingerprint`.
///
/// Falls back to `.local/state/aoc/session-fingerprint` relative to the working
/// directory on hosts with no home directory at all, mirroring [`cache_root`].
#[must_use]
pub fn session_fingerprint_path() -> PathBuf {
    state_root().join(SESSION_FINGERPRINT_FILE_NAME)
}

/// Root of the state tree (`$XDG_STATE_HOME/aoc`), with the same no-home
/// fallback as the cache.
fn state_root() -> PathBuf {
    ProjectDirs::from("", "", APP_NAME)
        .and_then(|dirs| dirs.state_dir().map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from(".local").join("state").join(APP_NAME))
}

/// The recorded fingerprint, if there is one.
///
/// A missing, unreadable, or empty file is `None` — the state file is a hint,
/// never something that should stop a run.
#[must_use]
pub fn read_session_fingerprint() -> Option<String> {
    let raw = fs::read_to_string(session_fingerprint_path()).ok()?;
    let trimmed = raw.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

/// Records `fingerprint` as the session that owns the cache, creating the state
/// directory as needed.
///
/// # Errors
///
/// Returns [`WebError::Io`] when the state directory cannot be created or the
/// fingerprint file cannot be written.
pub fn write_session_fingerprint(fingerprint: &str) -> Result<(), WebError> {
    let path = session_fingerprint_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, format!("{fingerprint}\n"))?;
    Ok(())
}

/// Whether the cache has to be thrown away before this submit.
///
/// Only a *change* of session invalidates the cache: with nothing recorded yet
/// the cache can only have been filled by the session in hand (that is what
/// `aoc fetch`/`aoc run` did), so it is kept as-is.
#[must_use]
pub fn should_clear(stored: Option<&str>, current: &str) -> bool {
    match stored {
        Some(stored) => stored != current,
        None => false,
    }
}

/// Brings the input cache in line with `session` before an input is used for a
/// submit: clears it when a *different* session filled it, then records
/// `session` as the owner.
///
/// The network is not touched here — proving the cookie works is
/// [`Client::check_session`]'s job — which keeps this testable offline.
///
/// [`Client::check_session`]: crate::client::Client::check_session
///
/// # Errors
///
/// Propagates [`clear_inputs`] and [`write_session_fingerprint`], the two
/// filesystem steps it performs.
pub fn reconcile_submit_cache(session: &Session) -> Result<(), WebError> {
    let current = session.fingerprint();
    if should_clear(read_session_fingerprint().as_deref(), &current) {
        clear_inputs()?;
    }
    write_session_fingerprint(&current)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Mutex, MutexGuard};

    /// The XDG paths are process-global, so the tests that point them at a
    /// temporary directory take turns.
    static XDG_LOCK: Mutex<()> = Mutex::new(());

    /// A unique, not-yet-existing directory inside the temp dir.
    fn temp_root(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!("aoc-web-cache-{tag}-{}", std::process::id()))
    }

    /// Points `XDG_STATE_HOME`/`XDG_CACHE_HOME` at a fresh temp tree for the
    /// duration of the guard, and hands back the guard plus that tree.
    fn temp_xdg(tag: &str) -> (MutexGuard<'static, ()>, PathBuf) {
        let lock = XDG_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let root = temp_root(tag);
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("state")).unwrap();
        fs::create_dir_all(root.join("cache")).unwrap();
        std::env::set_var("XDG_STATE_HOME", root.join("state"));
        std::env::set_var("XDG_CACHE_HOME", root.join("cache"));
        (lock, root)
    }

    /// Drops the temp tree and the env overrides.
    fn cleanup(root: &Path) {
        std::env::remove_var("XDG_STATE_HOME");
        std::env::remove_var("XDG_CACHE_HOME");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn input_path_zero_pads_the_day() {
        let path = input_path(2024, 1);
        assert!(
            path.ends_with("aoc/inputs/2024/day01.txt"),
            "got {}",
            path.display()
        );
        assert_eq!(path.file_name().unwrap().to_string_lossy(), "day01.txt");
    }

    #[test]
    fn input_path_keeps_two_digit_days() {
        let path = input_path(2015, 25);
        assert!(
            path.ends_with("aoc/inputs/2015/day25.txt"),
            "got {}",
            path.display()
        );
    }

    #[test]
    fn input_path_is_year_scoped() {
        assert_ne!(input_path(2023, 3), input_path(2024, 3));
        assert!(input_path(2023, 3).to_string_lossy().contains("/2023/"));
    }

    #[test]
    fn input_path_in_matches_input_path_tail() {
        let root = Path::new("/tmp/cache-root");
        let path = input_path_in(root, 2024, 9);
        assert_eq!(path, PathBuf::from("/tmp/cache-root/inputs/2024/day09.txt"));
    }

    #[test]
    fn write_then_read_roundtrip_in_temp_root() {
        let root = temp_root("roundtrip");
        let _ = fs::remove_dir_all(&root);
        let path = input_path_in(&root, 2024, 12);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "1\n2\n3\n").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "1\n2\n3\n");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn read_cached_misses_for_a_far_future_day() {
        // Nothing should ever be cached for 9999/day 25.
        assert_eq!(read_cached(9999, 25), None);
    }

    #[test]
    fn problem_path_zero_pads_the_day_and_uses_markdown() {
        let path = problem_path(2024, 1);
        assert!(
            path.ends_with("aoc/problems/2024/day01.md"),
            "got {}",
            path.display()
        );
        assert_eq!(path.file_name().unwrap().to_string_lossy(), "day01.md");
    }

    #[test]
    fn problem_path_is_year_scoped_and_is_not_an_input_path() {
        assert_ne!(problem_path(2023, 3), problem_path(2024, 3));
        assert_ne!(problem_path(2024, 3), input_path(2024, 3));
        assert!(problem_path(2024, 3).to_string_lossy().contains("/2024/"));
    }

    #[test]
    fn problem_path_in_matches_problem_path_tail() {
        let root = Path::new("/tmp/cache-root");
        assert_eq!(
            problem_path_in(root, 2015, 25),
            PathBuf::from("/tmp/cache-root/problems/2015/day25.md")
        );
    }

    #[test]
    fn a_written_problem_reads_back() {
        let (_lock, root) = temp_xdg("problem-roundtrip");
        assert_eq!(read_cached_problem(2024, 1), None, "nothing cached yet");

        let path = write_cached_problem(2024, 1, "# Day 1\n").unwrap();
        assert!(path.is_file(), "got {}", path.display());
        assert_eq!(read_cached_problem(2024, 1).as_deref(), Some("# Day 1\n"));

        cleanup(&root);
    }

    #[test]
    fn session_fingerprint_path_ends_with_app_and_file() {
        let path = session_fingerprint_path();
        assert!(
            path.ends_with("aoc/session-fingerprint"),
            "got {}",
            path.display()
        );
    }

    #[test]
    fn should_clear_only_on_a_changed_session() {
        assert!(!should_clear(None, "aaaa"), "first submit keeps the cache");
        assert!(
            !should_clear(Some("aaaa"), "aaaa"),
            "same session, no clear"
        );
        assert!(should_clear(Some("aaaa"), "bbbb"), "changed session, clear");
    }

    #[test]
    fn a_recorded_fingerprint_round_trips() {
        let (_lock, root) = temp_xdg("fingerprint-roundtrip");
        assert_eq!(read_session_fingerprint(), None, "nothing recorded yet");

        write_session_fingerprint("abcd").unwrap();
        assert_eq!(read_session_fingerprint().as_deref(), Some("abcd"));

        cleanup(&root);
    }

    #[test]
    fn an_empty_fingerprint_file_reads_as_none() {
        let (_lock, root) = temp_xdg("fingerprint-empty");
        write_session_fingerprint("   ").unwrap();
        assert_eq!(read_session_fingerprint(), None);

        cleanup(&root);
    }

    #[test]
    fn first_submit_records_the_fingerprint_and_keeps_the_cache() {
        let (_lock, root) = temp_xdg("reconcile-first");
        let cached = input_path(2024, 1);
        cache_file(&cached, "cached input\n");

        let session = Session::new("first-session");
        reconcile_submit_cache(&session).unwrap();

        assert_eq!(
            read_session_fingerprint().as_deref(),
            Some(session.fingerprint().as_str()),
            "the fingerprint is recorded"
        );
        assert!(cached.is_file(), "an unchanged session keeps the cache");

        cleanup(&root);
    }

    #[test]
    fn an_unchanged_session_keeps_the_cache() {
        let (_lock, root) = temp_xdg("reconcile-unchanged");
        let cached = input_path(2024, 1);
        cache_file(&cached, "cached input\n");

        let session = Session::new("same-session");
        reconcile_submit_cache(&session).unwrap();
        reconcile_submit_cache(&session).unwrap();

        assert!(cached.is_file(), "the second run reuses the cache");

        cleanup(&root);
    }

    #[test]
    fn a_changed_session_clears_the_cache_and_records_the_new_fingerprint() {
        let (_lock, root) = temp_xdg("reconcile-changed");
        let cached = input_path(2024, 1);
        cache_file(&cached, "cached input\n");
        write_session_fingerprint("0".repeat(64).as_str()).unwrap();

        let session = Session::new("second-session");
        reconcile_submit_cache(&session).unwrap();

        assert!(
            !cached.exists(),
            "a changed session throws the cached input away"
        );
        assert_eq!(
            read_session_fingerprint().as_deref(),
            Some(session.fingerprint().as_str()),
            "the new fingerprint replaces the old one"
        );

        cleanup(&root);
    }

    /// Creates `path` (and its parents) with `contents`.
    fn cache_file(path: &Path, contents: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }
}
